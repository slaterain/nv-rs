//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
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
    const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
    #[test]
    fn bhk_shape_load_binary() {
        Diff::new(entry!(
            0x00c8_4d00,
            geometry_ops::bhkshape::bhk_shape_load_binary(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cases = [
                (1u8, 0x0000_0005u32, 5u32),
                (0, 0x0500_0000, 5),
                (1, 0x24, 0),
                (1, 0x23, 0x23),
                (1, 0xffff_fffe, 0xffff_fffe),
                (0, 0x2400_0000, 0),
            ];
            let (byte, word, _stored) = cases[0];

            e.map(0x0100_0000, 0x0030_0000);

            e.register(SERIALIZABLE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo, word);
            let this = shape(e, cinfo, 0);
            e.mem.set_u32(this + 0x10, 0x77);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e5, byte);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_7650])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_shape_is_equal() {
        Diff::new(
            entry!(0x00c8_4dc0, geometry_ops::bhkshape::bhk_shape_is_equal(Ptr, Ptr) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cases = [
                (true, 0x25u32, 0x05u32, true),
                (true, 0x05, 0x06, false),
                (false, 0x05, 0x05, false),
            ];
            let (base, mine, theirs, _expected) = cases[0];

            e.map(0x0100_0000, 0x0030_0000);

            e.register_double(BASE_IS_EQUAL, move |_, _| u32::from(base).into_ret());
            let this = e.mem.alloc(0x20);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, mine);
            e.mem.set_u32(other + 0x10, theirs);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_flag_turns_a_zero_float_into_one {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn flag_turns_a_zero_float_into_one() {
        Diff::new(entry!(0x00c9_0e00, geometry_ops::support_90_flag_turns_a_zero_float_into_one::flag_turns_a_zero_float_into_one(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f64(0x0101_2060, 0.0);
        let this = e.mem.alloc(0x40);
        let cases = [
            (0u32, 0x0000_0000u32, 0x0000_0000u32),
            (1, 0x0000_0000, 0x3f80_0000),
            (1, 0x8000_0000, 0x3f80_0000),
            (1, 0x4000_0000, 0x4000_0000),
            (1, 0x7fc0_0000, 0x7fc0_0000),
            (0, 0x7f80_0001, 0x7f80_0001),
        ];
        let (flag, before, _after) = cases[0];
            e.mem.set_u32(this, 0);
            e.mem.set_u32(this + 0x24, before);
args![this, flag].to_vec()
}).run().assert_same();
    }
}

mod hkpboxshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpBoxShape;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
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
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }
    #[test]
    fn hkp_box_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00c9_de40,
            geometry_ops::hkpboxshape::hkp_box_shape_cast_ray_impl(
                Ptr<HkpBoxShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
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

            let (from, to, hit_fraction) = ([-5.0, 0.0, 0.0, 0.0], [5.0, 0.0, 0.0, 0.0], 1.0);

            let this = the_box(e);
            let _stream = profile_stream(e);
            let input = e.mem.alloc(0x30);
            store_vec(e, input, from);
            store_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem.set_f32(output + 0x10, hit_fraction);
            e.mem.set_u32(output + 0x40, 3);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbasetypes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    fn table_entry(index: u32) -> u32 {
        0x3c23_d70a + ENTRY_STEP * index
    }
    const ENTRY_STEP: u32 = 0xe_69eb;
    #[test]
    fn hk_ufloat8_operator_assign() {
        Diff::new(entry!(0x00ca_9360, geometry_ops::hkbasetypes::hk_ufloat8_operator_assign(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_7000, 0x2000);
        for index in 0..256u32 {
            e.mem.set_u32(0x010c_7948 + 4 * index, table_entry(index));
        }

let (bits,) = (0x3c23_d709,);

        let this = e.mem.alloc(8);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, bits);
        e.mem.set_u8(this, 0x77);
args![this, value].to_vec()
}).run().assert_same();
    }
}

mod hkstring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    #[test]
    fn hk_string_mem_cmp() {
        Diff::new(
            entry!(0x00cb_1290, geometry_ops::hkstring::hk_string_mem_cmp(Ptr, Ptr, u32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (left, right, count) = (b"abcdefgh", b"abcdefgh", 8);

            let l = put_string(e, left);
            let r = put_string(e, right);
            args![l, r, count].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkMapBase;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn hk_map_base_insert() {
        Diff::new(entry!(
            0x00cb_1bc0,
            geometry_ops::hkmap::hk_map_base_insert(Ptr<HkMapBase>, Ptr, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
            let storage = e.mem.alloc(8 * 16);
            e.call(0x00cb_1b80, &args![map, storage, 8 * 16u32]);
            let allocator = e.mem.alloc(16);
            let (key, value) = ((1u32, 2u32), (3u32, 4u32));
            args![map, allocator, key.0, key.1, value.0, value.1].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const ISLAND_ENTITIES: u32 = 0x48;
    fn island(e: &mut Engine, id: u32) -> u32 {
        let island = e.mem.alloc(0x6c);
        let entities = e.mem.alloc(4);
        let entity = e.mem.alloc(0x210);
        e.mem.set_u32(entity + 0xd4, id);
        e.mem.set_u32(entities, entity);
        e.mem.set_u32(island + ISLAND_ENTITIES, entities);
        island
    }
    #[test]
    fn orders_islands_by_the_unique_id_of_their_first_entity() {
        Diff::new(entry!(0x00cb_3f90, geometry_ops::hkpworldoperationutil::orders_islands_by_the_unique_id_of_their_first_entity(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let low = island(e, 5);
        let high = island(e, 0x8000_0000);
let (a,b,) = (low, high,);

        let result = e.mem.alloc(4);
        e.mem.set_u32(result, 0xaaaa_aaaa);
args![result, a, b].to_vec()
}).run().assert_same();
    }
}

mod bhkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    use std::rc::Rc;
    const LIST_CLEAR: u32 = 0x00b4_df30;
    const POOL_FREE: u32 = 0x00aa_4060;
    pub(crate) type Calls = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    fn three_nodes(e: &mut Engine, a: u32, b: u32, c: u32) -> [u32; 3] {
        let nodes = [e.mem.alloc(8), e.mem.alloc(8), e.mem.alloc(8)];
        for (i, value) in [a, b, c].into_iter().enumerate() {
            e.mem.set_u32(nodes[i], value);
            e.mem
                .set_u32(nodes[i] + 4, nodes.get(i + 1).copied().unwrap_or(0));
        }
        nodes
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn list_remove_unlinks_the_middle_node_then_the_head_then_empties_the_list() {
        Diff::new(entry!(0x00cb_c810, geometry_ops::bhkliquidaction::list_remove_unlinks_the_middle_node_then_the_head_then_empties_the_list(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Calls = Rc::default();
        record(e, LIST_CLEAR, 0, &log);
        record(e, POOL_FREE, 0, &log);
        let [head, _second, _third] = three_nodes(e, 0xa, 0xb, 0xc);
let (head,value,) = (head, 0xd,);

        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, value);
args![head, slot].to_vec()
}).run().assert_same();
    }
}

mod hkphavoksnapshot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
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
    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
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
        e.register_double(ALLOC_DOUBLE, move |e, a| {
            sink.borrow_mut().push((ALLOC_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        log_double(e, log, FREE_DOUBLE, 0);
        allocator
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    const ALLOC_DOUBLE: u32 = 0x0900_0021;
    const FREE_DOUBLE: u32 = 0x0900_0022;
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
    fn the_list_destructor_destroys_its_items_and_frees_an_owned_block() {
        Diff::new(entry!(0x00cc_0ae0, geometry_ops::hkphavoksnapshot::the_list_destructor_destroys_its_items_and_frees_an_owned_block(Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let cases = [
            (3u32, 0x10u32, true),
            (3, 0x8000_0010, false),
            (0, 0x10, true),
        ];
        let (size, capacity, _freed) = cases[0];

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = memory(e, &log);
            let first = logging_object(e, &log, 0x00e2_0000);
            let second = logging_object(e, &log, 0x00e3_0000);
            let data = e.mem.alloc(0x40);
            for (index, item) in [first, 0, second].into_iter().enumerate() {
                e.mem.set_u32(data + 4 * index as u32, item);
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, size);
            e.mem.set_u32(this + 0x10, capacity);
args![this].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }
}

mod bhkplaneshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use engine_typed::havok::geometry_ops::layouts::BhkPlaneShape;
    const CLASS_RTTI: u32 = 0x0126_8670;
    const OBJECT_COUNT: u32 = 0x0126_866c;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_COUNT: u32 = 0x0126_8f8c;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPlaneShape> {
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
    #[test]
    fn bhk_plane_shape_copy_members() {
        Diff::new(entry!(
            0x00cc_b2b0,
            geometry_ops::bhkplaneshape::bhk_plane_shape_copy_members(Ptr<BhkPlaneShape>, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cases = [
                (2.5f32.to_bits(), Some(2.5f32)),
                (1.0f32.to_bits(), None),
                (0.0f32.to_bits(), Some(0.0)),
                (0x7fc0_0000, Some(f32::NAN)),
                (0x7f80_0001, Some(f32::NAN)),
            ];
            let (bits, _multiplier) = cases[0];

            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let cinfo = e.mem.alloc(0x50);
            for index in 0..8u32 {
                e.mem.set_f32(cinfo + 0x20 + 4 * index, 1.0 + index as f32);
            }
            e.mem.set_f32(cinfo + 0x1c, 9.0);
            e.mem.set_f32(cinfo + 0x40, 9.0);
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            e.register(SHAPE_COPY_MEMBERS, |_, _| Ret::default());
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let process = e.mem.alloc(0x20);
            e.mem.set_u32(process + 0x10, bits);
            args![this, 0x5000u32, process].to_vec()
        })
        .goes_by_address(&[0x00c8_4df0])
        .run()
        .assert_same();
    }
}

mod hkpsphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpSphereShape;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x0101_6410;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const HUNDRED: u32 = 0x0101_7a40;
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;
    pub(crate) const ONES: u32 = 0x010c_7170;
    const ONES_RAY_UTIL: u32 = 0x010e_c7f0;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    const THREE_VECTOR: u32 = 0x010c_71c0;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const X87_SQRT: u32 = 0x00ec_6040;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }
    fn sphere(e: &mut Engine, radius: f32) -> Ptr<HkpSphereShape> {
        let this = e.new_object::<HkpSphereShape>();
        e.set(this, HkpSphereShape::m_radius, radius);
        this
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_sphere_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00cd_8190,
            geometry_ops::hkpsphereshape::hkp_sphere_shape_cast_ray_impl(
                Ptr<HkpSphereShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let (from, to) = ([0.0, 0.0, 5.0, 0.0], [0.0, 0.0, -5.0, 0.0]);

            let this = sphere(e, 1.0);
            let _stream = profile_stream(e);
            let input = e.mem.alloc(0x20);
            store_vec(e, input, from);
            store_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem.set_f32(output + 0x10, 1.0);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_util_cast_ray_util() {
        Diff::new(entry!(0x00cd_85c0, geometry_ops::hkpsphereshape::hkp_sphere_util_cast_ray_util(Ptr, f32, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(HUNDRED, 100.0f64);
        e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
            e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
        }
        e.register_double(X87_SQRT, |_, a| {
            let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
            Ret {
                st0: argument.sqrt(),
                ..Ret::default()
            }
        });


let (radius,from,to,hit_fraction,) = (1.0f32,
            [0.0, 0.0, 5.0, 0.0],
            [0.0, 0.0, -5.0, 0.0],
            1.0,);

        let rays = e.mem.alloc(0x20);
        store_vec(e, rays, from);
        store_vec(e, rays + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, hit_fraction);
        e.mem.set_u32(output + 0x40, 2);
        let result = e.mem.alloc(8);
args![result, radius, rays, output].to_vec()
}).run().assert_same();
    }
}

mod hkqstransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const VECTOR_ONES: u32 = 0x010c_7170;
    fn transform(e: &mut Engine, translation: Vec4, quaternion: Vec4, scale: Vec4) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, translation);
        store_vec(e, block + 0x10, quaternion);
        store_vec(e, block + 0x20, scale);
        block
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hk_qs_transform_is_approximately_equal() {
        Diff::new(entry!(0x00ce_5120, geometry_ops::hkqstransform::hk_qs_transform_is_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0020_0000);
        store_vec(e, VECTOR_ONES, [1.0; 4]);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);

        let h = std::f32::consts::FRAC_1_SQRT_2;
        let a = transform(
            e,
            [1.0, 2.0, 3.0, 0.0],
            [0.0, 0.0, h, h],
            [1.0, 1.0, 1.0, 1.0],
        );
        let same = transform(
            e,
            [1.0, 2.0, 3.0, 9.0],
            [0.0, 0.0, h, h],
            [1.0, 1.0, 1.0, 5.0],
        );
let (a,b,epsilon,) = (a, same, 0.01,);

        let out = e.mem.alloc(4);
args![a, out, b, epsilon].to_vec()
}).run().assert_same();
    }
}

mod hkpmultithreadedsimulation {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRAINT_QUERY_SET: u32 = 0x00cf_a6e0;
    const CONTINUOUS_PROCESS_ENTRIES: u32 = 0x00d0_c9c0;
    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;
    const JOB_QUEUE_PROCESS_ALL: u32 = 0x00d0_51b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const POST_COLLIDE_JOB: u32 = 0x00d9_31a0;
    const SECTOR_HEADER_ALLOCATE: u32 = 0x00d9_6530;
    const SIM_JOB_QUEUE: u32 = 0xc0;
    const SIM_WORLD: u32 = 0x0c;
    fn island_records(j: &mut Jobs<'_>) -> (u32, [u32; 2]) {
        let e = &mut j.r.e;
        let first = e.mem.alloc(0x40);
        e.mem.set_u16(first + 0x20, 0x5555);
        let third = e.mem.alloc(0x40);
        e.mem.set_u16(third + 0x20, 0x6666);
        let records = e.mem.alloc(0x60);
        for (index, (island, count, start)) in [(first, 3u32, 0u32), (0x22, 4, 3), (third, 0, 7)]
            .into_iter()
            .enumerate()
        {
            let at = records + 0x18 * index as u32;
            e.mem.set_u32(at, island);
            e.mem.set_u32(at + 4, count);
            e.mem.set_u32(at + 8, start);
        }
        e.mem.set_u32(j.r.world + 0x20, 0x22);
        (records, [first, third])
    }
    fn jobs_rig<'a>(e: &'a mut Engine) -> Jobs<'a> {
        let mut r = rig(e);
        let (sim, world) = (r.sim, r.world);
        let queue = r.e.mem.alloc(0x10);
        let integrator = r.e.mem.alloc(0x80);
        let input = r.e.mem.alloc(0x70);
        let owner = r.e.mem.alloc(0x40);
        let query = r.e.mem.alloc(8);
        let e = &mut r.e;
        e.mem.set_u32(sim + SIM_JOB_QUEUE, queue);
        e.mem.set_u32(world + 0xec, 4);
        e.mem.set_u32(world + 0xe8, 8);
        e.mem.set_u32(world + 0x74, 0x4321);
        e.mem.set_u32(world + 0x78, integrator);
        e.mem.set_u32(world + 0x1b8, query);
        e.mem.set_u32(integrator, 0x1357);
        e.mem.set_f32(integrator + 8, 0.25);
        for lane in 0..4 {
            e.mem.set_u32(input + 0x50 + 4 * lane, 1 + lane);
        }
        e.mem.set_u16(owner + 0x20, 0x1234);
        answer(e, SECTOR_HEADER_ALLOCATE, 0xaaaa_0000);
        let jobs = snapshots(e, JOB_QUEUE_ADD_JOB, 1, 0x44);
        let posts: Snapshots = Rc::default();
        let states: Snapshots = Rc::default();
        let (post_sink, state_sink) = (Rc::clone(&posts), Rc::clone(&states));
        e.register_double(POST_COLLIDE_JOB, move |e, a| {
            state_sink.borrow_mut().push(e.mem.bytes(a[0], 0x120));
            post_sink.borrow_mut().push(e.mem.bytes(a[2], 0x30));
            e.mem.set_u32(a[0] + 0xf4, 0xbbbb_0000);
            Ret::default()
        });
        plain(
            e,
            &[
                JOB_QUEUE_PROCESS_ALL,
                CONSTRAINT_QUERY_SET,
                CONTINUOUS_PROCESS_ENTRIES,
            ],
        );
        Jobs {
            r,
            queue,
            input,
            owner,
            jobs,
            posts,
            states,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Jobs<'a> {
        r: Rig<'a>,
        queue: u32,
        input: u32,
        owner: u32,
        jobs: Snapshots,
        posts: Snapshots,
        states: Snapshots,
    }
    type Snapshots = Rc<RefCell<Vec<Vec<u8>>>>;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn plain(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }
    fn rig<'a>(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let stack_top = e.mem.alloc(0x4000);
        let router = e.mem.alloc(0x40);
        e.mem.set_u32(router, stack_top);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        plain(e, &[FREE_BLOCK, FREE_ARRAY]);
        let stream = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let world = e.mem.alloc(0x400);
        let sim = e.mem.alloc(0x200);
        e.mem.set_u32(sim + SIM_WORLD, world);
        Rig {
            e,
            sim,
            world,
            router,
            allocator,
            stack_top,
            stream,
        }
    }
    fn snapshots(e: &mut Engine, address: u32, arg: usize, len: u32) -> Snapshots {
        let seen: Snapshots = Rc::default();
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            sink.borrow_mut().push(e.mem.bytes(a[arg], len));
            Ret::default()
        });
        seen
    }
    const FREE_ARRAY: u32 = 0x0900_0802;
    const FREE_BLOCK: u32 = 0x0900_0801;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        sim: u32,
        world: u32,
        router: u32,
        allocator: u32,
        stack_top: u32,
        stream: u32,
    }
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_CLEAR_UNCONFIRMED: u32 = 0x00cb_1a60;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    fn psi_rig<'a>(e: &'a mut Engine) -> Psi<'a> {
        let mut r = rig(e);
        let world = r.world;
        let e = &mut r.e;
        e.map(0x0400_0000, 0x1000);
        e.map(0x0410_0000, 0x1000);
        e.map(0x0420_0000, 0x1000);
        e.map(0x0430_0000, 0x1000);
        e.mem.set_u32(0x0430_0000 + 0xcc, 0x200);
        let table = e.mem.alloc(0x2000);
        e.mem.set_u32(world + 0x80, table);

        e.mem.set_u32(table + 0x1c30 + 0x40, 1);
        e.mem.set_u8(table + 0x1c34 + 0x40, 1);
        e.mem.set_u32(table + 0x1c30 + 0x80, 1);
        let first = e.mem.alloc(0x200);
        e.mem.set_u32(first + 0xcc, 0x100);
        let second = 0x0400_0000u32;
        e.mem.set_u8(second + 0xe8, 5);
        e.mem.set_u32(second + 0xcc, 0x999);
        let entry = |e: &mut Engine, kind: u8| {
            let entry = e.mem.alloc(0x40);
            e.mem.set_u8(entry + 0xc, kind);
            entry
        };
        let items = [
            entry(e, 0),
            entry(e, 1),
            entry(e, 2),
            entry(e, 0),
            entry(e, 0),
        ];
        e.mem.set_u32(items[4] + 0x14, 0x0410_0000);
        e.mem.set_u32(items[4] + 0x10, 0x0420_0000);
        let blocks = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for (index, item) in items[..4].iter().enumerate() {
            e.mem.set_u32(blocks[0] + 8 * index as u32, *item);
        }
        e.mem.set_u32(blocks[1], items[4]);
        let slots = e.mem.alloc(0x40);
        for slot in 0..4 {
            e.mem.set_u32(slots + 8 * slot, 0xffff_ffff);
        }
        e.mem.set_u32(slots + 8, 5);
        e.mem.set_u32(slots + 12, first);
        e.mem.set_u32(slots + 24, 6);
        e.mem.set_u32(slots + 28, second);
        let entities = e.mem.alloc(0x10);
        e.mem.set_u32(entities, slots);
        e.mem.set_u32(entities + 4, 2);
        e.mem.set_u32(entities + 8, 3);
        let used = Rc::new(Cell::new(0usize));
        let fills = [(blocks[0], 4u32), (blocks[1], 1)];
        e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
            let (block, count) = fills[used.get()];
            used.set(used.get() + 1);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 4, count);
            e.mem.set_u32(a[1] + 8, count);
            Ret::default()
        });
        let present = items[3];
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: u32::from(a[1] == present),
            ..Ret::default()
        });
        let grown: Rc<RefCell<Vec<u32>>> = Rc::default();
        let sink = Rc::clone(&grown);
        e.register_double(ARRAY_GROW, move |e, a| {
            let data = e.mem.alloc(a[2] * 4);
            sink.borrow_mut().push(data);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        plain(
            e,
            &[
                MAP_RESERVE,
                MAP_INSERT,
                MAP_CLEAR_UNCONFIRMED,
                MAP_CLEAR_AND_DEALLOCATE,
                RELEASE_REFERENCE,
                0x00a2_9680,
                CONTINUOUS_PROCESS_ENTRIES,
                0x00c9_1120,
                0x00c9_1140,
            ],
        );
        Psi {
            r,
            entities,
            items,
            grown,
            blocks,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Psi<'a> {
        r: Rig<'a>,
        entities: u32,
        items: [u32; 5],
        grown: Rc<RefCell<Vec<u32>>>,
        blocks: [u32; 2],
    }
    #[test]
    fn process_agent_nn_entries_from_multiple_islands() {
        Diff::new(entry!(0x00d0_2930, geometry_ops::hkpmultithreadedsimulation::process_agent_nn_entries_from_multiple_islands(Ptr, u32, i32, u32, i32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let mut j = jobs_rig(e);
        let (sim, world, _queue, input) = (j.r.sim, j.r.world, j.queue, j.input);
        let (records, [_first, _]) = island_records(&mut j);
        j.r.e.mem.set_u32(world + 0xec, 2);
        j.r.e.mem.set_u32(world + 0xe8, 2);
        let _top = j.r.stack_top;
        let base = 0x2000_0000u32;
args![sim, base, 10u32, records, 3u32, input, 0x1ffu32].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d9_6530,0x00d0_4b90,0x00d0_51b0,0x00cf_a7d0,0x00cf_a6e0,0x00d9_31a0,0x00d0_c9c0]).run().assert_same();
    }

    #[test]
    fn process_agent_nn_entries() {
        Diff::new(entry!(
            0x00d0_3030,
            geometry_ops::hkpmultithreadedsimulation::process_agent_nn_entries(
                Ptr, u32, i32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let j = jobs_rig(e);
            let (sim, _world, _queue, input, owner) =
                (j.r.sim, j.r.world, j.queue, j.input, j.owner);
            args![sim, 0x1000_0000u32, 20u32, input, owner, 0x1ffu32].to_vec()
        })
        .goes_by_address(&[
            0x00d9_6530,
            0x00d0_4b90,
            0x00d0_51b0,
            0x00cf_a7d0,
            0x00cf_a6e0,
            0x00d9_31a0,
            0x00c8_5750,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn collide_entities_needing_psi_collision_detection_narrow_phase_toi_only() {
        Diff::new(entry!(0x00d0_3c20, geometry_ops::hkpmultithreadedsimulation::collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


let p=psi_rig(e);
        let (sim, world, _top, _allocator) = (p.r.sim, p.r.world, p.r.stack_top, p.r.allocator);
        let _first = p.r.e.mem.u32(p.r.e.mem.u32(p.entities) + 12);
        let _second = 0x0400_0000u32;
        let integrator = p.r.e.mem.alloc(0x80);
        p.r.e.mem.set_u32(world + 0x78, integrator);
        p.r.e.mem.set_u32(world + 0x8c, 1);
        p.r.e.mem.set_u32(world + 0xa4, 1);
        p.r.e.mem.set_u32(world + 0x90, 1);
args![sim, 0u32, p.entities].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1fe0,0x00d0_8260,0x00cb_1930,0x00c9_0940,0x00cb_1a60,0x00d0_2930,0x00c9_1120,0x00c9_1140,0x00cb_1a90]).run().assert_same();
    }
}

mod hkptriangleshape {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpTriangleShape;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const ALL_ONES: u32 = 0x010c_e1c0;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;
    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;
    const EXTRUSION: u32 = 0x50;
    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;
    const FLOAT_MINIMUM: u32 = 0x00c9_e0f0;
    const ONES_CAST_RAY: u32 = 0x010e_c7f0;
    const ONE_THIRD: u32 = 0x0106_c2e0;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const VERTEX_C: u32 = 0x40;
    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    fn weld_doubles(e: &mut Engine) -> u32 {
        for helper in [
            SET_ROTATED_DIR,
            SET_TRANSFORMED_INVERSE_POS,
            SET_TRANSFORMED_POS,
        ] {
            e.register_double(helper, |e, a| {
                let v = load_vec(e, a[2]);
                store_vec(e, a[0], v);
                Ret::default()
            });
        }
        e.register_double(FLOAT_MINIMUM, |_, a| {
            let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
            Ret {
                st0: if y > x { x } else { y } as f64,
                ..Ret::default()
            }
        });
        e.put_vtable(COLLIDING_VTABLE, &[FAKE_CENTRE; 24]);
        e.register_double(FAKE_CENTRE, |e, a| {
            store_vec(e, a[1], [0.0; 4]);
            Ret::default()
        });
        let shape = e.mem.alloc(0x10);
        e.mem.set_u32(shape, COLLIDING_VTABLE);
        shape
    }
    const COLLIDING_VTABLE: u32 = 0x0200_0000;
    const FAKE_CENTRE: u32 = 0x7000_0044;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;
    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_triangle_shape_weld_contact_point_impl() {
        Diff::new(entry!(
            0x00d2_03f0,
            geometry_ops::hkptriangleshape::hkp_triangle_shape_weld_contact_point_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            e.set(this, HkpTriangleShape::m_weldingType, 6);
            let (this, ids, contact) = (this, &[0], [0.0, 0.0, -1.0, 0.0]);

            let shape = weld_doubles(e);

            let points = e.mem.alloc(8);
            for (index, id) in ids.iter().enumerate() {
                e.mem.set_u16(points + 2 * index as u32, *id);
            }
            let count = e.mem.alloc(4);
            e.mem.set_u8(count, ids.len() as u8);
            let contact = vector_at(e, contact);
            let transform = e.mem.alloc(0x40);
            for (index, column) in [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ]
            .into_iter()
            .enumerate()
            {
                store_vec(e, transform + 0x10 * index as u32, column);
            }
            let colliding_transform = e.mem.alloc(0x40);
            let separating = vector_at(e, [0.0, 0.0, 1.0, 0.5]);
            args![
                this,
                points,
                count,
                contact,
                transform,
                shape,
                colliding_transform,
                separating
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00d2_0a70,
            geometry_ops::hkptriangleshape::hkp_triangle_shape_cast_ray_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let (from, to, hit_fraction) = ([0.25, 0.25, 1.0, 0.0], [0.25, 0.25, -1.0, 0.0], 1.0);

            let this = triangle(e, false);
            let _stream = profile_stream(e);
            let input = e.mem.alloc(0x20);
            store_vec(e, input, from);
            store_vec(e, input + 0x10, to);
            let output = e.mem.alloc(0x50);
            e.mem.set_f32(output + 0x10, hit_fraction);
            e.mem.set_u32(output + 0x40, 1);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_is_true_for_an_empty_array_and_quiet_motions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const CHECK_OFFSET: u32 = 0x010c_e490;
    const CHECK_SCALE: u32 = 0x0102_90b0;
    #[test]
    fn is_true_for_an_empty_array_and_quiet_motions() {
        Diff::new(entry!(0x00d2_8560, geometry_ops::support_92_is_true_for_an_empty_array_and_quiet_motions::is_true_for_an_empty_array_and_quiet_motions(u32, Ptr, i32, u32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0102_9000, 0x1000);
        e.map(0x010c_e000, 0x1000);
        e.set_global(CHECK_SCALE, 0.25f64);
        e.set_global(CHECK_OFFSET, 0.010000001f64);

let (blocks,) = (&[],);

        let array = e.mem.alloc(4 * blocks.len() as u32 + 4);
        for (i, block) in blocks.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *block);
        }
args![0u32, array, blocks.len() as u32, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpmultisphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpMultiSphereShape;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const BOUND_MAX_START: u32 = 0x0104_e148;
    const BOUND_MIN_START: u32 = 0x0104_da48;
    const FOUR: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_1588;
    const ONES: u32 = 0x010e_c7f0;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const SPHERES: u32 = 0x20;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }
    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }
    #[test]
    fn internal_records_the_hit_spheres_with_their_fractions() {
        Diff::new(entry!(0x00d2_a960, geometry_ops::hkpmultisphereshape::internal_records_the_hit_spheres_with_their_fractions(Ptr, Ptr, Ptr, i32, Ptr) -> i32)).family(&HAVOK).goes_by_address(&[0x00ed_2808,0x00ed_2795]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        store_vec(e, ONES, [1.0; 4]);
        e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
        e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
        e.set_global(FOUR, 4.0f64);
        e.set_global(HALF, 0.5f64);


        let spheres = [
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 3.0, 0.0, 1.0],
            [5.0, 0.0, 0.0, 1.0],
        ];
let (spheres,from,to,) = (&spheres,
            [0.0, -5.0, 0.0, 0.0],
            [0.0, 5.0, 0.0, 0.0],);

        let _stream = profile_stream(e);
        let this = shape(e, spheres);
        let input = ray(e, from, to);
        let indices = e.mem.alloc(0x20);
        let fractions = e.mem.alloc(0x20);
args![indices,
                    input,
                    this.addr() + SPHERES,
                    spheres.len() as i32,
                    fractions].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    const NEGATE_XYZ: u32 = 0x010c_4c00;
    #[test]
    fn hkp_symmetric_agent_linear_cast_convex_list_process_collision() {
        Diff::new(entry!(0x00d3_4c10, geometry_ops::hkpconvexlistagent::hkp_symmetric_agent_linear_cast_convex_list_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0100_0000, 0x0030_0000); let cases = [
            (1.0f32.to_bits(), 1.0f32.to_bits(), false),
            (1.0f32.to_bits(), 2.0f32.to_bits(), true),
            (f32::NAN.to_bits(), f32::NAN.to_bits(), true),
        ];
        let (before, after, _swapped) = cases[0];
            let result=e.mem.alloc(0x3100);
let (this,a,b,info)=(e.mem.alloc(0x100),e.mem.alloc(16),e.mem.alloc(16),e.mem.alloc(16));
for lane in 0..4 {
                let mask = if lane < 3 { 0x8000_0000u32 } else { 0 };
                e.set_global(NEGATE_XYZ + 4 * lane, mask);
            }
            e.mem.set_u32(result, result + 0x100);
            e.mem.set_u32(result + 0x3030, before);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(result + 0x3020 + 4 * lane as u32, value);
            }
            e.mem.set_u8(result + 0x3048, 2);
            e.mem.set_u8(result + 0x3049, 2);
            e.mem.set_u8(result + 0x304a, 0x12);
            for (index, word) in [0xa0u16, 0xa1, 0xa2, 0xa3].into_iter().enumerate() {
                e.mem.set_u16(result + 0x3040 + 2 * index as u32, word);
            }

            e.register_double(0x00d3_3f40,move |e,a| {let stream = e.mem.u32(a[4]);
                let records = [
                    [1.0f32, 2.0, 3.0, 4.0, 0.5, 0.25, 2.0, 3.0],
                    [1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 3.0, 2.0],
                ];
                for (n, record) in records.iter().enumerate() {
                    for (lane, value) in record.iter().enumerate() {
                        e.mem
                            .set_f32(stream + 0x30 * n as u32 + 4 * lane as u32, *value);
                    }
                }
                e.mem.set_u32(a[4], stream + 0x60);
                e.mem.set_u32(a[4] + 0x3030, after);
                Ret::default()
            });
            args![this, b, a, info, result].to_vec()
}).run().assert_same();
    }
}

mod hkpmultirayconvexagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_4c00;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    type Vec4 = [f32; 4];

    fn load_vec(e: &Engine, at: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }
    fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    const BODY_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];
    const CAST: u32 = 0x0900_0010;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Cast {
        start: Vec4,
        end: Vec4,
        input_words: [u32; 2],
        fraction: f32,
        output_words: [u32; 3],
        hit_to_input: u32,
        input_to_output: u32,
    }
    type Hit = (Vec4, f32);
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const RELATIVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        casts: Rc<RefCell<Vec<Cast>>>,
        script: Rc<RefCell<Vec<Option<Hit>>>>,
        timer: u32,
        timer_records: u32,
        transform_a: u32,
        transform_b: u32,
    }
    fn store_columns(e: &mut Engine, at: u32, columns: [Vec4; 4]) {
        for (i, column) in columns.into_iter().enumerate() {
            store_vec(e, at + 0x10 * i as u32, column);
        }
    }
    #[test]
    fn the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed() {
        Diff::new(entry!(0x00d3_76b0, geometry_ops::hkpmultirayconvexagent::the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(Ptr, Ptr, u32, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let cases = [
            (0u32, None),
            (3, None),
            (4, None),
            (6, Some(8u32)),
            (8, Some(8)),
            (9, Some(9)),
        ];
        let (count, _requested) = cases[0];


        e.map(0x0100_0000, 0x0030_0000);
        store_vec(e, ONES, [1.0; 4]);
        for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
        }
        e.mem.set_f64(DOUBLE_ONE, 1.0);
        e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
        let timer = e.mem.alloc(0x20);
        let timer_records = e.mem.alloc(0x60);
        e.mem.set_u32(timer + 4, timer_records);
        e.mem.set_u32(timer + 0xc, timer_records + 0x60);
        e.set_global(MONITOR_SLOT, 7u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a, [7]);
            Ret {
                eax: timer,
                ..Ret::default()
            }
        });
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
            sink.borrow_mut()
                .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
            store_columns(e, a[0], RELATIVE);
            Ret::default()
        });
        let casts: Rc<RefCell<Vec<Cast>>> = Rc::new(RefCell::new(Vec::new()));
        let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
        let (seen, plan) = (Rc::clone(&casts), Rc::clone(&script));
        e.register_double(CAST, move |e, a| {
            let mut seen = seen.borrow_mut();
            let index = seen.len();
            seen.push(Cast {
                start: load_vec(e, a[2]),
                end: load_vec(e, a[2] + 0x10),
                input_words: [e.mem.u32(a[2] + 0x20), e.mem.u32(a[2] + 0x24)],
                fraction: e.mem.f32(a[3] + 0x10),
                output_words: [
                    e.mem.u32(a[3] + 0x14),
                    e.mem.u32(a[3] + 0x20),
                    e.mem.u32(a[3] + 0x40),
                ],
                hit_to_input: a[2].wrapping_sub(a[1]),
                input_to_output: a[3].wrapping_sub(a[2]),
            });
            match plan.borrow().get(index).copied().flatten() {
                Some((normal, fraction)) => {
                    e.mem.set_u8(a[1], 1);
                    store_vec(e, a[3], normal);
                    e.mem.set_f32(a[3] + 0x10, fraction);
                }
                None => e.mem.set_u8(a[1], 0),
            }
            Ret::default()
        });
        let transform_a = e.mem.alloc(0x40);
        let transform_b = e.mem.alloc(0x40);
        store_columns(e, transform_b, BODY_B);
        let r = Rig{log,
            casts,
            script,
            timer,
            timer_records,
            transform_a,
            transform_b,
        };
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&r.log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
let shape=e.mem.alloc(0x40);let data=e.mem.alloc(32*count+32);
e.mem.set_u32(shape+0x10,data);e.mem.set_u32(shape+0x14,count);
let body=e.mem.alloc(16);e.mem.set_u32(body,shape);e.mem.set_u32(body+8,transform_a);

            let this = e.mem.alloc(0x40);
args![this, body, 1u32, 2u32, 0x1234u32].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }
}

mod hkpmultisphereagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FAKE_CREATE: u32 = 0x7000_0200;
    #[test]
    fn hkp_multi_sphere_agent_construct() {
        Diff::new(entry!(0x00d4_4b00, geometry_ops::hkpmultisphereagent::hkp_multi_sphere_agent_construct(Ptr, u32, u32, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        fn store_vec(e:&mut Engine,p:u32,v:[f32;4]) {for (i,x) in (0..4u32).zip(v){e.mem.set_f32(p+4*i,x);}}
let dispatcher=e.mem.alloc(0x1000);e.mem.set_u32(dispatcher+0x9a0,FAKE_CREATE);
let router=e.mem.alloc(32);e.register_double(0x00c8_5750,move|_,_|Ret{eax:router,..Ret::default()});
e.register_double(0x00cd_8160,|e,a|{e.mem.set_u32(a[0]+12,1);Ret{eax:a[0],..Ret::default()}});
e.register_double(0x00d4_31b0,|e,a|{let data=e.mem.bytes(a[1],0x60);e.mem.write(a[0],&data);Ret{eax:a[0],..Ret::default()}});
let shape = e.mem.alloc(0x60);
        e.mem.set_u32(shape + 0x10, 2);
        store_vec(e, shape + 0x20, [1.0, 2.0, 3.0, 0.5]);
        store_vec(e, shape + 0x30, [4.0, 5.0, 6.0, 0.75]);
        let motion = e.mem.alloc(0xb0);
        store_vec(e, motion, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, motion + 0x10, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, motion + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, motion + 0x30, [10.0, 20.0, 30.0, 1.0]);
        store_vec(e, motion + 0x40, [11.0, 21.0, 31.0, 1.0]);
        store_vec(e, motion + 0x50, [12.0, 22.0, 32.0, 1.0]);
        let body_a = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, shape);
        e.mem.set_u32(body_a + 8, motion);
        let shape_b = e.mem.alloc(0x20);
        e.mem.set_u32(shape_b + 0xc, 3);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_b, shape_b);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input,dispatcher);
let mgr=0x4321u32;
let created = Rc::new(RefCell::new(0u32));
        let counter = Rc::clone(&created);
        e.register_double(FAKE_CREATE, move |_, _| {
            *counter.borrow_mut() += 1;
            Ret {
                eax: 0x7100_0000 + *counter.borrow(),
                ..Ret::default()
            }
        });
        let me = e.mem.alloc(0x40);
args![me, body_a, body_b, input, mgr].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d4_31b0]).run().assert_same();
    }
}

mod hkserializeutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;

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
    const TAGFILE_MAGIC_FIRST: u32 = 0xcab0_0d1e;
    const TAGFILE_MAGIC_SECOND: u32 = 0xd011_face;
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

    #[test]
    fn hk_binary_tagfile_is_binary_magic() {
        Diff::new(entry!(0x00d4_83a0, geometry_ops::hkserializeutil::hk_binary_tagfile_is_binary_magic(u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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

        let out = e.mem.alloc(4);
        let cases = [
            (TAGFILE_MAGIC_FIRST, TAGFILE_MAGIC_SECOND, 1),
            (
                TAGFILE_MAGIC_FIRST.swap_bytes(),
                TAGFILE_MAGIC_SECOND.swap_bytes(),
                1,
            ),
            (TAGFILE_MAGIC_FIRST, TAGFILE_MAGIC_SECOND.swap_bytes(), 0),
            (TAGFILE_MAGIC_FIRST.swap_bytes(), TAGFILE_MAGIC_SECOND, 0),
            (TAGFILE_MAGIC_FIRST, 0, 0),
            (0, 0, 0),
        ];
        let (first, second, _expected) = cases[0];
            e.mem.set_u8(out, 0xaa);
args![out, first, second].to_vec()
}).run().assert_same();
    }
}

mod hkpstoragesampledheightfieldshape {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CELL_BIAS: u32 = 0x011b_1bd0;
    const LARGE_F32: u32 = 0x0104_da48;
    const ONE_F32: u32 = 0x0101_2068;
    const ONE_F64: u32 = 0x0101_2070;
    const LARGE: f32 = 3.0e30;
    fn height_field(e: &mut Engine, flip: u8) -> (u32, crate::Observations<(u32, u32)>) {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let asked_log = Rc::clone(&asked);
        e.register_double(HEIGHT_SLOT_DOUBLE, move |_, a| {
            asked_log.borrow_mut().push((a[1], a[2]));
            Ret {
                st0: surface(a[1], a[2]),
                ..Ret::default()
            }
        });
        e.register_double(FLAG_SLOT_DOUBLE, move |e, a| {
            e.mem.set_u8(a[1], flip);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, HEIGHT_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x38, FLAG_SLOT_DOUBLE);
        let field = e.mem.alloc(0x80);
        e.mem.set_u32(field, vtable);
        e.mem.set_u32(field + 0x10, 4);
        e.mem.set_u32(field + 0x14, 4);
        for lane in 0..4 {
            e.mem.set_f32(field + 0x20 + 4 * lane, 1.0);
            e.mem.set_f32(field + 0x30 + 4 * lane, 1.0);
        }
        (field, asked)
    }
    const FLAG_SLOT_DOUBLE: u32 = 0x0900_0038;
    const HEIGHT_SLOT_DOUBLE: u32 = 0x0900_0034;
    fn surface(column: u32, row: u32) -> f64 {
        f64::from(2 * column + 3 * row) + f64::from(column * row) / 4.0
    }
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn hkp_storage_sampled_height_field_shape_collide_spheres() {
        Diff::new(entry!(0x00d4_9850, geometry_ops::hkpstoragesampledheightfieldshape::hkp_storage_sampled_height_field_shape_collide_spheres(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(ONE_F32, 1.0f32);
        e.set_global(LARGE_F32, LARGE);
        e.set_global(ONE_F64, 1.0f64);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4 {
            e.set_global(CELL_BIAS + 4 * lane, 196608.0f32);
        }

        let (field, _asked) = height_field(e, 0);
let (field,position,) = (field, [1.25, 5.0, 1.5],);

        let sphere = e.mem.alloc(0x10);
        for (lane, value) in position.into_iter().enumerate() {
            e.mem.set_f32(sphere + 4 * lane as u32, value);
        }
        e.mem.set_f32(sphere + 0xc, 0.5);
        let input = e.mem.alloc(8);
        e.mem.set_u32(input, sphere);
        e.mem.set_u32(input + 4, 1);
        let output = e.mem.alloc(0x10);
args![field, input, output].to_vec()
}).run().assert_same();
    }
}

mod hkpphysicsdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;

    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const LOAD_CONTACT_POINTS: u32 = 0x00dc_e7b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REGISTER_ALL_AGENTS: u32 = 0x00cb_fd20;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const WORLD_ADD_PHYSICS_SYSTEM: u32 = 0x00c9_7f80;
    const WORLD_CINFO_CONSTRUCT: u32 = 0x00c9_0b80;
    const WORLD_CONSTRUCT: u32 = 0x00c9_5a80;
    const WORLD_UPDATE_COLLISION_FILTER: u32 = 0x00c9_6ff0;
    fn world_rig<'a>(e: &'a mut Engine, stored_info: u32) -> WorldRig<'a> {
        let f = fixture(e);
        let world = f.e.mem.alloc(0x100);
        f.e.mem.set_u32(world + 0x80, 0xd15);
        let block_log = Rc::clone(&f.log);
        f.e.register_double(WORLD_CONSTRUCT, move |_, a| {
            block_log.borrow_mut().push((WORLD_CONSTRUCT, a.to_vec()));
            Ret {
                eax: world,
                ..Ret::default()
            }
        });
        let info_log = Rc::clone(&f.log);
        f.e.register_double(WORLD_CINFO_CONSTRUCT, move |e, a| {
            info_log
                .borrow_mut()
                .push((WORLD_CINFO_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0] + 0x6c, 0x61);
            e.mem.set_u32(a[0] + 0x5c, 0x62);
            e.mem.set_u32(a[0] + 0x58, 0x63);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for address in [
            REGISTER_ALL_AGENTS,
            WORLD_ADD_PHYSICS_SYSTEM,
            WORLD_UPDATE_COLLISION_FILTER,
            REMOVE_REFERENCE,
        ] {
            record(f.e, &f.log, address, 0);
        }
        let options_log = Rc::clone(&f.log);
        f.e.register_double(LOAD_CONTACT_POINTS, move |e, a| {
            let bytes = e.mem.bytes(a[0], 12);
            let mut seen = vec![a[1], a[2]];
            seen.extend(bytes.iter().map(|b| u32::from(*b)));
            options_log.borrow_mut().push((LOAD_CONTACT_POINTS, seen));
            Ret::default()
        });
        let table = f.e.mem.alloc(0x40);
        f.e.mem.set_u32(table + 0x10, SYSTEM_SAVES);
        let systems: Vec<u32> = (0..2)
            .map(|_| {
                let system = f.e.mem.alloc(0x40);
                f.e.mem.set_u32(system, table);
                system
            })
            .collect();
        let saving = systems[0];
        f.e.register_double(SYSTEM_SAVES, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[0] == saving));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let this = f.e.mem.alloc(0x20);
        f.e.mem.set_u32(this + 8, stored_info);
        let data = f.e.mem.alloc(8);
        f.e.mem.set_u32(data, systems[0]);
        f.e.mem.set_u32(data + 4, systems[1]);
        f.e.mem.set_u32(this + 0xc, data);
        f.e.mem.set_u32(this + 0x10, 2);
        WorldRig {
            f,
            this,
            world,
            systems,
        }
    }
    const SYSTEM_SAVES: u32 = 0x0900_0105;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct WorldRig<'a> {
        f: Fixture<'a>,
        this: u32,
        world: u32,
        systems: Vec<u32>,
    }
    fn fixture<'a>(e: &'a mut Engine) -> Fixture<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 4, SLOT_ALLOCATE);
        e.mem.set_u32(table + 0x10, SLOT_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_ALLOCATE, move |e, a| {
            sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        record(e, &log, SLOT_FREE, 0);

        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            let room = e.mem.alloc(64);
            for index in 0..size {
                let value = e.mem.u32(old + 4 * index);
                e.mem.set_u32(room + 4 * index, value);
            }
            e.mem.set_u32(a[1], room);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        Fixture { e, log, allocator }
    }
    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fixture<'a> {
        e: &'a mut Engine,
        log: Log,
        allocator: u32,
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_ALLOCATE: u32 = 0x0900_0101;
    const SLOT_FREE: u32 = 0x0900_0102;
    #[test]
    fn hkp_physics_data_create_world() {
        Diff::new(entry!(0x00d4_c0c0, geometry_ops::hkpphysicsdata::hkp_physics_data_create_world(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let rig = world_rig(e, 0);
        let cinfo = rig.f.e.mem.alloc(0x100);
        rig.f.e.mem.set_u32(cinfo + 0x58, 0x7777);
        rig.f.e.mem.set_u32(rig.this + 8, cinfo);
        let (this, _world) = (rig.this, rig.world);
args![this, 1u32].to_vec()
}).goes_by_address(&[0x00c9_0b80,0x00c8_5750,0x00cb_fd20,0x00c9_7f80,0x00dc_e7b0,0x00c9_6ff0]).run().assert_same();
    }
}

mod hkpprismaticconstraintdata {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec(e, at, v);
        at
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn world_space_setup_builds_a_basis_from_the_axis() {
        Diff::new(entry!(0x00d4_f8f0, geometry_ops::hkpprismaticconstraintdata::world_space_setup_builds_a_basis_from_the_axis(Ptr, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let identity = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let turned = [
            [0.0, -1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let cases = [
            ([0.0, 0.0, 2.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
            ([3.0, 0.0, 4.0], [0.8, 0.0, -0.6], [0.0, 1.0, 0.0]),
            (
                [1.0, 1.0, 0.0],
                [
                    -std::f32::consts::FRAC_1_SQRT_2,
                    std::f32::consts::FRAC_1_SQRT_2,
                    0.0,
                ],
                [0.0, 0.0, 1.0],
            ),
        ];
        let (axis, _perpendicular, _third) = cases[0];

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


            let data = e.mem.alloc(0x100);
            let a = e.mem.alloc(0x30);
            let b = e.mem.alloc(0x30);
            for (index, (row_a, row_b)) in identity.into_iter().zip(turned).enumerate() {
                store_vec(e, a + 0x10 * index as u32, row_a);
                store_vec(e, b + 0x10 * index as u32, row_b);
            }
            let pivot = vector(e, [1.0, 2.0, 3.0, 0.0]);
            let axis_vector = vector(e, [axis[0], axis[1], axis[2], 0.0]);
args![data, a, b, pivot, axis_vector].to_vec()
}).goes_by_address(&[0x00c7_f690]).run().assert_same();
    }
}

mod support_94_walk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn walk() {
        Diff::new(entry!(
            0x00d5_1760,
            geometry_ops::support_94_walk::walk(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let info = e.mem.alloc(16);
            let array = e.mem.alloc(16);
            let data = e.mem.alloc(64);
            for (i, w) in (0..16u32).zip([6, 9, 7, 0xc, 9, 0xe, 9, 3, 9, 0x13, 9, 9, 0x30, 0, 6, 9])
            {
                e.mem.set_u32(data + 4 * i, w);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 16);
            args![array, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcylindershape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const CLOSEST_POINTS_WRAPPER: u32 = 0x00d2_2700;
    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_24c0;
    const CONVEX_RADIUS: u32 = 0x10;
    const CYLINDER_RADIUS: u32 = 0x14;
    const DIRECTION_U: u32 = 0x40;
    const DIRECTION_V: u32 = 0x50;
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
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const RADIUS_FACTOR: u32 = 0x18;
    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;
    const THREE: u32 = 0x0101_7718;
    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_cylinder_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d5_7d50, geometry_ops::hkpcylindershape::hkp_cylinder_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).goes_by_address(&[0x00ed_2808,0x00ed_2795]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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

let (from,to,hit_fraction,closest,distance_squared,parameter,) = ([5.0, 0.0, 1.0, 0.0],
            [-5.0, 0.0, 1.0, 0.0],
            1.0,
            [0.0, 0.0, 1.0, 0.0],
            0.0,
            0.5,);

        let this = cylinder(e, 0.0, 1.0);
        let _stream = profile_stream(e);
        e.register_double(CLOSEST_POINT_ON_SEGMENT, move |e, a| {
            store_vec(e, a[3], closest);
            Ret::default()
        });
        e.register_double(CLOSEST_POINTS_WRAPPER, move |e, a| {

            e.mem.set_f32(a[4], distance_squared);
            e.mem.set_f32(a[5], parameter);
            Ret::default()
        });
        let input = e.mem.alloc(0x30);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, hit_fraction);
        e.mem.set_u32(output + 0x40, 3);
        let result = e.mem.alloc(8);

args![this, result, input, output].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexverticesshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const AABB_CENTRE: u32 = 0x30;
    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;
    const HALF: u32 = 0x0101_6248;
    const LANE_NUMBERS: u32 = 0x010d_9fe0;
    const LANE_STEP: u32 = 0x010d_0fa0;
    const MINUS_ONE: u32 = 0x0101_2054;
    const NUM_VERTICES: u32 = 0x4c;
    const PLANE_EQUATIONS: u32 = 0x54;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const RADIUS: u32 = 0x10;
    const ROTATED_VERTICES: u32 = 0x40;
    const ROTATED_VERTICES_SIZE: u32 = 0x44;
    const THREE: u32 = 0x0101_7718;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn cube(e: &mut Engine) -> Ptr {
        let this = hull(e);
        let planes = e.mem.alloc(0x60);
        let normals = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        for (index, normal) in normals.iter().enumerate() {
            store_vec(
                e,
                planes + 0x10 * index as u32,
                [normal[0], normal[1], normal[2], -1.0],
            );
        }
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS, planes);
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS + 4, 6);
        e.mem.set_u32(this.addr() + PLANE_EQUATIONS + 8, 6);
        this
    }
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            ret(stream)
        });
        stream
    }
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
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_convex_vertices_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d5_92a0, geometry_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = cube(e);
let (this,from,to,hit_fraction,) = (this,
            [3.0, 0.1, 0.2, 0.0],
            [-3.0, 0.1, 0.2, 0.0],
            1.0,);

        let _stream = profile_stream(e);
        let input = e.mem.alloc(0x30);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + 0x10, hit_fraction);
        e.mem.set_u32(output + 0x40, 2);
        let result = e.mem.alloc(8);

args![this, result, input, output].to_vec()
}).run().assert_same();
    }
}

mod hksolverallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn hk_solver_allocator_buf_alloc() {
        Diff::new(entry!(0x00d5_e9b0, geometry_ops::hksolverallocator::hk_solver_allocator_buf_alloc(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


for slot in [0x00fd_f05c,0x00fd_f100]{e.register_double(slot,|_,_|Ret::default());}
let this=e.mem.alloc(0x130);let storage=e.mem.alloc(0x100);
for (i,w) in (1..=8u32).zip([0x10000,0x20000,0x18000,3,0x100,storage,0,0x8000_0008]){e.mem.set_u32(this+4*i,w);}
let size=0x200;
        let cell = e.mem.alloc(4);
        e.mem.set_i32(cell, size);
args![this, cell].to_vec()
}).run().assert_same();
    }
}

mod hkpshapedisplayviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_PROPERTY: u32 = 0x00c6_d840;
    fn body_with(e: &mut Engine, props: &[(u32, u32)]) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(16 * props.len().max(1) as u32);
        for (index, (key, value)) in props.iter().enumerate() {
            e.mem.set_u32(records + 16 * index as u32, *key);
            e.mem.set_u32(records + 16 * index as u32 + 8, *value);
        }
        e.mem.set_u32(body + 0x78, records);
        e.mem.set_i32(body + 0x7c, props.len() as i32);
        body
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn properties(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(GET_PROPERTY, move |e, a| {
            log.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let records = e.mem.u32(a[0] + 0x78);
            let count = e.mem.i32(a[0] + 0x7c);
            let mut value = [0, 0];
            for index in 0..count.max(0) as u32 {
                if e.mem.u32(records + 16 * index) == a[2] {
                    value = [
                        e.mem.u32(records + 16 * index + 8),
                        e.mem.u32(records + 16 * index + 0xc),
                    ];
                    break;
                }
            }
            e.mem.set_u32(a[1], value[0]);
            e.mem.set_u32(a[1] + 4, value[1]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn property_choice_takes_the_first_record_that_is_present() {
        Diff::new(entry!(0x00d6_52c0, geometry_ops::hkpshapedisplayviewer::property_choice_takes_the_first_record_that_is_present(Ptr, u8, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

type Cases = Vec<(Vec<(u32, u32)>, u8, u32, u8)>;
        let cases: Cases = vec![
            (vec![(0x1234, 7), (0x1235, 8), (0x1135, 9)], 1, 7, 0),
            (vec![(0x1234, 7), (0x1235, 8), (0x1135, 9)], 0, 8, 0),
            (vec![(0x1234, 0), (0x1235, 8)], 1, 0, 1),
            (vec![(0x1234, 5)], 0, 0, 0),
            (vec![(0x1235, 0), (0x1135, 9)], 0, 0, 1),
            (vec![(0x1135, 9)], 1, 9, 0),
            (vec![(0x1135, 0)], 0, 0, 1),
            (vec![], 1, 0, 0),
            (vec![(0x1234, 3), (0x1135, 9)], 1, 3, 0),
            (vec![(0x1136, 3)], 1, 0, 0),
        ];
        let (records, use_first, _answer, _out_byte) = cases[0].clone();

        e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            properties(e, &log);
            let object = body_with(e, &records);
            let out = e.mem.alloc(4);
            e.mem.set_u8(out, 0xee);
args![object, use_first, out].to_vec()
}).goes_by_address(&[0x00c6_d840]).run().assert_same();
    }
}

mod hkpphantomdisplayviewer {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;

    use std::rc::Rc;
    const DISPLAY_AABB_CONSTRUCT: u32 = 0x00de_1210;
    const DISPLAY_AABB_SET_EXTENTS: u32 = 0x00de_1170;
    const HANDLER_WORD_A: u32 = 0x0126_8ff0;
    const HANDLER_WORD_B: u32 = 0x0126_8ff4;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn list_with(s: &mut Scene<'_>, entries: &[u32], capacity: u32) {
        let data = s.e.mem.alloc(0x40);
        for (index, entry) in entries.iter().enumerate() {
            s.e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        s.e.mem.set_u32(s.listener + 4, data);
        s.e.mem.set_u32(s.listener + 8, entries.len() as u32);
        s.e.mem.set_u32(s.listener + 0xc, capacity);
    }
    fn shown_item(e: &mut Engine, owner: u32) -> u32 {
        let item = e.mem.alloc(0x40);
        e.mem.set_u32(item + 0x18, owner);
        item
    }
    fn step_scene<'a>(e: &'a mut Engine, phantoms: u32) -> StepScene<'a> {
        let s = scene(e);
        s.e.set_global(PROFILE_SLOT, 3u32);
        let records = s.e.mem.alloc(0x30);
        let stream = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(stream + 4, records);
        s.e.mem.set_u32(stream + 0xc, records);
        s.e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let table = s.e.mem.alloc(0x40);
        s.e.mem.set_u32(table + 0x18, SLOT_GET_AABB);
        let step = s.e.mem.alloc(0x200);
        let list = s.e.mem.alloc(0x40);
        for index in 0..phantoms {
            let object = s.e.mem.alloc(0x20);
            s.e.mem.set_u32(object, table);
            s.e.mem.set_u32(object + 8, index);
            s.e.mem.set_u32(list + 4 * index, object);
        }
        s.e.mem.set_u32(step + 0x110, list);
        s.e.mem.set_u32(step + 0x114, phantoms);
        let sink = Rc::clone(&s.log);
        s.e.register_double(SLOT_GET_AABB, move |e, a| {
            sink.borrow_mut().push((SLOT_GET_AABB, a.to_vec()));
            let index = e.mem.u32(a[0] + 8) as f32;
            for lane in 0..4 {
                e.mem.set_f32(a[1] + 4 * lane, index);
                e.mem.set_f32(a[1] + 0x10 + 4 * lane, index + 1.0);
            }
            Ret::default()
        });
        let box_table = s.e.mem.alloc(0x10);
        s.e.mem.set_u32(box_table, SLOT_BOX_DESTRUCT);
        let sink = Rc::clone(&s.log);
        s.e.register_double(DISPLAY_AABB_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((DISPLAY_AABB_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0], box_table);
            Ret::default()
        });
        let sink = Rc::clone(&s.log);
        s.e.register_double(DISPLAY_AABB_SET_EXTENTS, move |e, a| {
            sink.borrow_mut().push((
                DISPLAY_AABB_SET_EXTENTS,
                vec![a[0], e.mem.f32(a[1]).to_bits(), e.mem.f32(a[2]).to_bits()],
            ));
            Ret::default()
        });
        let sink = Rc::clone(&s.log);
        s.e.register_double(SLOT_UPDATE_ALL, move |e, a| {
            sink.borrow_mut().push((
                SLOT_UPDATE_ALL,
                vec![a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 4), a[2], a[3], a[4]],
            ));
            Ret::default()
        });
        for address in [SLOT_SHOW, SLOT_BOX_DESTRUCT] {
            record(s.e, &s.log, address, 0);
        }
        let top = s.e.mem.u32(s.router);
        StepScene {
            s,
            step,
            records,
            top,
        }
    }
    const SLOT_BOX_DESTRUCT: u32 = 0x0900_050a;
    const SLOT_GET_AABB: u32 = 0x0900_0507;
    const SLOT_SHOW: u32 = 0x0900_0508;
    const SLOT_UPDATE_ALL: u32 = 0x0900_0509;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        listener: u32,
        handler: u32,
        heap: u32,
        router: u32,
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct StepScene<'a> {
        s: Scene<'a>,
        step: u32,
        records: u32,
        top: u32,
    }
    fn record(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn scene<'a>(e: &'a mut Engine) -> Scene<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        e.set_global(HANDLER_WORD_A, WORD_A);
        e.set_global(HANDLER_WORD_B, WORD_B);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x10, SLOT_FREE);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, table);
        let router = e.mem.alloc(0x20);
        let stack = e.mem.alloc(0x4000);
        e.mem.set_u32(router, stack);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let handler_table = e.mem.alloc(0x80);
        e.mem.set_u32(handler_table + 4, SLOT_ADD_GEOMETRIES);
        e.mem.set_u32(handler_table + 0xc, SLOT_SET_COLOUR);
        e.mem.set_u32(handler_table + 0x10, SLOT_SHOW);
        e.mem.set_u32(handler_table + 0x38, SLOT_UPDATE_ALL);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(handler, handler_table);
        let listener = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u32(listener - 0x10, handler);
        e.mem.set_u32(listener - 0x14, handler);
        record(e, &log, SLOT_FREE, 0);
        Scene {
            e,
            log,
            listener,
            handler,
            heap,
            router,
        }
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_ADD_GEOMETRIES: u32 = 0x0900_0502;
    const SLOT_FREE: u32 = 0x0900_0504;
    const SLOT_SET_COLOUR: u32 = 0x0900_0503;
    const WORD_A: u32 = 0x1234;
    const WORD_B: u32 = 0x5678;
    #[test]
    fn hkp_phantom_display_viewer_post_simulation_callback() {
        Diff::new(entry!(0x00d6_67b0, geometry_ops::hkpphantomdisplayviewer::hkp_phantom_display_viewer_post_simulation_callback(Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let mut t = step_scene(e, 3);
        let first = shown_item(t.s.e, 0x71);
        let second = shown_item(t.s.e, 0x72);
        list_with(&mut t.s, &[first, second], 4);
        let (listener, _top) = (t.s.listener, t.top);
args![listener, t.step].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00de_1210,0x00de_1170]).run().assert_same();
    }
}

mod support_95_finds_the_largest_component_and_adds_3_when_it_is_positive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const HALF: u32 = 0x0101_6248;
    #[test]
    fn finds_the_largest_component_and_adds_3_when_it_is_positive() {
        Diff::new(entry!(0x00d6_79c0, geometry_ops::support_95_finds_the_largest_component_and_adds_3_when_it_is_positive::finds_the_largest_component_and_adds_3_when_it_is_positive(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

let (values,) = ([3.0, 1.0, 2.0, 0.0],);

        let at = e.mem.alloc(16);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *v);
        }
args![at].to_vec()
}).run().assert_same();
    }
}

mod support_96_linear_info_normalises_the_difference_of_the_points {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_JACOBIAN_FIRST: u32 = 0x00dc_f5b0;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    fn block(e: &mut Engine, vectors: u32, contents: &[Vec4]) -> u32 {
        let address = e.mem.alloc(vectors * 16);
        put(e, address, contents);
        address
    }
    fn record(e: &mut Engine, callee: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(callee, move |e, a| {
            let at = a[0];
            let frame = [
                load_vec(e, at),
                load_vec(e, at + 0x10),
                load_vec(e, at + 0x20),
            ];
            log.borrow_mut().push((a.to_vec(), frame));
            Ret::default()
        });
        seen
    }
    type Seen = crate::Observations<(Vec<u32>, [Vec4; 3])>;
    fn put(e: &mut Engine, address: u32, vectors: &[Vec4]) {
        for (index, vector) in vectors.iter().enumerate() {
            store_vec(e, address + 16 * index as u32, *vector);
        }
    }
    #[test]
    fn linear_info_normalises_the_difference_of_the_points() {
        Diff::new(entry!(0x00d6_bf60, geometry_ops::support_96_linear_info_normalises_the_difference_of_the_points::linear_info_normalises_the_difference_of_the_points(u32, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

let (a,b,) = ([3.0, 5.0, 4.0, 1.0], [0.0, 5.0, 0.0, 0.5],);

        let _seen = record(e, BUILD_JACOBIAN_FIRST);
        let object_a = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], a]);
        let object_b = block(e, 4, &[[0.0; 4], [0.0; 4], [0.0; 4], b]);
        let holder = e.mem.alloc(8);
        e.mem.set_f32(holder + 4, 7.0);
args![object_a, object_b, holder, 0x1111u32, 0x2222u32].to_vec()
}).goes_by_address(&[0x00dc_f5b0]).run().assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_ATOMS_BASE: u32 = 0x00d8_5300;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn install(e: &mut Engine) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        for address in CONSTRUCTORS.into_iter().chain([0x00d4_df30, 0x00cd_f710]) {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                e.mem.set_u32(a[0], address);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            sink.borrow_mut().push((MEM_COPY, a.to_vec()));
            for offset in 0..a[2] {
                let byte = e.mem.u8(a[1] + offset);
                e.mem.set_u8(a[0] + offset, byte);
            }
            Ret::default()
        });
        for address in [REMOVE_REFERENCE, 0x00de_e6f0, COPY_ATOMS_BASE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        e.register_double(PATH_SLOT, |_, _| Ret {
            eax: PATH_ANSWER,
            ..Ret::default()
        });
        e.register_double(MOTOR_CLONE_SLOT, |_, _| Ret {
            eax: MOTOR_CLONE,
            ..Ret::default()
        });
        e.register_double(0x00cd_f6d0, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x38),
            ..Ret::default()
        });
        log
    }
    fn make_data(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT);
        e.mem.set_u32(vtable + 0x34, PATH_SLOT);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x30, kind);
        for offset in (0x40..0x1f0).step_by(4) {
            e.mem.set_u32(data + offset, 0x1000_0000 + offset);
        }
        for offset in (4..0x30).step_by(4) {
            e.mem.set_u32(data + offset, 0x2000_0000 + offset);
        }
        data
    }
    fn make_motor(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let motor = e.mem.alloc(8);
        e.mem.set_u32(motor, vtable);
        motor
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0004;
    const CONSTRUCTORS: [u32; 11] = [
        0x00d5_4290,
        0x00cb_e7b0,
        0x00cb_9090,
        0x00de_e750,
        0x00d4_fe80,
        0x00cd_f2f0,
        0x00d4_f0f0,
        0x00d4_edc0,
        0x00de_efd0,
        0x00d5_2fc0,
        0x00d4_f2a0,
    ];
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const MOTOR_CLONE: u32 = 0xc10e_0001;
    const MOTOR_CLONE_SLOT: u32 = 0x0900_000c;
    const PATH_ANSWER: u32 = 0x7a7a_0001;
    const PATH_SLOT: u32 = 0x0900_0034;
    const TYPE_SLOT: u32 = 0x0900_0020;
    #[test]
    fn hkp_constraint_data_cloning_util_clone_if_can_have_motors() {
        Diff::new(entry!(0x00d8_58f0, geometry_ops::hkpconstraintdatacloningutil::hkp_constraint_data_cloning_util_clone_if_can_have_motors(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let cases: [(u32, u32, u32, &[u32]); 3] = [
            (2, 0xe0, 0x00cb_9090, &[0xb0][..]),
            (6, 0xd0, 0x00d4_fe80, &[0xac][..]),
            (7, 0x140, 0x00cd_f2f0, &[0xe0, 0xe4, 0xe8][..]),
        ];
        let (kind, _size, _constructor, motors) = cases[0];

        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let data = make_data(e, kind);
            let motor = make_motor(e);

            for (index, offset) in motors.iter().enumerate() {
                let value = if index + 1 == motors.len() && motors.len() > 1 {
                    0
                } else {
                    motor
                };
                e.mem.set_u32(data + offset, value);
            }
args![data].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }
}

mod hkstringmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use engine_typed::havok::geometry_ops::layouts::HkCachedHashMap;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const STR_CMP: u32 = 0x00cb_0fa0;

    fn install(e: &mut Engine) -> Blocks {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let freed: Blocks = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        freed
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0050;
    type Blocks = crate::Observations<(u32, i32)>;
    const FREE_SLOT: u32 = 0x0900_0051;
    #[test]
    fn hk_cached_hash_map_hk_cached_hash_map() {
        Diff::new(entry!(
            0x00d8_7790,
            geometry_ops::hkstringmap::hk_cached_hash_map_hk_cached_hash_map(
                Ptr<HkCachedHashMap>,
                u32,
            ) -> Ptr<
                HkCachedHashMap,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let this = e.mem.alloc(0x10);
            args![this, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00cb_1280])
        .run()
        .assert_same();
    }
}

mod support_97_close_vertices_are_welded_into_the_first_of_their_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const HALF: u32 = 0x0101_1588;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RECORD_INIT: u32 = 0x00db_0060;
    const RECORD_SORT: u32 = 0x00db_06c0;
    fn empty_array(e: &mut Engine, array: u32) {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
    }
    fn empty(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        empty_array(e, array);
        array
    }
    fn install(e: &mut Engine) -> Frees {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(HALF, 0.5f64);
        e.put_vtable(0x0900_0000, &[0, 0, 0, ALLOC_SLOT, FREE_SLOT]);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOC_SLOT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(FREE_SLOT, move |_, a| {
            log.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let block = e.mem.alloc(capacity * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let wanted = (capacity * 2).max(4);
            let block = e.mem.alloc(wanted * element);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });
        e.register(RECORD_INIT, |e, a| {
            let low = e.mem.u32(a[1]);
            let high = e.mem.u32(a[1] + 0x10);
            e.mem.set_u32(a[0], low);
            e.mem.set_u32(a[0] + 0xc, a[2]);
            e.mem.set_u32(a[0] + 0x10, high);
            Ret::default()
        });
        e.register(RECORD_SORT, |e, a| {
            let mut records: Vec<Vec<u32>> = (0..a[1])
                .map(|i| (0..8).map(|w| e.mem.u32(a[0] + 0x20 * i + 4 * w)).collect())
                .collect();
            records.sort_by(|x, y| f32::from_bits(x[0]).total_cmp(&f32::from_bits(y[0])));
            for (i, record) in records.iter().enumerate() {
                for (w, word) in record.iter().enumerate() {
                    e.mem.set_u32(a[0] + 0x20 * i as u32 + 4 * w as u32, *word);
                }
            }
            Ret::default()
        });
        frees
    }
    fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(16 * vectors.len() as u32 + 16);
        for (i, v) in vectors.iter().enumerate() {
            put(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, vectors.len() as u32);
        e.mem.set_u32(array + 8, vectors.len() as u32);
        array
    }
    const ALLOC_SLOT: u32 = 0x0900_000c;
    const FREE_SLOT: u32 = 0x0900_0010;
    type Frees = crate::Observations<(u32, u32)>;
    fn put(e: &mut Engine, address: u32, vector: Vec4) {
        store_vec(e, address, vector);
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn close_vertices_are_welded_into_the_first_of_their_group() {
        Diff::new(entry!(0x00da_0f10, geometry_ops::support_97_close_vertices_are_welded_into_the_first_of_their_group::close_vertices_are_welded_into_the_first_of_their_group(u32, u32, u32, f32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vertices = [
            [1.0, 1.0, 1.0, 0.0],
            [1.05, 1.0, 1.0, 0.0],
            [5.0, 5.0, 5.0, 0.0],
            [1.02, 1.01, 1.0, 0.0],
            [5.05, 5.0, 5.0, 0.0],
            [9.0, 9.0, 9.0, 0.0],
        ];
let (vertices,tolerance,) = (&vertices, 0.2,);

        let _frees = install(e);
        let array = vector_array(e, vertices);
        let unique = empty(e);
        let remap = empty(e);
args![array, unique, remap, tolerance].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00db_0060,0x00db_06c0,0x00c9_0940]).run().assert_same();
    }
}

mod hkstacktracer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    fn install_reserves(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let data = e.mem.alloc(count * 0x10);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let array = a[1];
            let size = e.mem.u32(array + 4);
            let count = (size * 2).max(1);
            let data = e.mem.alloc(count * 0x10);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }
    fn tree(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x10);
        e.mem.set_u32(tree + 8, 0x8000_0000);
        e.mem.set_u32(tree + 0xc, 0x7777);
        tree
    }
    #[test]
    fn hk_stack_tracer_call_tree_insert_call_stack() {
        Diff::new(entry!(0x00da_2bd0, geometry_ops::hkstacktracer::hk_stack_tracer_call_tree_insert_call_stack(Ptr, u32, i32) -> i32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_reserves(e);
        let tree = tree(e);
let (tree,frames,) = (tree, &[0xa3, 0xa2, 0xa1],);

        let block = e.mem.alloc(4 * frames.len().max(1) as u32);
        for (i, frame) in frames.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *frame);
        }
args![tree, block, frames.len() as u32].to_vec()
}).goes_by_address(&[0x00c9_08c0,0x00c9_0940]).run().assert_same();
    }
}

mod hkpgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const BIG_FLOAT: u32 = 0x0104_da48;
    const EDGE_TOLERANCE: u32 = 0x0101_6978;
    const FEATURE_TOLERANCE: u32 = 0x010d_51c4;
    const HALF: u32 = 0x0101_6248;
    const MASK_TABLE: u32 = 0x010c_b438;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const POINT_TOLERANCE: u32 = 0x0101_7b70;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    const ZERO_VECTOR: u32 = 0x010c_7160;
    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }
    fn image_constants(e: &mut Engine) {
        e.mem.write(
            MASK_TABLE,
            &[0xff, 0, 1, 0xfa, 2, 0xf9, 0xf8, 0xff, 2, 0, 1, 2, 0],
        );
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            e.mem.set_u32(ABS_MASK + 4 * i, 0x7fff_ffff);
            e.mem.set_f32(ONES + 4 * i, 1.0);
            e.mem.set_f32(ZERO_VECTOR + 4 * i, 0.0);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(BIG_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(FEATURE_TOLERANCE, 1e-6);
        e.mem.set_f64(EDGE_TOLERANCE, 0.001);
        e.mem.set_f64(POINT_TOLERANCE, 1000.0);
    }
    fn vector(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(0x10);
        st(e, at, v);
        at
    }
    const LINEAR_CAST_BOUND_LIMIT: u32 = 0x010d_51a8;
    const LINEAR_CAST_STALL_LIMIT: u32 = 0x0109_cc78;
    const LINEAR_CAST_START_DISTANCE: u32 = 0x010d_51b0;
    fn ld(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }
    const ORIGIN: Vec4 = [0.0; 4];
    const SPHERE_CENTRE: Vec4 = [10.0, 0.0, 0.0, 0.0];
    fn make_ray(e: &mut Engine, start: Vec4, end: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        st(e, at, start);
        st(e, at + 0x10, end);
        at
    }
    fn record(e: &mut Engine, fraction: f32) -> u32 {
        let at = e.mem.alloc(0x60);
        st(e, at, SENTINEL);
        e.mem.set_f32(at + 0x10, fraction);
        at
    }
    fn sphere(e: &mut Engine, radius: f32, supports: &[Vec4]) -> (u32, Directions) {
        shape(e, 1, radius, SPHERE_CENTRE, supports)
    }
    type Directions = Rc<RefCell<Vec<Vec4>>>;
    const SENTINEL: Vec4 = [9.0; 4];
    fn shape(
        e: &mut Engine,
        tag: u32,
        radius: f32,
        first: Vec4,
        supports: &[Vec4],
    ) -> (u32, Directions) {
        let table = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_f32(object + 0x10, radius);
        let ids_code = 0x00ee_0000 + tag * 0x10;
        let support_code = ids_code + 4;
        e.mem.set_u32(table + 0x3c, ids_code);
        e.mem.set_u32(table + 0x38, support_code);
        e.register_double(ids_code, move |e, a| {
            st(e, a[3], first);
            Ret::default()
        });
        let directions: Directions = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&directions);
        let supports = supports.to_vec();
        let next = Cell::new(0usize);
        e.register_double(support_code, move |e, a| {
            sink.borrow_mut().push(ld(e, a[1]));
            let at = next.get().min(supports.len() - 1);
            next.set(next.get() + 1);
            st(e, a[2], supports[at]);
            Ret::default()
        });
        (object, directions)
    }
    #[test]
    fn hk_gsk_recalc_contact_internal() {
        Diff::new(entry!(
            0x00da_8a00,
            geometry_ops::hkpgsk::hk_gsk_recalc_contact_internal(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            image_constants(e);
            let (sides, reference) = ((&[[2.0, 0.0, 0.0, 0.0]], &[[0.0; 4]]), [1.0, 0.0, 0.0, 0.0]);

            let a = e.mem.alloc(0x40);
            for (i, v) in sides.0.iter().enumerate() {
                st(e, a + 0x10 * i as u32, *v);
            }
            let b = e.mem.alloc(0x40);
            for (i, v) in sides.1.iter().enumerate() {
                st(e, b + 0x10 * i as u32, *v);
            }
            let reference = vector(e, reference);
            let point = e.mem.alloc(0x10);
            let normal = e.mem.alloc(0x10);
            st(e, point, [9.0; 4]);
            st(e, normal, [8.0; 4]);
            let counts = [sides.0.len() as u32, sides.1.len() as u32];
            args![a, b, counts[0], counts[1], reference, point, normal].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_linear_cast() {
        Diff::new(entry!(
            0x00da_9b30,
            geometry_ops::hkpgsk::hkp_gsk_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for i in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
            }
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f64(EDGE_TOLERANCE, 0.001);
            e.mem.set_f64(LINEAR_CAST_BOUND_LIMIT, 1e14);
            e.mem.set_f32(LINEAR_CAST_START_DISTANCE, 1e7);
            e.mem.set_f64(LINEAR_CAST_STALL_LIMIT, 1e-10);

            let (shape_a, _directions) = sphere(e, 1.0, &[SPHERE_CENTRE]);
            let this = e.mem.alloc(0x200);
            let ray = make_ray(e, ORIGIN, [20.0, 0.0, 0.0, 0.0]);
            let result = record(e, 1.0);
            let (this, shapes, ray, result) = (this, (shape_a, 0), ray, result);

            let found = e.mem.alloc(4);
            e.mem.set_u8(found, 0xff);
            let transform = e.mem.alloc(0x40);
            for i in 0..4u32 {
                let mut row = ORIGIN;
                row[i as usize] = 1.0;
                st(e, transform + 0x10 * i, row);
            }
            args![this, found, shapes.0, shapes.1, transform, ray, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_first_entry_is_written_with_its_vertices_in_the_tables {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const EPSILON: u32 = 0x010d_5270;
    const GROWTH: u32 = 0x010d_5288;
    const RATIO: u32 = 0x010d_5268;
    const SQUARE_LIMIT: u32 = 0x010d_5280;
    const START_MINIMUM: u32 = 0x0104_da48;
    const START_RATIO: u32 = 0x010d_5278;
    fn make_info(e: &mut Engine, counts: [u8; 2], words: &[u16]) -> u32 {
        let info = e.mem.alloc(0x20);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(info + 2 * i as u32, *word);
        }
        e.mem.set_u8(info + 8, counts[0]);
        e.mem.set_u8(info + 9, counts[1]);
        info
    }
    fn make_object(e: &mut Engine, answer: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OBJECT_SLOT_C);
        e.mem.set_u32(vtable + 0x14, OBJECT_SLOT_14);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        e.register_double(OBJECT_SLOT_C, move |_, _| Ret {
            eax: answer,
            ..Ret::default()
        });
        e.register_double(OBJECT_SLOT_14, |_, _| Ret::default());
        object
    }
    fn make_record(e: &mut Engine, counts: [u8; 2], entries: &[[u8; 8]], words: &[u16]) -> u32 {
        let record = e.mem.alloc(0x80);
        e.mem.set_u8(record, counts[0]);
        e.mem.set_u8(record + 1, counts[1]);
        e.mem.set_u8(record + 2, entries.len() as u8);
        for (i, entry) in entries.iter().enumerate() {
            for (k, byte) in entry.iter().enumerate() {
                e.mem.set_u8(record + 4 + 8 * i as u32 + k as u32, *byte);
            }
        }
        let table = record + 4 + 8 * entries.len() as u32;
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u16(table + 2 * i as u32, *word);
        }
        record
    }
    const OBJECT_SLOT_14: u32 = 0x0900_0002;
    const OBJECT_SLOT_C: u32 = 0x0900_0001;
    #[test]
    fn the_first_entry_is_written_with_its_vertices_in_the_tables() {
        Diff::new(entry!(0x00da_f1e0, geometry_ops::support_98_the_first_entry_is_written_with_its_vertices_in_the_tables::the_first_entry_is_written_with_its_vertices_in_the_tables(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(START_MINIMUM, 0x7f7f_ffee);
        e.mem.set_u64(GROWTH, 0x3ff0_cccc_c000_0000);
        e.mem.set_u64(SQUARE_LIMIT, 526.0f64.to_bits());
        e.mem.set_u32(START_RATIO, 0x3cf9_8ae9);
        e.mem.set_u64(EPSILON, 0x3e11_2e0b_e000_0000);
        e.mem.set_u64(RATIO, 0x3f9f_315d_2000_0000);

        let object = make_object(e, 0x1234);
        let record = make_record(e, [0, 0], &[], &[]);
        let info = make_info(e, [2, 1], &[0x100, 0x200, 0x300]);
let (points,flag)=(0u32,0u32);

        let a4 = e.mem.alloc(8);
        e.mem.set_u32(a4 + 4, 0xa4a4);
        let out = e.mem.alloc(0x30);
args![record, 1u32, 2u32, 3u32, a4, info, out, points, object, flag].to_vec()
}).run().assert_same();
    }
}

mod support_98_a_second_list_query_meets_the_first_lists_groups {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    fn list(e: &mut Engine, boxes: [([u32; 3], u32, [u32; 3]); 4]) -> u32 {
        let at = e.mem.alloc(0x100);
        for (i, (min, tag, max)) in boxes.into_iter().enumerate() {
            record(e, at + 0x20 * i as u32, min, tag, max);
        }
        e.mem.set_u32(at + 0x80, 0xffff_ffff);
        at
    }
    fn record(e: &mut Engine, at: u32, min: [u32; 3], tag: u32, max: [u32; 3]) {
        e.mem.set_u32(at, min[0]);
        e.mem.set_u32(at + 4, min[1]);
        e.mem.set_u32(at + 8, min[2]);
        e.mem.set_u32(at + 0xc, tag);
        e.mem.set_u32(at + 0x10, max[0]);
        e.mem.set_u32(at + 0x14, max[1]);
        e.mem.set_u32(at + 0x18, max[2]);
    }
    #[test]
    fn a_second_list_query_meets_the_first_lists_groups() {
        Diff::new(entry!(0x00db_00f0, geometry_ops::support_98_a_second_list_query_meets_the_first_lists_groups::a_second_list_query_meets_the_first_lists_groups(u32, i32, u32, i32, u32, i32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let first = list(
            e,
            [
                ([10, 0, 0], 1, [100, 50, 50]),
                ([20, 100, 0], 2, [100, 150, 50]),
                ([30, 10, 10], 3, [100, 20, 20]),
                ([200, 0, 0], 4, [300, 50, 50]),
            ],
        );
        let second = list(
            e,
            [
                ([5, 5, 5], 100, [60, 15, 15]),
                ([0, 0, 0], 0, [0, 0, 0]),
                ([0, 0, 0], 0, [0, 0, 0]),
                ([0, 0, 0], 0, [0, 0, 0]),
            ],
        );
let (first,second,max_pairs,) = (first, second, 8,);

        let out = e.mem.alloc(0x40);
        let overflow = e.mem.alloc(4);
        e.mem.set_u32(overflow, 99);
args![first, 1i32, second, 1i32, out, max_pairs, overflow].to_vec()
}).run().assert_same();
    }
}

mod hkbinarytagfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use engine_typed::havok::geometry_ops::layouts::{MemberInfo, TagfileWriter};

    #[test]
    fn writer_write_binary_value() {
        Diff::new(entry!(
            0x00db_fef0,
            geometry_ops::hkbinarytagfilewriter::writer_write_binary_value(
                Ptr<TagfileWriter>,
                Ptr,
                Ptr<MemberInfo>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let writer = e.mem.alloc(0x80);
            let object = e.mem.alloc(16);
            let index = 0u32;
            let member_class = 0u32;
            e.register_double(0x00db_a920, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00db_a990, |_, _| Ret {
                eax: 0x1234_5607,
                ..Ret::default()
            });
            e.register_double(0x00d6_05d0, |e, a| {
                e.mem.set_u8(a[0], a[1].to_le_bytes()[0]);
                Ret::default()
            });
            let value = e.mem.alloc(8);
            e.mem.set_u32(value, object);
            e.mem.set_u32(value + 4, index);
            let member = e.mem.alloc(0x14);
            e.mem.set_u32(member + 0xc, member_class);
            args![writer, value, member].to_vec()
        })
        .goes_by_address(&[0x00db_a920, 0x00db_a990, 0x00d6_05d0])
        .run()
        .assert_same();
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use engine_typed::havok::geometry_ops::layouts::Copier;

    #[test]
    fn copier_find_or_copy() {
        Diff::new(entry!(
            0x00dc_4430,
            geometry_ops::hkdataobjectutil::copier_find_or_copy(Ptr<Copier>, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let handle = e.mem.alloc(8);
            let object = e.mem.alloc(16);
            e.mem.set_u32(handle, object);
            let out = e.mem.alloc(8);
            e.mem.set_u64(out, u64::MAX);
            let copier = e.mem.alloc(0x100);
            let flag = 1u32;
            e.register_double(0x00db_a850, |e, a| {
                e.mem.set_u32(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            args![copier, out, handle, flag].to_vec()
        })
        .goes_by_address(&[0x00db_a980, 0x00db_a850, 0x00db_a670, 0x00db_a660])
        .run()
        .assert_same();
    }
}

mod hkbinarytagfilereader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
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
    #[derive(Default)]
    struct Stream(Vec<u8>);
    impl Stream {
        /// A variable-length integer: the sign in bit 0 and six value bits in bits 1 to 6 of
        /// the first byte, seven more value bits in each following byte, bit 7 of a byte
        /// saying that another byte follows.
        fn int(mut self, value: i64) -> Self {
            let mut magnitude = value.unsigned_abs();
            let mut bytes = vec![(((magnitude & 0x3f) << 1) as u8) | u8::from(value < 0)];
            magnitude >>= 6;
            while magnitude != 0 {
                let last = bytes.len() - 1;
                bytes[last] |= 0x80;
                bytes.push((magnitude & 0x7f) as u8);
                magnitude >>= 7;
            }
            self.0.extend(bytes);
            self
        }
    }
    fn feed(e: &mut Engine, stream: Stream) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.0.into_iter().collect()));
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
    fn read_int_64() {
        Diff::new(
            entry!(0x00dc_5c80, geometry_ops::hkbinarytagfilereader::read_int_64(u32) -> u64),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            allshl_double(e);
            let this = e.mem.alloc(0x40);
            let values = [
                0i64,
                5,
                -5,
                1 << 31,
                1 << 40,
                -(1 << 40),
                0x1234_5678_9abc_def0,
                i64::MAX,
                i64::MIN,
                -1,
            ];
            let value = values[0];
            let _input = feed(e, Stream::default().int(value));
            args![this].to_vec()
        })
        .goes_by_address(&[0x00dd_8fe0])
        .run()
        .assert_same();
    }
}

mod support_98_the_mode_picks_the_first_float_and_mode_one_the_third_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const DEFAULT_VALUE: u32 = 0x0101_e2bc;
    const HALF: u32 = 0x0101_6248;
    const MODE_0_VALUE: u32 = 0x0101_df44;
    const MODE_1_VALUE: u32 = 0x0101_81bc;
    #[test]
    fn the_mode_picks_the_first_float_and_mode_one_the_third_word() {
        Diff::new(entry!(0x00dd_50f0, geometry_ops::support_98_the_mode_picks_the_first_float_and_mode_one_the_third_word::the_mode_picks_the_first_float_and_mode_one_the_third_word(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_e000, 0x0101_d000, 0x0101_8000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(DEFAULT_VALUE, 0.1);
        e.mem.set_f32(MODE_0_VALUE, 0.2);
        e.mem.set_f32(MODE_1_VALUE, 0.05);
        e.mem.set_f32(HALF, 0.5);

let (mode,) = (0,);

        let this = e.mem.alloc(0x20);
args![this, mode].to_vec()
}).run().assert_same();
    }
}

mod hkpmeshweldingutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn run_clip() {
        Diff::new(entry!(0x00dd_d0b0, geometry_ops::hkpmeshweldingutility::run_clip(Ptr, Ptr, Ptr, i32, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

e.map(0x0100_0000,0x0030_0000);
let result=e.mem.alloc(8);let planes=e.mem.alloc(64);let a=e.mem.alloc(16);let b=e.mem.alloc(16);
let out_a=e.mem.alloc(8);let out_b=e.mem.alloc(8);
for lane in 0..4u32 {e.mem.set_f32(0x010e_c7f0+4*lane,1.0);}
e.mem.set_f32(planes,1.0);e.mem.set_f32(planes+12,-1.0);e.mem.set_f32(b,2.0);
e.mem.set_u8(result,0xee);
args![result,a,b,1,planes,out_a,out_b].to_vec()
}).run().assert_same();
    }
}

mod hkppulleyconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn pulley_is_valid() {
        Diff::new(entry!(0x00de_ef90, geometry_ops::hkppulleyconstraintdata::pulley_is_valid(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let data = e.mem.alloc(0x80);
        let valid = e.mem.alloc(8);
        let cases = [
            (1.0, 2.0, 1),
            (0.0, 2.0, 0),
            (1.0, 0.0, 0),
            (-1.0, 2.0, 0),
            (1.0, -0.5, 0),
            (f32::NAN, 2.0, 0),
            (1.0, f32::NAN, 0),
            (f32::MIN_POSITIVE, f32::INFINITY, 1),
        ];
        let (first, second, _expected) = cases[0];
            e.mem.set_f32(data + 0x70, first);
            e.mem.set_f32(data + 0x74, second);
            e.mem.set_u8(valid, 0xaa);
args![data, valid].to_vec()
}).run().assert_same();
    }
}

mod hklocalframe {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;
    const COLLECT: u32 = 0x0900_5006;
    const COLLECTOR_VTABLE: u32 = 0x0128_4200;
    const FRAME_VTABLE: u32 = 0x0128_4100;
    const FREE_BUFFER: u32 = 0x0900_5001;
    const GET_LOCAL_POSITION: u32 = 0x0900_5003;
    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;
    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;
    const GET_PARENT: u32 = 0x0900_5005;
    const ROUTER_CELL: u32 = 0x0127_0800;

    fn frame_object(e: &mut Engine) -> u32 {
        let child = e.mem.alloc(0x100);
        e.mem.set_u32(child, FRAME_VTABLE);
        child
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn hk_simple_localframe_get_nearby_frames() {
        Diff::new(entry!(
            0x00df_65d0,
            geometry_ops::hklocalframe::hk_simple_localframe_get_nearby_frames(Ptr, Ptr, f32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let (radius, with_child) = (5.0, false);

            let frame = e.mem.alloc(0x100);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(frame + 0x40 + 4 * lane as u32, value);
            }
            let collector = e.mem.alloc(8);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            let position = e.mem.alloc(0x10);
            for (lane, value) in [4.0f32, 6.0, 3.0, 9.0].into_iter().enumerate() {
                e.mem.set_f32(position + 4 * lane as u32, value);
            }
            if with_child {
                let child = frame_object(e);
                let children = e.mem.alloc(8);
                e.mem.set_u32(children, child);
                e.mem.set_u32(frame + 0x50, children);
                e.mem.set_u32(frame + 0x54, 1);
            }
            args![frame, position, radius, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcpuworldraycastjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CAST_BLOCK_FIRST: u32 = 0x00e2_b070;
    const CAST_BLOCK_KD_TREE: u32 = 0x00e2_acf0;
    const CAST_BLOCK_SECOND: u32 = 0x00e2_b510;
    const CAST_BUNDLES_FIRST: u32 = 0x00e2_c8a0;
    const CAST_BUNDLES_SECOND: u32 = 0x00e2_cc30;
    const CAST_ONE_RAY: u32 = 0x00e2_abf0;
    const FRACTION_LIMIT: u32 = 0x0101_2068;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REPLACEMENT_DIRECTION: u32 = 0x010c_7170;
    const ZERO_DIRECTION: u32 = 0x0126_7e30;
    const ZERO_INVERSE: u32 = 0x010c_d670;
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
    fn world_rig<'a>(e: &'a mut Engine) -> World<'a> {
        let (e, rig) = job_rig(e);
        for lane in 0..4 {
            e.mem.set_u32(ZERO_DIRECTION + 4 * lane, 0);
            e.mem.set_f32(REPLACEMENT_DIRECTION + 4 * lane, 1.0);
            e.mem.set_u32(ZERO_INVERSE + 4 * lane, 0x7100_0000 + lane);
        }
        e.mem.set_f32(FRACTION_LIMIT, 3.0);
        let allocator = logging_object(e, &rig.log, ALLOCATOR);
        let top_block = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top_block);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let rays = e.mem.alloc(0x80);
        set_floats(e, rays, [1.0, 2.0, 3.0, 0.0]);
        set_floats(e, rays + 0x10, [3.0, 2.0, 7.0, 0.0]);
        set_floats(e, rays + 0x40, [0.0, 0.0, 0.0, 0.0]);
        set_floats(e, rays + 0x50, [1.0, 1.0, 1.0, 0.0]);
        let blocks = e.mem.alloc(0x200);
        let world = 0x1111_0000;
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0xc, world);
        let job = e.mem.alloc(0x60);
        for (offset, value) in [
            (0x1c, owner),
            (0x24, rays),
            (0x28, 2),
            (0x2c, blocks),
            (0x30, 2),
            (0x38, 0x138),
            (0x3c, 0x13c),
            (0x40, 0x140),
        ] {
            e.mem.set_u32(job + offset, value);
        }
        World {
            e,
            rig,
            job,
            top_block,
            router,
            rays,
            blocks,
            allocator,
            world,
        }
    }
    const ALLOCATOR: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World<'a> {
        e: &'a mut Engine,
        rig: JobRig,
        job: u32,
        top_block: u32,
        router: u32,
        rays: u32,
        blocks: u32,
        allocator: u32,
        world: u32,
    }
    pub(crate) fn job_rig(e: &mut Engine) -> (&mut Engine, JobRig) {
        let e = engine(e);
        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        (
            e,
            JobRig {
                log,
                stream,
                records,
            },
        )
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
    pub(crate) fn set_floats(e: &mut Engine, addr: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[allow(dead_code)] // Holds the profiling stream and storage allocated by job_rig.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
        stream: u32,
        records: u32,
    }
    pub(crate) fn engine(e: &mut Engine) -> &mut Engine {
        e.map(0x0100_0000, 0x0030_0000);
        e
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_world_ray_cast_job() {
        Diff::new(entry!(0x00df_8df0, geometry_ops::hkpcpuworldraycastjob::hk_cpu_world_ray_cast_job(u32, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let w = world_rig(e);


        let sink = w.rig.log.clone();
        w.e.register_double(CAST_BUNDLES_FIRST, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..16).map(|word| e.mem.u32(a[1] + 4 * word)));
            for k in 0..4 {
                let output = a[4] + 0x80 * k;
                words.extend((0..8).map(|word| e.mem.u32(output + 4 * word)));
                words.extend((0..4).map(|word| e.mem.u32(output + 0x70 + 4 * word)));
            }
            sink.borrow_mut().push((CAST_BUNDLES_FIRST, words));
            Ret::default()
        });
        log_double(w.e, &w.rig.log, CAST_BUNDLES_SECOND, 0);
        let sink = w.rig.log.clone();
        w.e.register_double(CAST_ONE_RAY, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..7).map(|word| e.mem.u32(a[3] + 4 * word)));
            sink.borrow_mut().push((CAST_ONE_RAY, words));
            Ret::default()
        });
        for target in [CAST_BLOCK_FIRST, CAST_BLOCK_SECOND, CAST_BLOCK_KD_TREE] {
            let sink = w.rig.log.clone();
            w.e.register_double(target, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[3] + 4 * word)));
                sink.borrow_mut().push((target, words));
                Ret::default()
            });
        }
args![0x99u32, w.job].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d0_4e80]).run().assert_same();
    }
}

mod hkpsavecontactpointsendianutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    fn bytes(e: &Engine, at: u32, len: u32) -> Vec<u8> {
        (0..len).map(|index| e.mem.u8(at + index)).collect()
    }
    fn numbered(e: &mut Engine, len: u32) -> u32 {
        let block = e.mem.alloc(len + 0x10);
        for index in 0..len {
            e.mem.set_u8(block + index, (index + 1) as u8);
        }
        block
    }
    #[test]
    fn the_counted_block_swaps_records_then_trailing_words() {
        Diff::new(entry!(0x00e0_6010, geometry_ops::hkpsavecontactpointsendianutil::the_counted_block_swaps_records_then_trailing_words(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

type Cases = [(u8, u8, u8, Vec<(usize, usize)>); 3];
        let cases: Cases = [
            (
                1,
                2,
                2,
                vec![(6, 2), (0xe, 2), (0x14, 2), (0x16, 2), (0x18, 2)],
            ),
            (1, 2, 0, vec![(4, 2), (6, 2), (8, 2)]),
            (0, 0, 0, vec![]),
        ];
        let (first, second, records, _groups) = cases[0].clone();

        e.map(0x0100_0000, 0x0030_0000);

            let block = numbered(e, 0x40);
            e.mem.set_u8(block, first);
            e.mem.set_u8(block + 1, second);
            e.mem.set_u8(block + 2, records);
            let _before = bytes(e, block, 0x40);
args![block].to_vec()
}).run().assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BAR_SCALE: u32 = 0x0102_fc70;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const CHILDREN: u32 = 0x30;
    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const COUNTS: u32 = 0x20;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const DEFAULT_TOTAL: u32 = 0x0101_3974;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const FTOL: u32 = 0x00ec_62c0;
    const HUNDRED: u32 = 0x0101_7a40;
    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
    const LIMIT_UNSET: u32 = 0x0101_2054;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const NODE_NAME: u32 = 0x4c;
    const NODE_SIZE: u32 = 0x58;
    const NOT_OWNED: u32 = 0x8000_0000;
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
    const FRAMES: [&[(&str, f32, u16)]; 2] = [
        &[("Main", 10.0, 1), ("Other", 2.0, 1)],
        &[("Main", 30.0, 1), ("Other", 4.0, 1)],
    ];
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
    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }
    fn thread_tree(e: &mut Engine, frames: &[&[(&str, f32, u16)]]) -> u32 {
        let tree = named(e, "thread");
        for (index, timers) in frames.iter().enumerate() {
            let frame = named(e, &format!("frame {index}"));
            adopt(e, tree, frame);
            for (name, value, count) in timers.iter() {
                let timer = named(e, name);
                e.mem.set_f32(timer, *value);
                e.mem.set_u16(timer + COUNTS, *count);
                adopt(e, frame, timer);
            }
        }
        tree
    }
    fn tree_array(e: &mut Engine, trees: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * trees.len().max(1) as u32);
        for (index, tree) in trees.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *tree);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, trees.len() as u32);
        e.mem.set_u32(array + 8, trees.len() as u32 | NOT_OWNED);
        array
    }
    type PrintEvent = (u32, usize, Vec<u32>);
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
    #[test]
    fn hk_monitor_stream_analyzer_write_statistics_details() {
        Diff::new(entry!(0x00e0_fec0, geometry_ops::hkmonitorstreamanalyzer::hk_monitor_stream_analyzer_write_statistics_details(u32, Ptr, i32, i32, u32, u32, u8))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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
        let tree = thread_tree(e, &FRAMES);
let (trees,threads,spus,flags,combine,) = (&[tree], 1, 0, 1, 1,);

        let array = tree_array(e, trees);
        let stream = e.mem.alloc(8);
        let name = text(e, "Main");

args![stream, array, threads, spus, flags, name, combine].to_vec()
}).goes_by_address(&[0x00e0_d000,0x00e0_d880,0x00e0_cb80,0x00e0_cbe0,0x00e0_c8e0,0x00e0_d0a0]).run().assert_same();
    }
}

mod hkpvehiclelinearcastwheelcollide {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpVehicleLinearCastWheelCollide;
    use engine_typed::havok::{geometry_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn collider(e: &mut Engine, log: &Log, phantoms: &[u32]) -> (u32, u32) {
        let this = object(e, log, SLOT_BASE, 0x40);
        let states = e.mem.alloc(0x60 * phantoms.len().max(1) as u32);
        for (i, phantom) in phantoms.iter().enumerate() {
            e.mem.set_u32(states + 0x60 * i as u32, *phantom);
        }
        e.mem.set_u32(this + 0x10, states);
        e.mem.set_i32(this + 0x14, phantoms.len() as i32);
        (this, states)
    }
    fn entries(e: &mut Engine, specs: &[(bool, f32)]) -> (u32, Vec<u32>) {
        let buffer = e.mem.alloc(0x28 + 0x40 * specs.len() as u32);
        let mut hits = Vec::new();
        for (i, (flag, fraction)) in specs.iter().enumerate() {
            let hit = e.mem.alloc(0x40);
            e.mem.set_f32(hit + 0x1c, *fraction);
            let entry = buffer + 0x28 + 0x40 * i as u32;
            e.mem.set_u32(entry, hit);
            e.mem.set_u32(entry + 8, u32::from(*flag));
            hits.push(hit);
        }
        (buffer, hits)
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
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    fn object(e: &mut Engine, log: &Log, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x50);
        for slot in (0..0x50).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn determine_nearest_hit() {
        Diff::new(entry!(
            0x00e3_6250,
            geometry_ops::hkpvehiclelinearcastwheelcollide::determine_nearest_hit(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                u32,
                Ptr,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (this, _) = collider(e, &log, &[]);
            let specs = [
                (false, 0.01),
                (true, 0.5),
                (true, 0.25),
                (true, 0.25),
                (true, f32::NAN),
                (true, 0.1),
            ];
            let (log, this, specs) = (&log, this, &specs);

            log_double(e, log, SLOT_BASE + 0x34, specs.len() as u32);
            let (buffer, _hits) = entries(e, specs);
            args![this, 0x55u32, buffer].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_copies_the_vector_into_every_named_slot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn scene<'a>(e: &'a mut Engine) -> (Scene<'a>, Log, u32) {
        let (e, log, allocator) = engine(e);
        let this = e.mem.alloc(0x30);
        let records = e.mem.alloc(0x18);
        for (index, (first, count)) in [(0u32, 1u32), (1, 2)].into_iter().enumerate() {
            e.mem.set_u32(records + 12 * index as u32, first);
            e.mem.set_u32(records + 12 * index as u32 + 4, count);
        }
        e.mem.set_u32(this + 8, records);
        let objects = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let storage = [e.mem.alloc(0x200), e.mem.alloc(0x200)];
        for (object, storage) in objects.iter().zip(storage) {
            e.mem.set_u32(object + 0x18, storage);
        }
        let entries = e.mem.alloc(0x18);
        for (index, (object, slot)) in [(0usize, 0u32), (0, 1), (1, 2)].into_iter().enumerate() {
            e.mem.set_u32(entries + 8 * index as u32, objects[object]);
            e.mem.set_u32(entries + 8 * index as u32 + 4, slot);
        }
        e.mem.set_u32(this + 0x14, entries);
        (Scene { e, this, storage }, log, allocator)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    struct Scene<'a> {
        e: &'a mut Engine,
        this: u32,
        storage: [u32; 2],
    }
    fn engine(e: &mut Engine) -> (&mut Engine, Log, u32) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_SLOT, RELEASE] {
            let calls = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let calls = Rc::clone(&log);
        e.register_double(GROW, move |e, a| {
            calls.borrow_mut().push((GROW, a.to_vec()));
            let storage = e.mem.alloc(0x200);
            e.mem.set_u32(a[1], storage);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        (e, log, allocator)
    }
    const FREE_SLOT: u32 = 0x0900_0011;
    const GROW: u32 = 0x00c9_0940;
    const RELEASE: u32 = 0x00c9_05b0;

    #[test]
    fn copies_the_vector_into_every_named_slot() {
        Diff::new(entry!(0x00e3_a4d0, geometry_ops::support_113_copies_the_vector_into_every_named_slot::copies_the_vector_into_every_named_slot(Ptr, i32, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (s, _, _) = scene(e);
        let vector = s.e.mem.alloc(0x10);
        for word in 0..4u32 {
            s.e.mem.set_u32(vector + 4 * word, 0x700 + word);
        }
args![s.this, 1i32, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_the_non_null_words() {
        Diff::new(entry!(0x00e3_a520, geometry_ops::support_113_copies_the_vector_into_every_named_slot::appends_the_non_null_words(Ptr, i32, u32, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (s, _log, _allocator) = scene(e);
        s.e.mem.set_u32(s.storage[0] + 0x40 + 12 + 0x50, 0);
        s.e.mem.set_u32(s.storage[1] + 0x40 + 12 + 0xa0, 0xcafe);
        let array = s.e.mem.alloc(0x10);
        let data = s.e.mem.alloc(0x40);
        s.e.mem.set_u32(array, data);
        s.e.mem.set_u32(array + 8, 4);
args![s.this, 1i32, 3u32, array].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }

    #[test]
    fn stores_the_averages() {
        Diff::new(entry!(
            0x00e3_ae70,
            geometry_ops::support_113_copies_the_vector_into_every_named_slot::stores_the_averages(
                Ptr, i32, u32, f32, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (s, _log, _allocator) = scene(e);
            let first = s.e.mem.alloc(0x20);
            let second = s.e.mem.alloc(0x20);
            s.e.mem.set_u32(s.storage[0] + 0x40 + 12 + 0x50, first);
            s.e.mem.set_u32(s.storage[1] + 0x40 + 12 + 0xa0, second);
            args![s.this, 1i32, 3u32, 6.0f32, 1.0f32].to_vec()
        })
        .goes_by_address(&[0x00e3_a520, 0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkpmultirayshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BOX_MAXIMUM_START: u32 = 0x0104_e148;
    const BOX_MINIMUM_START: u32 = 0x0104_da48;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const HALF: u32 = 0x0101_6248;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    fn statistics_rig<'a>(e: &'a mut Engine) -> (Rig<'a>, Log, u32, u32) {
        let r = rig(e);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in [
            GET_ALLOCATED_SIZE,
            REFERENCED_OBJECT_CALC_CONTENT_STATISTICS,
            REPORT_DOUBLE,
        ] {
            let sink = Rc::clone(&log);
            r.e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: 77,
                    ..Ret::default()
                }
            });
        }
        let vtable = r.e.mem.alloc(0x40);
        r.e.mem.set_u32(vtable + 0x14, REPORT_DOUBLE);
        let collector = r.e.mem.alloc(0x20);
        r.e.mem.set_u32(collector, vtable);
        let this = r.e.mem.alloc(0x40);
        r.e.mem.set_u32(this + 0x10, 0x5000);
        r.e.mem.set_u32(this + 0x14, 5);
        (r, log, this, collector)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const REPORT_DOUBLE: u32 = 0x0900_0020;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        allocator: u32,
        frees: Calls,
        reserves: Calls,
    }
    fn rig<'a>(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_u32(BOX_MINIMUM_START, 0x7f7f_ffee);
        e.mem.set_u32(BOX_MAXIMUM_START, 0xff7f_ffee);
        let frees: Calls = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&frees);
        e.register_double(FREE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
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
        let reserves: Calls = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        Rig {
            e,
            allocator,
            frees,
            reserves,
        }
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const FREE_DOUBLE: u32 = 0x0900_0010;
    #[test]
    fn hkp_multi_ray_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00e3_c620,
            geometry_ops::hkpmultirayshape::hkp_multi_ray_shape_calc_content_statistics(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (r, _log, this, collector) = statistics_rig(e);
            r.e.mem.set_u32(this + 0x18, 8);
            args![this, collector, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d0_6f80, 0x00c9_0360])
        .run()
        .assert_same();
    }
}

mod support_113_position_inside_a_run_gives_the_parity_or_the_run_end {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    fn run_table(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let words = e.mem.alloc(8);
        put_words(e, words, &[4, 6]);
        put_u32s(e, this, &[(0x20, 20), (0x28, words), (0x2c, 2)]);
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
    #[test]
    fn position_inside_a_run_gives_the_parity_or_the_run_end() {
        Diff::new(entry!(0x00e3_ca10, geometry_ops::support_113_position_inside_a_run_gives_the_parity_or_the_run_end::position_inside_a_run_gives_the_parity_or_the_run_end(Ptr, i32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = run_table(e);
let (this,index,) = (this, 0,);

        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0xdead);
args![this, index, out].to_vec()
}).run().assert_same();
    }
}

mod hkpcompressedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const LANE_W: u32 = 0x0101_1d78;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const ADD: f32 = 100.0;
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
    fn hkp_compressed_mesh_shape_convex_piece_get_vertices() {
        Diff::new(entry!(0x00e3_d9d0, geometry_ops::hkpcompressedmeshshape::hkp_compressed_mesh_shape_convex_piece_get_vertices(Ptr, f32, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let cases: [(u32, usize, Option<u32>); 6] = [
            (0, 6, Some(2)),
            (0x8000_0002, 15, Some(5)),
            (3, 12, Some(6)),
            (4, 12, None),
            (0xc000_0005, 12, None),
            (0, 0, None),
        ];
        let (capacity, count, _asked) = cases[0];
            let coordinates = vec![0u16; count];
            let coordinates: &[u16] = &coordinates;
let capacity: u32 =  capacity;

        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f32(LANE_W, 0.0);
        let log = new_log();
        let piece = e.mem.alloc(0x20);
        for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(piece + 4 * lane as u32, value);
        }
        let data = e.mem.alloc(0x40);
        for (i, value) in coordinates.iter().enumerate() {
            e.mem.set_u16(data + 2 * i as u32, *value);
        }
        e.mem.set_u32(piece + 0x10, data);
        e.mem.set_u32(piece + 0x14, coordinates.len() as u32);
        let array = e.mem.alloc(0x10);
        let storage = e.mem.alloc(0x200);
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, capacity);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x5151);
        log_double(e, &log, MEMORY_ROUTER, router);
        let seen = log.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let storage = e.mem.alloc(0x200);
            e.mem.set_u32(a[1], storage);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let seen = log.clone();
        e.register_double(SET_TRANSFORMED_POS, move |e, a| {
            seen.borrow_mut().push((SET_TRANSFORMED_POS, a.to_vec()));
            for lane in 0..3 {
                let value = e.mem.f32(a[2] + 4 * lane) + ADD;
                e.mem.set_f32(a[0] + 4 * lane, value);
            }
            Ret::default()
        });
        let transform = e.mem.alloc(0x40);
        let ( _log, piece, array, transform) = (log, piece, array, transform);
args![piece, 1.0f32, transform, array].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00c7_f640]).run().assert_same();
    }
}

mod hkpvehicledefaultanalogdriverinput {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::{
        HkpVehicleDefaultAnalogDriverInput, HkpVehicleDriverInputAnalogStatus,
    };
    use engine_typed::havok::{geometry_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn input(e: &mut Engine, log: &Log, auto_reverse: u8) -> u32 {
        let this = e.mem.alloc(0x18);
        e.mem.set_f32(this + 8, 0.5);
        e.mem.set_f32(this + 0xc, 2.0);
        e.mem.set_f32(this + 0x10, 0.125);
        e.mem.set_u8(this + 0x14, auto_reverse);
        let vtable = e.mem.alloc(0x20);
        for slot in (0x10..0x20).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let log = std::rc::Rc::clone(log);
            e.register_double(0x0900_0000 + slot, move |_, a| {
                log.borrow_mut().push((0x0900_0000 + slot, a.to_vec()));
                Ret::default()
            });
        }
        e.mem.set_u32(this, vtable);
        this
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn status(e: &mut Engine, x: f32, y: f32, handbrake: u8, reverse: u8) -> u32 {
        let status = e.mem.alloc(0x14);
        e.mem.set_f32(status + 8, x);
        e.mem.set_f32(status + 0xc, y);
        e.mem.set_u8(status + 0x10, handbrake);
        e.mem.set_u8(status + 0x11, reverse);
        status
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn calc_trying_to_reverse() {
        Diff::new(entry!(
            0x00e4_3780,
            geometry_ops::hkpvehicledefaultanalogdriverinput::calc_trying_to_reverse(
                Ptr<HkpVehicleDefaultAnalogDriverInput>,
                Ptr,
                u32,
                Ptr,
                Ptr<HkpVehicleDriverInputAnalogStatus>,
                u32,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = input(e, &log, 0);
            let pressed = status(e, 0.0, 0.0, 0, 1);
            let _released = status(e, 0.0, 0.0, 0, 0);
            let (this, instance, status) = (this, 0, pressed);

            let result = e.mem.alloc(4);
            args![this, result, 0u32, instance, status, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmountedballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_ENTITY: u32 = 0x00c9_14d0;
    const BODY_INFO_CONSTRUCT: u32 = 0x00cf_5ea0;
    const BULLET_MASS: u32 = 0x28;
    const BULLET_VALUE: u32 = 0x2c;
    const CALC_VELOCITY: u32 = 0x00e4_63d0;
    const CONSTANT_BODY_A: u32 = 0x0101_3ea4;
    const CONSTANT_BODY_B: u32 = 0x0102_31a8;
    const CONSTANT_RADIUS: u32 = 0x0101_df44;
    const LISTENERS: u32 = 0x14;
    const LISTENER_COUNT: u32 = 0x18;
    const MAX_BULLETS: u32 = 0x30;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MUZZLE_SPEED: u32 = 0x24;
    const MUZZLE_VECTOR: u32 = 0x60;
    const QUEUE: u32 = 0x50;
    const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const REMOVE_ENTITY: u32 = 0x00c9_1620;
    const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;
    const SET_SHAPE_MASS_PROPERTIES: u32 = 0x00cf_07a0;
    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
    const SPHERE_RADIUS: u32 = 0x20;
    const SWEEP_RADIUS: u32 = 0x0101_81bc;
    const SWEEP_SPHERE: u32 = 0x00e4_64e0;
    const TARGET_DISTANCE: u32 = 0x0102_226c;
    fn fire_setup<'a>(e: &'a mut Engine, bodies: &[u32], max: u32, sweep_result: u32) -> Fire<'a> {
        let (e, log) = logging_engine(e);
        log_callees(
            e,
            &log,
            &[
                BODY_INFO_CONSTRUCT,
                REMOVE_ENTITY,
                ADD_ENTITY,
                RELEASE_REFERENCE,
                QUEUE_SET_CAPACITY,
                LISTENER_ADDED,
                LISTENER_REMOVED,
            ],
        );
        e.set_global(TARGET_DISTANCE, 200.0f32);
        e.set_global(CONSTANT_RADIUS, 0.5f32);
        e.set_global(CONSTANT_BODY_A, 0.25f32);
        e.set_global(CONSTANT_BODY_B, 0.75f32);
        e.set_global(SWEEP_RADIUS, 0.125f32);
        let built = Rc::new(RefCell::new(Built::default()));
        let sink = Rc::clone(&log);
        e.register_double(SET_SHAPE_MASS_PROPERTIES, move |e, a| {
            sink.borrow_mut()
                .push((SET_SHAPE_MASS_PROPERTIES, a.to_vec()));

            e.mem.set_u32(a[2] + 0x90, 0x1111_1111);
            e.mem.set_u32(a[2] + 0x94, 0x2222_2222);
            e.mem.set_u32(a[2] + 0x98, 0x3333_3333);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SPHERE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((SPHERE_CONSTRUCT, a.to_vec()));
            assert_eq!(e.mem.u16(a[0] + 4), 0x20);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(SWEEP_SPHERE, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[3])));
            sink.borrow_mut().push((SWEEP_SPHERE, words));
            store_vec(e, a[4], SWEEP_HIT);
            Ret {
                eax: sweep_result,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(CALC_VELOCITY, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[0])));
            words.extend(bits(load_vec(e, a[1])));
            sink.borrow_mut().push((CALC_VELOCITY, words));
            store_vec(e, a[4], VELOCITY);
            Ret::default()
        });
        let seen = Rc::clone(&built);
        e.register_double(RIGID_BODY_CONSTRUCT, move |e, a| {
            let info = a[1];
            let mut built = seen.borrow_mut();
            built.shape = e.mem.u32(info + 4);
            built.position = bits(load_vec(e, info + 0x10));
            built.velocity = bits(load_vec(e, info + 0x30));
            built.words = [0x90, 0x94, 0x98, 0xa0, 0xa4, 0xb0]
                .map(|offset| e.mem.u32(info + offset))
                .to_vec();
            built
                .words
                .extend([e.mem.u8(info + 0xb4), e.mem.u8(info + 0xb7)].map(u32::from));
            assert_eq!(e.mem.u16(a[0] + 4), 0x220);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(LISTENER_FIRED, move |e, a| {
            let mut words = vec![a[0], a[1]];
            words.extend(bits(load_vec(e, a[2])));
            sink.borrow_mut().push((LISTENER_FIRED, words));
            Ret::default()
        });
        let gun = e.mem.alloc(0x70);
        let listener_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(listener_vtable + 0xc, LISTENER_ADDED);
        e.mem.set_u32(listener_vtable + 0x10, LISTENER_REMOVED);
        e.mem.set_u32(listener_vtable + 0x14, LISTENER_FIRED);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, listener_vtable);
        let listeners = e.mem.alloc(8);
        e.mem.set_u32(listeners, listener);
        e.mem.set_u32(gun + LISTENERS, listeners);
        e.mem.set_u32(gun + LISTENER_COUNT, 1);
        let queue = e.mem.alloc(0x14);
        let data = e.mem.alloc(8);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 4, 2);
        e.mem.set_u32(queue + 0xc, bodies.len() as u32 % 2);
        e.mem.set_u32(queue + 0x10, bodies.len() as u32);
        for (index, body) in bodies.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *body);
        }
        e.mem.set_u32(gun + QUEUE, queue);
        e.mem.set_f32(gun + SPHERE_RADIUS, 2.0);
        e.mem.set_f32(gun + MUZZLE_SPEED, 10.0);
        e.mem.set_f32(gun + BULLET_MASS, 3.0);
        e.mem.set_u32(gun + BULLET_VALUE, 0x4000_0001);
        e.mem.set_u32(gun + MAX_BULLETS, max);
        store_vec(e, gun + MUZZLE_VECTOR, [1.0, 2.0, 3.0, 4.0]);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x30, [10.0, 20.0, 30.0, 0.0]);
        let world = e.mem.alloc(0x40);
        Fire {
            e,
            log,
            built,
            gun,
            queue,
            matrix,
            world,
        }
    }
    #[derive(Default)]
    struct Built {
        shape: u32,
        position: [u32; 4],
        velocity: [u32; 4],
        words: Vec<u32>,
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fire<'a> {
        e: &'a mut Engine,
        log: Log,
        built: Rc<RefCell<Built>>,
        gun: u32,
        queue: u32,
        matrix: u32,
        world: u32,
    }
    const LISTENER_ADDED: u32 = 0x0900_0013;
    const LISTENER_FIRED: u32 = 0x0900_0015;
    const LISTENER_REMOVED: u32 = 0x0900_0014;
    const SWEEP_HIT: [f32; 4] = [5.0, 6.0, 7.0, 8.0];
    const VELOCITY: [f32; 4] = [9.0, 8.0, 7.0, 6.0];
    fn bits(vector: Vec4) -> [u32; 4] {
        vector.map(f32::to_bits)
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
    fn logging_engine(e: &mut Engine) -> (&mut Engine, Log) {
        let e = engine(e);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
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
        log_callees(e, &log, &[FREE_SLOT_DOUBLE]);
        (e, log)
    }
    const ALLOC_DOUBLE: u32 = 0x0900_0012;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn engine(e: &mut Engine) -> &mut Engine {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_mounted_ball_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_51b0,
            geometry_ops::hkpmountedballgun::hkp_mounted_ball_gun_fire_gun(Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let f = fire_setup(e, &[], 1, 1);
            let oldest = f.e.mem.alloc(0x20);
            f.e.mem.set_u32(oldest + 8, 0x7777);
            let data = f.e.mem.u32(f.queue);
            f.e.mem.set_u32(data, oldest);
            f.e.mem.set_u32(f.queue + 0xc, 1);
            f.e.mem.set_u32(f.queue + 0x10, 1);
            args![f.gun, f.world, f.matrix].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e4_64e0, 0x00c9_14d0, 0x00c9_1620])
        .run()
        .assert_same();
    }
}

mod hkpfirstpersongun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;
    const TIME_FACTOR: u32 = 0x0101_1598;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const COLLIDABLE_CONSTRUCTOR: u32 = 0x00cd_2d80;
    const LARGE_DISTANCE: u32 = 0x0104_da48;
    const LINEAR_CAST: u32 = 0x00c9_2430;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SPHERE_CONSTRUCTOR: u32 = 0x00cd_8160;

    fn install(
        e: &mut Engine,
        sphere: u32,
        hit: Option<(Vec4, Vec4, u32, u32)>,
    ) -> Rc<RefCell<Seen>> {
        let seen = Rc::new(RefCell::new(Seen::default()));
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0004, move |_, a| {
            assert_eq!(a[1], 0x20);
            Ret {
                eax: sphere,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&seen);
        e.register_double(SPHERE_CONSTRUCTOR, move |_, a| {
            assert_eq!(a[0], sphere);
            sink.borrow_mut().sphere_radius = a[1];
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(COLLIDABLE_CONSTRUCTOR, move |e, a| {
            assert_eq!(a[1], sphere);
            assert_eq!(a[3], 0);
            sink.borrow_mut().transform = (0..4).map(|v| load_vec(e, a[2] + 0x10 * v)).collect();
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(LINEAR_CAST, move |e, a| {
            let mut seen = sink.borrow_mut();
            seen.input = load_vec(e, a[2]);
            seen.tolerances = (e.mem.u32(a[2] + 0x10), e.mem.u32(a[2] + 0x14));
            seen.collector_words = (e.mem.u32(a[3]), e.mem.u32(a[3] + 4));
            assert_eq!(e.mem.u32(a[3] + 0x30), 0);
            assert_eq!(a[4], 0);
            if let Some((point, normal, body, key)) = hit {
                store_vec(e, a[3] + 0x10, point);
                store_vec(e, a[3] + 0x20, normal);
                e.mem.set_u32(a[3] + 0x30, 1);
                e.mem.set_u32(a[3] + 0x58, body);
                e.mem.set_u32(a[3] + 0x5c, key);
            }
            Ret::default()
        });
        let sink = Rc::clone(&seen);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().released.push(a[0]);
            Ret::default()
        });
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        seen
    }
    #[derive(Default)]
    struct Seen {
        sphere_radius: u32,
        transform: Vec<Vec4>,
        input: Vec4,
        tolerances: (u32, u32),
        collector_words: (u32, u32),
        released: Vec<u32>,
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    #[test]
    fn hkp_first_person_gun_calc_velocity_to_target() {
        Diff::new(entry!(
            0x00e4_63d0,
            geometry_ops::hkpfirstpersongun::hkp_first_person_gun_calc_velocity_to_target(
                Ptr, Ptr, Ptr, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (target, gravity, speed) = ([10.0, 0.0, 0.0, 0.0], [0.0, 0.0, -10.0, 0.0], 20.0f32);

            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(TIME_FACTOR, -0.5f64);
            let start = e.mem.alloc(0x10);
            let target_at = e.mem.alloc(0x10);
            store_vec(e, target_at, target);
            let gravity_at = e.mem.alloc(0x10);
            store_vec(e, gravity_at, gravity);
            let out = e.mem.alloc(0x10);
            args![start, target_at, gravity_at, speed, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_first_person_gun_sweep_sphere() {
        Diff::new(entry!(0x00e4_64e0, geometry_ops::hkpfirstpersongun::hkp_first_person_gun_sweep_sphere(Ptr, Ptr, f32, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let body = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u8(body + 0x18, 1);
        e.mem.set_u8(body + 0x10, (-0x20i8) as u8);
        let sphere = e.mem.alloc(0x20);
        let _seen = install(
            e,
            sphere,
            Some(([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], body, 0x77)),
        );
        let out = e.mem.alloc(0x30);


        let from = e.mem.alloc(0x10);
        store_vec(e, from, [1.0, 2.0, 3.0, 1.0]);
        let to = e.mem.alloc(0x10);
        store_vec(e, to, [4.0, 5.0, 6.0, 1.0]);
args![0x5000u32, from, 0.25f32, to, out].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cd_2d80,0x00c9_2430]).run().assert_same();
    }
}

mod hkpdisableentitycollisionfilter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};

    #[test]
    fn entity_list_walk_disables_a_match_on_either_address() {
        Diff::new(entry!(0x00e4_67d0, geometry_ops::hkpdisableentitycollisionfilter::entity_list_walk_disables_a_match_on_either_address(Ptr, Ptr, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0x1000);
        e.mem.set_u32(data + 4, 0x2000);
        e.mem.set_u32(this + 0x2c, data);
        e.mem.set_u32(this + 0x30, 2);
let (this,first,second,) = (this, 0x1010, 0,);

        let result = e.mem.alloc(8);
        e.mem.set_u8(result, 0x55);
args![this, result, first, second].to_vec()
}).run().assert_same();
    }
}

mod hkpballgun {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_ENTITY: u32 = 0x00c9_14d0;
    const BODY_INFO_CONSTRUCT: u32 = 0x00cf_5ea0;
    const BULLET_MASS: u32 = 0x28;
    const BULLET_VALUE: u32 = 0x2c;
    const CALC_VELOCITY: u32 = 0x00e4_63d0;
    const CONSTANT_BODY_A: u32 = 0x0101_3ea4;
    const CONSTANT_BODY_B: u32 = 0x0102_31a8;
    const CONSTANT_RADIUS: u32 = 0x0101_df44;
    const LISTENERS: u32 = 0x14;
    const LISTENER_COUNT: u32 = 0x18;
    const MAX_BULLETS: u32 = 0x30;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MUZZLE_OFFSET: u32 = 0x40;
    const MUZZLE_SPEED: u32 = 0x24;
    const QUEUE: u32 = 0x50;
    const QUEUE_SET_CAPACITY: u32 = 0x00e4_5460;
    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
    const REMOVE_ENTITY: u32 = 0x00c9_1620;
    const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;
    const SET_SHAPE_MASS_PROPERTIES: u32 = 0x00cf_07a0;
    const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
    const SPHERE_RADIUS: u32 = 0x20;
    const SWEEP_SPHERE: u32 = 0x00e4_64e0;
    const TARGET_DISTANCE: u32 = 0x0102_226c;
    fn body_in_world(e: &mut Engine, world: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body + 8, world);
        body
    }
    fn fire_setup<'a>(e: &'a mut Engine, bodies: &[u32], max: u32, sweep_result: u32) -> Fire<'a> {
        let (e, log) = setup(e);
        log_callees(
            e,
            &log,
            &[
                BODY_INFO_CONSTRUCT,
                SET_SHAPE_MASS_PROPERTIES,
                REMOVE_ENTITY,
                ADD_ENTITY,
                RELEASE_REFERENCE,
                QUEUE_SET_CAPACITY,
            ],
        );
        e.set_global(TARGET_DISTANCE, 200.0f32);
        e.set_global(CONSTANT_RADIUS, 0.5f32);
        e.set_global(CONSTANT_BODY_A, 0.25f32);
        e.set_global(CONSTANT_BODY_B, 0.75f32);
        let built = Rc::new(RefCell::new(Built::default()));
        let sink = Rc::clone(&log);
        e.register_double(SPHERE_CONSTRUCT, move |e, a| {
            sink.borrow_mut().push((SPHERE_CONSTRUCT, a.to_vec()));
            assert_eq!(e.mem.u16(a[0] + 4), 0x20);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(SWEEP_SPHERE, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[1])));
            words.extend(bits(load_vec(e, a[3])));
            sink.borrow_mut().push((SWEEP_SPHERE, words));
            store_vec(e, a[4], SWEEP_HIT);
            Ret {
                eax: sweep_result,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        let seen = Rc::clone(&built);
        e.register_double(CALC_VELOCITY, move |e, a| {
            let mut words = a.to_vec();
            words.extend(bits(load_vec(e, a[0])));
            words.extend(bits(load_vec(e, a[1])));
            sink.borrow_mut().push((CALC_VELOCITY, words));
            seen.borrow_mut().velocity_slot = a[4];
            store_vec(e, a[4], VELOCITY);
            Ret::default()
        });
        let seen = Rc::clone(&built);
        e.register_double(RIGID_BODY_CONSTRUCT, move |e, a| {
            let info = a[1];
            let mut built = seen.borrow_mut();
            built.shape = e.mem.u32(info + 4);
            built.position = bits(load_vec(e, info + 0x10));
            built.velocity = bits(load_vec(e, info + 0x30));
            built.words = [0x90, 0x94, 0x98, 0xa0, 0xa4, 0xb0]
                .map(|offset| e.mem.u32(info + offset))
                .to_vec();
            built
                .words
                .extend([e.mem.u8(info + 0xb4), e.mem.u8(info + 0xb7)].map(u32::from));
            assert_eq!(e.mem.u16(a[0] + 4), 0x220);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let (gun, queue, _) = gun_with_queue(e, 2, 0, bodies);
        e.mem.set_f32(gun + SPHERE_RADIUS, 2.0);
        e.mem.set_f32(gun + MUZZLE_SPEED, 10.0);
        e.mem.set_f32(gun + BULLET_MASS, 3.0);
        e.mem.set_u32(gun + BULLET_VALUE, 0x4000_0001);
        e.mem.set_u32(gun + MAX_BULLETS, max);
        store_vec(e, gun + MUZZLE_OFFSET, [1.0, 2.0, 3.0, 0.0]);
        let matrix = e.mem.alloc(0x40);
        store_vec(e, matrix, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, matrix + 0x30, [10.0, 20.0, 30.0, 0.0]);
        let world = e.mem.alloc(0x40);
        Fire {
            e,
            log,
            built,
            gun,
            queue,
            matrix,
            world,
        }
    }
    #[derive(Default)]
    struct Built {
        shape: u32,
        position: [u32; 4],
        velocity: [u32; 4],
        words: Vec<u32>,
        velocity_slot: u32,
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fire<'a> {
        e: &'a mut Engine,
        log: Log,
        built: Rc<RefCell<Built>>,
        gun: u32,
        queue: u32,
        matrix: u32,
        world: u32,
    }
    const SWEEP_HIT: [f32; 4] = [5.0, 6.0, 7.0, 8.0];
    const VELOCITY: [f32; 4] = [9.0, 8.0, 7.0, 6.0];
    fn bits(v: Vec4) -> [u32; 4] {
        v.map(f32::to_bits)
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
    fn setup(e: &mut Engine) -> (&mut Engine, Log) {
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
        (e, log)
    }
    const ALLOC_DOUBLE: u32 = 0x0900_0001;
    const FREE_DOUBLE: u32 = 0x0900_0002;
    const LISTENER_ADDED: u32 = 0x0900_0003;
    const LISTENER_FIRED: u32 = 0x0900_0005;
    const LISTENER_REMOVED: u32 = 0x0900_0004;
    const LISTENER_VTABLE: u32 = 0x0100_0100;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_ball_gun_fire_gun() {
        Diff::new(entry!(
            0x00e4_70d0,
            geometry_ops::hkpballgun::hkp_ball_gun_fire_gun(Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let probe = fire_setup(e, &[], 1, 1);
            let oldest = body_in_world(probe.e, 0x7777);
            let queue = probe.queue;
            let data = probe.e.mem.u32(queue);
            probe.e.mem.set_u32(data, oldest);
            probe.e.mem.set_u32(queue + 0xc, 1);
            probe.e.mem.set_u32(queue + 0x10, 1);
            args![probe.gun, probe.world, probe.matrix].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00e4_64e0, 0x00c9_14d0, 0x00c9_1620])
        .run()
        .assert_same();
    }
}

mod hkplinearparametriccurve {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops::layouts::HkpLinearParametricCurve;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const JUST_BEFORE: u32 = 0x0106_682c;
    const JUST_PAST: u32 = 0x0101_3ea4;
    type Lanes = [f32; 4];
    const ONE: u32 = 0x0101_2068;
    const ONES: u32 = 0x010e_c7f0;
    const PARALLEL_LIMIT: u32 = 0x010d_5378;
    const QUARTER: u32 = 0x0101_622c;
    const QUARTER_DOUBLE: u32 = 0x0102_90b0;
    const THREE: u32 = 0x0101_7718;
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }
    fn tangent_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        let this = curve(
            e,
            &[
                [0.0; 4],
                [10.0, 0.0, 0.0, 0.0],
                [10.0, 10.0, 0.0, 0.0],
                [10.0, 10.0, 10.0, 0.0],
            ],
        );
        e.mem.set_f32(this.addr() + 8, 0.5);
        this
    }
    fn curve(e: &mut Engine, points: &[Lanes]) -> Ptr<HkpLinearParametricCurve> {
        let this = e.new_object::<HkpLinearParametricCurve>();
        let data = e.mem.alloc(16 * points.len() as u32);
        for (index, lanes) in points.iter().enumerate() {
            store(e, data + 16 * index as u32, *lanes);
        }
        e.mem.set_u32(this.addr() + 0x20, data);
        e.mem.set_u32(this.addr() + 0x24, points.len() as u32);
        e.mem.set_u32(this.addr() + 0x28, points.len() as u32);
        this
    }
    #[test]
    fn hkp_linear_parametric_curve_get_tangent() {
        Diff::new(entry!(
            0x00e4_78d0,
            geometry_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_get_tangent(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = tangent_curve(e);
            let (this, parameter) = (this, 0.25f32);

            let out = e.mem.alloc(16);
            args![this, parameter, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_two_sided_triangle_pairs_every_edge {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn map_doubles(e: &mut Engine) -> Calls {
        let calls = record(e, &[MAP_RESERVE, MAP_CLEAR_AND_DEALLOCATE, MAP_DESTRUCTOR]);
        e.register(MAP_FIND_KEY, |e, a| {
            let hash_mod = e.mem.i32(a[0] + 8);
            if hash_mod < 0 {
                return Ret::default();
            }
            let data = e.mem.u32(a[0]);
            for index in 0..=hash_mod as u32 {
                if e.mem.u32(data + 8 * index) == a[1] {
                    return Ret {
                        eax: index,
                        ..Ret::default()
                    };
                }
            }
            Ret {
                eax: hash_mod as u32 + 1,
                ..Ret::default()
            }
        });
        e.register(MAP_INSERT, |e, a| {
            if e.mem.i32(a[0] + 8) < 0 {
                let data = e.mem.alloc(16 * 8);
                for index in 0..16 {
                    e.mem.set_u32(data + 8 * index, u32::MAX);
                }
                e.mem.set_u32(a[0], data);
                e.mem.set_u32(a[0] + 8, 15);
            }
            let data = e.mem.u32(a[0]);
            let mut index = 0;
            while e.mem.u32(data + 8 * index) != u32::MAX {
                index += 1;
            }
            e.mem.set_u32(data + 8 * index, a[2]);
            e.mem.set_u32(data + 8 * index + 4, a[3]);
            Ret::default()
        });
        calls
    }
    fn polygons(e: &mut Engine, lists: &[&[u16]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let lengths = e.mem.alloc(lists.len() as u32 + 4);
        let vertices = e.mem.alloc(64);
        let mut cursor = 0;
        for (index, list) in lists.iter().enumerate() {
            e.mem.set_u8(lengths + index as u32, list.len() as u8);
            for vertex in *list {
                e.mem.set_u16(vertices + 2 * cursor, *vertex);
                cursor += 1;
            }
        }
        put_u32s(
            e,
            this,
            &[(8, vertices), (0x14, lengths), (0x18, lists.len() as u32)],
        );
        this
    }
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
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
    #[test]
    fn two_sided_triangle_pairs_every_edge() {
        Diff::new(entry!(0x00e4_8e80, geometry_ops::support_116_two_sided_triangle_pairs_every_edge::two_sided_triangle_pairs_every_edge(Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });

let lists:&[&[u16]]=&[&[0,1,2],&[0,2,1]];

        let _calls = map_doubles(e);
        let this = polygons(e, lists);
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 0xee);
args![this, out].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1fe0,0x00cb_18f0,0x00cb_1a90]).run().assert_same();
    }
}

mod support_116_two_corners_are_rejected_and_the_first_positive_weight_is_returned {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{geometry_ops, HAVOK};
    const REJECTED_WEIGHT: u32 = 0x0101_2054;
    fn corners(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(0x40);
        for (index, v) in [
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
        .iter()
        .enumerate()
        {
            store_vec(e, base + 16 * index as u32, *v);
        }
        base
    }
    fn weights(e: &mut Engine, values: [f32; 3]) -> u32 {
        let at = e.mem.alloc(16);
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * index as u32, *value);
        }
        at
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn segment(e: &mut Engine) -> u32 {
        let record = e.mem.alloc(0x60);
        store_vec(e, record, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, record + 0x10, [2.0, 0.0, 0.0, 0.0]);
        store_vec(e, record + 0x40, [5.0; 4]);
        store_vec(e, record + 0x50, [6.0; 4]);
        record
    }
    #[test]
    fn two_corners_are_rejected_and_the_first_positive_weight_is_returned() {
        Diff::new(entry!(0x00e4_b570, geometry_ops::support_116_two_corners_are_rejected_and_the_first_positive_weight_is_returned::two_corners_are_rejected_and_the_first_positive_weight_is_returned(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0010_0000);
        e.mem.set_f32(REJECTED_WEIGHT, -1.0);

let (values,) = ([0.5, 0.5, 0.5],);

        let vertices = corners(e);
        let point = e.mem.alloc(16);
        store_vec(e, point, [0.25, 0.25, 0.25, 0.0]);
        let at = weights(e, values);
args![point, vertices, at].to_vec()
}).run().assert_same();
    }

    #[test]
    fn point_beside_the_segment_gives_a_unit_vector_result() {
        Diff::new(entry!(0x00e4_b6e0, geometry_ops::support_116_two_corners_are_rejected_and_the_first_positive_weight_is_returned::point_beside_the_segment_gives_a_unit_vector_result(u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0010_0000);
        e.mem.set_f32(REJECTED_WEIGHT, -1.0);

        let record = segment(e);
let (record,mode,p,) = (record, 0, [1.0, 1.0, 0.0, 0.0],);

        let point = e.mem.alloc(16);
        store_vec(e, point, p);
        let out = e.mem.alloc(16);
args![record, out, mode, point].to_vec()
}).run().assert_same();
    }
}

mod hkaprocessflyingcolors {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;

    #[test]
    fn hka_process_flying_colors() {
        Diff::new(entry!(0x00e6_3c60, geometry_ops::hkaprocessflyingcolors::hka_process_flying_colors(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000); e.register_double(0x00cb_1750, |_, _| Ret::default()); e.register_double(0x00e2_9910, |_, _| Ret::default()); let valid = e.mem.alloc(4);
        e.mem.set_u8(valid, 0xee);
args![valid].to_vec()
}).goes_by_address(&[0x00e2_9910]).run().assert_same();
    }
}

mod hkpmoppkdopgeometriesvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SAVED_K_DOP_SIZE: u32 = 0x70;
    fn rig<'a>(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = e.mem.u32(a[1] + 8);
            e.mem.set_u32(a[1] + 8, capacity + 4);
            Ret::default()
        });
        let code = e.mem.alloc(0x400);
        let kdops = e.mem.alloc(SAVED_K_DOP_SIZE * 16);
        let data = e.mem.alloc(0x400);
        let this = e.mem.alloc(0x100);
        let state = e.mem.alloc(0x20);
        e.mem.set_f32(this + 0x10, SCALE);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 4);
        let array = this + 0x34;
        let mut rig = Rig {
            e,
            log,
            this,
            state,
            code,
            kdops,
            array,
        };
        rig.reset();

        rig
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    impl Rig<'_> {
        fn reset(&mut self) {
            let t = self.this;
            for axis in 0..13 {
                self.e.mem.set_f32(t + 0x44 + 8 * axis, -1000.0);
                self.e.mem.set_f32(t + 0x48 + 8 * axis, 1000.0);
            }
            self.e.mem.set_u32(t + 0x40, self.kdops);
            self.e.mem.set_u32(t + 0x38, 0);
            self.e.mem.set_u32(t + 0x30, 0xffff_ffff);
            for offset in [0xac, 0xb4, 0xb8, 0xbc, 0xc0] {
                self.e.mem.set_u32(t + offset, 0);
            }
            self.e.mem.set_u8(t + 0xb0, 0);
        }
    }
    #[allow(dead_code)] // Keeps the original fixture handles available for setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        this: u32,
        state: u32,
        code: u32,
        kdops: u32,
        array: u32,
    }
    const SCALE: f32 = 0.5;
    const ERROR_REPORTER: u32 = 0x0126_8360;
    const ERR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    #[test]
    fn hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop() {
        Diff::new(entry!(0x00e6_5040, geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(Ptr, u8, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let r = rig(e);
        let t = r.this;
        for word in 0..0x1a {
            r.e.mem.set_u32(t + 0x44 + 4 * word, 0x1000 + word);
        }
        r.e.mem.set_u8(t + 0xac, 9);
        r.e.mem.set_u32(r.kdops + 0x70 + 0x68, 0x7777_7777);
args![t, 1u8, 0xabcdu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_k_dop_geometries_virtual_machine_add_hit() {
        Diff::new(entry!(0x00e6_5080, geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_add_hit(Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let r = rig(e);
        let t = r.this;
        r.e.mem.set_u8(t + 0xb8, 1);
        r.e.mem.set_u32(t + 0xbc, 9);
args![t, 7u32, 0u32].to_vec()
}).goes_by_address(&[0x00c8_5750]).run().assert_same();
    }

    #[test]
    fn hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse() {
        Diff::new(entry!(0x00e6_5140, geometry_ops::hkpmoppkdopgeometriesvirtualmachine::hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let r = rig(e);
        r.e.mem.write(r.code, &[0x08]);
        let code = r.code;
        for address in [ERR_STREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT] {
            let sink = Rc::clone(&r.log);
            r.e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&r.log);
        r.e.register_double(0x0900_000c, move |e, a| {
            sink.borrow_mut().push((0x0900_000c, a.to_vec()));

            e.mem.set_u8(code, 0x30);
            Ret {
eax: 0,
                ..Ret::default()
            }
        });
        let vtable = r.e.mem.alloc(0x20);
        r.e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        let reporter = r.e.mem.alloc(0x10);
        r.e.mem.set_u32(reporter, vtable);
        r.e.set_global(ERROR_REPORTER, reporter);
        let (t, s, c) = (r.this, r.state, r.code);
args![t, s, c].to_vec()
}).goes_by_address(&[0x00cb_1600,0x00cc_01c0,0x00cc_00e0,0x00e6_5080]).run().assert_same();
    }
}
