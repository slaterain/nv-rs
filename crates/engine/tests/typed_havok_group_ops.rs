//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod support_90_sorts_the_whole_range_only_from_two_elements {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const SORT_RANGE: u32 = 0x00c8_52c0;
    #[test]
    fn sorts_the_whole_range_only_from_two_elements() {
        Diff::new(entry!(0x00c8_55f0, group_ops::support_90_sorts_the_whole_range_only_from_two_elements::sorts_the_whole_range_only_from_two_elements(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let this = ((e.mem.alloc(0x200) + 0x100) & 0xffff_ff00) | 0x24;
        e.mem.set_u32(this + 0x10, 0x0222_0000);
        e.register_double(SORT_RANGE, |_, _| Ret::default());

        let count = [0u32, 1, 0xffff_ffff][0];
            e.mem.set_u32(this + 0x14, count);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkarrayutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkArrayBase;
    use engine_typed::havok::{group_ops, HAVOK};
    const ALLOCATE: u32 = 0x0200_0100;
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    const FREE: u32 = 0x0200_0104;
    const REALLOCATE: u32 = 0x0200_0108;
    #[test]
    fn hk_array_util_reduce() {
        Diff::new(entry!(
            0x00c9_09d0,
            group_ops::hkarrayutil::hk_array_util_reduce(Ptr, Ptr<HkArrayBase>, i32, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOCATE, FREE, REALLOCATE]);
            e.register(ALLOCATE, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], bytes + 8);
                e.mem.alloc(bytes + 8).into_ret()
            });
            e.register(FREE, |_, _| Ret::default());
            e.register(REALLOCATE, |e, a| {
                let bytes = e.mem.u32(a[3]);
                e.mem.set_u32(a[3], bytes + 8);
                e.mem.alloc(bytes + 8).into_ret()
            });
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let array = e.new_object::<HkArrayBase>();
            let (allocator, array) = (Ptr::<()>::new(allocator), array);
            let old = e.mem.alloc(64);
            let buffer = e.mem.alloc(64);
            e.mem.set_u32(old, 77);
            e.set(array, HkArrayBase::m_data, Ptr::new(old));
            e.set(array, HkArrayBase::m_size, 2);
            e.set(array, HkArrayBase::m_capacityAndFlags, 4);
            args![allocator, array, 8i32, Ptr::<()>::new(buffer), 6i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkentity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::BhkEntity;
    use engine_typed::havok::{group_ops, HAVOK};
    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub(crate) const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    pub(crate) const WORLD_OBJECT_LOAD_BINARY: u32 = 0x00c8_5f20;
    pub(crate) const WORLD_OBJECT_SAVE_BINARY: u32 = 0x00c8_6060;
    const WORLD_REMOVE: u32 = 0x00c6_8bf0;
    fn object_with_worlds(e: &mut Engine, world_object: u32, world: u32) -> u32 {
        e.map(0x0900_2000, 8);
        e.mem.set_u32(0x0900_2000, world_object);
        e.mem.set_u32(0x0900_2004, world);
        e.register(0x0900_0094, |e, _| Ret {
            eax: e.mem.u32(0x0900_2000),
            ..Ret::default()
        });
        e.register(0x0900_0098, |e, _| Ret {
            eax: e.mem.u32(0x0900_2004),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x14);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x94, 0x0900_0094);
        e.mem.set_u32(vtable + 0x98, 0x0900_0098);
        e.mem.set_u32(this + 8, 0x5555);
        this
    }
    const WORLD_UPDATE_ENTITY_FILTER: u32 = 0x00c9_46e0;
    const ENTITY_DEACTIVATE: u32 = 0x00c9_c240;
    const ENTITY_COUNT: u32 = 0x0126_81fc;
    pub(crate) const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
    const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;
    const ENTITY_RTTI: u32 = 0x0126_8200;
    pub(crate) const FORMAT_TEXT: u32 = 0x0040_6d00;
    pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    pub(crate) const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
    pub(crate) const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    pub(crate) const SCOPE_WORD: u32 = 0x2b4;
    pub(crate) const STRINGS_GROW: u32 = 0x0096_ad30;
    pub(crate) const STRINGS_SET_AT: u32 = 0x0096_ae90;
    pub(crate) const WORLD_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_6190;
    pub(crate) fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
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
    #[test]
    fn bhk_entity_kill() {
        Diff::new(entry!(
            0x00c9_d4c0,
            group_ops::bhkentity::bhk_entity_kill(Ptr<BhkEntity>) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(SERIALIZABLE_KILL, |_, _| Ret {
                eax: 0x1234,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x14);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(this + 8, entity);
            e.mem.set_u32(entity + 0x210, 0x6000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_load_binary() {
        Diff::new(entry!(
            0x00c9_d4f0,
            group_ops::bhkentity::bhk_entity_load_binary(Ptr<BhkEntity>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_OBJECT_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x40);
            e.register(0x0900_00b4, |e, a| {
                assert_eq!(e.mem.u32(a[1]), 0x0900_3000);
                Ret {
                    eax: e.mem.u32(0x0900_1000),
                    ..Ret::default()
                }
            });
            e.map(0x0900_1000, 4);
            e.mem.set_u32(0x0900_1000, cinfo);
            let this = e.mem.alloc(0x14);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0xb4, 0x0900_00b4);
            let stream = 0x0900_3000;
            e.map(stream, 0x200);
            e.mem.set_u16(cinfo + 0x1a, 0x1234);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_save_binary() {
        Diff::new(entry!(
            0x00c9_d530,
            group_ops::bhkentity::bhk_entity_save_binary(Ptr<BhkEntity>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cinfo = e.mem.alloc(0x40);
            e.map(0x0900_1000, 4);
            e.mem.set_u32(0x0900_1000, cinfo);
            e.register(0x0900_00b4, |e, _| Ret {
                eax: e.mem.u32(0x0900_1000),
                ..Ret::default()
            });
            e.register(WORLD_OBJECT_SAVE_BINARY, |e, _| {
                let cinfo = e.mem.u32(0x0900_1000);
                let seen = e.mem.u16(cinfo + 0x1a);
                e.mem.set_u16(cinfo + 0x30, seen);
                Ret::default()
            });
            let this = e.mem.alloc(0x14);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0xb4, 0x0900_00b4);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u16(cinfo + 0x1a, 0x1234);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_remove() {
        Diff::new(entry!(
            0x00c9_d590,
            group_ops::bhkentity::bhk_entity_remove(Ptr<BhkEntity>) -> u8
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_REMOVE, |_, _| Ret {
                eax: 0xffff_ff01,
                ..Ret::default()
            });
            let holder = e.mem.alloc(0x360);
            e.mem.set_u32(holder + 0x350, 0x7777);
            let this = object_with_worlds(e, holder, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_update_c_filter() {
        Diff::new(entry!(
            0x00c9_d5d0,
            group_ops::bhkentity::bhk_entity_update_c_filter(Ptr<BhkEntity>)
        ))
        .goes_by_address(&[0x00c9_46e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(WORLD_UPDATE_ENTITY_FILTER, |_, _| Ret::default());
            let this = object_with_worlds(e, 0, 0x8888);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn deactivate_helper_needs_the_object_and_its_entity() {
        Diff::new(entry!(
            0x00c9_d600,
            group_ops::bhkentity::deactivate_helper_needs_the_object_and_its_entity(Ptr<BhkEntity>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTITY_DEACTIVATE, |_, _| Ret::default());
            let this = e.mem.alloc(0x14);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_destruct() {
        Diff::new(entry!(
            0x00c9_d620,
            group_ops::bhkentity::bhk_entity_destruct(Ptr<BhkEntity>)
        ))
        .goes_by_address(&[0x00c8_76a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            e.register(SERIALIZABLE_KILL, |_, _| Ret::default());
            e.register(WORLD_OBJECT_DESTRUCT, |_, _| Ret::default());
            e.map(ENTITY_COUNT, 4);
            e.mem.set_u32(ENTITY_COUNT, 5);
            let this = e.mem.alloc(0x14);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(this + 8, entity);
            e.mem.set_u32(entity + 0x210, 0x6000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_entity_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_d6b0,
            group_ops::bhkentity::bhk_entity_get_viewer_strings(Ptr<BhkEntity>, u32)
        ))
        .goes_by_address(&[0x00c9_bff0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            viewer_doubles(e);
            e.register(WORLD_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| Ret {
                eax: 0x8000 + a[1],
                ..Ret::default()
            });
            e.register(ENTITY_IS_ACTIVE, |e, a| {
                e.mem.set_u8(a[1], 2);
                Ret::default()
            });
            e.register(FORMAT_TEXT, |e, a| {
                e.mem.set_cstr(a[0], b"0xFEEDBEEF");
                Ret::default()
            });
            e.register(NI_GET_VIEWER_STRING_TEXT, |e, a| Ret {
                eax: a[1] + e.mem.u8(a[1]) as u32,
                ..Ret::default()
            });
            e.map(ENTITY_RTTI, 4);
            e.mem.set_u32(ENTITY_RTTI, 0x300);
            let this = e.mem.alloc(0x14);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(this + 8, entity);
            e.mem.set_u8(entity + 0xe8, 5);
            e.mem.set_u32(entity + 0xcc, 0xfeed_beef);
            let strings = strings_header(e, 1, 4, 2);
            let tls = e.tls();
            e.mem.set_u32(tls + SCOPE_WORD, 7);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::BhkNiTriStripsShape;
    use engine_typed::havok::{group_ops, HAVOK};
    const CINFO_FLOAT: u32 = 0x010c_72c0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LOGGER: u32 = 0x0126_8360;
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
    fn bhk_ni_tri_strips_shape_load_c_info() {
        Diff::new(entry!(
            0x00ca_6780,
            group_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_load_c_info(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (version, native, _size, _swapped) = [
                (3, 0u8, 0x30u32, false),
                (4, 1, 0x40, false),
                (4, 0, 0x40, true),
                (7, 0, 0x40, true),
            ][0];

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

            let cinfo = e.mem.alloc(0x40);
            let offset = [0x20, 0x24, 0x28, 0x2c][0];
            e.mem.set_u32(cinfo + offset, 0x1122_3344);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            e.register(0x7000_00a8, |_, _| ret(0x40));
            e.register(0x7000_0008, |_, _| ret(0x2c));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa8, 0x7000_00a8)]);
            let (stream, _io) = stream_fixture(e, version, 0x7000_0008, 0);
            e.mem.set_u8(stream + 0x1e5, native);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkMapBase;
    use engine_typed::havok::{group_ops, HAVOK};
    const ALLOC: u32 = 0x0900_6001;
    const ALLOCATOR_VTABLE: u32 = 0x0128_5000;
    const FREE: u32 = 0x0900_6002;
    fn map(e: &mut Engine, slots: u32) -> (Ptr<HkMapBase>, u32) {
        let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
        let storage = e.mem.alloc(slots * 8);
        let answer = e.call(0x00cb_1830, &args![map, storage, slots * 8]).u32();
        assert_eq!(answer, map.addr());
        (map, storage)
    }
    fn hash(key_low: u32) -> u32 {
        (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
    }
    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
    fn insert(e: &mut Engine, map: Ptr<HkMapBase>, allocator: Ptr, key: u32, value: u32) {
        e.call(0x00cb_1870, &args![map, allocator, key, value]);
    }
    fn map64(e: &mut Engine, allocator: Ptr) -> Ptr<HkMapBase> {
        let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
        let storage = e.mem.alloc(8 * 16);
        e.call(0x00cb_1b80, &args![map, storage, 8 * 16u32]);
        for (key, value) in [((1u32, 2u32), (3u32, 4u32)), ((5, 6), (7, 8))] {
            e.call(
                0x00cb_1bc0,
                &args![map, allocator, key.0, key.1, value.0, value.1],
            );
        }
        map
    }
    #[test]
    fn hk_map_base_u32_get_mem_size() {
        Diff::new(entry!(
            0x00cb_17e0,
            group_ops::hkmap::hk_map_base_u32_get_mem_size(Ptr<HkMapBase>) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let (map, _) = map(e, 16);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn size_helpers() {
        Diff::new(entry!(0x00cb_17f0, group_ops::hkmap::size_helpers(i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
                e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                let allocator = e.mem.alloc(8);
                e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

                let (map, _) = map(e, 16);
                assert_eq!(e.call(0x00cb_17e0, &args![map]).u32(), 128);
                args![16u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_map_base_u32_construct() {
        Diff::new(entry!(
            0x00cb_1830,
            group_ops::hkmap::hk_map_base_u32_construct(Ptr<HkMapBase>, u32, u32) -> Ptr<HkMapBase>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let map = Ptr::<HkMapBase>::new(e.mem.alloc(0xc));
            let storage = e.mem.alloc(64);
            e.mem.write(storage, &[0x5a; 64]);
            args![map, storage, 64u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_find_key() {
        Diff::new(entry!(
            0x00cb_18f0,
            group_ops::hkmap::hk_map_base_u32_find_key(Ptr<HkMapBase>, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                insert(e, map, allocator, key, 10 + i as u32);
            }
            let _home = hash(0x100) & 7;
            args![map, 0x101u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_get_with_default() {
        Diff::new(entry!(
            0x00cb_1930,
            group_ops::hkmap::hk_map_base_u32_get_with_default(Ptr<HkMapBase>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                insert(e, map, allocator, key, 10 + i as u32);
            }
            let home = hash(0x100) & 7;
            let found: Vec<u32> = [0x100u32, 0x101, 0x102]
                .iter()
                .map(|key| e.call(0x00cb_18f0, &args![map, *key]).u32())
                .collect();
            assert_eq!(found, vec![home, (home + 1) & 7, (home + 2) & 7]);

            assert_eq!(e.call(0x00cb_18f0, &args![map, 0x103u32]).u32(), 8);

            insert(e, map, allocator, 0x101, 99);
            assert_eq!(e.get(map, HkMapBase::m_numElems) & 0x7fff_ffff, 3);
            args![map, 0x101u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_get() {
        Diff::new(entry!(
            0x00cb_1980,
            group_ops::hkmap::hk_map_base_u32_get(Ptr<HkMapBase>, u32, Ptr) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                insert(e, map, allocator, key, 10 + i as u32);
            }
            let home = hash(0x100) & 7;
            let found: Vec<u32> = [0x100u32, 0x101, 0x102]
                .iter()
                .map(|key| e.call(0x00cb_18f0, &args![map, *key]).u32())
                .collect();
            assert_eq!(found, vec![home, (home + 1) & 7, (home + 2) & 7]);

            assert_eq!(e.call(0x00cb_18f0, &args![map, 0x103u32]).u32(), 8);

            insert(e, map, allocator, 0x101, 99);
            assert_eq!(e.get(map, HkMapBase::m_numElems) & 0x7fff_ffff, 3);
            assert_eq!(e.call(0x00cb_1930, &args![map, 0x101u32, 7u32]).u32(), 99);
            assert_eq!(e.call(0x00cb_1930, &args![map, 0x103u32, 7u32]).u32(), 7);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0xdead);
            args![map, 0x102u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_remove() {
        Diff::new(entry!(
            0x00cb_19b0,
            group_ops::hkmap::hk_map_base_u32_remove(Ptr<HkMapBase>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            let (a, b, c) = (0x100u32, 0x101, 0x102);
            for (i, key) in [a, b, c].into_iter().enumerate() {
                insert(e, map, allocator, key, 1 + i as u32);
            }
            let _home = hash(a) & 7;

            let slot = e.call(0x00cb_18f0, &args![map, b]).u32();
            args![map, slot].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clear_empties_the_slots_and_keeps_the_ownership_flag() {
        Diff::new(entry!(
            0x00cb_1a60,
            group_ops::hkmap::clear_empties_the_slots_and_keeps_the_ownership_flag(Ptr<HkMapBase>)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_clear_and_deallocate() {
        Diff::new(entry!(
            0x00cb_1a90,
            group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(Ptr<HkMapBase>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5);
            args![map, allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u64_get_with_default() {
        Diff::new(entry!(
            0x00cb_1cb0,
            group_ops::hkmap::hk_map_base_u64_get_with_default(
                Ptr<HkMapBase>,
                u32,
                u32,
                u32,
                u32,
            ) -> u64
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let map = map64(e, allocator);
            args![map, 1u32, 2u32, 0xaau32, 0xbbu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_find_or_insert_key() {
        Diff::new(entry!(
            0x00cb_1f40,
            group_ops::hkmap::hk_map_base_u32_find_or_insert_key(
                Ptr<HkMapBase>,
                Ptr,
                u32,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::<()>::new(allocator);
            let (map, _) = map(e, 8);
            args![map, allocator, 0x100u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_by_key_answers_whether_the_key_was_there() {
        Diff::new(entry!(
            0x00cb_1fb0,
            group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(
                Ptr<HkMapBase>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5);
            args![map, 0x101u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u32_reserve() {
        Diff::new(entry!(
            0x00cb_1fe0,
            group_ops::hkmap::hk_map_base_u32_reserve(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let (map, _) = map(e, 8);
            insert(e, map, allocator, 0x100, 5);
            insert(e, map, allocator, 0x110, 6);
            args![map, allocator, 10u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_64_bit_remove_by_key_and_reserve() {
        Diff::new(entry!(
            0x00cb_2000,
            group_ops::hkmap::the_64_bit_remove_by_key_and_reserve(Ptr<HkMapBase>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let map = map64(e, allocator);
            args![map, 1u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_map_base_u64_reserve() {
        Diff::new(entry!(
            0x00cb_2030,
            group_ops::hkmap::hk_map_base_u64_reserve(Ptr<HkMapBase>, Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOC, FREE]);
            e.register(ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);

            let allocator = Ptr::new(allocator);
            let map = map64(e, allocator);
            assert_eq!(e.call(0x00cb_2000, &args![map, 1u32, 3u32]).u32(), 1);
            assert_eq!(e.call(0x00cb_2000, &args![map, 1u32, 2u32]).u32(), 0);
            assert_eq!(e.get(map, HkMapBase::m_numElems) & 0x7fff_ffff, 1);
            let gone = e
                .call(0x00cb_1cb0, &args![map, 1u32, 2u32, 0u32, 0u32])
                .u64();
            assert_eq!(gone, 0);
            args![map, allocator, 10u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkorienthingedbodyaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::BhkOrientHingedBodyAction;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTION_COUNT: u32 = 0x0126_8118;
    const BASE_LOAD_BINARY: u32 = 0x00c8_6790;
    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;
    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const OBJECT_COUNT: u32 = 0x0126_83e8;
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
    const BASE_SAVE_BINARY: u32 = 0x00c8_68b0;
    #[test]
    fn bhk_orient_hinged_body_action_load_binary() {
        Diff::new(entry!(
            0x00cb_8590,
            group_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_load_binary(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false), (2, true)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0102_0300 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = action_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e5, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_orient_hinged_body_action_save_binary() {
        Diff::new(entry!(
            0x00cb_8610,
            group_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_save_binary(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0a0b_0c00 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let during = seen.clone();
            e.register_double(BASE_SAVE_BINARY, move |e, _| {
                *during.borrow_mut() = (0..10).map(|w| e.mem.u32(cinfo + 0x10 + 4 * w)).collect();
                Ret::default()
            });
            let this = action_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e4, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmousespringaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLECTOR_CONSTANT: u32 = 0x0104_da48;
    const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;
    const DAMPING_DEFAULT: u32 = 0x0101_6248;
    const ELASTICITY_DEFAULT: u32 = 0x0101_7870;
    const LIMIT_DEFAULT: u32 = 0x0101_ffc0;
    const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const UNARY_ACTION_ENTITY_REMOVED: u32 = 0x00d2_b1f0;

    const ARRAY_ALLOC: u32 = 0x0900_0033;
    const ARRAY_FREE: u32 = 0x0900_0034;
    const BLOCK_ALLOC: u32 = 0x0900_0031;
    const BLOCK_FREE: u32 = 0x0900_0032;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    const STRING_ASSIGN: u32 = 0x00cb_0c10;
    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;
    fn set_words(e: &mut Engine, address: u32, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * index as u32, *word);
        }
    }
    fn word_array(e: &mut Engine, values: &[u32]) -> u32 {
        let array = e.mem.alloc(8);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        set_words(e, data, values);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, values.len() as u32);
        array
    }

    const UNARY_ACTION_DESTRUCT: u32 = 0x00d2_b2b0;
    const BOUNDING_VOLUME_CONSTRUCT: u32 = 0x00d0_1a60;
    const SPRING_SET_MOUSE_POSITION: u32 = 0x00cb_b150;
    #[test]
    fn hkp_mouse_spring_action_set_max_relative_force() {
        Diff::new(entry!(
            0x00cb_b1b0,
            group_ops::hkpmousespringaction::hkp_mouse_spring_action_set_max_relative_force(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let action = e.mem.alloc(0x60);
            args![action, 12.5f32.to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mouse_spring_action_entity_removed_callback() {
        Diff::new(entry!(
            0x00cb_b1c0,
            group_ops::hkpmousespringaction::hkp_mouse_spring_action_entity_removed_callback(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d2_b1f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(DAMPING_DEFAULT, 0.5f32);
            e.set_global(ELASTICITY_DEFAULT, 0.3f32);
            e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
            e.set_global(LIMIT_DEFAULT, 0.95f32);
            e.set_global(COLLECTOR_CONSTANT, 3.5f32);
            e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BLOCK_ALLOC, move |e, a| {
                sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_ALLOC, move |e, a| {
                let requested = e.mem.u32(a[1]);
                sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

                e.mem.set_u32(a[1], requested + 6);
                Ret {
                    eax: e.mem.alloc(requested + 8),
                    ..Ret::default()
                }
            });
            for address in [BLOCK_FREE, ARRAY_FREE] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a[1..].to_vec()));
                    Ret::default()
                });
            }

            log_callees(e, &log, &[UNARY_ACTION_ENTITY_REMOVED]);
            let action = e.mem.alloc(0x60);
            e.mem.set_u32(action + 0x18, 0x1234);
            args![action, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mouse_spring_action_hkp_mouse_spring_action() {
        Diff::new(entry!(0x00cb_b4e0, group_ops::hkpmousespringaction::hkp_mouse_spring_action_hkp_mouse_spring_action(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(DAMPING_DEFAULT, 0.5f32);
        e.set_global(ELASTICITY_DEFAULT, 0.3f32);
        e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
        e.set_global(LIMIT_DEFAULT, 0.95f32);
        e.set_global(COLLECTOR_CONSTANT, 3.5f32);
        e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BLOCK_ALLOC, move |e, a| {
            sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_ALLOC, move |e, a| {
            let requested = e.mem.u32(a[1]);
            sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

            e.mem.set_u32(a[1], requested + 6);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        for address in [BLOCK_FREE, ARRAY_FREE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        log_callees(e, &log, &[UNARY_ACTION_CONSTRUCT, STRING_ASSIGN]);
        let action = e.mem.alloc(0x60);
        for offset in (0..0x60).step_by(4) {
            e.mem.set_u32(action + offset, 0xdead_beef);
        }
args![action, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mouse_spring_action_clone() {
        Diff::new(entry!(0x00cb_b790, group_ops::hkpmousespringaction::hkp_mouse_spring_action_clone(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00cb_b4e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(DAMPING_DEFAULT, 0.5f32);
        e.set_global(ELASTICITY_DEFAULT, 0.3f32);
        e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
        e.set_global(LIMIT_DEFAULT, 0.95f32);
        e.set_global(COLLECTOR_CONSTANT, 3.5f32);
        e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BLOCK_ALLOC, move |e, a| {
            sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_ALLOC, move |e, a| {
            let requested = e.mem.u32(a[1]);
            sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

            e.mem.set_u32(a[1], requested + 6);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        for address in [BLOCK_FREE, ARRAY_FREE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        log_callees(e, &log, &[UNARY_ACTION_CONSTRUCT, STRING_ASSIGN]);
        let action = e.mem.alloc(0x60);
        set_words(e, action + 0x20, &[1, 2, 3, 4, 5, 6, 7, 8]);
        e.mem.set_f32(action + 0x40, 0.25);
        e.mem.set_u32(action + 0x44, 0x7f80_0002);
        e.mem.set_f32(action + 0x48, 8.0);
        e.mem.set_f32(action + 0x4c, 9.0);
        e.mem.set_u32(action + 0x10, 0xabcd);
        e.mem.set_u32(action + 0x50, 0x42);
        let data = e.mem.alloc(16);
        set_words(e, data, &[11, 22]);
        e.mem.set_u32(action + 0x54, data);
        e.mem.set_u32(action + 0x58, 2);
        e.mem.set_u32(action + 0x5c, 2);
        let first = word_array(e, &[0x1234]);
        let second = word_array(e, &[]);
        let first_data = e.mem.u32(first);
        e.mem.set_u32(first_data, 0x1234);
args![action, first, second].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mouse_spring_action_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_b8b0, group_ops::hkpmousespringaction::hkp_mouse_spring_action_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00d2_b2b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(DAMPING_DEFAULT, 0.5f32);
        e.set_global(ELASTICITY_DEFAULT, 0.3f32);
        e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
        e.set_global(LIMIT_DEFAULT, 0.95f32);
        e.set_global(COLLECTOR_CONSTANT, 3.5f32);
        e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BLOCK_ALLOC, move |e, a| {
            sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_ALLOC, move |e, a| {
            let requested = e.mem.u32(a[1]);
            sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

            e.mem.set_u32(a[1], requested + 6);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        for address in [BLOCK_FREE, ARRAY_FREE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        log_callees(e, &log, &[UNARY_ACTION_DESTRUCT]);
        let action = e.mem.alloc(0x60);
        e.mem.set_u16(action + 4, 0x60);
        e.mem.set_u32(action + 0x54, 0x7000);
        e.mem.set_u32(action + 0x58, 5);
        e.mem.set_u32(action + 0x5c, 0x4000_0006);
args![action, 1u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_collidable_hkp_collidable() {
        Diff::new(entry!(0x00cd_2d80, group_ops::hkpmousespringaction::hkp_collidable_hkp_collidable(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00d0_1a60]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(DAMPING_DEFAULT, 0.5f32);
        e.set_global(ELASTICITY_DEFAULT, 0.3f32);
        e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
        e.set_global(LIMIT_DEFAULT, 0.95f32);
        e.set_global(COLLECTOR_CONSTANT, 3.5f32);
        e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(BLOCK_ALLOC, move |e, a| {
            sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_ALLOC, move |e, a| {
            let requested = e.mem.u32(a[1]);
            sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

            e.mem.set_u32(a[1], requested + 6);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        for address in [BLOCK_FREE, ARRAY_FREE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let sink = Rc::clone(&log);
        e.register_double(BOUNDING_VOLUME_CONSTRUCT, move |e, a| {

            sink.borrow_mut().push((
                BOUNDING_VOLUME_CONSTRUCT,
                vec![a[0], u32::from(e.mem.u8(a[0] - 0x20 + 0x19))],
            ));
            Ret::default()
        });
        let collidable = e.mem.alloc(0x60);
        for offset in (0..0x60).step_by(4) {
            e.mem.set_u32(collidable + offset, 0xdead_beef);
        }
args![collidable, 0x11u32, 0x22u32, 0x1234_5601u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mouse_spring_action_set_mouse_position() {
        Diff::new(entry!(
            0x00d6_6bf0,
            group_ops::hkpmousespringaction::hkp_mouse_spring_action_set_mouse_position(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(DAMPING_DEFAULT, 0.5f32);
            e.set_global(ELASTICITY_DEFAULT, 0.3f32);
            e.set_global(MAX_FORCE_DEFAULT, 250.0f32);
            e.set_global(LIMIT_DEFAULT, 0.95f32);
            e.set_global(COLLECTOR_CONSTANT, 3.5f32);
            e.set_global(COLLIDABLE_CONSTANT, -1.0f32);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, BLOCK_ALLOC);
            e.mem.set_u32(vtable + 8, BLOCK_FREE);
            e.mem.set_u32(vtable + 0xc, ARRAY_ALLOC);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BLOCK_ALLOC, move |e, a| {
                sink.borrow_mut().push((BLOCK_ALLOC, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(ARRAY_ALLOC, move |e, a| {
                let requested = e.mem.u32(a[1]);
                sink.borrow_mut().push((ARRAY_ALLOC, vec![requested]));

                e.mem.set_u32(a[1], requested + 6);
                Ret {
                    eax: e.mem.alloc(requested + 8),
                    ..Ret::default()
                }
            });
            for address in [BLOCK_FREE, ARRAY_FREE] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a[1..].to_vec()));
                    Ret::default()
                });
            }

            log_callees(e, &log, &[SPRING_SET_MOUSE_POSITION]);
            let viewer = e.mem.alloc(0x40);
            args![viewer, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbasesystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MONITOR_STREAM_INIT: u32 = 0x00cb_0db0;
    const REPLACE_INSTANCE: u32 = 0x00c8_5730;
    fn double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
    const API_TLS_GET_VALUE: u32 = 0x00fd_f044;
    const GET_INSTANCE_PTR: u32 = 0x00c8_5760;
    const MONITOR_STREAM_QUIT: u32 = 0x00cb_0df0;
    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const SINGLETON_LIST: u32 = 0x0126_8790;
    fn install_grow(e: &mut Engine, log: &Log, buffer: u32, capacity: u32) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let array = a[1];
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            for word in 0..size {
                let value = e.mem.u32(old + word * 4);
                e.mem.set_u32(buffer + word * 4, value);
            }
            e.mem.set_u32(array, buffer);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    fn install_router(e: &mut Engine, log: &Log, blocks: Vec<u32>) -> (u32, u32, u32) {
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, HEAP_ALLOCATE);
        e.mem.set_u32(heap_vtable + 0x10, HEAP_FREE);
        let small_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(small_vtable + 4, SMALL_ALLOCATE);
        e.mem.set_u32(small_vtable + 0x10, SMALL_FREE);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, heap_vtable);
        let small = e.mem.alloc(8);
        e.mem.set_u32(small, small_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, heap);
        e.mem.set_u32(router + 0x10, small);
        double(e, log, MEMORY_ROUTER, router);
        double(e, log, HEAP_FREE, 0);
        double(e, log, SMALL_FREE, 0);
        let next = Cell::new(0usize);
        let allocate_log = Rc::clone(log);
        e.register_double(SMALL_ALLOCATE, move |_, a| {
            allocate_log.borrow_mut().push((SMALL_ALLOCATE, a.to_vec()));
            let block = blocks[next.get()];
            next.set(next.get() + 1);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (router, heap, small)
    }
    fn link(e: &mut Engine, nodes: &[u32]) {
        e.mem
            .set_u32(SINGLETON_LIST, nodes.first().copied().unwrap_or(0));
        for pair in nodes.windows(2) {
            e.mem.set_u32(pair[0] + 8, pair[1]);
        }
    }
    fn node(e: &mut Engine, creator: u32, slot: u32) -> u32 {
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node + 4, creator);
        e.mem.set_u32(node + 0xc, slot);
        node
    }
    const HEAP_ALLOCATE: u32 = 0x0900_0104;
    const HEAP_FREE: u32 = 0x0900_0110;
    const SMALL_ALLOCATE: u32 = 0x0900_0204;
    const SMALL_FREE: u32 = 0x0900_0210;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OBJECT_01268360: u32 = 0x0126_8360;
    const OBJECT_01268364: u32 = 0x0126_8364;
    const OBJECT_CONSTRUCT: u32 = 0x00d2_b640;
    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
    const STARTUP_OBJECT: u32 = 0x0126_8410;
    const LIST_DIRECTORY_POINTER: u32 = 0x011b_3dbc;
    const VCALL_THIS: u32 = 0x7777_0000;
    const BUFFERED_READER_CONSTRUCT: u32 = 0x00d2_bc30;
    const OPEN_FILE_POINTER: u32 = 0x011b_3dc0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STDIO_READER_CONSTRUCT: u32 = 0x00d2_bd60;
    fn install_stream(e: &mut Engine, log: &Log, construct: u32, answer: u8) -> u32 {
        e.mem.set_u32(OPEN_FILE_POINTER, 0x0900_0c01);
        double(e, log, 0x0900_0c01, 0x7777);
        let flag = e.mem.alloc(4);
        e.mem.set_u8(flag, answer);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x18, 0x0900_0c18);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        double(e, log, construct, stream);
        double(e, log, 0x0900_0c18, flag);
        double(e, log, REMOVE_REFERENCE, 0);
        stream
    }
    const BUFFERED_WRITER_CONSTRUCT: u32 = 0x00d2_7460;
    const STDIO_WRITER_CONSTRUCT: u32 = 0x00d2_bf70;
    #[test]
    fn hk_base_system_init_thread() {
        Diff::new(
            entry!(0x00cb_b930, group_ops::hkbasesystem::hk_base_system_init_thread(u32) -> u32),
        )
        .goes_by_address(&[0x00c8_5730, 0x00cb_0db0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            double(e, &log, REPLACE_INSTANCE, 7);
            double(e, &log, MONITOR_STREAM_INIT, 7);
            args![0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn processors() {
        Diff::new(entry!(
            0x00cb_b960,
            group_ops::hkbasesystem::processors(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count: u32 = 2;
            e.map(0x0100_0000, 0x0030_0000);

            e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
                e.mem.set_u32(a[0] + 0x14, count);
                Ret::default()
            });
            let result = e.mem.alloc(4);
            args![result].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_base_system_quit_thread() {
        Diff::new(
            entry!(0x00cb_b990, group_ops::hkbasesystem::hk_base_system_quit_thread() -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            e.mem.set_u32(MONITOR_TLS_INDEX, 3);
            double(e, &log, API_TLS_GET_VALUE, 0);
            double(e, &log, GET_INSTANCE_PTR, 0);
            double(e, &log, MONITOR_STREAM_QUIT, 0);
            double(e, &log, REPLACE_INSTANCE, 0);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end() {
        Diff::new(entry!(0x00cb_b9f0, group_ops::hkbasesystem::creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end())).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_router, _heap, _small) = install_router(e, &log, vec![]);
        let slots = e.mem.alloc(0x10);
        let (slot_a, slot_b, slot_c) = (slots, slots + 4, slots + 8);
        e.mem.set_u32(slot_c, 0x333);
        let a = node(e, 0x0900_0a01, slot_a);
        let b = node(e, 0x0900_0b01, slot_b);
        let c = node(e, 0x0900_0c01, slot_c);

        let d = node(e, 0, slots + 12);
        link(e, &[a, b, c, d]);
        double(e, &log, 0x0900_0a01, 0x111);
        let tries = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&tries);
        e.register_double(0x0900_0b01, move |_, _| {
            counted.set(counted.get() + 1);
            Ret {
                eax: if counted.get() == 1 { 0 } else { 0x222 },
                ..Ret::default()
            }
        });
        let buffer = e.mem.alloc(16);
        install_grow(e, &log, buffer, 4);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn start_up_makes_the_objects_and_runs_once() {
        Diff::new(entry!(0x00cb_bb10, group_ops::hkbasesystem::start_up_makes_the_objects_and_runs_once(u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_b930,0x00c8_5750,0x00d2_b640,0x00cb_b9f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let small_block = e.mem.alloc(8);
        let big_block = e.mem.alloc(0x28);
        let (_router, _heap, _small) = install_router(e, &log, vec![small_block, big_block]);
        e.mem.set_u32(SINGLETON_LIST, 0);
        double(e, &log, REPLACE_INSTANCE, 0);
        double(e, &log, MONITOR_STREAM_INIT, 0);
        let made = e.mem.alloc(0x28);
        double(e, &log, OBJECT_CONSTRUCT, made);
        double(e, &log, REMOVE_REFERENCE_UNCHECKED, 0);
        let startup_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(startup_vtable + 0xc, 0x0900_0f0c);
        let startup = e.mem.alloc(8);
        e.mem.set_u32(startup, startup_vtable);
        e.mem.set_u32(STARTUP_OBJECT, startup);
        double(e, &log, 0x0900_0f0c, 0);
        e.mem.set_u32(OBJECT_01268364, 0x7001);
        e.mem.set_u32(OBJECT_01268360, 0x7002);
args![0x55u32, 0x66u32, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots() {
        Diff::new(entry!(0x00cb_bbd0, group_ops::hkbasesystem::releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots())).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &log, vec![]);
        double(e, &log, REMOVE_REFERENCE_UNCHECKED, 0);
        let slots = e.mem.alloc(0x10);
        e.mem.set_u32(slots, 0x1001);
        e.mem.set_u32(slots + 8, 0x1003);
        let a = node(e, 0, slots);
        let b = node(e, 0, slots + 4);
        let c = node(e, 0, slots + 8);
        link(e, &[a, b, c]);


        let _frame = e.next_stack_local(0x210);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shutdown_does_nothing_unless_started() {
        Diff::new(entry!(0x00cb_bcb0, group_ops::hkbasesystem::shutdown_does_nothing_unless_started() -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &log, vec![]);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_native_file_system_list_directory() {
        Diff::new(entry!(0x00cb_bd20, group_ops::hkbasesystem::hk_native_file_system_list_directory(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        e.mem.set_u32(LIST_DIRECTORY_POINTER, 0x0900_0d01);
        double(e, &log, 0x0900_0d01, 0x55);
args![VCALL_THIS, 0x10u32, 0x20u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clearing_a_char_array_frees_only_a_buffer_it_owns() {
        Diff::new(entry!(
            0x00cb_bd40,
            group_ops::hkbasesystem::clearing_a_char_array_frees_only_a_buffer_it_owns(u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let (_router, _heap, _small) = install_router(e, &log, vec![]);
            let array = e.mem.alloc(12);
            e.mem.set_u32(array, 0x5000);
            e.mem.set_u32(array + 4, 3);
            e.mem.set_u32(array + 8, 0x4000_0005);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte() {
        Diff::new(entry!(0x00cb_bd80, group_ops::hkbasesystem::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &log, vec![]);
        let buffer = e.mem.alloc(0x8c);
        e.mem.set_u8(buffer + 0xc, 0x41);
args![buffer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_native_file_system_open_reader() {
        Diff::new(entry!(0x00cb_bde0, group_ops::hkbasesystem::hk_native_file_system_open_reader(u32, u32) -> u32)).goes_by_address(&[0x00cb_bd80,0x00c8_5750,0x00d2_bd60,0x00d2_bc30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let small_block = e.mem.alloc(0x20);
        let wrapper_block = e.mem.alloc(0x30);
        let (_router, _heap, _small) =
            install_router(e, &log, vec![small_block, wrapper_block]);
        let _reader = install_stream(e, &log, STDIO_READER_CONSTRUCT, 0);
        double(e, &log, BUFFERED_READER_CONSTRUCT, 0x9999);

        let _frame = e.next_stack_local(0x94);
args![VCALL_THIS, 0xabcdu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_native_file_system_open_writer() {
        Diff::new(entry!(0x00cb_bee0, group_ops::hkbasesystem::hk_native_file_system_open_writer(u32, u32) -> u32)).goes_by_address(&[0x00cb_bd80,0x00c8_5750,0x00d2_bf70,0x00d2_7460]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x30);
        let (_router, _heap, _small) = install_router(e, &log, vec![first, second]);
        let _writer = install_stream(e, &log, STDIO_WRITER_CONSTRUCT, 0);
        double(e, &log, BUFFERED_WRITER_CONSTRUCT, 0x8888);

        let _frame = e.next_stack_local(0x94);
args![VCALL_THIS, 0xabcdu32].to_vec()
}).run().assert_same();
    }
}

mod bhkragdolllimitsconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    const CONSTRAINT_CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const SWAP_BLOCK: u32 = 0x00c8_cdb0;
    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn stream_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
        let (this, data) = wrapper_with_data(e);
        let file = object(e, &[]);
        e.mem.set_u32(file + 8, 0x0900_0040);
        e.mem.set_u32(file + 0xc, 0x0900_0044);
        e.mem.set_u32(file + 4, 100);
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        (this, data, stream, file)
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn wrapper_with_data(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 4, data);
        for word in 0..24u32 {
            e.mem.set_u32(data + 0x20 + 4 * word, 0x100 + word);
        }
        for (offset, value) in [
            (0xa0u32, 1.0f32),
            (0xb0, 2.0),
            (0xb4, 3.0),
            (0x88, 4.0),
            (0x8c, 5.0),
        ] {
            e.mem.set_f32(data + offset, value);
        }
        (this, data)
    }
    const CONSTRAINT_CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00cc_61f0,
            group_ops::bhkragdolllimitsconstraint::hk_ragdoll_limits_constraint_cinfo_load_binary(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_cdb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag = [0u8, 1][0];

            let (this, _data, stream, _file) = stream_setup(e);
            e.mem.set_u8(stream + 0x1e5, flag);
            e.register(CONSTRAINT_CINFO_LOAD_BINARY, nothing);
            e.register(SWAP_BLOCK, nothing);
            e.register(0x0900_0040, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00cc_63e0,
            group_ops::bhkragdolllimitsconstraint::hk_ragdoll_limits_constraint_cinfo_save_binary(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_cdb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag = [0u8, 1][0];

            let (this, _data, stream, _file) = stream_setup(e);
            e.mem.set_u8(stream + 0x1e4, flag);
            e.register(CONSTRAINT_CINFO_SAVE_BINARY, nothing);
            e.register(SWAP_BLOCK, nothing);
            e.register(0x0900_0044, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkprismaticconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::PrismaticCinfo;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_COUNT: u32 = 0x0126_8188;
    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
    const CINFO_WRITE_MOTOR: u32 = 0x00c8_a4b0;
    const OBJECT_COUNT: u32 = 0x0126_8618;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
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
    fn bhk_prismatic_constraint_save_binary() {
        Diff::new(entry!(
            0x00cc_7bc0,
            group_ops::bhkprismaticconstraint::bhk_prismatic_constraint_save_binary(
                Ptr<PrismaticCinfo>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let motor = [0u32, 0x9999][0];

            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CINFO_SAVE_BINARY, |_, _| Ret::default());
            e.register(CINFO_WRITE_MOTOR, |_, _| Ret::default());
            let data = e.mem.alloc(0xd0);
            e.mem.set_u32(data + 0xac, motor);
            let this = e.new_object::<PrismaticCinfo>();
            e.set(this, PrismaticCinfo::data, Ptr::new(data));
            let sizes = Rc::new(RefCell::new(Vec::new()));
            let seen = sizes.clone();
            e.register_double(0x7000_000c, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[3]));
                ret(a[2])
            });
            let (stream, _io) = stream_fixture(e, 0x20, 0x7000_0008, 0x7000_000c);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkplaneshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::BhkPlaneShape;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_DESTRUCTOR_BODY: u32 = 0x00d5_4e60;
    const CLASS_RTTI: u32 = 0x0126_8670;
    const OBJECT_COUNT: u32 = 0x0126_866c;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COUNT: u32 = 0x0126_8f8c;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const VECTOR_ASSIGN: u32 = 0x004b_4db0;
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
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const REF_OBJECT_CONSTRUCTOR: u32 = 0x00c8_7c30;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const HAVOK_PLANE_CONSTRUCT: u32 = 0x00d5_5240;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    const ALLOCATOR_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00d5_4ed0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const SCALE_VECTOR: u32 = 0x0045_8620;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }
    fn install_viewer_doubles(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
        e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
        e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
        e.register(NI_POINT3_GET_VIEWER_STRING, |_, _| ret(0xb000));
        e.register(NI_GET_VIEWER_STRING_FLOAT, |_, _| ret(0xc000));
        e.register(STRINGS_GROW, |_, _| Ret::default());
        let stored = Rc::new(RefCell::new(Vec::new()));
        let sink = stored.clone();
        e.register_double(STRINGS_SET_AT, move |e, a| {
            sink.borrow_mut().push(e.mem.u32(a[2]));
            Ret::default()
        });
        stored
    }
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_plane_shape_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cc_b180,
            group_ops::bhkplaneshape::bhk_plane_shape_scalar_deleting_destructor(
                Ptr<BhkPlaneShape>,
                u32,
            )
                -> Ptr<
                BhkPlaneShape,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(BASE_DESTRUCTOR_BODY, |_, _| Ret::default());
            e.register(SIZED_DELETE, |_, _| Ret::default());
            e.mem.set_u32(OBJECT_COUNT, 5);
            let this = e.new_object::<BhkPlaneShape>();
            args![this, 0xfffe_u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_b1b0,
            group_ops::bhkplaneshape::bhk_plane_shape_copy_cinfo(Ptr<BhkPlaneShape>, Ptr)
        ))
        .goes_by_address(&[0x00c8_4e20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(SHAPE_COPY_CINFO, |_, _| Ret::default());
            e.register(VECTOR_ASSIGN, |_, _| Ret::default());
            let this = shape_with_slots(e, &[]);
            let cinfo = 0x6000u32;
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_the_object_or_answers_null() {
        Diff::new(entry!(0x00cc_b200, group_ops::bhkplaneshape::constructs_the_object_or_answers_null() -> Ptr<BhkPlaneShape>)).goes_by_address(&[0x00c8_7c30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(SERIALIZABLE_COUNT, 4);
        e.map(SHAPE_COUNT, 4);
        e.map(OBJECT_COUNT, 0x10);
        e.map(CLASS_RTTI, 4);


        e.register(REF_OBJECT_CONSTRUCTOR, |_, _| Ret::default());
        let block = e.mem.alloc(0x14);
        e.mem.set_u32(block + 0xc, 0x99);
        e.mem.set_u32(block + 0x10, 0x77);
        e.mem.set_u32(SERIALIZABLE_COUNT, 1);
        e.mem.set_u32(SHAPE_COUNT, 2);
        e.mem.set_u32(OBJECT_COUNT, 3);
        e.register_double(OPERATOR_NEW, move |_, _| ret(block));
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_plane_shape_load_binary() {
        Diff::new(entry!(
            0x00cc_b350,
            group_ops::bhkplaneshape::bhk_plane_shape_load_binary(Ptr<BhkPlaneShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false), (2, true)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(SHAPE_LOAD_BINARY, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0102_0300 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e5, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_save_binary() {
        Diff::new(entry!(
            0x00cc_b3e0,
            group_ops::bhkplaneshape::bhk_plane_shape_save_binary(Ptr<BhkPlaneShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (flag, _swapped) = [(0u8, true), (1, false)][0];
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let cinfo = e.mem.alloc(0x50);
            let word = 0u32;
            e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x0a0b_0c00 + word);

            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let during = seen.clone();
            e.register_double(SHAPE_SAVE_BINARY, move |e, _| {
                *during.borrow_mut() = (0..12)
                    .map(|word| e.mem.u32(cinfo + 0x10 + 4 * word))
                    .collect();
                Ret::default()
            });
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u8(stream + 0x1e4, flag);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_create_clone() {
        Diff::new(entry!(
            0x00cc_b4e0,
            group_ops::bhkplaneshape::bhk_plane_shape_create_clone(
                Ptr<BhkPlaneShape>,
                Ptr,
            )
                -> Ptr<BhkPlaneShape>
        ))
        .goes_by_address(&[0x00c8_76f0, 0x00c8_7700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(CLONE_LOCK, |_, _| Ret::default());
            e.register(CLONE_UNLOCK, |_, _| Ret::default());
            e.register(REF_OBJECT_CONSTRUCTOR, |_, _| Ret::default());
            e.register(0x7000_00c4, |_, _| Ret::default());
            let block = e.mem.alloc(0x14);
            e.register_double(OPERATOR_NEW, move |_, _| ret(block));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let this = shape_with_slots(e, &[(0xc4, 0x7000_00c4)]);
            args![this, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_init() {
        Diff::new(entry!(
            0x00cc_b5d0,
            group_ops::bhkplaneshape::bhk_plane_shape_init(Ptr<BhkPlaneShape>, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d5_5240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let allocator = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(ALLOCATOR_ROUTER, move |_, _| ret(router));
            let block = e.mem.alloc(0x40);
            e.register_double(0x7000_0004, move |_, _| ret(block));
            let made = e.mem.alloc(0x10);
            let vectors = Rc::new(RefCell::new(Vec::new()));
            let seen = vectors.clone();
            e.register_double(HAVOK_PLANE_CONSTRUCT, move |e, a| {
                assert_eq!(a[1] & 0xf, 0);
                *seen.borrow_mut() = [a[1], a[2], a[3]]
                    .iter()
                    .map(|vector| (0..4).map(|lane| e.mem.u32(vector + 4 * lane)).collect())
                    .collect::<Vec<Vec<u32>>>();
                ret(made)
            });
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            e.register(0x7000_008c, |_, _| Ret::default());
            e.register(0x7000_00bc, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            for word in 0..12 {
                e.mem.set_u32(cinfo + 0x10 + 4 * word, 0x100 + word);
            }
            let this = shape_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_create_cinfo() {
        Diff::new(entry!(
            0x00cc_b730,
            group_ops::bhkplaneshape::bhk_plane_shape_create_cinfo(Ptr<BhkPlaneShape>, Ptr) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            e.register(SHAPE_COPY_CINFO, |_, _| Ret::default());
            e.register(VECTOR_ASSIGN, |_, _| Ret::default());

            let raw = e.mem.alloc(0x80) + 0x9;
            let raw = raw - (raw & 0xf) + 9;
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, _| {
                for offset in 0..0x50 {
                    e.mem.set_u8(raw + 7 + offset, 0xaa);
                }
                ret(raw)
            });
            let this = shape_with_slots(e, &[]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let created = e.mem.alloc(4);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_plane_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_b810,
            group_ops::bhkplaneshape::bhk_plane_shape_get_viewer_strings(Ptr<BhkPlaneShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(CLASS_RTTI, 4);

            let _stored = install_viewer_doubles(e);
            let converted = Rc::new(RefCell::new(Vec::new()));
            let seen = converted.clone();
            e.register_double(SCALE_VECTOR, move |e, a| {
                assert_eq!(a[1] & 0xf, 0);
                *seen.borrow_mut() = (0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)).collect();
                for lane in 0..3 {
                    e.mem.set_f32(a[0] + 4 * lane, 7.0 + lane as f32);
                }
                ret(a[0])
            });
            let havok = aligned_block(e, 0x40);
            for (lane, bits) in [0x1111u32, 0x2222, 0x3333, 0x7f80_0001].iter().enumerate() {
                e.mem.set_u32(havok + 0x10 + 4 * lane as u32, *bits);
            }
            let this = shape_with_slots(e, &[]);
            e.set(this, BhkPlaneShape::phkObject, Ptr::new(havok));
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 20);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaposematchingutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUATERNION_FROM_MATRIX: u32 = 0x00cb_26e0;
    const SCALE_FILL: u32 = 0x0101_2068;
    const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
    const WORST_DISTANCE: u32 = 0x0104_da48;

    const ALLOCATOR: u32 = 0x00a1_10c0;
    const NEG_HALF_LANES: u32 = 0x010c_71e0;
    fn put_points(e: &mut Engine, points: &[Vec4]) -> u32 {
        let base = e.mem.alloc(0x30 * points.len() as u32);
        for (k, point) in points.iter().enumerate() {
            store_vec(e, base + 0x30 * k as u32, *point);
        }
        base
    }
    fn utility(e: &mut Engine, indices: [i16; 3], reference: Vec4) -> u32 {
        let this = e.mem.alloc(0x40);
        for (k, index) in indices.into_iter().enumerate() {
            e.mem.set_i16(this + 0x20 + 2 * k as u32, index);
        }
        store_vec(e, this + 0x10, reference);
        this
    }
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
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    fn twist_doubles(e: &mut Engine) -> Rc<RefCell<Vec<Vec4>>> {
        let rows: Rc<RefCell<Vec<Vec4>>> = Rc::default();
        let r = Rc::clone(&rows);
        e.register_double(QUATERNION_FROM_MATRIX, move |e, a| {
            r.borrow_mut()
                .extend((0..3).map(|k| load_vec(e, a[1] + 0x10 * k)));
            store_vec(e, a[0], [0.1, 0.2, 0.3, 0.9]);
            Ret::default()
        });
        let r = Rc::clone(&rows);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
            r.borrow_mut().push(p);
            store_vec(e, a[0], add4(p, q));
            Ret::default()
        });
        rows
    }
    pub(crate) fn add4(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    const COMPUTE_ORIENTATION: u32 = 0x00ce_0d30;
    const REMOVE_TWIST: u32 = 0x00ce_0ff0;
    fn candidates(e: &mut Engine, log: &Log, vectors: &[Vec4]) -> u32 {
        let this = utility(e, [0, 1, 2], [0.25, 0.5, 0.75, 1.0]);
        let data = e.mem.alloc(0x20 * vectors.len() as u32);
        for (k, v) in vectors.iter().enumerate() {
            store_vec(e, data + 0x20 * k as u32, *v);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, vectors.len() as u32);
        let l = Rc::clone(log);
        e.register_double(COMPUTE_ORIENTATION, move |e, a| {
            l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
            store_vec(e, a[2], [0.5; 4]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(REMOVE_TWIST, move |e, a| {
            l.borrow_mut().push((REMOVE_TWIST, vec![a[0]]));
            let q = load_vec(e, a[1]);
            store_vec(e, a[1], q.map(|lane| -lane));
            Ret::default()
        });
        this
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const DECOMPOSE_REST_AXIS: u32 = 0x00cb_2ca0;
    const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    fn adder(e: &mut Engine, log: &Log) {
        let l = Rc::clone(log);
        e.register_double(COMPUTE_ORIENTATION, move |e, a| {
            l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
            store_vec(e, a[2], [1.0, 2.0, 3.0, 4.0]);
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(REMOVE_TWIST, move |e, a| {
            l.borrow_mut().push((REMOVE_TWIST, vec![a[0]]));
            let q = load_vec(e, a[1]);
            store_vec(e, a[1], q.map(|lane| lane + 10.0));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2;
            let data = e.mem.alloc(capacity * a[2]);
            let old = e.mem.bytes(e.mem.u32(a[1]), e.mem.u32(a[1] + 4) * a[2]);
            e.mem.write(data, &old);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
    }
    #[test]
    fn hka_pose_matching_utility_compute_orientation() {
        Diff::new(entry!(
            0x00ce_0d30,
            group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_orientation(
                Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_26e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = utility(e, [0, 1, 2], [0.0; 4]);
            let base = put_points(e, &[[0.0; 4], [2.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]]);
            let seen: Rc<RefCell<Vec<Vec4>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(QUATERNION_FROM_MATRIX, move |e, a| {
                let rows = (0..3).map(|k| load_vec(e, a[1] + 0x10 * k));
                s.borrow_mut().extend(rows);
                store_vec(e, a[0], [7.0, 8.0, 9.0, 10.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, base, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_remove_twist() {
        Diff::new(entry!(
            0x00ce_0ff0,
            group_ops::hkaposematchingutility::hk_remove_twist(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_26e0, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let _rows = twist_doubles(e);
            let reference = e.mem.alloc(0x10);
            store_vec(e, reference, [0.1, 0.2, 0.9, 0.3]);
            let quaternion = e.mem.alloc(0x10);
            store_vec(e, quaternion, [0.0, 0.0, 0.0, 1.0]);
            args![reference, quaternion].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_find_best_candidate_pose_index() {
        Diff::new(entry!(0x00ce_11f0, group_ops::hkaposematchingutility::hka_pose_matching_utility_find_best_candidate_pose_index(Ptr, Ptr, Ptr) -> i32)).goes_by_address(&[0x00ce_0d30,0x00ce_0ff0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
        store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
        store_bits(
            e,
            SIGN_BITS_XYZ,
            [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
        );
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(SCALE_FILL, 0.5);
        e.mem.set_f32(WORST_DISTANCE, 3.0e38);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::default();
        let this = candidates(
            e,
            &log,
            &[
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 2.0, 0.0, 0.0],
                [-0.5, -0.5, -0.5, -0.5],
            ],
        );
        let best = e.mem.alloc(4);
args![this, 0x4000u32, best].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_compute_reference_frame() {
        Diff::new(entry!(
            0x00ce_12a0,
            group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_reference_frame(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00ce_0d30, 0x00cb_2450])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
            store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
            e.mem.set_f32(SCALE_FILL, 0.5);
            e.mem.set_f32(WORST_DISTANCE, 3.0e38);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let this = utility(e, [1, 0, 0], [0.1, 0.2, 0.3, 0.9]);
            let first = put_points(e, &[[0.0; 4], [1.0, 2.0, 3.0, 4.0]]);
            let second = put_points(e, &[[0.0; 4], [10.0, 20.0, 30.0, 40.0]]);
            let log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(COMPUTE_ORIENTATION, move |e, a| {
                l.borrow_mut().push((COMPUTE_ORIENTATION, vec![a[0], a[1]]));
                let q = if a[1] == first {
                    [1.0, 0.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0, 0.0]
                };
                store_vec(e, a[2], q);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(QUATERNION_PRODUCT, move |e, a| {
                let mut seen = vec![a[0]];
                seen.extend(bits(load_vec(e, a[1])));
                seen.extend(bits(load_vec(e, a[2])));
                l.borrow_mut().push((QUATERNION_PRODUCT, seen));
                store_vec(e, a[0], [0.0, 0.0, 0.0, 1.0]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(DECOMPOSE_REST_AXIS, move |e, a| {
                let mut seen = vec![a[0], a[1]];
                seen.extend(bits(load_vec(e, a[2])));
                seen.extend(bits(load_vec(e, a[0])));
                l.borrow_mut().push((DECOMPOSE_REST_AXIS, seen));
                e.mem.set_f32(a[3], 0.75);
                store_vec(e, a[2], [9.0; 4]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(SET_AXIS_ANGLE, move |_, a| {
                l.borrow_mut().push((SET_AXIS_ANGLE, a.to_vec()));
                Ret::default()
            });
            let out1 = e.mem.alloc(0x30);
            let out2 = e.mem.alloc(0x30);
            args![this, first, second, out1, out2].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_pose_matching_utility_add_candidate_pose() {
        Diff::new(entry!(0x00ce_1420, group_ops::hkaposematchingutility::hka_pose_matching_utility_add_candidate_pose(Ptr, Ptr, u32, f32) -> i32)).goes_by_address(&[0x00ce_0d30,0x00ce_0ff0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(0x0101_1d78, 0.0);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(0x0101_6248, 0.5);
        store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
        store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
        store_bits(
            e,
            SIGN_BITS_XYZ,
            [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
        );
        store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(SCALE_FILL, 0.5);
        e.mem.set_f32(WORST_DISTANCE, 3.0e38);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::default();
        adder(e, &log);
        let list = utility(e, [0, 1, 2], [0.0; 4]);
        let storage = e.mem.alloc(0x80);
        e.mem.set_u32(list, storage);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 4);
args![list, 0x4000u32, 0x1234u32, 0.5f32].to_vec()
}).run().assert_same();
    }
}

mod hkaragdollutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COLLAPSE_TRANSFORMS: u32 = 0x00d7_48d0;
    const HALF_NEGATIVE: u32 = 0x010c_71e0;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const IS_APPROXIMATELY_EQUAL: u32 = 0x00ce_5120;
    const ONE: u32 = 0x0101_2068;
    const ONES: u32 = 0x010c_7170;
    const OPTIONS_INIT_FIRST: u32 = 0x00d7_33e0;
    const OPTIONS_INIT_SECOND: u32 = 0x00d7_3410;
    const PIVOT_THRESHOLD: u32 = 0x0109_59f4;
    const QS_TO_TRANSFORM: u32 = 0x00ce_50b0;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_CENTER_OF_MASS_LOCAL: u32 = 0x00ca_85f0;
    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;
    const SET_TRANSFORM: u32 = 0x00ca_8890;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const SINK: u32 = 0x0126_8360;
    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
    const TEXT_BUILDER_APPEND_STRING_PTR: u32 = 0x00cc_05a0;
    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00cf_5990;
    const XYZ_MASK: u32 = 0x010c_4c10;
    const XYZ_SIGN_MASK: u32 = 0x010c_4c00;
    fn pivot_setup(e: &mut Engine, equal: u8, motion_type: u8) -> Pivot {
        install_vectors(e);
        install_text(e);
        let logs: Log = Rc::new(RefCell::new(Vec::new()));
        let compare = Rc::clone(&logs);
        e.register_double(IS_APPROXIMATELY_EQUAL, move |e, a| {
            e.mem.set_u8(a[1], equal);
            compare.borrow_mut().push(("equal", a.to_vec()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            store_vec(e, a[0], [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, a[0] + 0x20, [2.0, 3.0, 4.0, 0.0]);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            store_vec(e, a[0], [7.0, 8.0, 9.0, 10.0]);
            Ret::default()
        });
        let conversions = Rc::clone(&logs);
        e.register_double(QS_TO_TRANSFORM, move |e, a| {
            let mut seen = words(e, a[0], 12);
            seen.push(a[1]);
            conversions.borrow_mut().push(("to_transform", seen));
            Ret::default()
        });
        install_router(e);
        let shape_block = e.mem.alloc(0x80);
        answer(e, ALLOCATE_SLOT, shape_block);
        let shapes = Rc::clone(&logs);
        e.register_double(TRANSFORM_SHAPE_CONSTRUCT, move |_, a| {
            shapes.borrow_mut().push(("shape", a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        for (name, address) in [
            ("remove", REMOVE_REFERENCE),
            ("first_options", OPTIONS_INIT_FIRST),
            ("second_options", OPTIONS_INIT_SECOND),
            ("collapse", COLLAPSE_TRANSFORMS),
            ("set_transform", SET_TRANSFORM),
            ("inverse_pos", SET_TRANSFORMED_INVERSE_POS),
            ("centre", SET_CENTER_OF_MASS_LOCAL),
            ("set_shape", SET_SHAPE_SLOT),
        ] {
            let log = Rc::clone(&logs);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        let body_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(body_vtable + 0xc, SET_SHAPE_SLOT);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(body, body_vtable);
        e.mem.set_u32(body + 0x10, 0x00ab_cdef);
        e.mem.set_u8(body + 0xe8, motion_type);
        store_vec(e, body + 0x140, [0.5, 1.5, 2.5, 3.5]);
        let transform = e.mem.alloc(0x40);
        store_vec(e, transform, [10.0, 20.0, 30.0, 0.0]);
        store_vec(e, transform + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, transform + 0x20, [5.0, 6.0, 7.0, 1.0]);
        Pivot {
            body,
            transform,
            logs,
        }
    }
    const ALLOCATE_SLOT: u32 = 0x0900_3004;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Pivot {
        body: u32,
        transform: u32,
        logs: Log,
    }
    const SET_SHAPE_SLOT: u32 = 0x0900_4000;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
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
    fn install_vectors(e: &mut Engine) {
        store_vec(e, HALF_NEGATIVE, [-0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                XYZ_SIGN_MASK + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem
                .set_u32(XYZ_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }
        store_vec(e, ONES, [1.0; 4]);
        store_vec(e, IDENTITY_ROTATION, [0.0, 0.0, 0.0, 1.0]);
        e.mem.set_f32(ONE, 1.0);
        e.mem.set_f32(PIVOT_THRESHOLD, 1e-6);
        e.mem.set_f32(TOLERANCE, 0.001);
    }
    fn words(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count)
            .map(|word| e.mem.u32(address + 4 * word))
            .collect()
    }
    const BUFFER_SLOT: u32 = 0x0900_300c;
    const FREE_SLOT: u32 = 0x0900_3010;
    const SINK_IS_ENABLED: u32 = 0x0900_2014;
    const SINK_REPORT: u32 = 0x0900_200c;
    const SINK_SET_ENABLED: u32 = 0x0900_2010;
    fn answer_this(e: &mut Engine, address: u32) {
        e.register_double(address, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn constraint(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT + kind);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(data, vtable);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0xc, data);
        constraint
    }
    fn data_of(e: &Engine, constraint: u32) -> u32 {
        e.mem.u32(constraint + 0xc)
    }
    fn install_types(e: &mut Engine) {
        for kind in 0..=10 {
            answer(e, TYPE_SLOT + kind, kind);
        }
    }
    fn list(e: &mut Engine, items: &[u32]) -> u32 {
        array(e, items, items.len() as u32, 0)
    }
    const TYPE_SLOT: u32 = 0x0900_1000;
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
    const ARRAY_GROW: u32 = 0x00c9_0940;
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
    fn link(e: &mut Engine, first: u32, second: u32) -> u32 {
        let link = e.mem.alloc(0x20);
        e.mem.set_u32(link + 0x14, first);
        e.mem.set_u32(link + 0x18, second);
        link
    }
    const MARK_BONES: u32 = 0x00cd_d410;
    const RAGDOLL_INSTANCE_CONSTRUCT: u32 = 0x00ce_2510;
    type Built = crate::Observations<(u32, Vec<u32>, Vec<u32>, Vec<u32>)>;
    fn contents(e: &Engine, header: u32) -> Vec<u32> {
        words(e, e.mem.u32(header), e.mem.u32(header + 4))
    }
    fn make_pieces(e: &mut Engine) -> Pieces {
        let this = e.mem.alloc(0x40);
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(skeleton + 0x1c, 3);
        e.mem.set_u32(this + 0x2c, skeleton);
        let bodies = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
        let bodies_array = list(e, &bodies);
        let bodies_data = e.mem.u32(bodies_array);
        e.mem.set_u32(this + 8, bodies_data);
        let constraints = [e.mem.alloc(0x10)];
        let constraints_array = list(e, &constraints);
        let constraints_data = e.mem.u32(constraints_array);
        e.mem.set_u32(this + 0x14, constraints_data);
        let indexes = e.mem.alloc(12);
        for (index, value) in [0u32, 1, 0xffff_ffff].into_iter().enumerate() {
            e.mem.set_u32(indexes + 4 * index as u32, value);
        }
        e.mem.set_u32(this + 0x20, indexes);
        Pieces {
            this,
            bodies,
            constraints,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Pieces {
        this: u32,
        bodies: [u32; 2],
        constraints: [u32; 1],
    }
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
    const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn posed_body(
        e: &mut Engine,
        name: Option<&[u8]>,
        translation: [f32; 4],
        rotation: [f32; 4],
        scale: [f32; 4],
    ) -> u32 {
        let body = rigid_body(e, name);
        store_vec(e, body + 0xf0 + 0x10, scale);
        store_vec(e, body + 0xf0 + 0x20, rotation);
        store_vec(e, body + 0xf0 + 0x30, translation);
        body
    }
    fn skeleton_setup(e: &mut Engine) -> (u32, Log, u32) {
        install_vectors(e);
        install_text(e);
        let (_, allocator) = install_router(e);
        let block = e.mem.alloc(0x48);
        answer(e, ALLOCATE_SLOT, block);
        let logs: Log = Rc::new(RefCell::new(Vec::new()));
        e.register_double(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            for lane in 0..4 {
                let translation = e.mem.u32(a[1] + 0x30 + 4 * lane);
                e.mem.set_u32(a[0] + 4 * lane, translation);
                let rotation = e.mem.u32(a[1] + 0x20 + 4 * lane);
                e.mem.set_u32(a[0] + 0x10 + 4 * lane, rotation);
                let scale = e.mem.u32(a[1] + 0x10 + 4 * lane);
                e.mem.set_u32(a[0] + 0x20 + 4 * lane, scale);
            }
            Ret::default()
        });
        let multiplications = Rc::clone(&logs);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let mut seen = a.to_vec();
            seen.extend(words(e, a[1], 4));
            seen.extend(words(e, a[2], 4));
            multiplications.borrow_mut().push(("set_mul", seen));
            store_vec(e, a[0], [1.0, 2.0, 3.0, 4.0]);
            Ret::default()
        });
        for (name, address) in [
            ("construct", STRING_PTR_CONSTRUCT),
            ("destruct", STRING_PTR_DESTRUCT),
            ("assign_text", STRING_PTR_ASSIGN_TEXT),
            ("assign", STRING_PTR_ASSIGN),
        ] {
            let log = Rc::clone(&logs);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        (block, logs, allocator)
    }
    fn rigid_body(e: &mut Engine, name: Option<&[u8]>) -> u32 {
        let body = e.mem.alloc(0x200);
        if let Some(name) = name {
            let at = text(e, name);
            e.mem.set_u32(body + 0x74, at);
        }
        body
    }
    fn text(e: &mut Engine, value: &[u8]) -> u32 {
        let at = e.mem.alloc(value.len() as u32 + 1);
        e.mem.set_cstr(at, value);
        at
    }

    #[test]
    fn an_identity_pivot_leaves_the_body_alone() {
        Diff::new(entry!(0x00ce_9880, group_ops::hkaragdollutils::an_identity_pivot_leaves_the_body_alone(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let pivot = pivot_setup(e, 1, 0);
args![pivot.transform, pivot.body].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted() {
        Diff::new(entry!(0x00ce_9db0, group_ops::hkaragdollutils::pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted(Ptr) -> u32)).translation_calls_plainly(&[0x00ce_9ba0, 0x00ce_9c40]).goes_by_address(&[0x00ce_9880]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_types(e);
        install_text(e);
        install_vectors(e);
        e.register_double(IS_APPROXIMATELY_EQUAL, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let unsupported = constraint(e, 3);
        let small = constraint(e, 0);
        let big = constraint(e, 0);
        let body = e.mem.alloc(0x200);
        for c in [unsupported, small, big] {
            e.mem.set_u32(c + 0x14, body);
        }
        {
            let at = data_of(e, small) + 0x20;
            store_vec(e, at, [0.0, 0.0, 0.0005, 0.0]);
        }
        {
            let at = data_of(e, big) + 0x20;
            store_vec(e, at, [1.0, 2.0, 3.0, 0.0]);
        }
        let constraints = list(e, &[unsupported, small, big]);
args![constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_reorder_for_ragdoll() {
        Diff::new(entry!(0x00ce_a030, group_ops::hkaragdollutils::hka_ragdoll_utils_reorder_for_ragdoll(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        install_text(e);
        let (router, _) = install_arrays(e);
        let _before = e.mem.u32(router);
        let (b0, b1, b2) = (0x1000, 0x2000, 0x3000);

        let ca = link(e, b1, b0);
        let cb = link(e, b2, b1);
        let bodies = array(e, &[b2, b0, b1], 4, 4);
        let constraints = array(e, &[ca, cb], 4, 4);
args![bodies, constraints].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_marked_groups_of_bones_each_make_an_instance() {
        Diff::new(entry!(
            0x00ce_af60,
            group_ops::hkaragdollutils::the_two_marked_groups_of_bones_each_make_an_instance(
                Ptr, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cd_d410, 0x00c9_0940, 0x00ce_2510])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            install_text(e);
            let (_router, _allocator) = install_arrays(e);
            let pieces = make_pieces(e);

            e.register_double(MARK_BONES, |e, a| {
                for (index, mark) in [0u8, 0, 1].into_iter().enumerate() {
                    e.mem.set_u8(a[2] + index as u32, mark);
                }
                Ret::default()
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
                    eax: 0x5000 + sink.borrow().len() as u32,
                    ..Ret::default()
                }
            });
            let block = e.mem.alloc(0x40);
            answer(e, ALLOCATE_SLOT, block);
            let outputs = e.mem.alloc(8);
            let _skeleton = e.mem.u32(pieces.this + 0x2c);
            args![pieces.this, 0u32, outputs, outputs + 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_ragdoll_utils_construct_skeleton_for_ragdoll() {
        Diff::new(entry!(0x00ce_b2c0, group_ops::hkaragdollutils::hka_ragdoll_utils_construct_skeleton_for_ragdoll(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00ce_5070,0x00c6_6320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (_skeleton, _logs, _allocator) = skeleton_setup(e);
        let identity = [0.0, 0.0, 0.0, 1.0];
        let root = posed_body(
            e,
            Some(b"root"),
            [1.0, 2.0, 3.0, 0.0],
            identity,
            [2.0, 2.0, 2.0, 1.0],
        );
        let child = posed_body(
            e,
            Some(b"child"),
            [4.0, 6.0, 8.0, 0.0],
            identity,
            [4.0, 6.0, 8.0, 1.0],
        );
        let link_to_root = link(e, child, root);
        let bodies = list(e, &[root, child]);
        let constraints = list(e, &[link_to_root]);
args![bodies, constraints].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    #[test]
    fn is_constrained_to_world() {
        Diff::new(entry!(0x00cf_2fb0, group_ops::hkpconstraintinstance::is_constrained_to_world(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let world = e.mem.alloc(0x40);
        let fixed = e.mem.alloc(0x10);
        e.mem.set_u32(world + 0x24, fixed);
        let first = e.mem.alloc(0x10);
        e.mem.set_u32(first + 8, world);
        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 9);
args![this, out].to_vec()
}).run().assert_same();
    }
}

mod support_91_compares_the_second_words_when_the_first_words_match {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn record_00cf74b0(e: &mut Engine, object: u32, key: u32) -> u32 {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record, object);
        e.mem.set_u32(record + 8, key);
        record
    }
    fn object(e: &mut Engine, world: u32, island: u32, motion: u8) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object + 8, world);
        e.mem.set_u32(object + 0xcc, island);
        e.mem.set_u8(object + 0xe8, motion);
        object
    }
    fn record(e: &mut Engine, kind: u8, words: [u32; 4]) -> u32 {
        let record = e.mem.alloc(0x14);
        e.mem.set_u8(record, kind);
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(record + 4 + 4 * i as u32, *w);
        }
        record
    }
    fn keyed_record_00cf74e0(e: &mut Engine, first_key: u16, second_key: u16) -> u32 {
        let record = e.mem.alloc(0x10);
        for (offset, key) in [(4, first_key), (8, second_key)] {
            let object = e.mem.alloc(0x100);
            let group = e.mem.alloc(0x40);
            e.mem.set_u32(object + 0xcc, group);
            e.mem.set_u16(group + 0x20, key);
            e.mem.set_u32(record + offset, object);
        }
        record
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const LOCK_ENTER: u32 = 0x00c9_0490;
    const LOCK_LEAVE: u32 = 0x00c9_04e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0120;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_SWAP: u32 = 0x00d9_ec10;
    const COMPARE_MERGES: u32 = 0x00cf_74e0;
    const COMPARE_PAIRS: u32 = 0x00cf_74b0;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MERGE_ISLANDS: u32 = 0x00cb_5570;
    const RELEASE_BATCH: u32 = 0x00c9_0740;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
    const UPDATE_ENTITY_BP: u32 = 0x00cb_5750;
    const UPDATE_WARPED_BODY: u32 = 0x00ca_8700;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0100;
    const CALLEES: &[u32] = &[
        LOCK_ENTER,
        LOCK_LEAVE,
        ADD_REFERENCE,
        REMOVE_REFERENCE,
        REMOVE_REFERENCE_UNCHECKED,
        ARRAY_RESERVE_MORE,
        ARRAY_RESERVE,
        RELEASE_BATCH,
        MERGE_ISLANDS,
        UPDATE_ENTITY_BP,
        UPDATE_WARPED_BODY,
        0x00c9_14d0,
        0x00c9_1620,
        0x00ca_8420,
        0x00c9_4bd0,
        0x00c9_51b0,
        0x00c9_7d30,
        0x00c9_7e80,
        0x00c9_7370,
        0x00c9_7f50,
        0x00c9_36a0,
        0x00c9_2c70,
        0x00c9_54e0,
        0x00c9_5800,
        0x00d0_7ec0,
        0x00c9_46e0,
        0x00c9_13b0,
        0x00c9_44a0,
        0x00c9_6ff0,
        0x00ca_8860,
        0x0056_16d0,
        0x0056_1800,
        0x00c9_c1d0,
        0x00c9_c240,
        0x00d8_7c20,
        0x00c9_3c30,
        COMPARE_PAIRS,
        COMPARE_MERGES,
    ];
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    const FREE_DOUBLE: u32 = 0x0900_0110;
    const OBJECT_DOUBLE: u32 = 0x0900_0170;
    fn enqueue(e: &mut Engine, queue: u32, kind: u8, words: [u32; 4]) {
        let op = record(e, kind, words);
        e.call(0x00cf_7690, &args![queue, op]);
    }
    fn queue(e: &mut Engine, capacity: u32) -> (u32, u32) {
        let world = e.mem.alloc(0x100);
        let queue = e.mem.alloc(0x30);
        let data = e.mem.alloc(capacity * 0x14 + 4);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 8, capacity);
        e.mem.set_u32(queue + 0xc, world);
        (queue, world)
    }
    const LISTENER_DOUBLE: u32 = 0x0900_0130;
    fn keyed(e: &mut Engine, keys: &[u32], size: u32) -> u32 {
        let base = e.mem.alloc(keys.len() as u32 * size);
        for (i, key) in keys.iter().enumerate() {
            let element = base + i as u32 * size;
            e.mem.set_u32(element, *key);
            for word in 1..size / 4 {
                e.mem.set_u32(element + 4 * word, key * 10 + word);
            }
        }
        base
    }
    #[test]
    fn compares_the_second_words_when_the_first_words_match() {
        Diff::new(entry!(0x00cf_74b0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::compares_the_second_words_when_the_first_words_match(Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let shared = e.mem.alloc(0x100);
        let low = record_00cf74b0(e, shared, 3);
        let high = record_00cf74b0(e, shared, 5);
args![high, low].to_vec()
}).run().assert_same();
    }

    #[test]
    fn decides_by_the_first_keys() {
        Diff::new(entry!(0x00cf_74e0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::decides_by_the_first_keys(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let out = e.mem.alloc(8);
        let low = keyed_record_00cf74e0(e, 1, 9);
        let high = keyed_record_00cf74e0(e, 2, 0);
args![out, low, high].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_pair_is_queued_under_the_lock() {
        Diff::new(entry!(0x00cf_7540, group_ops::support_91_compares_the_second_words_when_the_first_words_match::a_pair_is_queued_under_the_lock(Ptr, u32, u32, u32, u32))).goes_by_address(&[0x00c9_0490,0x00c8_5750,0x00c9_0940,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let alloc = e.mem.alloc(0x10);
        e.mem.set_u32(alloc, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (LOCK_ENTER, "lock"),
            (LOCK_LEAVE, "unlock"),
            (ADD_REFERENCE, "reference"),
            (ARRAY_RESERVE_MORE, "grow"),
            (FREE_ARRAY_DOUBLE, "free"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                if name == "grow" {

                    let new = e.mem.alloc(0x40);
                    let size = e.mem.u32(a[1] + 4);
                    for i in 0..size * 4 {
                        let word = e.mem.u32(e.mem.u32(a[1]) + 4 * i);
                        e.mem.set_u32(new + 4 * i, word);
                    }
                    e.mem.set_u32(a[1], new);
                    e.mem.set_u32(a[1] + 8, 4);
                }
                Ret::default()
            });
        }
        let ( _log, _) = (log, alloc);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0x90, 5);
        let queue = e.mem.alloc(0x40);
        e.call(0x00cf_75c0, &args![queue, world]);
args![queue, 0x11u32, 0x22u32, 0x33u32, 0x44u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_pair_is_queued_under_the_lock_ov2() {
        Diff::new(entry!(0x00cf_75c0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::a_pair_is_queued_under_the_lock_ov2(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let alloc = e.mem.alloc(0x10);
        e.mem.set_u32(alloc, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (LOCK_ENTER, "lock"),
            (LOCK_LEAVE, "unlock"),
            (ADD_REFERENCE, "reference"),
            (ARRAY_RESERVE_MORE, "grow"),
            (FREE_ARRAY_DOUBLE, "free"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                if name == "grow" {

                    let new = e.mem.alloc(0x40);
                    let size = e.mem.u32(a[1] + 4);
                    for i in 0..size * 4 {
                        let word = e.mem.u32(e.mem.u32(a[1]) + 4 * i);
                        e.mem.set_u32(new + 4 * i, word);
                    }
                    e.mem.set_u32(a[1], new);
                    e.mem.set_u32(a[1] + 8, 4);
                }
                Ret::default()
            });
        }
        let ( _log, _) = (log, alloc);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0x90, 5);
        let queue = e.mem.alloc(0x40);
args![queue, world].to_vec()
}).run().assert_same();
    }

    #[test]
    fn constructor_and_destructor_of_the_queue() {
        Diff::new(entry!(0x00cf_75f0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::constructor_and_destructor_of_the_queue(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let alloc = e.mem.alloc(0x10);
        e.mem.set_u32(alloc, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (LOCK_ENTER, "lock"),
            (LOCK_LEAVE, "unlock"),
            (ADD_REFERENCE, "reference"),
            (ARRAY_RESERVE_MORE, "grow"),
            (FREE_ARRAY_DOUBLE, "free"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                if name == "grow" {

                    let new = e.mem.alloc(0x40);
                    let size = e.mem.u32(a[1] + 4);
                    for i in 0..size * 4 {
                        let word = e.mem.u32(e.mem.u32(a[1]) + 4 * i);
                        e.mem.set_u32(new + 4 * i, word);
                    }
                    e.mem.set_u32(a[1], new);
                    e.mem.set_u32(a[1] + 8, 4);
                }
                Ret::default()
            });
        }
        let ( log, _alloc) = (log, alloc);
        let queue = e.mem.alloc(0x40);
        e.mem.write(queue, &[0xaa; 0x40]);
        assert_eq!(e.call(0x00cf_75c0, &args![queue, 0x777u32]).u32(), queue);
        for array in [0u32, 0x10, 0x1c] {
            assert_eq!(e.mem.u32(queue + array), 0);
            assert_eq!(e.mem.u32(queue + array + 4), 0);
            assert_eq!(e.mem.u32(queue + array + 8), 0x8000_0000);
        }
        assert_eq!(e.mem.u32(queue + 0xc), 0x777);
        assert_eq!(e.mem.u32(queue + 0x28), 0xaaaa_aaaa);
        for (array, data, capacity) in [
            (0x1cu32, 0x5000u32, 2u32),
            (0x10, 0x6000, 3),
            (0, 0x7000, 0x8000_0004),
        ] {
            e.mem.set_u32(queue + array, data);
            e.mem.set_u32(queue + array + 4, 1);
            e.mem.set_u32(queue + array + 8, capacity);
        }
        log.borrow_mut().clear();
args![queue].to_vec()
}).run().assert_same();
    }

    #[test]
    fn execute_object_calls_collision_updates_and_activation() {
        Diff::new(entry!(0x00cf_7690, group_ops::support_91_compares_the_second_words_when_the_first_words_match::execute_object_calls_collision_updates_and_activation(Ptr, Ptr))).goes_by_address(&[0x00c9_0490,0x00c8_5750,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 12);
        let body = object(e, world, 1, 1);
        let other = object(e, world, 1, 1);
        let outsider = object(e, 0, 1, 1);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OBJECT_DOUBLE);
        e.mem.set_u32(body, vtable);
        let log = Rc::clone(&calls);
        e.register_double(OBJECT_DOUBLE, move |_, a| {
            log.borrow_mut().push((OBJECT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x20);
        enqueue(e, queue, 5, [body, 0x99, 0, 0]);
        enqueue(e, queue, 36, [body, 0x98, 0, 0]);
        enqueue(e, queue, 17, [body, block, 0, 0]);
        enqueue(e, queue, 18, [body, 0x0201, 0, 0]);
        enqueue(e, queue, 19, [body, other, 0, 0]);
        enqueue(e, queue, 19, [body, outsider, 0, 0]);
        enqueue(e, queue, 20, [body, 0x07, 0, 0]);
        let filter_op = record(e, 21, [0, 0, 0, 0]);
        e.mem.set_u8(filter_op + 1, 2);
        e.mem.set_u8(filter_op + 2, 3);
args![queue, filter_op].to_vec()
}).run().assert_same();
    }

    #[test]
    fn flush_pairs_sorts_calls_the_listeners_and_releases() {
        Diff::new(entry!(0x00cf_7ae0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::flush_pairs_sorts_calls_the_listeners_and_releases(Ptr))).goes_by_address(&[0x00d9_ec10,0x00c8_5750,0x00c9_08c0,0x00cf_83c0,0x00c9_0490,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 1);
        e.mem.set_u32(world + 0x90, 7);

        e.register_double(COMPARE_PAIRS, |e, a| Ret {
            eax: u32::from(e.mem.u32(a[0]) < e.mem.u32(a[1])),
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, LISTENER_DOUBLE);
        let listener = e.mem.alloc(0x10);
        e.mem.set_u32(listener, vtable);
        let log = Rc::clone(&calls);
        e.register_double(LISTENER_DOUBLE, move |e, a| {
            log.borrow_mut()
                .push((LISTENER_DOUBLE, vec![a[0], a[1], e.mem.u32(a[2])]));
            Ret::default()
        });
        let pairs = e.mem.alloc(3 * 16);
        for (i, first) in [30u32, 10, 20].iter().enumerate() {
            e.mem.set_u32(pairs + 16 * i as u32, *first);
            e.mem.set_u32(pairs + 16 * i as u32 + 4, listener);
        }
        e.mem.set_u32(queue + 0x1c, pairs);
        e.mem.set_u32(queue + 0x20, 3);
        e.mem.set_u32(queue + 0x24, 3);
args![queue].to_vec()
}).run().assert_same();
    }

    #[test]
    fn execute_runs_entity_operations_and_releases_their_objects() {
        Diff::new(entry!(0x00cf_7c10, group_ops::support_91_compares_the_second_words_when_the_first_words_match::execute_runs_entity_operations_and_releases_their_objects(Ptr))).goes_by_address(&[0x00c9_0490,0x00d9_ec10,0x00c9_14d0,0x00c9_1620,0x00cb_5750,0x00c9_04e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 8);
        let outsider = object(e, 0, 1, 1);
        let member = object(e, world, 1, 1);
        enqueue(e, queue, 1, [outsider, 5, 0, 0]);
        enqueue(e, queue, 1, [member, 5, 0, 0]);
        enqueue(e, queue, 2, [member, 0, 0, 0]);
        enqueue(e, queue, 2, [outsider, 0, 0, 0]);
        enqueue(e, queue, 3, [member, 0, 0, 0]);
        enqueue(e, queue, 4, [member, 0x0302_0100, 0, 0]);
        calls.borrow_mut().clear();
args![queue].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sort_16_orders_ascending_and_moves_whole_elements() {
        Diff::new(entry!(0x00cf_83c0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::sort_16_orders_ascending_and_moves_whole_elements(u32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        e.register_double(0x0900_0200, |e, a| Ret {
            eax: u32::from(e.mem.u32(a[0]) < e.mem.u32(a[1])),
            ..Ret::default()
        });
        let keys = [7, 3, 9, 1, 8, 2, 6, 4, 5, 0];
        let base = keyed(e, &keys, 16);
args![base, 0u32, 9u32, 0x0900_0200u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sort_20_orders_ascending_through_the_hidden_result() {
        Diff::new(entry!(0x00cf_8510, group_ops::support_91_compares_the_second_words_when_the_first_words_match::sort_20_orders_ascending_through_the_hidden_result(u32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        e.register_double(0x0900_0210, |e, a| {
            let less = e.mem.u32(a[1]) < e.mem.u32(a[2]);
            e.mem.set_u8(a[0], u8::from(less));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let keys = [4, 8, 1, 9, 2, 7, 3, 6, 0, 5];
        let base = keyed(e, &keys, 20);
args![base, 0u32, 9u32, 0x0900_0210u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copies_and_float_helpers() {
        Diff::new(entry!(0x00cf_8690, group_ops::support_91_compares_the_second_words_when_the_first_words_match::copies_and_float_helpers(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let from = e.mem.alloc(0x20);
        let to = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(from + 4 * i, 0x100 + i);
        }
args![to, from].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copies_and_float_helpers_ov2() {
        Diff::new(entry!(0x00cf_86e0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::copies_and_float_helpers_ov2(Ptr, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let from = e.mem.alloc(0x20);
        let to = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(from + 4 * i, 0x100 + i);
        }
        e.call(0x00cf_8690, &args![to, from]);
        let words: Vec<u32> = (0..8).map(|i| e.mem.u32(to + 4 * i)).collect();
        assert_eq!(words, (0..8).map(|i| 0x100 + i).collect::<Vec<_>>());
        e.call(0x00cf_86d0, &args![to]);
        assert_eq!(e.mem.u32(to), 0x0102_e388);
        let object = e.mem.alloc(0x40);
        e.mem.set_f32(object + 0x14, 1.5);
args![object, 2.25f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copies_and_float_helpers_ov3() {
        Diff::new(entry!(0x00cf_86f0, group_ops::support_91_compares_the_second_words_when_the_first_words_match::copies_and_float_helpers_ov3(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let from = e.mem.alloc(0x20);
        let to = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(from + 4 * i, 0x100 + i);
        }
        e.call(0x00cf_8690, &args![to, from]);
        let words: Vec<u32> = (0..8).map(|i| e.mem.u32(to + 4 * i)).collect();
        assert_eq!(words, (0..8).map(|i| 0x100 + i).collect::<Vec<_>>());
        e.call(0x00cf_86d0, &args![to]);
        assert_eq!(e.mem.u32(to), 0x0102_e388);
        let object = e.mem.alloc(0x40);
        e.mem.set_f32(object + 0x14, 1.5);
        e.call(0x00cf_86e0, &args![object, 2.25f32]);
        assert_eq!(e.mem.f32(object + 0x20), 3.75);
args![object].to_vec()
}).run().assert_same();
    }
}

mod hkpsimpleconstraintcontactmgr {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const FIRE_CONTACT_POINT_REMOVED: u32 = 0x00d0_1900;
    const FIRE_CONTACT_POINT_REMOVED_INTERNAL: u32 = 0x00d0_01c0;
    fn log_event(e: &mut Engine, address: u32, offsets: &'static [u32], log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut entry = vec![address, a[0], a[1]];
            entry.extend(offsets.iter().map(|offset| e.mem.u32(a[1] + offset)));
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn two_bodies(e: &mut Engine, count_a: u16, count_b: u16) -> (u32, u32) {
        let body_a = e.mem.alloc(0x400);
        let body_b = e.mem.alloc(0x400);
        e.mem.set_u16(body_a + 0x204, count_a);
        e.mem.set_u16(body_b + 0x204, count_b);
        (body_a, body_b)
    }
    const FIRE_CONTACT_POINT_CALLBACK: u32 = 0x00d0_0ca0;
    const FIRE_CONTACT_POINT_CALLBACK_INTERNAL: u32 = 0x00cf_ff00;
    const FIRE_CONTACT_POINT_ADDED: u32 = 0x00d0_1850;
    const FIRE_CONTACT_POINT_ADDED_INTERNAL: u32 = 0x00d0_0110;
    const SET_CONTACT_POINT_PROPERTIES: u32 = 0x00cf_d800;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const MINUS_ONE_FIFTH: u32 = 0x010c_c8d8;
    const ONE_OVER_128: u32 = 0x010c_c8d0;
    const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;
    const OPTIMIZE_CAPACITY: u32 = 0x00d9_2740;
    const TINY: u32 = 0x0109_cc78;
    const UPDATE_FATHER_OF_MOVED_ATOM: u32 = 0x00d2_75a0;
    const MANAGER_SLOT_14: u32 = 0x0d00_0300;
    const MANAGER_VTABLE: u32 = 0x0d00_0200;
    const OWNER_SLOT_10: u32 = 0x0d00_0100;
    const OWNER_SLOT_14: u32 = 0x0d00_0120;
    const OWNER_SLOT_C: u32 = 0x0d00_0110;
    const OWNER_VTABLE: u32 = 0x0d00_0000;
    type Seen = crate::Observations<(u32, Vec<u32>)>;
    fn manager(e: &mut Engine, count: u16) -> Manager {
        let mgr = e.mem.alloc(0x100);
        let atom = e.mem.alloc(0x400);
        let (body_a, body_b) = (e.mem.alloc(0x300), e.mem.alloc(0x300));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner, OWNER_VTABLE);
        e.mem.set_u32(mgr, MANAGER_VTABLE);
        e.mem.set_u32(mgr + 0xc, 0x7001);
        e.mem.set_u32(mgr + 0x58, body_a);
        e.mem.set_u32(mgr + 0x5c, body_b);
        e.mem.set_u32(mgr + 0x3c, atom);
        e.mem.set_u16(atom + 2, 0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 4);
        e.mem.set_u8(atom + 0xa, 0x10);
        e.mem.set_u16(atom + 0xc, 10);
        let table = e.mem.alloc(8);
        e.mem.write(table, &[0, 1, 2, 0xff, 0xff, 0xff, 0xff, 0xff]);
        e.mem.set_u32(mgr + 0x20, table);
        e.mem.set_u32(mgr + 0x24, 3);
        e.mem.set_u32(mgr + 0x28, 8);
        Manager {
            mgr,
            atom,
            body_a,
            body_b,
            owner,
            first_node: 0,
        }
    }
    fn record(e: &mut Engine, seen: &Seen, address: u32, answer: Ret) {
        let seen = Rc::clone(seen);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            answer
        });
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Manager {
        mgr: u32,
        atom: u32,
        body_a: u32,
        body_b: u32,
        owner: u32,

        first_node: u32,
    }
    fn manager_with_atom(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let ids = e.mem.alloc(0x20);
        e.mem.set_u8(ids + 5, 2);
        e.mem.set_u8(ids + 6, 0xff);
        let atom = e.mem.alloc(0x2100);
        e.mem.set_u16(atom + 6, 3);
        e.mem.set_u8(atom + 10, 0x10);
        e.mem.set_u32(this + 0x20, ids);
        e.mem.set_u32(this + 0x3c, atom);
        (this, atom)
    }
    const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine, log: &EventLog, block: u32) -> u32 {
        let mut slots = vec![0u32; 8];
        slots[1] = ALLOC_DOUBLE;
        slots[2] = FREE_BLOCK_DOUBLE;
        slots[4] = FREE_ARRAY_DOUBLE;
        e.put_vtable(ALLOCATOR_VTABLE, &slots);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let alloc_log = Rc::clone(log);
        e.register_double(ALLOC_DOUBLE, move |_, a| {
            alloc_log.borrow_mut().push(vec![4, a[1]]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_BLOCK_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(vec![8, a[1], a[2]]);
            Ret::default()
        });
        let array_log = Rc::clone(log);
        e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
            array_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }
    const ALLOCATOR_VTABLE: u32 = 0x0900_0200;
    const ALLOC_DOUBLE: u32 = 0x0900_0031;
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0033;
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0032;
    const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3f40;
    const CONSTRAINT_INSTANCE_SET_PRIORITY: u32 = 0x00cf_3070;
    const CONTACT_CONSTRAINT_DATA_CONSTRUCT: u32 = 0x00d9_2f20;
    const CONSTRUCTOR_CALLEES: [u32; 3] = [
        CONTACT_CONSTRAINT_DATA_CONSTRUCT,
        CONSTRAINT_INSTANCE_CONSTRUCT,
        CONSTRAINT_INSTANCE_SET_PRIORITY,
    ];
    fn priority_world(e: &mut Engine) -> (u32, u32, u32) {
        let world = e.mem.alloc(0x100);
        let tables = e.mem.alloc(0x2100);
        e.mem.set_u32(world + 0x80, tables);
        let body_a = e.mem.alloc(0x80);
        let body_b = e.mem.alloc(0x80);
        e.mem.set_u8(body_a + 0x2a, 0xff);
        e.mem.set_u8(body_b + 0x2a, 3);

        e.mem.set_u8(tables + 0x1bb0 - 7, 2);
        e.mem.set_u16(tables + 0x80 + 0x1c5c, 0x4455);
        (world, body_a, body_b)
    }
    const ATOM_SIZE_ROUND_UP: u32 = 0x00d9_2440;
    const CONSTRAINT_INSTANCE_DESTRUCT: u32 = 0x00cf_40b0;
    const REMOVE_CONSTRAINT_IMMEDIATELY: u32 = 0x00cb_3dd0;
    const CI_SQRT: u32 = 0x00ec_6040;
    const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
    fn node(e: &mut Engine, id: u32, next: u32) -> u32 {
        let node = e.mem.alloc(0x400);
        e.mem.set_u32(node + 4, id);
        e.mem.set_u32(node + 0xc, next);
        e.mem.set_i8(node + 0x10, 0x20);
        node
    }
    fn atom_with_points(e: &mut Engine, count: u16) -> u32 {
        let atom = e.mem.alloc(0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 3);
        e.mem.set_u8(atom + 10, 6);
        for point in 0..3 {
            for lane in 0..8 {
                e.mem
                    .set_u32(atom + 0x30 + 0x20 * point + 4 * lane, 0x1000 * point + lane);
            }
            e.mem.set_u32(atom + 0x90 + 6 * point, 0xa0a0_a0a0 + point);
        }
        atom
    }
    #[test]
    fn hkp_simple_constraint_contact_mgr_get_constraint_instance() {
        Diff::new(entry!(0x00cf_cc60, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_get_constraint_instance(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|_,_|{


args![0x1000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_reserve_contact_points_impl() {
        Diff::new(entry!(0x00cf_cc70, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_reserve_contact_points_impl(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x80);
        let atom = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x3c, atom);
        e.mem.set_u16(atom + 4, 3);
        e.mem.set_u16(atom + 0xc, 10);
        e.mem.set_u16(this + 0x10, 2);
args![this, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback() {
        Diff::new(entry!(0x00cf_ccb0, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback(Ptr, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x80);
        let mut slots = vec![0u32; 0x20];
        slots[0x40 / 4] = 0x0900_0040;
        slots[0x44 / 4] = 0x0900_0044;
        e.put_vtable(0x0900_1000, &slots);
        e.mem.set_u32(this + 0x14, 0x0900_1000);
        let log = new_log();
        log_calls(e, 0x0900_0040, &log);
        log_calls(e, 0x0900_0044, &log);
args![this, 11u32, 12u32, 13u32, 14u32, 15u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback() {
        Diff::new(entry!(0x00cf_ccc0, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback(Ptr, u32, f32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x80);
        let mut slots = vec![0u32; 0x20];
        slots[0x40 / 4] = 0x0900_0040;
        slots[0x44 / 4] = 0x0900_0044;
        e.put_vtable(0x0900_1000, &slots);
        e.mem.set_u32(this + 0x14, 0x0900_1000);
        let log = new_log();
        log_calls(e, 0x0900_0040, &log);
        log_calls(e, 0x0900_0044, &log);

        e.call(0x00cf_ccb0, &args![this, 11u32, 12u32, 13u32, 14u32, 15u32]);
args![this, 1u32, 1.5f32, 3u32, 4u32, 5u32, 6u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_remove_toi_impl() {
        Diff::new(entry!(0x00cf_ccf0, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_remove_toi_impl(Ptr, u32, u32))).goes_by_address(&[0x00d0_1900]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (body_a, body_b) = two_bodies(e, 0, 1);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0xc, 0x7000);
        e.mem.set_u32(this + 0x58, body_a);
        e.mem.set_u32(this + 0x5c, body_b);
        let log = new_log();
        const WORDS: &[u32] = &[0, 4, 8, 0xc, 0x14, 0x18];
        for address in [
            FIRE_CONTACT_POINT_REMOVED,
            FIRE_CONTACT_POINT_REMOVED_INTERNAL,
        ] {
            log_event(e, address, WORDS, &log);
        }
args![this, 0xaau32, 0xbbu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi() {
        Diff::new(entry!(0x00cf_cd70, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi(Ptr, Ptr, u32))).goes_by_address(&[0x00d0_0ca0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (body_a, body_b) = two_bodies(e, 1, 1);
        e.mem.set_u32(body_a + 8, 0x7100);
        let toi = e.mem.alloc(0x100);
        e.mem.set_u32(toi + 0xc, body_a);
        e.mem.set_u32(toi + 0x10, body_b);
        let log = new_log();
        const WORDS: &[u32] = &[
            0, 4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30,
        ];
        for address in [
            FIRE_CONTACT_POINT_CALLBACK,
            FIRE_CONTACT_POINT_CALLBACK_INTERNAL,
        ] {
            log_event(e, address, WORDS, &log);
        }
args![0x1234u32, toi, 0xccu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_add_toi_impl() {
        Diff::new(entry!(0x00cf_ce80, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_add_toi_impl(Ptr, u32, u32, u32, u32, f32, u32, u32, Ptr, u32) -> u32)).goes_by_address(&[0x00cf_d800,0x00d0_1850]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (body_a, body_b) = two_bodies(e, 1, 0);
        let this = e.mem.alloc(0x80);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, 0x0900_0020);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0xc, 0x7300);
        e.mem.set_u32(this + 0x5c, 0x1234_0000);
        e.mem.set_u32(this + 0x58, body_b ^ 0x1234_0000 ^ body_a);
        let log = new_log();
        log_calls(e, 0x0900_0020, &log);
        e.register_double(SET_CONTACT_POINT_PROPERTIES, move |_, _| Ret {
            eax: body_a,
            ..Ret::default()
        });
        log_calls(e, FIRE_CONTACT_POINT_ADDED_INTERNAL, &log);
        let answer = Rc::new(RefCell::new(0u32));
        let answer_in_double = Rc::clone(&answer);
        let event_log = new_log();
        let event_log_in_double = Rc::clone(&event_log);
        e.register_double(FIRE_CONTACT_POINT_ADDED, move |e, a| {
            let words = (0..0x34)
                .step_by(4)
                .map(|offset| e.mem.u32(a[1] + offset))
                .collect();
            event_log_in_double.borrow_mut().push(words);
            e.mem.set_u32(a[1] + 0x20, *answer_in_double.borrow());
            e.mem.set_f32(a[1] + 0x1c, 7.5);
            Ret::default()
        });
        let target = e.mem.alloc(0x10);
        e.mem.set_u32(target + 4, 0x44);
        let float_pointer = e.mem.alloc(0x10);
        e.mem.set_u32(float_pointer, 0x7f80_0001);
args![this,
                    0x11u32,
                    0x22u32,
                    0x33u32,
                    target,
                    2.5f32,
                    0x66u32,
                    0x77u32,
                    float_pointer,
                    0x99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_data_free_contact_point() {
        Diff::new(entry!(0x00cf_d200, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_data_free_contact_point(Ptr, Ptr, u16) -> i32)).goes_by_address(&[0x00cf_d950,0x00d9_2740,0x00cf_d7d0,0x00d2_75a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0102_e000, 0x1000);
        e.map(0x0109_c000, 0x1000);
        e.map(0x010c_c000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
        e.set_global(ONE_OVER_128, 0.0078125f64);
        e.set_global(MINUS_ONE_FIFTH, -0.2f64);
        e.set_global(TINY, 1e-10f64);
        e.set_global(FLOAT_ZERO, 0.0f32);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        e.put_vtable(
            OWNER_VTABLE,
            &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
        );
        e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
        for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
            record(e, &seen, address, Ret::default());
        }

        let m = manager(e, 3);

        let block = e.mem.alloc(0x40);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0x30, block);
        e.mem.set_u32(m.mgr + 0x38, constraint);
        for (offset, value) in [(0x14u32, 100u16), (0x16, 100), (0x18, 100)] {
            e.mem.set_u16(block + offset, value);
        }
        for offset in [0xcu32, 0x10, 0x14] {
            e.mem.set_u32(m.owner + offset, 1000);
        }
        let moved = e.mem.alloc(0x400);
        e.mem.set_u16(moved + 2, 0x222);
        let flag_seen = Rc::clone(&seen);
        e.register_double(OPTIMIZE_CAPACITY, move |e, a| {
            flag_seen.borrow_mut().push((OPTIMIZE_CAPACITY, a.to_vec()));
            e.mem.set_u8(a[2], 1);
            moved.into_ret()
        });
        record(e, &seen, UPDATE_FATHER_OF_MOVED_ATOM, Ret::default());
args![m.mgr + 0x14, m.owner, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_get_contact_point() {
        Diff::new(entry!(0x00cf_d3f0, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_get_contact_point(Ptr, u16) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _atom) = manager_with_atom(e);
args![this, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_get_contact_point_properties() {
        Diff::new(entry!(0x00cf_d410, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_get_contact_point_properties(Ptr, u16) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, atom) = manager_with_atom(e);
        assert_eq!(
            e.call(0x00cf_d3f0, &args![this, 5u32]).u32(),
            atom + 0x30 + 0x40
        );
args![this, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_small_constructor_sets_the_vtable_and_the_owner() {
        Diff::new(entry!(0x00cf_d450, group_ops::hkpsimpleconstraintcontactmgr::the_small_constructor_sets_the_vtable_and_the_owner(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
args![this, 0x4321u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_calc_content_statistics() {
        Diff::new(entry!(0x00cf_d5e0, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_calc_content_statistics(Ptr, Ptr, u32))).goes_by_address(&[0x00d0_6fb0,0x00d0_6f80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x100);
        let atom = e.mem.alloc(0x40);
        e.mem.set_u16(atom + 2, 0x123);
        e.mem.set_u32(this + 0x3c, atom);
        e.mem.set_u32(this + 0x20, 0x6000);
        e.mem.set_u32(this + 0x24, 9);
        let collector = e.mem.alloc(0x40);
        let mut slots = vec![0u32; 8];
        slots[5] = 0x0900_0014;
        slots[6] = 0x0900_0018;
        slots[7] = 0x0900_001c;
        e.put_vtable(0x0900_2100, &slots);
        e.mem.set_u32(collector, 0x0900_2100);
        let log = new_log();
        for address in [0x0900_0014, 0x0900_0018, 0x0900_001c, ADD_NORMAL_CHUNK] {
            log_calls(e, address, &log);
        }
        let sizes = new_log();
        let sizes_in_double = Rc::clone(&sizes);
        e.register_double(GET_ALLOCATED_SIZE, move |_, a| {
            sizes_in_double
                .borrow_mut()
                .push(vec![GET_ALLOCATED_SIZE, a[0], a[1]]);
            Ret {
                eax: 0x55,
                ..Ret::default()
            }
        });
        e.mem.set_u32(this + 0x28, 0x4000_0004);
args![this, collector, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_get_all_contact_point_ids() {
        Diff::new(entry!(0x00cf_d660, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_get_all_contact_point_ids(Ptr, Ptr))).translation_calls_plainly(&[0x00cf_d9f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        install_allocator(e, &log, 0);
        let this = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x10);
        for (index, value) in [0xffu8, 3, 0xff, 9].into_iter().enumerate() {
            e.mem.set_u8(table + index as u32, value);
        }
        e.mem.set_u32(this + 0x20, table);
        e.mem.set_u32(this + 0x24, 4);
        let out = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x2);
        e.mem.set_u32(out, data);
        e.mem.set_u32(out + 8, 0x4000_0001);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            let grown = e.mem.alloc(0x20);
            let old = e.mem.u32(a[1]);
            let value = e.mem.u16(old);
            e.mem.set_u16(grown, value);
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, 0x4000_0008);
            Ret::default()
        });
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_contact_manager_constructor_sets_its_fields() {
        Diff::new(entry!(0x00cf_d670, group_ops::hkpsimpleconstraintcontactmgr::the_contact_manager_constructor_sets_its_fields(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00d9_2f20,0x00cf_3f40,0x00cf_3070]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        for address in CONSTRUCTOR_CALLEES {
            log_calls(e, address, &log);
        }
        let (world, body_a, body_b) = priority_world(e);
        let this = e.mem.alloc(0x100);
        for offset in [0x10, 0x12, 0x18, 0x48] {
            e.mem.set_u16(this + offset, 0xffff);
        }
        e.mem.set_u32(this + 8, 0xffff_ffff);
args![this, world, body_a, body_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_destructor() {
        Diff::new(entry!(
            0x00cf_d720,
            group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_destructor(
                Ptr
            )
        ))
        .goes_by_address(&[0x00cb_3dd0, 0x00cf_40b0, 0x00cf_da50])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = new_log();
            install_allocator(e, &log, 0);
            for address in [REMOVE_CONSTRAINT_IMMEDIATELY, CONSTRAINT_INSTANCE_DESTRUCT] {
                log_calls(e, address, &log);
            }
            e.register_double(ATOM_SIZE_ROUND_UP, |_, _| Ret {
                eax: 0x77,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x100);
            let atom = e.mem.alloc(0x40);
            e.mem.set_u16(atom + 2, 0x30);
            e.mem.set_u16(atom + 4, 2);
            e.mem.set_u32(this + 0xc, 0x7500);
            e.mem.set_u32(this + 0x3c, atom);
            e.mem.set_u32(this + 0x20, 0x6000);
            e.mem.set_u32(this + 0x28, 0x4000_0006);
            e.mem.set_u32(this + 0x58, 1);
            e.mem.set_u32(this + 0x5c, 2);
            e.mem.set_u32(this + 0x50, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_factory_create_contact_mgr() {
        Diff::new(entry!(0x00cf_d780, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_factory_create_contact_mgr(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00cf_d670]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        let block = e.mem.alloc(0x80);
        install_allocator(e, &log, block);
        for address in CONSTRUCTOR_CALLEES {
            log_calls(e, address, &log);
        }
        let (world, body_a, body_b) = priority_world(e);
        let factory = e.mem.alloc(0x20);
        e.mem.set_u32(factory + 8, world);

        let collidable_a = body_a - 0x10;
        let collidable_b = body_b + 0x10;
        e.mem.set_u8(collidable_a + 0x10, 0x10);
        e.mem.set_u8(collidable_b + 0x10, 0xf0);
args![factory, collidable_a, collidable_b, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn ids_above_the_threshold_are_decremented() {
        Diff::new(entry!(
            0x00cf_d7d0,
            group_ops::hkpsimpleconstraintcontactmgr::ids_above_the_threshold_are_decremented(
                Ptr, i32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x10);
            for (index, value) in [0u8, 1, 2, 3, 0xff, 2].into_iter().enumerate() {
                e.mem.set_u8(table + index as u32, value);
            }
            e.mem.set_u32(this, table);
            e.mem.set_u32(this + 4, 6);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_set_contact_point_properties() {
        Diff::new(entry!(0x00cf_d800, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_set_contact_point_properties(Ptr, u32, u32, i32, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0102_e000, 0x1000);
        e.map(0x0109_c000, 0x1000);
        e.map(0x010c_c000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
        e.set_global(ONE_OVER_128, 0.0078125f64);
        e.set_global(MINUS_ONE_FIFTH, -0.2f64);
        e.set_global(TINY, 1e-10f64);
        e.set_global(FLOAT_ZERO, 0.0f32);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        e.put_vtable(
            OWNER_VTABLE,
            &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
        );
        e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
        for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
            record(e, &seen, address, Ret::default());
        }

        let m = manager(e, 1);
        e.mem.set_u8(m.atom + 8, 2);
        e.mem.set_u8(m.atom + 9, 1);

        let end = node(e, 6, 0);
        e.mem.set_u32(m.mgr + 0x58, end + 0x20);
        let first = node(e, 5, end);
        let second = node(e, 7, 0);
        e.mem.set_f32(end + 0x20 + 0x90, 4.0);
        e.mem.set_f32(m.body_b + 0x90, 1.0);
        e.mem.set_f32(end + 0x20 + 0x94, 0.25);
        e.mem.set_f32(m.body_b + 0x94, 1.0);
        record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
        e.register(CI_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        let properties = e.mem.alloc(0x40);
args![m.mgr, first, second, 10000u32, properties].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_atom_util_remove_at_and_copy() {
        Diff::new(entry!(0x00cf_d950, group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_atom_util_remove_at_and_copy(Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let atom = atom_with_points(e, 3);
args![atom, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_data_destructor() {
        Diff::new(entry!(
            0x00cf_da50,
            group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_data_destructor(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = new_log();
            install_allocator(e, &log, 0);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, 0x6000);
            e.mem.set_u32(this + 0x10, 5);
            e.mem.set_u32(this + 0x14, 0x8000_0001);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpagentnnmachine {
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
    const AGENT_FUNCTION: u32 = 0x0900_0040;
    fn make_entry(e: &mut Engine, kind: u8) -> u32 {
        let entry = e.mem.alloc(0x80);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, 1);
        entry
    }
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
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    fn make_dispatcher(e: &mut Engine, function: u32) -> u32 {
        let dispatcher = e.mem.alloc(0x1800);
        for table in [0x16b4, 0x16c8, 0x16d4] {
            e.mem.set_u32(dispatcher + 0x50 + table, function);
        }
        dispatcher
    }
    fn make_collidable(e: &mut Engine, pairs: &[(u32, u32)]) -> u32 {
        let collidable = e.mem.alloc(0x60);
        let data = e.mem.alloc(8 * pairs.len().max(1) as u32);
        for (index, (entry, partner)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *entry);
            e.mem.set_u32(data + 8 * index as u32 + 4, *partner);
        }
        e.mem.set_u32(collidable + 0x50, data);
        e.mem.set_i32(collidable + 0x54, pairs.len() as i32);
        collidable
    }
    fn typed_body(e: &mut Engine, kind: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, kind);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        body
    }
    const ARRAY_REDUCE: u32 = 0x00c9_09d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0001;
    fn init_entry(e: &mut Engine, entry: u32, a: u32, b: u32, element: u16, marker: u32) {
        e.mem.set_u8(entry, 2);
        e.mem.set_u8(entry + 1, 1);
        e.mem.set_u16(entry + 4, element);
        e.mem.set_u16(entry + 6, element);
        e.mem.set_u32(entry + 8, marker);
        e.mem.set_u32(entry + 0x10, a);
        e.mem.set_u32(entry + 0x14, b);
        let a_data = e.mem.u32(a + 0x50);
        let b_data = e.mem.u32(b + 0x50);
        e.mem.set_u32(a_data + 8 * u32::from(element), entry);
        e.mem.set_u32(a_data + 8 * u32::from(element) + 4, b);
        e.mem.set_u32(b_data + 8 * u32::from(element), entry);
        e.mem.set_u32(b_data + 8 * u32::from(element) + 4, a);
    }
    fn install_router(e: &mut Engine, log: &CallLog) -> u32 {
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
        e.register_double(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        record(e, log, FREE_SLOT, 0);
        allocator
    }
    fn make_track(e: &mut Engine, sectors: &[u32], used: u32, capacity_word: u32) -> u32 {
        let track = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * sectors.len().max(1) as u32);
        for (index, sector) in sectors.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *sector);
        }
        e.mem.set_u32(track, used);
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, sectors.len() as u32);
        e.mem.set_u32(track + 0xc, capacity_word);
        track
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0001;
    const FREE_SLOT: u32 = 0x0900_0002;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn transform_scene(e: &mut Engine) -> TransformScene {
        let child = e.mem.alloc(0x40);
        e.mem.set_u32(child + 0xc, 5);
        let shape = e.mem.alloc(0x80);
        e.mem.set_u32(shape + 0xc, 0xf);
        e.mem.set_u32(shape + 0x14, child);
        store_vec(e, shape + 0x30, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, shape + 0x40, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, shape + 0x50, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x60, [1.0, 2.0, 3.0, 0.0]);
        let record = e.mem.alloc(0xb0);
        store_vec(e, record, [2.0, 0.0, 0.0, 0.0]);
        store_vec(e, record + 0x10, [0.0, 3.0, 0.0, 0.0]);
        store_vec(e, record + 0x20, [0.0, 0.0, 4.0, 0.0]);
        store_vec(e, record + 0x30, [10.0, 20.0, 30.0, 0.0]);
        store_vec(e, record + 0x40, [7.0, 8.0, 9.0, 0.5]);
        store_vec(e, record + 0x50, [6.0, 5.0, 4.0, 0.25]);
        store_vec(e, record + 0x80, [5.0, 6.0, 7.0, 0.0]);
        store_vec(e, record + 0x90, [0.1, 0.2, 0.3, 0.4]);
        e.mem.set_f32(record + 0xa0, 0.75);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, record);
        TransformScene {
            body,
            record,
            shape,
            child,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct TransformScene {
        body: u32,
        record: u32,
        shape: u32,
        child: u32,
    }
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const UNSET_DISTANCE: u32 = 0x0104_e148;
    fn process_world(e: &mut Engine) -> Process {
        let log = new_log();
        let snapshots: Snapshots = Rc::default();
        e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
        const SKIP_CREATE: u32 = 0x0126_9200;
        const SWEPT_LERP2: u32 = 0x00cf_1510;
        e.mem.set_u32(SKIP_CREATE, 0);
        e.mem.set_u32(UNSET_DISTANCE, 0xff7f_ffee);
        record(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
        record(e, &log, SWEPT_LERP2, 0);
        record(e, &log, PASS_FUNCTION, 0);
        record(e, &log, OBJECT_SLOT, 0);
        for address in [PROCESS_FUNCTION, PREPARE_FUNCTION, CREATE_FUNCTION] {
            snapshot(e, &snapshots, address);
        }
        let dispatcher = e.mem.alloc(0x2000);
        for (table, function) in [
            (0x16b0, CREATE_FUNCTION),
            (0x16b8, PASS_FUNCTION),
            (0x16d8, PREPARE_FUNCTION),
            (0x16dc, PROCESS_FUNCTION),
        ] {
            e.mem.set_u32(dispatcher + 0x50 + table, function);
        }
        e.mem.set_u32(dispatcher + 0xa0 + 0x16b0, CREATE_FUNCTION);
        e.mem.set_u32(dispatcher + 0xa0 + 0x16dc, PROCESS_FUNCTION);

        let motions = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
        let (a, b) = (motions[0], motions[1]);
        e.mem.set_f32(a + 0x40, 4.0);
        e.mem.set_f32(a + 0x44, 2.0);
        e.mem.set_f32(a + 0x5c, 2.0);
        e.mem.set_f32(a + 0x9c, 2.0);
        e.mem.set_f32(a + 0xa0, 3.0);
        e.mem.set_f32(b + 0x48, 1.0);
        e.mem.set_f32(b + 0x5c, 4.0);
        e.mem.set_f32(b + 0x9c, 1.0);
        e.mem.set_f32(b + 0xa0, 5.0);
        let shapes = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let bodies = [e.mem.alloc(0x60), e.mem.alloc(0x60)];
        for side in 0..2 {
            e.mem.set_u32(bodies[side], shapes[side]);
            e.mem.set_u32(bodies[side] + 4, 0x5b00 + side as u32);
            e.mem.set_u32(bodies[side] + 8, motions[side]);
        }
        let object = e.mem.alloc(0x40);
        let ctx = e.mem.alloc(0x100);
        e.mem.set_u32(ctx, dispatcher);
        e.mem.set_f32(ctx + 8, 1.0);
        e.mem.set_f32(ctx + 0x50, 1.0);
        e.mem.set_f32(ctx + 0x54, 0.5);
        e.mem.set_f32(ctx + 0x58, 0.25);
        e.mem.set_u32(ctx + 0x60, object);
        let third = e.mem.alloc(8);
        e.mem.set_u32(third, 0x7777);
        e.mem.set_u32(third + 4, 0x6666);
        Process {
            dispatcher,
            ctx,
            third,
            shapes,
            bodies,
            motions,
            object,
            log,
            snapshots,
        }
    }
    const CREATE_FUNCTION: u32 = 0x0900_0053;
    const OBJECT_SLOT: u32 = 0x0900_0054;
    const PASS_FUNCTION: u32 = 0x0900_0050;
    const PREPARE_FUNCTION: u32 = 0x0900_0051;
    const PROCESS_FUNCTION: u32 = 0x0900_0052;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Process {
        dispatcher: u32,
        ctx: u32,
        third: u32,
        shapes: [u32; 2],
        bodies: [u32; 2],
        motions: [u32; 2],
        object: u32,
        log: CallLog,
        snapshots: Snapshots,
    }
    type Snapshots = Rc<RefCell<Vec<Snapshot>>>;
    fn snapshot(e: &mut Engine, log: &Snapshots, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let words: Vec<u32> = (0..5).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            let first = (0..4).map(|i| e.mem.u32(words[0] + 4 * i)).collect();
            let second = (0..4).map(|i| e.mem.u32(words[1] + 4 * i)).collect();
            let vector = (0..4).map(|i| e.mem.f32(a[0] + 0x70 + 4 * i)).collect();
            log.borrow_mut().push(Snapshot {
                address,
                args: a.to_vec(),
                words,
                first,
                second,
                pending: e.mem.f32(a[0] + 0x60),
                vector,
            });
            Ret::default()
        });
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Snapshot {
        address: u32,
        args: Vec<u32>,

        words: Vec<u32>,

        first: Vec<u32>,
        second: Vec<u32>,
        pending: f32,
        vector: Vec<f32>,
    }
    const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
    #[test]
    fn hk_agent_nn_machine_invalidate_tim_in_agent() {
        Diff::new(entry!(
            0x00cf_dbe0,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_invalidate_tim_in_agent(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
            let log = new_log();
            record(e, &log, AGENT_FUNCTION, 0);
            let dispatcher = e.mem.alloc(0x1800);
            e.mem.set_u32(dispatcher + 0x50 + 0x16d0, AGENT_FUNCTION);
            let input = e.mem.alloc(8);
            e.mem.set_u32(input, dispatcher);
            let entry = make_entry(e, 2);
            args![entry, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_warp_time_in_agent() {
        Diff::new(entry!(
            0x00cf_dc90,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_warp_time_in_agent(
                Ptr, f32, f32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, AGENT_FUNCTION, 0);
            let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
            let input = e.mem.alloc(8);
            e.mem.set_u32(input, dispatcher);
            let entry = make_entry(e, 2);
            let (time_a, time_b) = (1.5f32, 2.5f32);
            args![entry, time_a, time_b, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_find_agent() {
        Diff::new(entry!(0x00cf_dd70, group_ops::hkpagentnnmachine::hk_agent_nn_machine_find_agent(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let a = make_collidable(e, &[(0x1111, 0x9999), (0x2222, 0x8888)]);
        let b = make_collidable(e, &[(0x3333, a)]);
args![a, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_get_agent_type() {
        Diff::new(entry!(
            0x00cf_df60,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_get_agent_type(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let dispatcher = e.mem.alloc(0x2000);
            let input = e.mem.alloc(0x20);
            e.mem.set_u32(input, dispatcher);
            let (a, b) = (typed_body(e, 3), typed_body(e, 5));
            let out = e.mem.alloc(8);

            e.mem.set_u8(dispatcher + 0xeb0 + 0x65, 7);
            e.mem.set_u8(dispatcher + 0xeb0 + 0xa3, 9);
            args![a, b, input, out, out + 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_internal_deallocate_entry() {
        Diff::new(entry!(
            0x00cf_e020,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_internal_deallocate_entry(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            install_router(e, &log);
            record(e, &log, ARRAY_REDUCE, 0);
            let sector = e.mem.alloc(0x200);

            let a = make_collidable(e, &[(0, 0), (0, 0)]);
            let b = make_collidable(e, &[(0, 0), (0, 0)]);
            init_entry(e, sector, a, b, 0, 0xaa);
            init_entry(e, sector + 0x80, a, b, 1, 0xbb);

            let track = make_track(e, &[sector], 0x100, NOT_OWNED);
            args![track, sector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_machine_process_transformed_shapes() {
        Diff::new(entry!(0x00cf_e1d0, group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr)).goes_by_address(&[0x00c6_6320]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        record(e, &log, QUATERNION_SET_MUL, 0);
        let scene = transform_scene(e);
        let bodies = e.mem.alloc(0x40);
        let transforms = e.mem.alloc(0x2c0);
        let changed = e.mem.alloc(8);
args![scene.body, bodies, transforms, 4u32, changed].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_allocate_entry() {
        Diff::new(entry!(0x00cf_e820, group_ops::hkpagentnnmachine::hk_agent_nn_machine_allocate_entry(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let sector = e.mem.alloc(0x200);
        let track = make_track(e, &[sector], 0x100, 0x8001);
args![track].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_create_agent() {
        Diff::new(entry!(0x00cf_e8a0, group_ops::hkpagentnnmachine::hk_agent_nn_machine_create_agent(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> Ptr)).goes_by_address(&[0x00cf_e820,0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let w = process_world(e);
        let log = Rc::clone(&w.log);
        install_router(e, &log);

        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            reserve_log
                .borrow_mut()
                .push((ARRAY_RESERVE_MORE, a.to_vec()));
            let room = e.mem.alloc(32);
            let old = e.mem.u32(a[1]);
            e.mem.set_u32(room, e.mem.u32(old));
            e.mem.set_u32(room + 4, e.mem.u32(old + 4));
            e.mem.set_u32(a[1], room);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        let make_list = |e: &mut Engine, signed: u8, capacity: u32| {
            let collidable = e.mem.alloc(0x60);
            let data = e.mem.alloc(32);
            e.mem.set_u32(data, 0xaaaa);
            e.mem.set_u32(collidable + 0x50, data);
            e.mem.set_u32(collidable + 0x54, 1);
            e.mem.set_u32(collidable + 0x58, capacity);
            e.mem.set_u8(collidable + 0x1a, signed);
            collidable
        };

        let a = make_list(e, 2, 4);
        let b = make_list(e, 3, 1);

        e.mem.set_u8(w.dispatcher + 0x1bb0 + 23, 5);
        let sector = e.mem.alloc(0x200);
        let track = make_track(e, &[sector], 0x100, NOT_OWNED);
args![track,
                    a,
                    w.bodies[0],
                    b,
                    w.bodies[1],
                    0x10u32,
                    2u32,
                    w.ctx,
                    0x4242u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_destroy_agent() {
        Diff::new(entry!(
            0x00cf_ea30,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_destroy_agent(Ptr, Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_09d0, 0x00cf_e020])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = install_router(e, &log);
            record(e, &log, ARRAY_REDUCE, 0);
            record(e, &log, AGENT_FUNCTION, 0);
            let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
            let sector = e.mem.alloc(0x200);
            let a = make_collidable(e, &[(0, 0), (0, 0)]);
            let b = make_collidable(e, &[(0, 0), (0, 0)]);
            e.mem.set_u32(a + 0x58, 16);
            init_entry(e, sector, a, b, 0, 0xaa);
            init_entry(e, sector + 0x80, a, b, 1, 0xbb);
            let track = make_track(e, &[sector], 0x100, NOT_OWNED);
            args![track, sector, dispatcher, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00cf_eba0,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_update_shape_collection_filter(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            record(e, &log, AGENT_FUNCTION, 0);
            let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
            let input = e.mem.alloc(8);
            e.mem.set_u32(input, dispatcher);
            let entry = make_entry(e, 4);
            e.mem.set_u32(entry + 8, 0x77);
            e.mem.set_u32(entry + 0x10, 0x1000);
            e.mem.set_u32(entry + 0x14, 0x2000);
            args![entry, input, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_copy_and_relink_agent_entry() {
        Diff::new(entry!(0x00cf_eca0, group_ops::hkpagentnnmachine::hk_agent_nn_machine_copy_and_relink_agent_entry(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let sector = e.mem.alloc(0x200);
        let other = e.mem.alloc(0x200);
        let a = make_collidable(e, &[(0, 0)]);
        let b = make_collidable(e, &[(0, 0)]);
        init_entry(e, other, a, b, 0, 0xcc);
        let track = make_track(e, &[sector], 0x80, 0x8001);
args![track, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_agent_nn_machine_append_track() {
        Diff::new(entry!(
            0x00cf_f290,
            group_ops::hkpagentnnmachine::hk_agent_nn_machine_append_track(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cf_eca0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            install_router(e, &log);
            record(e, &log, ARRAY_INSERT_AT, 0);
            let target_sector = e.mem.alloc(0x200);
            let source_sector = e.mem.alloc(0x200);
            let a = make_collidable(e, &[(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
            let b = make_collidable(e, &[(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
            init_entry(e, target_sector, a, b, 0, 1);
            init_entry(e, target_sector + 0x80, a, b, 1, 2);
            init_entry(e, source_sector, a, b, 2, 3);
            init_entry(e, source_sector + 0x80, a, b, 3, 4);
            init_entry(e, source_sector + 0x100, a, b, 4, 5);
            let target = make_track(e, &[target_sector], 0x100, NOT_OWNED);
            let source = make_track(e, &[source_sector], 0x180, NOT_OWNED);
            args![target, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimulationisland {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkpSimulationIsland;
    use engine_typed::havok::{group_ops, HAVOK};
    fn island(e: &mut Engine) -> Ptr<HkpSimulationIsland> {
        e.new_object::<HkpSimulationIsland>()
    }
    fn make_array(e: &mut Engine, array: u32, capacity: u32, items: &[u32]) -> u32 {
        let words = (capacity & 0x3fff_ffff).max(items.len() as u32);
        let block = e.mem.alloc(4 * words + 4) + 4;
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        block
    }
    #[test]
    fn remove_action_nulls_its_slot_and_flags_the_island() {
        Diff::new(entry!(
            0x00d0_7130,
            group_ops::hkpsimulationisland::remove_action_nulls_its_slot_and_flags_the_island(
                Ptr<HkpSimulationIsland>,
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

            let this = island(e);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second + 0xc, this.addr());
            let _block = make_array(e, this.addr() + 0x38, 4, &[first, second]);
            e.mem.set_u8(this.addr() + 0x25, 0xee);
            args![this, second].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_destroys_the_tree_and_frees_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;

    #[test]
    fn destroys_the_tree_and_frees_it() {
        Diff::new(entry!(
            0x00d0_a4f0,
            group_ops::support_91_destroys_the_tree_and_frees_it::destroys_the_tree_and_frees_it(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c9_17a0, 0x00c9_17f0, 0x00d9_7850, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let tree = [0x5678u32, 0][0];
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, 0x0900_0011);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            for addr in [0x00c9_17a0, 0x00c9_17f0, 0x00d9_7850, 0x0900_0011] {
                e.register_double(addr, |_, _| Ret::default());
            }

            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x10, tree);
            e.mem.set_u32(this + 0x1c, 0x4321);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_adjusts_the_pointers_and_removes_the_reference {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const OBJECT_CALL_FIRST: u32 = 0x00c9_1a70;
    const OBJECT_CALL_SECOND: u32 = 0x00c9_18e0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn adjusts_the_pointers_and_removes_the_reference() {
        Diff::new(entry!(0x00d0_b530, group_ops::support_91_adjusts_the_pointers_and_removes_the_reference::adjusts_the_pointers_and_removes_the_reference(Ptr, u32))).goes_by_address(&[0x00c9_1a70,0x00c9_18e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = Rc::new(RefCell::new(Vec::new()));
        for (address, name) in [
            (OBJECT_CALL_FIRST, "first"),
            (OBJECT_CALL_SECOND, "second"),
            (REMOVE_REFERENCE, "remove"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(block + 0x14, 0x5555);
        let this = block + 8;
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpbroadphaseborder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    use std::rc::Rc;
    const REMOVE_PHANTOM_BATCH: u32 = 0x00c9_5800;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const ON_EXIT_ACTION: u32 = 0x30;
    const REMOVE_ENTITY: u32 = 0x00c9_1620;
    const SET_MOTION_TYPE: u32 = 0x00ca_8420;
    const ARRAY_FREE: u32 = 0x00c9_0740;
    const ENTITY_LESS: u32 = 0x00d0_b5d0;
    const SLOT_ENTITY: u32 = 0x0900_0302;
    fn ascending(e: &mut Engine) {
        e.register_double(ENTITY_LESS, |_, a| Ret {
            eax: u32::from(a[0] < a[1]),
            ..Ret::default()
        });
    }
    fn collected(e: &mut Engine, values: &[u32]) -> (u32, u32) {
        let border = object_with_slots(e, 0, &[(0xc, SLOT_ENTITY)]);
        let listener = border + 0x10;
        let array = array_of(e, values);
        e.mem.set_u32(listener + 0x28, array);
        e.mem.set_u32(listener + 0x2c, values.len() as u32);
        (border, array)
    }
    fn array_of(e: &mut Engine, values: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *value);
        }
        array
    }
    fn object_with_slots(e: &mut Engine, base: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = if base == 0 { e.mem.alloc(0x80) } else { base };
        e.mem.set_u32(object, table);
        object
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    fn overlap_event(e: &mut Engine, kind: u8, delta: i8) -> (u32, u32) {
        let collidable = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u8(collidable + 0x18, kind);
        e.mem.set_u8(collidable + 0x10, delta as u8);
        let event = e.mem.alloc(0x10);
        e.mem.set_u32(event + 4, collidable);
        (event, collidable)
    }
    const AABB_PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;
    const ADD_OVERLAP_LISTENER: u32 = 0x00d0_7de0;
    const ADD_PHANTOM: u32 = 0x00c9_36a0;
    const ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const ADD_WORLD_DELETION_LISTENER: u32 = 0x00c9_3a60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn memory(e: &mut Engine, log: &Log) -> u32 {
        let sink = Rc::clone(log);
        e.register_double(SLOT_ALLOCATE, move |e, a| {
            sink.borrow_mut().push((SLOT_ALLOCATE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(0x100),
                ..Ret::default()
            }
        });
        let allocator = object_with_slots(e, 0, &[(4, SLOT_ALLOCATE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    const SLOT_ALLOCATE: u32 = 0x0900_0303;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn hkp_broad_phase_border_deactivate() {
        Diff::new(entry!(
            0x00d0_b570,
            group_ops::hkpbroadphaseborder::hkp_broad_phase_border_deactivate(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            log_callees(e, &log, &[REMOVE_PHANTOM_BATCH]);
            let border = e.mem.alloc(0x80);
            args![border].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_broad_phase_border_max_position_exceeded_callback() {
        Diff::new(entry!(
            0x00d0_b5f0,
            group_ops::hkpbroadphaseborder::hkp_broad_phase_border_max_position_exceeded_callback(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            log_callees(e, &log, &[SET_MOTION_TYPE, REMOVE_ENTITY]);
            let border = e.mem.alloc(0x80);
            let action = [0, 1][0];
            e.mem.set_u32(border + ON_EXIT_ACTION, action);
            args![border, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collected_entities_are_sorted_handled_and_freed() {
        Diff::new(entry!(
            0x00d0_b630,
            group_ops::hkpbroadphaseborder::collected_entities_are_sorted_handled_and_freed(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00e1_0760])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            ascending(e);
            log_callees(e, &log, &[SLOT_ENTITY, ARRAY_FREE]);
            let (border, _array) = collected(e, &[30, 10, 20]);
            args![border + 0x10, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn an_overlap_of_a_non_body_collidable_is_ignored() {
        Diff::new(entry!(
            0x00d0_b6a0,
            group_ops::hkpbroadphaseborder::an_overlap_of_a_non_body_collidable_is_ignored(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::default();
            log_callees(e, &log, &[SLOT_ENTITY, ADD_REFERENCE]);
            let border = object_with_slots(e, 0, &[(0xc, SLOT_ENTITY)]);
            let (event, _) = overlap_event(e, 2, -8);
            args![border + 0xc, event].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_broad_phase_border_construct() {
        Diff::new(entry!(0x00d0_b710, group_ops::hkpbroadphaseborder::hkp_broad_phase_border_construct(Ptr, u32, u32, u8) -> Ptr)).goes_by_address(&[0x00c9_3a60,0x00c9_3920,0x00c8_5750,0x00cf_2cb0,0x00d0_7de0,0x00c9_36a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::default();
        log_callees(
            e,
            &log,
            &[
                ADD_REFERENCE,
                ADD_WORLD_DELETION_LISTENER,
                ADD_POST_SIMULATION_LISTENER,
                ADD_OVERLAP_LISTENER,
                ADD_PHANTOM,
            ],
        );
        let _allocator = memory(e, &log);
        let sink = Rc::clone(&log);
        e.register_double(AABB_PHANTOM_CONSTRUCT, move |e, a| {
            let aabb: Vec<u32> = (0..8).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
            sink.borrow_mut()
                .push((AABB_PHANTOM_CONSTRUCT, [vec![a[0], a[2]], aabb].concat()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.mem.set_u32(ZERO_F32, 0x1234_5678);
        let world = e.mem.alloc(0x340);

        for (offset, word) in [(0x310, 1), (0x314, 2), (0x318, 3), (0x31c, 4)] {
            e.mem.set_u32(world + offset, word);
        }
        for (offset, word) in [(0x320, 11), (0x324, 12), (0x328, 13), (0x32c, 14)] {
            e.mem.set_u32(world + offset, word);
        }
        let border = e.mem.alloc(0x80);
args![border, world, 2u32, 1u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn quick_sort_recursive_entities() {
        Diff::new(entry!(
            0x00e1_0760,
            group_ops::hkpbroadphaseborder::quick_sort_recursive_entities(u32, i32, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            ascending(e);
            let values = [9, 3, 7, 3, 1, 8, 2, 6, 5, 4, 0, 7];
            let array = array_of(e, &values);
            args![array, 0u32, 11u32, ENTITY_LESS].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpentityaabbutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const ENTITY_MOTION: u32 = 0xf0;
    const ENTITY_SHAPE: u32 = 0x10;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const INPUT_OFFSET_HIGH: u32 = 0x30;
    const INPUT_OFFSET_LOW: u32 = 0x20;
    const INPUT_SCALE: u32 = 0x40;
    const INPUT_TOLERANCE: u32 = 0x08;
    const LOWER_CLAMP: u32 = 0x0126_7e30;
    const MOTION_CENTRE_0: u32 = 0x40;
    const MOTION_CENTRE_1: u32 = 0x50;
    const MOTION_DELTA_ANGLE_W: u32 = 0x9c;
    const MOTION_OBJECT_RADIUS: u32 = 0xa0;
    const ONES: u32 = 0x010e_c7f0;
    const SHAPE_GET_AABB: u32 = 0x1c;
    const UPPER_CLAMP: u32 = 0x011b_6d70;
    const GET_AABB_SINGLE: u32 = 0x0000_a010;
    fn get_aabb_from_shape(e: &mut Engine, a: &[u32]) -> Ret {
        for word in 0..8 {
            let value = e.mem.u32(a[0] + 0x10 + 4 * word);
            e.mem.set_u32(a[3] + 4 * word, value);
        }
        Ret::default()
    }
    fn make_input(e: &mut Engine, low: f32, scale: f32) -> u32 {
        let input = e.mem.alloc(0x50);
        e.mem.set_f32(input + INPUT_TOLERANCE, 2.0);
        set_vec(e, input + INPUT_OFFSET_LOW, [low; 4]);
        set_vec(e, input + INPUT_OFFSET_HIGH, [0.0; 4]);
        set_vec(e, input + INPUT_SCALE, [scale; 4]);
        input
    }
    fn map_constants(e: &mut Engine) {
        for page in [
            0x0101_1000,
            0x0101_6000,
            0x010e_c000,
            0x011b_6000,
            0x0126_7000,
        ] {
            e.map(page, 0x1000);
        }
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4u32 {
            e.set_global(ONES + 4 * lane, 1.0f32);
            e.set_global(UPPER_CLAMP + 4 * lane, 0x4eff_fc00u32);
            e.set_global(LOWER_CLAMP + 4 * lane, 0u32);
        }
    }
    fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x20);
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let this = e.mem.alloc(size);
        e.mem.set_u32(this, vtable);
        this
    }
    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[test]
    fn hkp_entity_aabb_util_entity_batch_recalc_aabb() {
        Diff::new(entry!(
            0x00d1_a330,
            group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(
                Ptr, Ptr, i32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            map_constants(e);
            e.register(GET_AABB_SINGLE, get_aabb_from_shape);
            let input = make_input(e, 0.0, 1000.0);
            let shape = object(e, 0x30, &[(SHAPE_GET_AABB, GET_AABB_SINGLE)]);
            set_vec(e, shape + 0x10, [1.0, 2.0, 3.0, 0.0]);
            set_vec(e, shape + 0x20, [5.0, 6.0, 7.0, 0.0]);
            let entity = e.mem.alloc(0x200);
            e.mem.set_u32(entity + ENTITY_SHAPE, shape);
            let motion = entity + ENTITY_MOTION;
            set_vec(e, motion + MOTION_CENTRE_0, [1.0, 4.0, 9.0, 0.0]);
            set_vec(e, motion + MOTION_CENTRE_1, [3.0, 4.0, 5.0, 0.0]);
            e.mem.set_f32(motion + MOTION_DELTA_ANGLE_W, 2.0);
            e.mem.set_f32(motion + MOTION_OBJECT_RADIUS, 0.5);
            let entities = e.mem.alloc(4);
            e.mem.set_u32(entities, entity);

            args![input, entities, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpfixedrigidmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MOTION_STATE_ASSIGN: u32 = 0x00c8_6660;
    #[test]
    fn hkp_fixed_rigid_motion_get_position_and_velocities() {
        Diff::new(entry!(
            0x00d1_e190,
            group_ops::hkpfixedrigidmotion::hkp_fixed_rigid_motion_get_position_and_velocities(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_6660])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(MOTION_STATE_ASSIGN, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            let out = e.mem.alloc(0x100);
            for word in 0..8 {
                e.mem.set_u32(out + 0xd0 + 4 * word, 0xdead_beef);
            }
            e.mem.set_u32(out + 0xf0, 0x55);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_fills_the_array_with_ones_and_clears_the_flag {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    #[test]
    fn fills_the_array_with_ones_and_clears_the_flag() {
        Diff::new(entry!(0x00d1_fa20, group_ops::support_92_fills_the_array_with_ones_and_clears_the_flag::fills_the_array_with_ones_and_clears_the_flag(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x30);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, data);
        e.mem.set_u32(this + 0x1c, 3);
        e.mem.set_u8(this + 0x24, 1);
        for index in 0..8 {
            e.mem.set_u32(data + index * 4, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpshapecollection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NO_KEY: u32 = 0xffff_ffff;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CHILD_CAST: u32 = 0x0a10_0012;

    fn rig(e: &mut Engine, children: u32) -> (u32, u32) {
        e.map(0x0104_e000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let mut slots = vec![0u32; 8];
        slots[8 / 4] = FIRST_KEY;
        slots[0xc / 4] = NEXT_KEY;
        slots[0x14 / 4] = GET_CHILD;
        e.put_vtable(CONTAINER_VTABLE, &slots);
        let mut child_slots = vec![0u32; 0x10];
        child_slots[0xc / 4] = CHILD_PROJECTION;
        child_slots[0x20 / 4] = CHILD_CAST;
        e.put_vtable(CHILD_VTABLE, &child_slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, CHILD_VTABLE);
        e.register_double(FIRST_KEY, move |_, _| Ret {
            eax: if children == 0 { NO_KEY } else { 0 },
            ..Ret::default()
        });

        e.register_double(NEXT_KEY, move |_, a| Ret {
            eax: if a[1] + 1 < children {
                a[1] + 1
            } else {
                NO_KEY
            },
            ..Ret::default()
        });
        e.register_double(GET_CHILD, move |_, _| Ret {
            eax: child,
            ..Ret::default()
        });

        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(MONITOR_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (this, stream)
    }
    const CHILD_PROJECTION: u32 = 0x0a10_0011;
    const CHILD_VTABLE: u32 = 0x0a00_1000;
    const CONTAINER_VTABLE: u32 = 0x0a00_0000;
    const FIRST_KEY: u32 = 0x0a10_0001;
    const GET_CHILD: u32 = 0x0a10_0003;
    const NEXT_KEY: u32 = 0x0a10_0002;
    #[test]
    fn walk_without_a_filter_remembers_the_last_hitting_key() {
        Diff::new(entry!(0x00d2_1450, group_ops::hkpshapecollection::walk_without_a_filter_remembers_the_last_hitting_key(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _stream) = rig(e, 3);
        let input = e.mem.alloc(0x40);
        let output = e.mem.alloc(0x80);
        e.mem.set_u32(output + 0x40, 5);
        let casts = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&casts);
        let keys_seen = Rc::new(RefCell::new(0u32));
        e.register_double(CHILD_CAST, move |e, a| {

            log.borrow_mut().push((a[2], a[3], e.mem.u32(a[3] + 0x40)));
            let mut n = keys_seen.borrow_mut();

            e.mem.set_u8(a[1], u8::from(*n < 2));
            *n += 1;
            Ret::default()
        });
        let out = e.mem.alloc(4);
args![this, out, input, output].to_vec()
}).run().assert_same();
    }
}

mod support_92_entries_are_sorted_by_key_then_by_length {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_1588;
    const LINE_EPSILON: u32 = 0x010c_b420;
    const MARGIN_STEP: u32 = 0x010c_9300;
    const MINIMUM_ADVANCE: u32 = 0x0103_2980;
    const ONE: u32 = 0x0101_2070;
    const ONE_THOUSANDTH: u32 = 0x0101_6978;
    const PLANE_TOLERANCE: u32 = 0x0104_ffb8;
    const SQUARE_ROOT: u32 = 0x00ec_6040;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_2060;
    fn entry_word(e: &Engine, context: u32, entry: u32, word: u32) -> u32 {
        e.mem.u32(context + 12 * entry + 4 * word)
    }
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn sort_fixture(e: &mut Engine, planes: &[(i32, Vec4)]) -> u32 {
        let solver = e.mem.alloc(0x70);
        e.mem.set_u32(solver + 0x30, planes.len() as u32);
        for (index, (key, vector)) in planes.iter().enumerate() {
            let plane = e.mem.alloc(0x40);
            e.mem.set_i32(plane + 0x30, *key);
            store_vec(e, plane + 0x10, *vector);
            let entry = solver + 12 * index as u32;
            e.mem.set_u32(entry, 10 + index as u32);
            e.mem.set_u32(entry + 4, plane);
            e.mem.set_u32(entry + 8, 20 + index as u32);
        }
        solver
    }
    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let addr = e.mem.alloc(16);
        store_vec(e, addr, v);
        addr
    }
    fn two_planes(e: &mut Engine) -> World {
        let w = world(e);
        let scalars = [0.0, 1.0, 0.0, 1.0];
        set_plane(
            e,
            &w,
            0,
            [[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]],
            scalars,
        );
        set_plane(
            e,
            &w,
            1,
            [[0.0, 1.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0]],
            scalars,
        );
        store_vec(e, w.input + 0x30, [0.0, 0.0, 1.0, 0.0]);
        w
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct World {
        context: u32,
        input: u32,
        output: u32,
        planes: u32,
        records: u32,
    }
    fn set_plane(e: &mut Engine, w: &World, index: u32, vectors: [Vec4; 2], scalars: [f32; 4]) {
        let plane = w.planes + 0x40 * index;
        for (n, vector) in vectors.into_iter().enumerate() {
            store_vec(e, plane + 0x10 * n as u32, vector);
        }
        for (n, scalar) in scalars.into_iter().enumerate() {
            e.mem.set_f32(plane + 0x20 + 4 * n as u32, scalar);
        }
    }
    fn world(e: &mut Engine) -> World {
        let context = e.mem.alloc(0x70);
        let input = e.mem.alloc(0x80);
        let output = e.mem.alloc(0x40);
        let planes = e.mem.alloc(0x40 * 4);
        let records = e.mem.alloc(0x10 * 4);
        e.mem.set_u32(context + 0x38, input);
        e.mem.set_u32(context + 0x3c, output);
        e.mem.set_u32(input + 0x48, planes);
        e.mem.set_u32(output + 0x24, records);
        store_vec(e, input + 0x20, [100.0; 4]);
        World {
            context,
            input,
            output,
            planes,
            records,
        }
    }
    fn projection(
        e: &mut Engine,
        radius: f32,
        margins: [f32; 2],
        blend: f32,
        side: Vec4,
    ) -> Projection {
        let shape = e.mem.alloc(0x40);
        store_vec(e, shape, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x10, [1.0, 2.0, 3.0, 0.0]);
        e.mem.set_f32(shape + 0x20, radius);
        e.mem.set_f32(shape + 0x24, margins[0]);
        e.mem.set_f32(shape + 0x28, margins[1]);
        e.mem.set_f32(shape + 0x2c, blend);
        let input = e.mem.alloc(0x80);
        store_vec(e, input + 0x30, side);
        let context = e.mem.alloc(0x70);
        e.mem.set_u32(context + 0x38, input);
        let point = vec_at(e, [5.0, 2.0, 6.0, 0.0]);
        let out = e.mem.alloc(16);
        Projection {
            shape,
            context,
            point,
            out,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Projection {
        shape: u32,
        context: u32,
        point: u32,
        out: u32,
    }
    fn search_fixture(e: &mut Engine, budget: f32) -> (u32, u32) {
        let input = e.mem.alloc(0x80);
        store_vec(e, input, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, input + 0x10, [0.5, 0.0, 0.0, 0.0]);
        e.mem.set_f32(input + 0x40, budget);
        e.mem.set_f32(input + 0x44, 10.0);
        let output = e.mem.alloc(0x40);
        (input, output)
    }
    const HEIGHT_ONE_DOUBLE: u32 = 0x0101_2070;
    const HEIGHT_ONE_SINGLE: u32 = 0x0101_2068;
    fn shape(e: &mut Engine, flag: u8) -> u32 {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(HEIGHT_ONE_SINGLE, 0x3f80_0000);
        e.mem.set_f64(HEIGHT_ONE_DOUBLE, 1.0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x34, 0x0900_00b1);
        e.mem.set_u32(vtable + 0x38, 0x0900_00b2);
        e.register(0x0900_00b1, |_, a| Ret {
            st0: f64::from(a[1] * a[1] + 3 * a[2]),
            ..Ret::default()
        });
        e.register_double(0x0900_00b2, move |e, a| {
            e.mem.set_u8(a[1], flag);
            Ret::default()
        });
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape, vtable);
        shape
    }
    #[test]
    fn entries_are_sorted_by_key_then_by_length() {
        Diff::new(entry!(0x00d2_3380, group_ops::support_92_entries_are_sorted_by_key_then_by_length::entries_are_sorted_by_key_then_by_length(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let solver = sort_fixture(
            e,
            &[
                (2, [1.0, 0.0, 0.0, 0.0]),
                (1, [2.0, 0.0, 0.0, 0.0]),
                (1, [1.0, 0.0, 0.0, 0.0]),
            ],
        );
        let _planes: Vec<u32> = (0..3).map(|n| entry_word(e, solver, n, 1)).collect();
args![solver].to_vec()
}).run().assert_same();
    }

    #[test]
    fn point_behind_a_plane_is_flagged() {
        Diff::new(entry!(0x00d2_3480, group_ops::support_92_entries_are_sorted_by_key_then_by_length::point_behind_a_plane_is_flagged(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let plane = e.mem.alloc(0x40);
        store_vec(e, plane, [0.0, 0.0, 1.0, 0.0]);
        let behind = vec_at(e, [0.0, 0.0, -1.0, 0.0]);
        let _ahead = vec_at(e, [0.0, 0.0, 1.0, 0.0]);
        let result = e.mem.alloc(8);
args![result, plane, behind].to_vec()
}).run().assert_same();
    }

    #[test]
    fn two_planes_meet_in_a_line_and_the_point_is_moved_along_it() {
        Diff::new(entry!(0x00d2_3850, group_ops::support_92_entries_are_sorted_by_key_then_by_length::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let w = two_planes(e);
        let point = vec_at(e, [2.0, 3.0, 5.0, 0.0]);
        let out = e.mem.alloc(16);
        let (first, second) = (w.planes, w.planes + 0x40);
args![w.context, first, second, point, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn simplex_of_one_projects_onto_its_plane() {
        Diff::new(entry!(0x00d2_3f50, group_ops::support_92_entries_are_sorted_by_key_then_by_length::simplex_of_one_projects_onto_its_plane(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let p = projection(e, 0.0, [0.0, 0.0], 0.0, [0.0; 4]);
        let w = world(e);

        store_vec(e, w.input + 0x10, [5.0, 2.0, 6.0, 0.0]);
        e.mem.set_u32(w.context + 0x30, 1);
        e.mem.set_u32(w.context + 4, p.shape);
args![w.context].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_search_state_sits_at_0x30_of_the_aligned_frame() {
        Diff::new(entry!(0x00d2_4360, group_ops::support_92_entries_are_sorted_by_key_then_by_length::the_search_state_sits_at_0x30_of_the_aligned_frame(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(EPSILON, f32::from_bits(0x3400_0000));
        e.mem.set_f32(PLANE_TOLERANCE, -0.001);
        e.mem.set_f64(LINE_EPSILON, 2.0_f64.powi(-20));
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(ZERO, 0.0);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(ONE_THOUSANDTH, f64::from(0.001_f32));
        e.mem.set_f64(MINIMUM_ADVANCE, f64::from(0.0001_f32));
        e.mem.set_f64(MARGIN_STEP, 2.0_f64.powi(-23));
        e.register_double(SQUARE_ROOT, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            Ret {
                st0: f64::from_bits(bits).sqrt(),
                ..Ret::default()
            }
        });

        let (input, output) = search_fixture(e, 1.0);
        let _raw = e.next_stack_local(0x80);
args![input, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn query() {
        Diff::new(entry!(
            0x00d2_4670,
            group_ops::support_92_entries_are_sorted_by_key_then_by_length::query(
                Ptr, u32, u32, f32, f32, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u8 = 1;
            let fx: f32 = 0.75;
            let fz: f32 = 0.25;
            let this = shape(e, flag);
            let normal = e.mem.alloc(0x10);
            let outputs = e.mem.alloc(0x10);
            args![this, 2u32, 3u32, fx, fz, normal, outputs, outputs + 4].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsampledheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CAST_RAY_INTERNAL: u32 = 0x00d2_4b50;
    fn cast_double(e: &mut Engine, ray_words: u32, collector_words: u32, found: u8) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(CAST_RAY_INTERNAL, move |e, a| {
            let mut record = a.to_vec();
            for word in 0..ray_words {
                record.push(e.mem.u32(a[1] + 4 * word));
            }
            for word in 0..collector_words {
                record.push(e.mem.u32(a[5] + 4 * word));
            }
            log.borrow_mut().push(record);
            e.mem.set_u8(a[5] + 8, found);
            Ret::default()
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    fn nearest_collector(e: &mut Engine, best: f32) -> (u32, u32) {
        let record = e.mem.alloc(0x50);
        e.mem.write(record, &[0xcd; 0x50]);
        e.mem.set_u32(record + 0x40, 2);
        let collector = e.mem.alloc(0x10);
        e.mem.write(collector, &[0; 0x10]);
        e.mem.set_f32(collector + 4, best);
        e.mem.set_u32(collector + 0xc, record);
        (collector, record)
    }
    fn set_floats(e: &mut Engine, at: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * index as u32, *value);
        }
    }
    #[test]
    fn hk_sampled_height_field_shape_cast_sphere() {
        Diff::new(entry!(
            0x00d2_6120,
            group_ops::hkpsampledheightfieldshape::hk_sampled_height_field_shape_cast_sphere(
                Ptr, Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _seen = cast_double(e, 12, 0, 0);
            let shape = e.mem.alloc(0x40);
            let input = e.mem.alloc(0x40);
            e.mem.set_u32(input + 4, 0x7f80_0003);
            e.mem.set_u32(input + 0x30, 0x3f80_0000);
            e.mem.set_u32(input + 0x34, 0x7f80_0005);
            let hits = e.mem.alloc(0x10);
            args![shape, input, 0u32, hits].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn nearest_hit_collector_add_ray_hit() {
        Diff::new(entry!(
            0x00d2_61b0,
            group_ops::hkpsampledheightfieldshape::nearest_hit_collector_add_ray_hit(Ptr, u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (collector, _record) = nearest_collector(e, 1.0);
            let hit = e.mem.alloc(0x20);
            set_floats(e, hit, &[0.0, 1.0, 0.0, 0.5, 0.25]);
            e.mem.set_u32(hit + 0x14, 0xabcd);
            args![collector, 0u32, hit].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_asks_the_inner_object_for_a_length {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    #[test]
    fn asks_the_inner_object_for_a_length() {
        Diff::new(entry!(0x00d2_63f0, group_ops::support_92_asks_the_inner_object_for_a_length::asks_the_inner_object_for_a_length(Ptr, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let embedded = [false, true][0];

            let this = e.mem.alloc(0x80);
            let inner = if embedded {
                this + 0x40
            } else {
                e.mem.alloc(0x20)
            };
            e.mem.set_u32(this + 0x18, inner);
            e.mem.set_u32(this + 0x1c, 0x77);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, 0x0900_0041);
            e.mem.set_u32(inner, vtable);
            e.register(0x0900_0041, |_, a| {

                let limit = a[2] as i32;
                let answer = match a[1] {
                    1 => 10,
                    2 => -3,
                    3 => limit + 1,
                    _ => limit,
                };
                Ret {
                    eax: answer as u32,
                    ..Ret::default()
                }
            });

args![this, 1u32, 0x140u32].to_vec()
}).run().assert_same();
    }
}

mod support_92_fills_the_table_and_registers_the_handlers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;

    #[test]
    fn fills_the_table_and_registers_the_handlers() {
        Diff::new(entry!(0x00d2_cca0, group_ops::support_92_fills_the_table_and_registers_the_handlers::fills_the_table_and_registers_the_handlers(Ptr))).goes_by_address(&[0x00d0_4a20,0x00d0_44c0,0x00da_3400,0x00da_3480]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let (before, _after) = [(0, 2), (1, 2), (2, 2), (5, 5), (-3, 2)] [0];

            e.map(0x0126_8000, 0x1000);
            for address in [0x00d0_4a20, 0x00d0_44c0, 0x00da_3400, 0x00da_3480] { e.register_double(address, |_, _| Ret::default()); }

            let queue = e.mem.alloc(0x80);
            e.mem.set_i32(queue + 0x60, before);

args![queue].to_vec()
}).run().assert_same();
    }
}

mod support_92_clears_the_record_and_runs_the_fill {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const FILL_FROM_SHAPE: u32 = 0x00cd_72a0;
    #[test]
    fn clears_the_record_and_runs_the_fill() {
        Diff::new(entry!(0x00d3_90a0, group_ops::support_92_clears_the_record_and_runs_the_fill::clears_the_record_and_runs_the_fill(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(FILL_FROM_SHAPE, |_, _| Ret::default());
        let shape = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(holder, shape);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 4, holder);
        let entry = e.mem.alloc(0x10);
        e.mem.set_u8(entry + 2, 0x55);
        let record = e.mem.alloc(0x40);

args![input, entry, record].to_vec()
}).run().assert_same();
    }
}

mod hkppredgskagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    const GSK_INIT_OTHER: u32 = 0x00da_fcd0;
    const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;
    fn shape_pair(e: &mut Engine, shape_type: u32) -> (u32, u32, u32) {
        let shape_a = e.mem.alloc(0x20);
        let shape_b = e.mem.alloc(0x20);
        e.mem.set_u32(shape_b + 0xc, shape_type);
        let body_a = e.mem.alloc(0x10);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, shape_a);
        e.mem.set_u32(body_b, shape_b);
        let pair = e.mem.alloc(0x40);
        e.mem.set_u32(pair, body_a);
        e.mem.set_u32(pair + 4, body_b);
        (pair, shape_a, shape_b)
    }
    #[test]
    fn hkp_pred_gsk_agent3_create() {
        Diff::new(entry!(0x00d4_18d0, group_ops::hkppredgskagent3::hkp_pred_gsk_agent3_create(Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let (shape_type, used, unused) = [
            (3, GSK_INIT_TYPE_3, GSK_INIT_OTHER),
            (4, GSK_INIT_OTHER, GSK_INIT_TYPE_3),
        ] [0];




            let (pair, _shape_a, _shape_b) = shape_pair(e, shape_type);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u8(entry + 2, 5);
            let data = e.mem.alloc(0x40);
            e.mem.set_u8(data + 0xb, 0xff);
            let builder = [used, unused][0];
                e.register_double(builder, |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0x0707_0707);
                    Ret::default()
                });


args![pair, entry, data].to_vec()
}).run().assert_same();
    }
}

mod hkrootlevelcontainer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;
    const REF_VARIANT_SET: u32 = 0x00d4_7770;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;
    #[test]
    fn hk_root_level_container_named_variant_named_variant() {
        Diff::new(entry!(0x00d4_81d0, group_ops::hkrootlevelcontainer::hk_root_level_container_named_variant_named_variant(Ptr, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00d4_7770,0x00d4_77a0,0x00d4_6d40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let has_class = [true, false][0];

            e.register(STRING_PTR_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STRING_PTR_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(REF_VARIANT_SET, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 0x100, a[2]);
                Ret::default()
            });
            e.register_double(REF_VARIANT_GET_CLASS, move |e, a| Ret {
                eax: if has_class {
                    e.mem.u32(a[0] + 0x100)
                } else {
                    0
                },
                ..Ret::default()
            });
            e.register(CLASS_GET_NAME, |_, a| Ret {
                eax: a[0] + 0x40,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x200);

args![this, 0x500u32, 0x600u32, 0x700u32].to_vec()
}).run().assert_same();
    }
}

mod hkpbreakableconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    use std::rc::Rc;
    const BUILD_ATOMS: u32 = 0x00d6_f2b0;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const REMOVE_WHEN_BROKEN: u32 = 0x24;
    const REVERT_VELOCITY: u32 = 0x25;
    const RUNTIME_COUNT: u32 = 0x1e;
    const RUNTIME_OFFSET: u32 = 0x1c;
    const THRESHOLD: u32 = 0x20;
    const WRAPPED: u32 = 0x18;
    const SLOT_INFO: u32 = 0x0900_0201;
    fn data(e: &mut Engine, wrapped: u32, count: u16, threshold: f32, options: [u8; 2]) -> u32 {
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data + WRAPPED, wrapped);
        e.mem.set_u16(data + RUNTIME_OFFSET, 0x40);
        e.mem.set_u16(data + RUNTIME_COUNT, count);
        e.mem.set_f32(data + THRESHOLD, threshold);
        e.mem.set_u8(data + REMOVE_WHEN_BROKEN, options[0]);
        e.mem.set_u8(data + REVERT_VELOCITY, options[1]);
        data
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    const SLOT_VALID: u32 = 0x0900_0202;
    const INSTANCE_BROKEN: u32 = 0x00d8_5fa0;
    const INSTANCE_REPAIRED: u32 = 0x00d8_6050;
    const WORLD_BROKEN: u32 = 0x00d0_0b40;
    const WORLD_REPAIRED: u32 = 0x00d0_0bf0;
    fn break_setup(e: &mut Engine, log: &Log, listeners: u16) -> Break {
        for address in [
            INSTANCE_BROKEN,
            INSTANCE_REPAIRED,
            WORLD_BROKEN,
            WORLD_REPAIRED,
        ] {
            let sink = Rc::clone(log);
            let event_at = if address == INSTANCE_BROKEN || address == INSTANCE_REPAIRED {
                0
            } else {
                1
            };
            e.register_double(address, move |e, a| {
                let event: Vec<u32> = (0..6).map(|w| e.mem.u32(a[event_at] + 4 * w)).collect();
                sink.borrow_mut()
                    .push((address, [a.to_vec(), event].concat()));
                Ret::default()
            });
        }
        let world = e.mem.alloc(0x20);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0x18, world);
        let runtime = e.mem.alloc(0x80);
        let internal = e.mem.alloc(0x40);
        e.mem.set_u32(internal + 0x1c, runtime);
        e.mem.set_u8(internal + 0x12, 0x5a);
        let instance = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 8, owner);
        e.mem.set_u32(instance + 0x30, internal);
        e.mem.set_u16(instance + 0x24, listeners);
        let data = data(e, 0, 0, 3.0, [0, 0]);
        Break {
            data,
            instance,
            internal,
            runtime,
            world,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Break {
        data: u32,
        instance: u32,
        internal: u32,
        runtime: u32,
        world: u32,
    }
    const WORLD_REMOVE_CONSTRAINT: u32 = 0x00c9_7e80;
    fn params(e: &mut Engine) -> Params {
        let params = e.mem.alloc(0x80);
        let runtime = e.mem.alloc(0x100);
        let world = e.mem.alloc(0x20);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 8, world);
        let instance = e.mem.alloc(0x40);
        e.mem.set_u32(instance + 0x14, owner);
        let body_a = e.mem.alloc(0x40);
        let body_b = e.mem.alloc(0x40);
        for word in 0..12 {
            e.mem.set_f32(body_a + 0x10 + 4 * word, 1.0 + word as f32);
            e.mem.set_f32(body_b + 0x10 + 4 * word, 100.0 + word as f32);
        }
        e.mem.set_u32(params + 0x30, body_a);
        e.mem.set_u32(params + 0x34, body_b);
        e.mem.set_u32(params + 0x60, instance);
        e.mem.set_u32(params + 0x64, runtime);
        Params {
            params,
            runtime,
            instance,
            world,
            body_a,
            body_b,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Params {
        // fixture fields // fixture fields // fixture fields // fixture fields // fixture fields // fixture fields
        params: u32,
        runtime: u32,
        instance: u32,
        world: u32,
        body_a: u32,
        body_b: u32,
    }
    const SET_BROKEN: u32 = 0x00d4_e020;
    fn callback_setup(
        e: &mut Engine,
        log: &Log,
        results: &[f32],
        threshold: f32,
        revert: u8,
    ) -> (u32, Params) {
        log_callees(e, log, &[SET_BROKEN]);
        let p = params(e);
        for (i, value) in results.iter().enumerate() {
            e.mem.set_f32(p.runtime + 8 * i as u32, *value);
            e.mem.set_f32(p.runtime + 8 * i as u32 + 4, 55.0);
        }
        let this = data(e, 0, results.len() as u16, threshold, [0, revert]);
        (this, p)
    }
    #[test]
    fn broken_jacobian_builder_appends_zero_and_eight() {
        Diff::new(entry!(
            0x00d4_de30,
            group_ops::hkpbreakableconstraintdata::broken_jacobian_builder_appends_zero_and_eight(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            let log = Rc::default();
            log_callees(e, &log, &[BUILD_ATOMS]);
            args![0x1111u32, 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_get_constraint_info() {
        Diff::new(entry!(0x00d4_de50, group_ops::hkpbreakableconstraintdata::hkp_breakable_constraint_data_get_constraint_info(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register_double(X87_SQRT, |_, a| {
            let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                st0: x.sqrt(),
                ..Ret::default()
            }
        });
        let log = Rc::default();
        log_callees(e, &log, &[SLOT_INFO]);
        let wrapped = object_with_slots(e, &[(0x3c, SLOT_INFO)]);
        let this = data(e, wrapped, 0, 1.0, [0, 0]);
        let info = e.mem.alloc(0x18);
        e.mem.set_u32(info + 0x10, 0xdead);
args![this, info].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_get_runtime_info() {
        Diff::new(entry!(
            0x00d4_de80,
            group_ops::hkpbreakableconstraintdata::hkp_breakable_constraint_data_get_runtime_info(
                Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });

            let this = data(e, 0, 7, 1.0, [0, 0]);
            let info = e.mem.alloc(8);
            args![this, 0xffffu32, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_is_valid() {
        Diff::new(entry!(0x00d4_dea0, group_ops::hkpbreakableconstraintdata::hkp_breakable_constraint_data_is_valid(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register_double(X87_SQRT, |_, a| {
            let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                st0: x.sqrt(),
                ..Ret::default()
            }
        });
        let log = Rc::default();
        log_callees(e, &log, &[SLOT_VALID]);
        let wrapped = object_with_slots(e, &[(0x1c, SLOT_VALID)]);
        let this = data(e, wrapped, 0, 1.0, [0, 0]);
args![this, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn breaking_notifies_the_instance_then_the_world() {
        Diff::new(entry!(
            0x00d4_e020,
            group_ops::hkpbreakableconstraintdata::breaking_notifies_the_instance_then_the_world(
                Ptr, Ptr, u8, f32
            )
        ))
        .goes_by_address(&[0x00d8_5fa0, 0x00d0_0b40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            let log = Rc::default();
            let b = break_setup(e, &log, 2);
            e.mem.set_u8(b.internal + 0x12, 0x5e);
            args![b.data, b.instance, 1u8, 7.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_build_jacobian() {
        Diff::new(entry!(
            0x00d4_e0f0,
            group_ops::hkpbreakableconstraintdata::hkp_breakable_constraint_data_build_jacobian(
                Ptr, Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d4_de30, 0x00c9_7e80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                Ret {
                    st0: x.sqrt(),
                    ..Ret::default()
                }
            });
            let log = Rc::default();
            log_callees(e, &log, &[BUILD_ATOMS]);
            let p = params(e);
            let sink = Rc::clone(&log);
            e.register_double(WORLD_REMOVE_CONSTRAINT, move |e, a| {
                let slot = e.mem.u32(a[1]);
                sink.borrow_mut()
                    .push((WORLD_REMOVE_CONSTRAINT, vec![a[0], slot, a[2]]));
                Ret::default()
            });
            let this = data(e, 0, 0, 1.0, [1, 0]);
            e.mem.set_u8(p.runtime + 0x40, 1);
            args![this, p.params, 0x3333u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_breakable_constraint_data_build_jacobian_callback() {
        Diff::new(entry!(0x00d4_e1e0, group_ops::hkpbreakableconstraintdata::hkp_breakable_constraint_data_build_jacobian_callback(Ptr, Ptr))).goes_by_address(&[0x00d4_e020]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register_double(X87_SQRT, |_, a| {
            let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                st0: x.sqrt(),
                ..Ret::default()
            }
        });
        let log = Rc::default();
        let (this, p) = callback_setup(e, &log, &[3.0, 4.0], 4.0, 0);
args![this, p.params].to_vec()
}).run().assert_same();
    }
}

mod hkpwheelconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    fn put(e: &mut Engine, vector: [f32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, vector);
        address
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const MEMSET: u32 = 0x00ec_61c0;
    const NEGATIVE_HALF: u32 = 0x0102_295c;
    fn log_memset(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(MEMSET, move |_, a| {
            sink.borrow_mut().push((MEMSET, a.to_vec()));
            Ret::default()
        });
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
    #[test]
    fn hkp_wheel_constraint_data_get_constraint_info() {
        Diff::new(entry!(
            0x00d4_e560,
            group_ops::hkpwheelconstraintdata::hkp_wheel_constraint_data_get_constraint_info(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00d2_1a60])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            let log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(GET_CONSTRAINT_INFO_UTIL, move |_, a| {
                sink.borrow_mut()
                    .push((GET_CONSTRAINT_INFO_UTIL, a.to_vec()));
                Ret::default()
            });
            args![0x1000u32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_wheel_constraint_data_set_in_body_space() {
        Diff::new(entry!(
            0x00d4_e960,
            group_ops::hkpwheelconstraintdata::hkp_wheel_constraint_data_set_in_body_space(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);

            let this = e.mem.alloc(0x180);
            let pivot_a = put(e, [1.0, 2.0, 3.0, 4.0]);
            let pivot_b = put(e, [5.0, 6.0, 7.0, 8.0]);
            let first = put(e, [0.0, 0.0, 2.0, 0.0]);
            let second = put(e, [3.0, 0.0, 0.0, 0.0]);
            let axle = put(e, [1.0, 2.0, -3.0, 0.0]);
            let third = put(e, [0.0, 0.0, 5.0, 0.0]);
            args![this, pivot_a, pivot_b, first, second, axle, third].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_wheel_constraint_data_constructor() {
        Diff::new(entry!(0x00d4_edc0, group_ops::hkpwheelconstraintdata::hkp_wheel_constraint_data_constructor(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        let log = Rc::new(RefCell::new(Vec::new()));
        e.mem.set_f32(NEGATIVE_HALF, -0.5);
        log_memset(e, &log);
        let this = e.mem.alloc(0x140);
        for word in 0..0x50u32 {
            e.mem.set_u32(this + 4 * word, 0xaaaa_aaaa);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_wheel_constraint_data_is_valid() {
        Diff::new(entry!(0x00d4_eec0, group_ops::hkpwheelconstraintdata::hkp_wheel_constraint_data_is_valid(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);

        e.register_double(IS_ORTHONORMAL, |e, a| {
            e.mem.set_u8(a[1], 0);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x140);
        let out = e.mem.alloc(4);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_atom_types() {
        Diff::new(entry!(0x00d4_f000, group_ops::hkpwheelconstraintdata::stores_the_atom_types(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        let log = Rc::new(RefCell::new(Vec::new()));
        log_memset(e, &log);
        let this = e.mem.alloc(0x140);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpplaneshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const ONES: u32 = 0x010e_c7f0;
    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;
    fn collector_with_early_out(e: &mut Engine, early_out: f32) -> (u32, u32) {
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0900_0400);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, vtable);
        e.mem.set_f32(collector + 4, early_out);
        let seen = e.mem.alloc(0x50);
        e.register_double(0x0900_0400, move |e, a| {
            for word in 0..0x14 {
                let value = e.mem.u32(a[2] + 4 * word);
                e.mem.set_u32(seen + 4 * word, value);
            }
            Ret::default()
        });
        (collector, seen)
    }
    #[test]
    fn plane_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(
            0x00d5_4f90,
            group_ops::hkpplaneshape::plane_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let hit = [0u8, 1u8][0];

            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x20, 0x0900_0410);
            let shape = e.mem.alloc(0x40);
            e.mem.set_u32(shape, vtable);
            let outputs = e.mem.alloc(0x10);
            e.register_double(0x0900_0410, move |e, a| {
                e.mem.set_u8(a[1], hit);
                e.mem.set_u32(outputs, a[3]);

                Ret::default()
            });
            e.register(VECTOR_SET_MUL3, |_, _| Ret::default());
            let (collector, _seen) = collector_with_early_out(e, 0.75);
            let body = e.mem.alloc(0x10);
            e.mem.set_u32(body + 8, 0x7000);
            args![shape, 0x6000u32, body, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_rebuilds_the_table_and_inserts_the_old_entries {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY_KEY: u32 = 0xffff_ffff;
    const MAP_INSERT: u32 = 0x00d5_f480;
    fn allocator(e: &mut Engine) -> (u32, Log) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, 0x0900_0141);
        e.mem.set_u32(vtable + 8, 0x0900_0142);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0141, move |e, a| {
            allocations.borrow_mut().push((0x0900_0141, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0142, move |_, a| {
            frees.borrow_mut().push((0x0900_0142, a.to_vec()));
            Ret::default()
        });
        (allocator, log)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn rebuilds_the_table_and_inserts_the_old_entries() {
        Diff::new(entry!(0x00d5_f670, group_ops::support_94_rebuilds_the_table_and_inserts_the_old_entries::rebuilds_the_table_and_inserts_the_old_entries(Ptr, u32, i32))).goes_by_address(&[0x00d5_f480]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let (owned, wanted) = [(true, 4i32), (false, 40)] [0];

            let (allocator, _log) = allocator(e);
            let inserts = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let insert_log = Rc::clone(&inserts);
            e.register_double(MAP_INSERT, move |_, a| {
                insert_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            let old = e.mem.alloc(4 * 16);
            let slot = 0u32;
                e.mem.set_u32(old + slot * 16, EMPTY_KEY);

            for (slot, key) in [(0u32, 0x10u32), (2, 0x20)] {
                e.mem.set_u32(old + slot * 16, key);
                for word in 1..4 {
                    e.mem.set_u32(old + slot * 16 + word * 4, key + word);
                }
            }
            e.mem.set_u32(this, old);
            e.mem.set_u32(this + 4, if owned { 2 } else { 0x8000_0002 });
            e.mem.set_u32(this + 8, 3);
args![this, allocator, wanted as u32].to_vec()
}).run().assert_same();
    }
}

mod hkpworldsnapshotviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NATIVE_PROCESS_ID: u32 = 0x0126_8fc4;
    const PC_PROCESS_ID: u32 = 0x0126_8fc0;
    const SNAPSHOT_SAVE: u32 = 0x00cc_0d60;
    const STREAM_WRITER_CONSTRUCT: u32 = 0x00cc_06f0;
    const STREAM_WRITER_DESTRUCT: u32 = 0x00cc_0780;
    const TAG_CLEAR: u32 = 0x011b_7b88;
    const TAG_SET: u32 = 0x010d_6ae8;
    fn buffer_doubles(e: &mut Engine, log: &Log, buffer: u32, reserves: bool, sizes: Vec<u32>) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            if reserves {
                e.mem.set_u32(a[1], buffer);
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let array = Rc::new(Cell::new(0u32));
        let remember = Rc::clone(&array);
        let sink = Rc::clone(log);
        e.register_double(STREAM_WRITER_CONSTRUCT, move |_, a| {
            sink.borrow_mut()
                .push((STREAM_WRITER_CONSTRUCT, a.to_vec()));
            remember.set(a[1]);
            Ret::default()
        });
        let sink = Rc::clone(log);
        let mut sizes = sizes.into_iter();
        e.register_double(SNAPSHOT_SAVE, move |e, a| {
            sink.borrow_mut().push((SNAPSHOT_SAVE, a.to_vec()));
            assert_eq!(e.mem.u32(array.get() + 4), 0);
            e.mem.set_u32(array.get() + 4, sizes.next().unwrap());
            Ret::default()
        });
    }
    fn viewer(e: &mut Engine, log: &Log, archive: u32, flag: u8, count: u32) -> (u32, u32, u32) {
        e.set_global(NATIVE_PROCESS_ID, 0x40u32);
        e.set_global(PC_PROCESS_ID, 0x70u32);
        e.mem.set_u8(TAG_SET, 1);
        e.mem.set_u8(TAG_SET + 1, 2);
        e.mem.set_u8(TAG_SET + 2, 3);
        e.mem.set_u8(TAG_SET + 3, 4);
        e.mem.set_u8(TAG_CLEAR, 9);
        let this = e.mem.alloc(0x30);
        let context = e.mem.alloc(0x80);
        let bodies = e.mem.alloc(8);
        e.mem.set_u32(bodies, 0x111);
        e.mem.set_u32(bodies + 4, 0x222);
        e.mem.set_u32(context + 0x6c, bodies);
        e.mem.set_u32(context + 0x70, count);
        e.mem.set_u32(this + 0xc, archive);
        e.mem.set_u32(this + 0x1c, context);
        e.mem.set_u8(this + 0x20, flag);
        let next = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(next, table);
        e.mem.set_u32(table + 0x18, SLOT_BASE + 0x18);
        e.mem.set_u32(this + 0x14, next);
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let allocator_table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, allocator_table);
        e.mem.set_u32(allocator_table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(
            e,
            log,
            &[
                STREAM_WRITER_DESTRUCT,
                ARCHIVE_WRITE_32U,
                ARCHIVE_WRITE_BYTE,
                ARCHIVE_WRITE_32,
                ARCHIVE_WRITE_RAW,
                SLOT_BASE + 0x10,
                SLOT_BASE + 0x18,
            ],
        );
        (this, next, allocator)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }

    #[test]
    fn hkp_world_snapshot_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_3000,
            group_ops::hkpworldsnapshotviewer::hkp_world_snapshot_viewer_register_viewer()
        ))
        .goes_by_address(&[0x00dd_9380])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            e.set_global(PROCESS_FACTORY, 0x100u32);
            let sink = Rc::clone(&log);
            let mut results = vec![0x61u32, 0x62].into_iter();
            e.register_double(REGISTER_PROCESS, move |e, a| {
                sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                e.set_global(PROCESS_FACTORY, 0x200u32);
                Ret {
                    eax: results.next().unwrap(),
                    ..Ret::default()
                }
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_snapshot_viewer_step() {
        Diff::new(entry!(
            0x00d6_3040,
            group_ops::hkpworldsnapshotviewer::hkp_world_snapshot_viewer_step(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00cc_06f0,
            0x00d6_05d0,
            0x00d6_07b0,
            0x00cc_0780,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _next, _allocator) = viewer(e, &log, 0xa000, 1, 2);
            let buffer = e.mem.alloc(0x40);
            buffer_doubles(e, &log, buffer, true, vec![0, 5]);
            args![this, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvehicleviewer {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTITY_CALL_A: u32 = 0x00c9_1700;
    const ENTITY_CALL_B: u32 = 0x00c9_18e0;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const WORLD_VIEWER_BASE_CONSTRUCT: u32 = 0x00dd_ccb0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WORLD_VIEWER_BASE_DESTRUCT: u32 = 0x00dd_cc60;
    fn memory(e: &mut Engine, log: &Log, top: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, top);
        let allocator = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(allocator, table);
        e.mem.set_u32(table + 0x10, SLOT_BASE + 0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_callees(e, log, &[SLOT_BASE + 0x10]);
        (router, allocator)
    }
    const SLOT_BASE: u32 = 0x0900_0000;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn passes_the_listener_pointers_for_the_entity() {
        Diff::new(entry!(
            0x00d6_3480,
            group_ops::hkpvehicleviewer::passes_the_listener_pointers_for_the_entity(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_1700, 0x00c9_18e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            log_callees(e, &log, &[ENTITY_CALL_A, ENTITY_CALL_B]);
            args![0x1020u32, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_vtables_and_clears_the_array() {
        Diff::new(entry!(0x00d6_3c50, group_ops::hkpvehicleviewer::stores_the_vtables_and_clears_the_array(Ptr, u32) -> Ptr)).goes_by_address(&[0x00dd_ccb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        log_callees(e, &log, &[WORLD_VIEWER_BASE_CONSTRUCT]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, 0x1111);
args![this, 0x7777u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_entities_and_the_array() {
        Diff::new(entry!(
            0x00d6_3cb0,
            group_ops::hkpvehicleviewer::releases_the_entities_and_the_array(Ptr)
        ))
        .goes_by_address(&[0x00d6_3480, 0x00c8_5750, 0x00dd_cc60])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (_, _allocator) = memory(e, &log, 0);
            log_callees(
                e,
                &log,
                &[ENTITY_CALL_A, ENTITY_CALL_B, WORLD_VIEWER_BASE_DESTRUCT],
            );
            let this = e.mem.alloc(0x40);
            let world = e.mem.alloc(0x80);
            let entities = e.mem.alloc(8);
            e.mem.set_u32(entities, 0xe1);
            e.mem.set_u32(entities + 4, 0xe2);
            e.mem.set_u32(world + 0x6c, entities);
            e.mem.set_u32(world + 0x70, 2);
            e.mem.set_u32(this + 0x24, world);
            e.mem.set_u32(this + 0x30, 0x5000);
            e.mem.set_u32(this + 0x34, 3);
            e.mem.set_u32(this + 0x38, 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_3da0,
            group_ops::hkpvehicleviewer::hkp_vehicle_viewer_register_viewer()
        ))
        .goes_by_address(&[0x00dd_9380])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            e.set_global(PROCESS_FACTORY, 0x1234u32);
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                Ret {
                    eax: 0x77,
                    ..Ret::default()
                }
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexradiusviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;
    const GET_CURRENT_TIME: u32 = 0x00c9_1020;
    const PROCESS_TAG: u32 = 0x0126_9010;
    const TAG: u32 = 0x77;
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
    fn viewer(e: &mut Engine, log: &Log) -> (u32, u32) {
        let handler = logging_object(e, log, HANDLER);
        let viewer = e.mem.alloc(0x50);
        e.mem.set_u32(viewer + 0x18, handler);
        (viewer, handler)
    }
    const HANDLER: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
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
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const BUILDER_CONSTRUCTOR: u32 = 0x00de_3060;
    const BUILDER_SETUP: u32 = 0x00de_3050;
    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_4420;
    const ERROR_REPORTER: u32 = 0x0126_8360;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_STREAM_APPEND: u32 = 0x00cc_01c0;
    const STRING_STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
    const STRING_STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
    const ALLOCATOR: u32 = 0x0910_0000;
    const REPORTER: u32 = 0x0920_0000;
    fn display(e: &mut Engine, log: &Log, kind: u32, geometry: u32) -> u32 {
        let logging = logging_object(e, log, DISPLAY);
        let object = e.mem.alloc(0x60);
        let vtable = e.mem.u32(logging);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + 0x50, kind);
        e.mem.set_u32(object + 8, geometry);
        object
    }
    fn entry(e: &mut Engine, key: u32, ids: &[u32]) -> u32 {
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        for (index, id) in ids.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *id);
        }
        e.mem.set_u32(entry, key);
        e.mem.set_u32(entry + 4, data);
        e.mem.set_u32(entry + 8, ids.len() as u32);
        e.mem.set_u32(entry + 0xc, 8);
        entry
    }
    fn set_entries(e: &mut Engine, viewer: u32, entries: &[u32]) {
        let data = e.mem.alloc(0x20);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(viewer + 0x30, data);
        e.mem.set_u32(viewer + 0x34, entries.len() as u32);
    }
    const DISPLAY: u32 = 0x0930_0000;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn hkp_convex_radius_viewer_post_simulation_callback() {
        Diff::new(entry!(
            0x00d6_8970,
            group_ops::hkpconvexradiusviewer::hkp_convex_radius_viewer_post_simulation_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c9_1020])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (_stream, _records) = monitor(e, 0x100);
            let (viewer, _handler) = viewer(e, &log);

            let entities: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x100)).collect();
            let world = e.mem.alloc(0x40);
            let islands = e.mem.alloc(8);
            e.mem.set_u32(world + 0x28, islands);
            e.mem.set_u32(world + 0x2c, 2);
            for (island, members) in [&entities[..1], &entities[1..]].into_iter().enumerate() {
                let record = e.mem.alloc(0x60);
                let data = e.mem.alloc(8);
                for (index, member) in members.iter().enumerate() {
                    e.mem.set_u32(data + 4 * index as u32, *member);
                }
                e.mem.set_u32(record + 0x48, data);
                e.mem.set_u32(record + 0x4c, members.len() as u32);
                e.mem.set_u32(islands + 4 * island as u32, record);
            }
            e.register(GET_CURRENT_TIME, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            log_double(e, &log, APPROX_TRANSFORM_AT, 0);
            args![viewer + 0x2c, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_radius_viewer_entity_added_callback() {
        Diff::new(entry!(
            0x00d6_8c00,
            group_ops::hkpconvexradiusviewer::hkp_convex_radius_viewer_entity_added_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[
            0x00de_3050,
            0x00de_3060,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00c8_5750,
            0x00c9_0940,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            let (viewer, handler) = viewer(e, &log);
            let entity = e.mem.alloc(0x100);
            e.mem.set_u32(entity + 8, 0x20);
            e.mem.set_u32(entity + 0x10, 0x4321);
            let motion_type_5 = [5u8, 3];
            let ids = entry(e, 0x20, &[]);
            e.mem.set_u32(ids + 0xc, 0);
            set_entries(e, viewer, &[ids]);
            let this = viewer + 0x28;
            e.mem.set_u32(this - 0x10, handler);
            e.mem.set_u32(this + 0x14, 0xc3c3);
            e.mem.set_u32(this + 0x18, 0xc4c4);

            let good = display(e, &log, 1, 0);
            let bad = display(e, &log, 6, 0);
            let notes = Rc::clone(&log);
            e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
                notes
                    .borrow_mut()
                    .push((BUILD_DISPLAY_GEOMETRIES, a.to_vec()));
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, good);
                e.mem.set_u32(data + 4, bad);
                e.mem.set_u32(a[2], data);
                e.mem.set_u32(a[2] + 4, 2);
                e.mem.set_u32(a[2] + 8, 2);
                Ret::default()
            });
            for address in [
                BUILDER_SETUP,
                BUILDER_CONSTRUCTOR,
                STRING_STREAM_CONSTRUCTOR,
                STRING_STREAM_APPEND,
                STRING_STREAM_DESTRUCTOR,
            ] {
                log_double(e, &log, address, 0);
            }
            let reporter = logging_object(e, &log, REPORTER);
            e.mem.set_u32(ERROR_REPORTER, reporter);
            let router = e.mem.alloc(0x20);
            let allocator = logging_object(e, &log, ALLOCATOR);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            let notes = Rc::clone(&log);
            e.register_double(ARRAY_GROW, move |e, a| {
                notes.borrow_mut().push((ARRAY_GROW, a.to_vec()));
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let motion = motion_type_5[0];
            e.mem.set_u8(entity + 0xe8, motion);
            log.borrow_mut().clear();
            e.mem.set_u32(ids + 4, 0);
            e.mem.set_u32(ids + 8, 0);
            e.mem.set_u32(ids + 0xc, 0);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_radius_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_8e40,
            group_ops::hkpconvexradiusviewer::hkp_convex_radius_viewer_register_viewer()
        ))
        .goes_by_address(&[0x00dd_9380])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_TAG, TAG);
            let log = new_log();
            e.mem.set_u32(PROCESS_FACTORY, 0x6000);
            let notes = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                notes.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                Ret {
                    eax: 0x42,
                    ..Ret::default()
                }
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpconvexhull {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkgpConvexHull;
    use engine_typed::havok::{group_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const ONES_VECTOR: u32 = 0x010c_7170;
    const ZERO_VECTOR: u32 = 0x010c_7160;
    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }
    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn picks_the_row_of_the_largest_reciprocal() {
        Diff::new(entry!(
            0x00d7_56a0,
            group_ops::hkgpconvexhull::picks_the_row_of_the_largest_reciprocal(
                Ptr<HkgpConvexHull>,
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

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u8(imp + 0x1b4, 1);
            put_vec(e, ONES_VECTOR, [1.0; 4]);
            e.mem.set_u32(ZERO_VECTOR, 0);
            for lane in 0..3u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for row in 0..3u32 {
                put_vec(
                    e,
                    imp + 0x120 + 0x10 * row,
                    [row as f32 + 1.0, 0.5, 0.25, 9.0],
                );
            }
            put_vec(e, imp + 0x150, [1.0, 2.0, 3.0, 4.0]);
            let out = e.mem.alloc(0x10);

            let (vector, _row) = [
                ([1.0, 4.0, 2.0, 0.0], 0u32),
                ([4.0, 1.0, 2.0, 0.0], 1),
                ([2.0, 4.0, 1.0, 0.0], 2),
            ][0];
            put_vec(e, imp + 0x160, vector);
            args![hull, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_allocates_and_initialises_the_block {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;
    #[test]
    fn allocates_and_initialises_the_block() {
        Diff::new(entry!(0x00d8_7b90, group_ops::support_96_allocates_and_initialises_the_block::allocates_and_initialises_the_block() -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sizes = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&sizes);
        e.register_double(ALLOCATE_SLOT_DOUBLE, move |e, a| {
            log.borrow_mut().push(a[1]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });

args![].to_vec()
}).run().assert_same();
    }
}

mod hkpsolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x80);
        e.mem.set_f32(body + 8, 0.5);
        put(e, body + 0x10, [1.0, 2.0, 3.0, 4.0]);
        put(e, body + 0x20, [5.0, 6.0, 7.0, 8.0]);
        put(e, body + 0x40, [0.5, 0.5, 0.5, 0.5]);
        put(e, body + 0x50, [1.0, 1.0, 1.0, 1.0]);
        body
    }
    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn body_integration_follows_the_damping_byte() {
        Diff::new(entry!(
            0x00d8_92f0,
            group_ops::hkpsolver::body_integration_follows_the_damping_byte(Ptr, Ptr, Ptr, Ptr, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let gravity = e.mem.alloc(0x10);
            put(e, gravity, [0.0, -10.0, 0.0, 0.0]);
            let damping = e.mem.alloc(0x10);
            put(e, damping, [0.5, 0.25, 2.0, 1.0]);
            let input = e.mem.alloc(0x40);
            e.mem.set_f32(input + 0x30, 0.5);

            let first = body(e);
            args![first, damping, gravity, input, 0u8].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcpusplitsimulationislandjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const SPLIT_ISLAND: u32 = 0x00d9_42f0;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_split_simulation_island_job() {
        Diff::new(entry!(0x00d9_4340, group_ops::hkpcpusplitsimulationislandjob::hk_cpu_split_simulation_island_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d9_42f0,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, SPLIT_ISLAND, 0);
        let job = e.mem.alloc(0x30);
        e.mem.set_u32(job + 0x14, 0x111);
        e.mem.set_u32(job + 0x18, 0x2000);
args![0u32, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpuintegratemotionjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_ACCUMULATORS: u32 = 0x00d2_9bf0;
    pub(crate) const APPLY_FORCES_AND_STEP: u32 = 0x00d2_8a30;
    pub(crate) const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_integrate_motion_job() {
        Diff::new(entry!(0x00d9_43d0, group_ops::hkpcpuintegratemotionjob::hk_cpu_integrate_motion_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d2_9bf0,0x00d1_a330,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, APPLY_ACCUMULATORS, 0x66);
        log_double(e, &rig.log, APPLY_FORCES_AND_STEP, 0x77);
        log_double(e, &rig.log, ENTITY_BATCH_RECALC_AABB, 0);
        let state = e.mem.alloc(0x300);
        e.mem.set_u32(state + 0x78, 0x7777);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner, state);
        let set = e.mem.alloc(0x60);
        e.mem.set_u32(set + 0x30, 0x4000);
        e.mem.set_u32(set + 0x50, 0x5000);
        let job = e.mem.alloc(0x50);
        e.mem.set_u32(job + 0x18, set);
        e.mem.set_u16(job + 0x34, 3);
        e.mem.set_u16(job + 0x36, 2);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpusolveconstraintsjobs {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_GRAVITY: u32 = 0x00d8_9ed0;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
    fn owner(e: &mut Engine) -> (u32, u32) {
        let state = e.mem.alloc(0x300);
        e.mem.set_u32(state + 0x2f8, 0xab);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(owner, state);
        (owner, state)
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    const SOLVE_CONSTRAINTS_BY_THE_STEPS: u32 = 0x00d8_fb70;
    const INTEGRATE_VELOCITIES: u32 = 0x00d8_9f80;
    const EXPORT_IMPULSES_AND_RHS: u32 = 0x00df_0680;
    pub(crate) const ADD_JOB: u32 = 0x00d0_4b50;
    const SOLVE_CONSTRAINTS: u32 = 0x00d8_d030;
    #[test]
    fn hk_cpu_solve_apply_gravity_job() {
        Diff::new(entry!(0x00d9_44d0, group_ops::hkpcpusolveconstraintsjobs::hk_cpu_solve_apply_gravity_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d8_9ed0,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, APPLY_GRAVITY, 0);
        let (owner, _state) = owner(e);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x20, 0x21);
        e.mem.set_u32(job + 0x24, 0x22);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn zeroes_the_block_only_without_a_selector() {
        Diff::new(entry!(0x00d9_4570, group_ops::hkpcpusolveconstraintsjobs::zeroes_the_block_only_without_a_selector(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, SOLVE_CONSTRAINTS_BY_THE_STEPS, 0);
        let (owner, _state) = owner(e);
        let data = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_u32(data + 4 * word, 0xdead_beef);
        }
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 8, 0x81);
        e.mem.set_u32(block + 0xc, 0x82);
        e.mem.set_u32(block + 0x10, data);

        e.mem.set_u32(block + 0x18, 0x25);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x28, 0x28);
        e.mem.set_u32(job + 0x2c, block);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_cpu_solve_integrate_velocities_job() {
        Diff::new(entry!(0x00d9_4670, group_ops::hkpcpusolveconstraintsjobs::hk_cpu_solve_integrate_velocities_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d8_9f80,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        let (owner, _state) = owner(e);
        let log = rig.log.clone();
        e.register_double(INTEGRATE_VELOCITIES, move |e, a| {

            let mut words = a.to_vec();
            words.push(u32::from(e.mem.u8(a[4])));
            log.borrow_mut().push((INTEGRATE_VELOCITIES, words));
            e.mem.set_u8(a[4], 1);
            Ret::default()
        });
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x20, 0x21);
        e.mem.set_u32(job + 0x24, 0x22);
        e.mem.set_u32(job + 0x28, 0x23);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn exports_the_three_block_words() {
        Diff::new(entry!(0x00d9_4730, group_ops::hkpcpusolveconstraintsjobs::exports_the_three_block_words(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00df_0680,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, EXPORT_IMPULSES_AND_RHS, 0);
        let (owner, _state) = owner(e);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 8, 0x31);
        e.mem.set_u32(block + 0xc, 0x32);
        e.mem.set_u32(block + 0x10, 0x33);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x20, block);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_cpu_solve_constraints_job() {
        Diff::new(entry!(0x00d9_47e0, group_ops::hkpcpusolveconstraintsjobs::hk_cpu_solve_constraints_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d8_d030,0x00d0_4b50,0x00df_0680,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, SOLVE_CONSTRAINTS, 0);
        log_double(e, &rig.log, EXPORT_IMPULSES_AND_RHS, 0);
        let sink = rig.log.clone();
        e.register_double(ADD_JOB, move |e, a| {

            let mut words = a.to_vec();
            words.extend((0..16).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((ADD_JOB, words));
            Ret::default()
        });
        let (owner, _state) = owner(e);
        let area = e.mem.alloc(0x100);
        for word in 0..0x40 {
            e.mem.set_u32(area + 4 * word, 0xdead_beef);
        }
        let set = e.mem.alloc(0x80);
        e.mem.set_u32(set + 0x14, 0x4141);
        e.mem.set_u32(set + 0x30, 0x4343);
        e.mem.set_u32(set + 0x3c, 0x4444);
        e.mem.set_u32(set + 0x40, 0x4545);
        e.mem.set_u16(set + 0x54, 0x5454);
        e.mem.set_u32(set + 0x78, 0x7878);
        let job = e.mem.alloc(0x60);
        e.mem.set_u16(job + 0x10, 0x1010);
        e.mem.set_u32(job + 0x14, 0x1414);
        e.mem.set_u32(job + 0x18, set);
        e.mem.set_u32(job + 0x1c, 0x1c1c);
        e.mem.set_u32(job + 0x20, area);
        e.mem.set_u32(job + 0x28, 0x10);
        e.mem.set_u32(job + 0x2c, 0x20);
        e.mem.set_u32(job + 0x30, 0x40);

        e.mem.set_u32(job + 0x38, 5);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpubuildjacobiansjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_ATOMS_JACOBIAN: u32 = 0x00d6_f460;
    const BUILD_CONTACT_JACOBIAN: u32 = 0x00d7_2190;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
        stream: u32,
        records: u32,
    }
    fn builders(e: &mut Engine, rig: &JobRig) {
        for address in [BUILD_CONTACT_JACOBIAN, BUILD_ATOMS_JACOBIAN] {
            let sink = rig.log.clone();
            e.register_double(address, move |e, a| {
                let (input, cursor_cell) = if address == BUILD_CONTACT_JACOBIAN {
                    (a[1], a[3])
                } else {
                    (a[2], a[3])
                };
                let mut words = a.to_vec();
                for offset in [0x30, 0x34, 0x38, 0x3c, 0x60, 0x64, 0x6c, 0x70, 0x74] {
                    words.push(e.mem.u32(input + offset));
                }
                sink.borrow_mut().push((address, words));
                let cursor = e.mem.u32(cursor_cell);
                e.mem.set_u32(cursor_cell, cursor + 0x10);
                Ret::default()
            });
        }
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

    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_build_jacobians_job() {
        Diff::new(entry!(0x00d9_4a80, group_ops::hkpcpubuildjacobiansjob::hk_cpu_build_jacobians_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d7_2190,0x00d6_f460,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        builders(e, &rig);
        let owner = e.mem.alloc(0x100);
        for word in 0..0x20 {
            e.mem.set_u32(owner + 0x10 + 4 * word, 0x100 + word);
        }
        let output = e.mem.alloc(0x100);
        e.mem.set_f32(output + 0x20, 1.0);
        let contact = e.mem.alloc(0x10);
        e.mem.set_u16(contact, 0x16);
        let other = e.mem.alloc(0x10);
        e.mem.set_u16(other, 0x0b);
        let block = e.mem.alloc(0x80);
        e.mem.set_u32(block, 1);
        e.mem.set_u32(block + 8, 0x1000);
        e.mem.set_u32(block + 0xc, output);
        e.mem.set_u32(block + 0x10, output + 0x80);
        e.mem.set_u32(block + 0x14, 2);
        for (slot, atoms) in [contact, other].into_iter().enumerate() {
            let record = block + 0x18 + 0x1c * slot as u32;
            e.mem.set_u32(record, atoms);
            e.mem.set_u32(record + 4, 0x40 + slot as u32);
            e.mem.set_u32(record + 8, 0x50 + slot as u32);
            e.mem.set_u32(record + 0xc, 0x60 + slot as u32);
            e.mem.set_u32(record + 0x10, 0x70 + slot as u32);
            e.mem.set_u16(record + 0x14, 0x14 + slot as u16);
            e.mem.set_u16(record + 0x18, 1 + slot as u16);
            e.mem.set_u16(record + 0x1a, 3 + slot as u16);
        }
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x20, block);
        e.mem.set_u8(job + 0x28, 1);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpufirejacobiansetupcallbackjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
        e.mem.set_u32(stream + 0xc, records + room);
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_fire_jacobian_setup_callback_job() {
        Diff::new(entry!(0x00d9_4c40, group_ops::hkpcpufirejacobiansetupcallbackjob::hk_cpu_fire_jacobian_setup_callback_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let _rig = JobRig {
                log,
                stream,
                records,
            };
        let owner = e.mem.alloc(0x100);
        let set = e.mem.alloc(0x80);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x18, set);
args![owner, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpubuildaccumulatorsjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_FORCES_AND_BUILD_ACCUMULATORS: u32 = 0x00d2_9830;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_build_accumulators_job() {
        Diff::new(entry!(0x00d9_4df0, group_ops::hkpcpubuildaccumulatorsjob::hk_cpu_build_accumulators_job(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00d2_9830,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        log_double(e, &rig.log, APPLY_FORCES_AND_BUILD_ACCUMULATORS, 0);
        let set = e.mem.alloc(0x40);
        e.mem.set_u32(set + 0x30, 0x4000);
        let job = e.mem.alloc(0x40);
        e.mem.set_u32(job + 0x18, set);
        e.mem.set_u32(job + 0x20, 0x5000);
        e.mem.set_u16(job + 0x24, 2);
        e.mem.set_u16(job + 0x26, 5);
args![0x1000u32, 0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpendofstepcallbackutil {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_SWAP: u32 = 0x00d9_ec10;
    const CALLBACK_FLAGS_OWNER: u32 = 0x00cf_3dd0;
    const ENTRIES_EQUAL: u32 = 0x00d9_e2b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ALLOCATOR: u32 = 0x0900_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        stream: u32,
        records: u32,
        allocator: u32,
        vtable: u32,
    }
    const VIEW_CALL: u32 = 0x0900_1000;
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
    fn object(e: &mut Engine, rig: &Rig, hi: u32, lo: u32, flags: u8) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, rig.vtable);
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x3c, block);
        for (at, value) in [(0x58, hi), (0x5c, lo)] {
            let part = e.mem.alloc(0xe0);
            e.mem.set_u32(part + 0xd4, value);
            e.mem.set_u32(object + at, part);
        }
        let owner = e.mem.alloc(0x40);
        e.mem.set_u8(owner + 0x26, flags);
        e.mem.set_u32(object + 0x70, owner);
        let group = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0x30, group);
        e.mem.set_u32(object + 0x14, 0x111);
        e.mem.set_u32(object + 0x18, 0x222);
        object
    }

    fn walker(e: &mut Engine, rig: &Rig, entry_flags: &[u8], group_flag: u8) -> (u32, u32, u32) {
        let object = object(e, rig, 0, 0, 0);
        let block = e.mem.alloc(0x100);
        e.mem.set_u16(block + 4, entry_flags.len() as u16);
        e.mem.set_u16(block + 6, 2);
        e.mem.set_u8(block + 0xa, 0x10);
        for (index, flags) in entry_flags.iter().enumerate() {
            e.mem
                .set_u8(block + 0x70 + 0x10 * index as u32 + 0xf, *flags);
        }
        e.mem.set_u32(object + 0x3c, block);
        let group = e.mem.u32(object + 0x30);
        e.mem.set_u8(group + 0x12, group_flag);
        let callback = e.mem.alloc(0x10);
        let callback_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(callback, callback_vtable);
        e.mem.set_u32(callback_vtable, CALLBACK);
        let sink = rig.log.clone();
        e.register_double(CALLBACK, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend((0..13).map(|word| e.mem.u32(a[1] + 4 * word)));
            sink.borrow_mut().push((CALLBACK, logged));
            Ret::default()
        });
        (object, block, callback)
    }
    const CALLBACK: u32 = 0x0900_2000;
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
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    fn array(e: &mut Engine, words: &[u32], element_words: u32) -> u32 {
        let at = e.mem.alloc(0xc);
        array_at(e, at, words, element_words)
    }
    fn array_at(e: &mut Engine, at: u32, words: &[u32], element_words: u32) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *word);
        }
        let count = words.len() as u32 / element_words;
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, count);
        at
    }

    #[test]
    fn calls_back_for_the_flagged_entries() {
        Diff::new(entry!(
            0x00d9_e2e0,
            group_ops::hkpendofstepcallbackutil::calls_back_for_the_flagged_entries(Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig {
                log,
                stream,
                records,
                allocator,
                vtable,
            };
            let (object, _block, callback) = walker(e, &rig, &[1, 0, 1], 0);
            args![object, callback, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn drops_the_matching_16_byte_entries() {
        Diff::new(entry!(
            0x00d9_e4a0,
            group_ops::hkpendofstepcallbackutil::drops_the_matching_16_byte_entries(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_e2b0, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig {
                log,
                stream,
                records,
                allocator,
                vtable,
            };
            log_double(e, &rig.log, ARRAY_RESERVE, 0);
            let entries = array(e, &[1, 1, 1, 2, 2, 2, 3, 3, 3], 3);
            let items = array(e, &[2, 2, 2, 90, 7, 7, 7, 80, 3, 3, 3, 60, 9, 9, 9, 50], 4);
            let _old_data = e.mem.u32(items);
            args![entries, items].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn drops_the_matching_12_byte_entries() {
        Diff::new(entry!(
            0x00d9_e680,
            group_ops::hkpendofstepcallbackutil::drops_the_matching_12_byte_entries(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_e2b0, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let _rig = Rig {
                log,
                stream,
                records,
                allocator,
                vtable,
            };
            let entries = array(e, &[1, 1, 1, 2, 2, 2], 3);
            let items = array(e, &[2, 2, 2, 5, 5, 5], 3);
            let _old_data = e.mem.u32(items);
            args![entries, items].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn merges_by_key() {
        Diff::new(entry!(
            0x00d9_e8b0,
            group_ops::hkpendofstepcallbackutil::merges_by_key(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d9_ec10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let shift: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            let allocator = logging_object(e, &log, ALLOCATOR);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(ALLOCATOR + 0xc, move |e, a| {
                let cell = e.mem.u32(a[1]);
                let block = e.mem.alloc(cell.max(4));
                e.mem.set_u32(a[1], cell >> shift);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(ARRAY_SWAP, move |e, a| {
                sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
                for word in 0..3 {
                    let first = e.mem.u32(a[0] + 4 * word);
                    let second = e.mem.u32(a[1] + 4 * word);
                    e.mem.set_u32(a[0] + 4 * word, second);
                    e.mem.set_u32(a[1] + 4 * word, first);
                }
                Ret::default()
            });
            let sink = log.clone();
            e.register_double(ENTRIES_EQUAL, move |e, a| {
                sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
                let same =
                    (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
                e.mem.set_u8(a[1], u8::from(same));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(VIEW_CALL, move |_, a| {
                sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let sink = log.clone();
            e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
                sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
                Ret {
                    eax: e.mem.u32(a[0] + 0x70),
                    ..Ret::default()
                }
            });
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(vtable + 0x40, VIEW_CALL);
            let rig = Rig {
                log,
                stream,
                records,
                allocator,
                vtable,
            };
            let a1 = object(e, &rig, 1, 5, 0);
            let a2 = object(e, &rig, 3, 0, 0);
            let b1 = object(e, &rig, 1, 2, 0);
            let b2 = object(e, &rig, 1, 5, 0);
            let b3 = object(e, &rig, 4, 0, 0);
            let b4 = object(e, &rig, 0, 9, 0);
            let first = array(e, &[a1, 11, 12, 13, a2, 21, 22, 23], 4);
            let second = array(e, &[b4, 41, 42, b1, 11, 12, b2, 21, 22, b3, 31, 32], 3);
            let _old_data = e.mem.u32(second);
            args![first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_end_of_step_callback_util_post_simulation_callback() {
        Diff::new(entry!(0x00d9_ea80, group_ops::hkpendofstepcallbackutil::hkp_end_of_step_callback_util_post_simulation_callback(Ptr, u32))).goes_by_address(&[0x00d9_e4a0,0x00d9_e680,0x00c8_5750,0x00c9_08c0,0x00cf_3dd0,0x00d9_e2e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let shift: u32 = 0;

        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        let allocator = logging_object(e, &log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR + 0xc, move |e, a| {
            let cell = e.mem.u32(a[1]);
            let block = e.mem.alloc(cell.max(4));
            e.mem.set_u32(a[1], cell >> shift);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(ARRAY_SWAP, move |e, a| {
            sink.borrow_mut().push((ARRAY_SWAP, a.to_vec()));
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        let sink = log.clone();
        e.register_double(ENTRIES_EQUAL, move |e, a| {
            sink.borrow_mut().push((ENTRIES_EQUAL, a.to_vec()));
            let same = (0..3).all(|word| e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[2] + 4 * word));
            e.mem.set_u8(a[1], u8::from(same));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(VIEW_CALL, move |_, a| {
            sink.borrow_mut().push((VIEW_CALL, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let sink = log.clone();
        e.register_double(CALLBACK_FLAGS_OWNER, move |e, a| {
            sink.borrow_mut().push((CALLBACK_FLAGS_OWNER, a.to_vec()));
            Ret {
                eax: e.mem.u32(a[0] + 0x70),
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, VIEW_CALL);
        let rig = Rig {
                log,
                stream,
                records,
                allocator,
                vtable,
            };
        let callback = e.mem.alloc(0x10);
        let callback_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(callback, callback_vtable);
        e.mem.set_u32(callback_vtable, CALLBACK);
        let sink = rig.log.clone();
        e.register_double(CALLBACK, move |e, a| {
            sink.borrow_mut()
                .push((CALLBACK, vec![a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 0xc)]));
            Ret::default()
        });
        let sink = rig.log.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let used = e.mem.u32(a[1] + 4) * a[3];
            let block = e.mem.alloc(a[2] * a[3]);
            let old = e.mem.u32(a[1]);
            for word in 0..used / 4 {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(block + 4 * word, value);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let first = object(e, &rig, 1, 1, 4);
        let second = object(e, &rig, 2, 2, 0);
        let third = object(e, &rig, 3, 3, 8);

        let block = e.mem.alloc(0x100);
        e.mem.set_u16(block + 4, 1);
        e.mem.set_u16(block + 6, 0);
        e.mem.set_u8(block + 0xa, 0x10);
        e.mem.set_u8(block + 0x30 + 0xf, 1);
        e.mem.set_u32(first + 0x3c, block);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 4, 5);
        e.mem.set_u8(this + 8, 0);
        array_at(e, this + 0xc, &[first, callback, 0x32], 3);
        array_at(
            e,
            this + 0x18,
            &[second, 0x41, 0x42, 0xdead, third, 0x51, 0x52, 0xbeef],
            4,
        );
        array_at(e, this + 0x24, &[second, 0x41, 0x42], 3);
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkclassenum {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkClassEnum;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn make_enum(
        e: &mut Engine,
        name: &[u8],
        items: &[(u32, &[u8])],
    ) -> (Ptr<HkClassEnum>, Vec<u32>) {
        let this: Ptr<HkClassEnum> = e.new_object();
        let enum_name = e.mem.alloc(32);
        e.mem.set_cstr(enum_name, name);
        e.set(this, HkClassEnum::m_name, Ptr::new(enum_name));
        let table = e.mem.alloc(8 * items.len().max(1) as u32);
        let mut names = vec![];
        for (index, (value, text)) in items.iter().enumerate() {
            let string = e.mem.alloc(32);
            e.mem.set_cstr(string, text);
            e.mem.set_u32(table + 8 * index as u32, *value);
            e.mem.set_u32(table + 8 * index as u32 + 4, string);
            names.push(string);
        }
        e.set(this, HkClassEnum::m_items, Ptr::new(table));
        e.set(this, HkClassEnum::m_numItems, items.len() as i32);
        (this, names)
    }
    const STR_CASECMP: u32 = 0x00cb_0fe0;
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;
    const ARCHIVE_WRITE32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const STR_LEN: u32 = 0x00cb_10d0;
    fn double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn install_archive(e: &mut Engine) -> crate::Observations<(String, u32)> {
        let written = Rc::new(RefCell::new(Vec::new()));
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(ARCHIVE_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let raw = Rc::clone(&written);
        e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
            let text = String::from_utf8(e.mem.cstr(a[1])[..a[2] as usize].to_vec()).unwrap();
            assert_eq!(text.len() as u32, a[2]);
            raw.borrow_mut().push((format!("raw:{text}"), a[2]));
            Ret::default()
        });
        let words = Rc::clone(&written);
        e.register_double(ARCHIVE_WRITE32, move |_, a| {
            words.borrow_mut().push(("w32".to_string(), a[1]));
            Ret::default()
        });
        e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
        written
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const CRC_WRITER_CONSTRUCT: u32 = 0x00db_7870;
    const CRC_WRITER_RESULT: u32 = 0x00db_7860;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    fn install_growth(e: &mut Engine, log: &Log) -> u32 {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        double(e, log, MEMORY_ROUTER, router);
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let buffer = e.mem.alloc(16);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        allocator
    }
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn hk_class_enum_get_name_of_value() {
        Diff::new(entry!(
            0x00db_7570,
            group_ops::hkclassenum::hk_class_enum_get_name_of_value(
                Ptr<HkClassEnum>,
                u32,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _names) = make_enum(e, b"E", &[(1, b"A"), (2, b"B"), (2, b"C")]);
            let out = e.mem.alloc(4);
            args![this, 2u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_enum_get_value_of_name() {
        Diff::new(entry!(
            0x00db_75b0,
            group_ops::hkclassenum::hk_class_enum_get_value_of_name(
                Ptr<HkClassEnum>,
                u32,
                u32,
            ) -> u32
        ))
        .goes_by_address(&[0x00cb_0fe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, names) = make_enum(e, b"E", &[(10, b"A"), (20, b"B"), (30, b"C")]);
            let second = names[1];
            let seen = Rc::clone(&log);
            e.register_double(STR_CASECMP, move |_, a| {
                seen.borrow_mut().push((STR_CASECMP, a.to_vec()));
                Ret {
                    eax: u32::from(a[1] != second),
                    ..Ret::default()
                }
            });
            let out = e.mem.alloc(4);
            let probe = 0x1234_5678;
            args![this, probe, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_enum_write_signature() {
        Diff::new(entry!(
            0x00db_7600,
            group_ops::hkclassenum::hk_class_enum_write_signature(Ptr<HkClassEnum>, u32)
        ))
        .goes_by_address(&[0x00d6_0830, 0x00cb_10d0, 0x00d6_07b0, 0x00d6_0590])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _written = install_archive(e);
            double(e, &log, ARCHIVE_CONSTRUCT, 0);
            let (this, _) = make_enum(e, b"Mode", &[(1, b"On"), (5, b"Off")]);
            let writer = 0x0abc_0000;
            args![this, writer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_signature_crc_is_the_writer_result_after_writing_the_signature() {
        Diff::new(entry!(0x00db_76c0, group_ops::hkclassenum::the_signature_crc_is_the_writer_result_after_writing_the_signature(Ptr<HkClassEnum>) -> u32)).goes_by_address(&[0x00db_7870,0x00db_7600,0x00db_7860]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let _written = install_archive(e);
        double(e, &log, CRC_WRITER_CONSTRUCT, 0);
        double(e, &log, CRC_WRITER_RESULT, 0xdead_beef);
        let (this, _) = make_enum(e, b"E", &[(3, b"X")]);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_class_enum_decompose_flags() {
        Diff::new(entry!(
            0x00db_76f0,
            group_ops::hkclassenum::hk_class_enum_decompose_flags(
                Ptr<HkClassEnum>,
                u32,
                u32,
                u32,
            ) -> bool
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _allocator = install_growth(e, &log);
            let (this, _names) = make_enum(
                e,
                b"Flags",
                &[(1, b"One"), (2, b"Two"), (4, b"Four"), (6, b"SixOnly")],
            );
            let array = e.mem.alloc(12);
            e.mem.set_u32(array + 4, 9);
            let rest = e.mem.alloc(4);
            args![this, 0x17u32, array, rest].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkbinarypackfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_SIGNATURE: u32 = 0x00d4_7690;
    const CRT_MEM_SET: u32 = 0x00ec_61c0;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const STRING_COPY_N: u32 = 0x00cb_10b0;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn crt_doubles(e: &mut Engine) {
        for address in [MEM_SET, CRT_MEM_SET] {
            e.register_double(address, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_COPY_N, |e, a| {
            let text = e.mem.cstr(a[1]);
            for i in 0..a[2] {
                let byte = text.get(i as usize).copied().unwrap_or(0);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
    }
    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }
    fn record_writes(e: &mut Engine) -> Writes {
        let writes: Writes = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&writes);
        e.register_double(SLOT_WRITE, move |e, a| {
            log.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        writes
    }
    fn stream(e: &mut Engine, position: u32) -> u32 {
        nothing(
            e,
            &[
                SLOT_IS_OK,
                SLOT_WRITE,
                SLOT_FLUSH,
                SLOT_SUPPORTED,
                SLOT_SEEK,
            ],
        );
        answer(e, SLOT_TELL, position);
        object_with_slots(
            e,
            &[
                (0xc, SLOT_IS_OK),
                (0x10, SLOT_WRITE),
                (0x14, SLOT_FLUSH),
                (0x18, SLOT_SUPPORTED),
                (0x1c, SLOT_SEEK),
                (0x20, SLOT_TELL),
            ],
        )
    }
    const SLOT_FLUSH: u32 = 0x0900_0014;
    const SLOT_IS_OK: u32 = 0x0900_000c;
    const SLOT_SEEK: u32 = 0x0900_001c;
    const SLOT_SUPPORTED: u32 = 0x0900_0018;
    const SLOT_TELL: u32 = 0x0900_0020;
    const SLOT_WRITE: u32 = 0x0900_0010;
    type Writes = Rc<RefCell<Vec<Vec<u8>>>>;
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;
    const VERSION_TEXT: u32 = 0x00db_da20;
    const SLOT_WRITE_OBJECT: u32 = 0x0900_0030;
    #[test]
    fn write_class_name() {
        Diff::new(entry!(
            0x00db_c6f0,
            group_ops::hkbinarypackfilewriter::write_class_name(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00d4_7690, 0x00d4_6d40, 0x00cb_10d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let swap = [0u8, 1][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crt_doubles(e);
            let stream = stream(e, 100);
            let _writes = record_writes(e);
            answer(e, CLASS_GET_SIGNATURE, 0x1122_3344);
            let name = e.mem.alloc(8);
            e.mem.set_cstr(name, b"hkFoo");
            answer(e, CLASS_GET_NAME, name);
            nothing(e, &[STRING_MAP_INSERT]);
            let context = e.mem.alloc(0x50);
            e.mem.set_u32(context + 0x1c, stream);
            e.mem.set_u8(context + 0x4c, swap);
            args![0u32, context, 0x5000u32, 40u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_file_header() {
        Diff::new(entry!(
            0x00db_c860,
            group_ops::hkbinarypackfilewriter::save_file_header(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_1280, 0x00cb_1260, 0x00db_da20, 0x00e0_28e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let version = [0u32, 1][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crt_doubles(e);
            let seen: Writes = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let writer = object_with_slots(e, &[(0xc, SLOT_WRITE_OBJECT)]);
            e.register_double(SLOT_WRITE_OBJECT, move |e, a| {
                log.borrow_mut().push(e.mem.bytes(a[2], 0x40));
                log.borrow_mut().push(e.mem.bytes(a[4], 0x34));
                Ret::default()
            });
            nothing(e, &[RELOCATION_INFO_DESTRUCT]);
            e.register_double(VERSION_TEXT, |e, a| {
                e.mem.set_cstr(a[0], b"default");
                Ret::default()
            });
            let options = e.mem.alloc(0x20);
            e.mem.set_u32(options, 0x1234_5678);
            e.mem.write(options + 4, &[4, 1, 0, 1]);
            let text = e.mem.alloc(32);
            e.mem.set_cstr(text, b"abcdefghijklmnopqrst");
            e.mem
                .set_u32(options + 0xc, if version == 0 { 0 } else { text });
            args![options, writer, 0x7777u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_runs_the_callee_unless_the_object_is_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    const IS_DEGENERATE: u32 = 0x00ce_b8d0;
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
    const GET_TRIANGLE_DOUBLE: u32 = 0x0073_0010;
    const NEXT_KEY_DOUBLE: u32 = 0x0073_0020;
    fn put_subpart(e: &mut Engine, at: u32, fields: &[(u32, u32)]) {
        for &(offset, value) in fields {
            e.mem.set_u32(at + offset, value);
        }
    }
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn shifting_transform(e: &mut Engine) {
        e.register(SET_TRANSFORMED_POS, |e, a| {
            let v = load_vec4(e, a[2]);
            store_vec4(e, a[0], [v[0] + 1.0, v[1] + 1.0, v[2] + 1.0, v[3]]);
            Ret::default()
        });
    }
    fn vec3(e: &mut Engine, lanes: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, v) in lanes.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, v);
        }
        at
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
    fn triangle_mesh(e: &mut Engine, wide: bool) -> (u32, u32) {
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38);
        let vertices = e.mem.alloc(0x40);
        let triangles = e.mem.alloc(0x40);
        for (i, v) in [1.0f32, 1.0, 1.0, 2.0, 2.0, 2.0, 4.0, 4.0, 4.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(vertices + 4 * i as u32, v);
        }

        let indices = [0u32, 1, 2, 2, 0, 1];
        for (i, v) in indices.into_iter().enumerate() {
            if wide {
                e.mem.set_u32(triangles + 4 * i as u32, v);
            } else {
                e.mem.set_u16(triangles + 2 * i as u32, v as u16);
            }
        }
        put_subpart(
            e,
            subparts,
            &[
                (0, vertices),
                (4, 12),
                (0xc, triangles),
                (0x14, if wide { 12 } else { 6 }),
                (0x18, 0),
                (0x1c, 2),
                (0x34, 1),
            ],
        );
        e.mem.set_u8(subparts + 0x10, u8::from(!wide));
        e.mem.set_u32(this + 0x20, 1);
        e.mem.set_u32(this + 0x24, subparts);
        for (i, v) in [2.0f32, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(this + 0x10 + 4 * i as u32, v);
        }
        e.mem.set_f32(this + 0x40, 0.5);
        e.mem.set_u8(this + 0x3c, 9);
        (this, subparts)
    }
    #[test]
    fn runs_the_callee_unless_the_object_is_null() {
        Diff::new(entry!(0x00dc_cae0, group_ops::support_98_runs_the_callee_unless_the_object_is_null::runs_the_callee_unless_the_object_is_null(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00cb_0a70, |_, _| Ret::default());
        let _object = e.mem.alloc(0x40);

args![0u32, 7u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hands_the_object_to_the_callee() {
        Diff::new(entry!(0x00dc_cb10, group_ops::support_98_runs_the_callee_unless_the_object_is_null::hands_the_object_to_the_callee(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00cb_0c00, |_, _| Ret {
            eax: 0x55,
            ..Ret::default()
        });
        let object = e.mem.alloc(0x40);

args![object].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_welding_value_is_stored_at_the_triangles_slot() {
        Diff::new(entry!(0x00dc_cb70, group_ops::support_98_runs_the_callee_unless_the_object_is_null::a_welding_value_is_stored_at_the_triangles_slot(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let this = e.mem.alloc(0x50);
        let subparts = e.mem.alloc(2 * 0x38);
        let welding = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x30, 2);
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x40, welding);
        e.mem.set_u32(subparts + 0x38 + 0x34, 5);
        let key = (1u32 << 30) | 3;
args![this, key, 0xabcd_1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_first_triangle_is_checked_only_when_there_are_subparts() {
        Diff::new(entry!(0x00dc_cbc0, group_ops::support_98_runs_the_callee_unless_the_object_is_null::the_first_triangle_is_checked_only_when_there_are_subparts(u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _) = mesh_with_triangles(e, |_| false);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_table_word_is_answered_through_the_interface() {
        Diff::new(entry!(0x00dc_cd00, group_ops::support_98_runs_the_callee_unless_the_object_is_null::a_table_word_is_answered_through_the_interface(u32, u32) -> u32)).goes_by_address(&[0x00dc_d410]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let object = e.mem.alloc(0x50);
        let subparts = e.mem.alloc(2 * 0x38);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(object + 0x30, 1);
        e.mem.set_u32(object + 0x34, subparts);
        put_subpart(e, subparts + 0x38, &[(0x28, table), (0x2c, 8)]);
        e.mem.set_u32(table + 8 * 2, 0xfeed);
        e.register_double(0x00dc_d410, |_, a| Ret {
            eax: if a[1] == 0x8000_0000 { 2 } else { 0xffff_ffff },
            ..Ret::default()
        });
args![object + 0x10, 0x8000_0000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_vertex_is_scaled_transformed_and_merged_into_the_bounds() {
        Diff::new(entry!(0x00dc_cd50, group_ops::support_98_runs_the_callee_unless_the_object_is_null::a_vertex_is_scaled_transformed_and_merged_into_the_bounds(u32, u32, u32, u32))).goes_by_address(&[0x00c7_f640]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        shifting_transform(e);
        let vertex = vec3(e, [1.0, 2.0, 3.0]);
        let scale = vec3(e, [2.0, 2.0, 2.0]);
        let bounds = e.mem.alloc(0x20);
        store_vec4(e, bounds, [5.0, 5.0, 5.0, 5.0]);
        store_vec4(e, bounds + 0x10, [0.0, 0.0, 0.0, 0.0]);
args![vertex, scale, bounds, 0x1111u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_bounding_box_covers_every_triangle_and_the_margin() {
        Diff::new(entry!(0x00dc_cdd0, group_ops::support_98_runs_the_callee_unless_the_object_is_null::the_bounding_box_covers_every_triangle_and_the_margin(u32, u32, f32, u32))).goes_by_address(&[0x00dc_cd50]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        shifting_transform(e);
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38);
        let vertices = e.mem.alloc(0x30);
        let triangles = e.mem.alloc(0x10);

        for (i, v) in [0.0f32, 0.0, 0.0, 1.0, 2.0, 3.0, -1.0, 0.0, 5.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(vertices + 4 * i as u32, v);
        }
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(triangles + 2 * i as u32, v);
        }
        put_subpart(
            e,
            subparts,
            &[
                (0, vertices),
                (4, 12),
                (0xc, triangles),
                (0x14, 6),
                (0x1c, 1),
            ],
        );
        e.mem.set_u8(subparts + 0x10, 1);
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x38, 1);
        for i in 0..3 {
            e.mem.set_f32(this + 0x20 + 4 * i, 1.0);
        }
        e.mem.set_f32(this + 0x50, 0.5);
        let out = e.mem.alloc(0x20);
args![this, 0x2222u32, 0.25f32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_scale_vector_is_copied() {
        Diff::new(entry!(0x00dc_cf40, group_ops::support_98_runs_the_callee_unless_the_object_is_null::the_scale_vector_is_copied(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let this = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(source + 4 * i, 0x100 + i);
        }
args![this, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_child_shape_answers_the_buffer() {
        Diff::new(entry!(0x00dc_cf60, group_ops::support_98_runs_the_callee_unless_the_object_is_null::the_child_shape_answers_the_buffer(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x011b_2000, 0x0104_d000, 0x0104_e000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(DEGENERATE_TOLERANCE, 1e-7);

        let (this, _) = triangle_mesh(e, true);
        let result = e.mem.alloc(0x60);

args![this, 1u32, result].to_vec()
}).run().assert_same();
    }
}

mod hkpsavecontactpointsutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const PROCESSES: [u32; 9] = [
        0x00d3_fe90,
        0x00d3_9390,
        0x00d4_1a30,
        0x00d4_0d80,
        0x00d3_2cd0,
        0x00da_6eb0,
        0x00d2_d890,
        0x00d3_5770,
        0x00d3_65d0,
    ];
    fn context_with_agent(e: &mut Engine, slot: u8, process: u32) -> u32 {
        let table = e.mem.alloc(0x2000);
        e.mem
            .set_u32(table + 0x16dc + 0x50 * u32::from(slot), process);
        let context = e.mem.alloc(8);
        e.mem.set_u32(context, table);
        context
    }
    fn entry_of(e: &mut Engine, kind: u8, slot: u8, size: u8) -> u32 {
        let entry = e.mem.alloc(0x80);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, slot);
        e.mem.set_u8(entry + 3, size);
        entry
    }
    #[test]
    fn hkp_save_contact_points_util_destroy_old_entry() {
        Diff::new(entry!(0x00dc_d6a0, group_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_destroy_old_entry(u32, Ptr, u32, u32, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let context = context_with_agent(e, 2, PROCESSES[3]);
        let kind = [0u8, 1, 3, 5, 6, 12][0];
            let entry = entry_of(e, kind, 2, 0);
args![4u32, context, 0u32, 0u32, entry].to_vec()
}).run().assert_same();
    }
}

mod hkp1dbilateralconstraintbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const AXES: u32 = 0x0126_8370;
    const HEADER_ADDEND: u32 = 0x010c_9300;
    type Lanes = [f32; 4];
    const ONES: u32 = 0x010e_c7f0;
    fn store(e: &mut Engine, address: u32, lanes: Lanes) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }
    fn atoms(e: &mut Engine, rows: [Lanes; 3]) -> u32 {
        let atoms = e.mem.alloc(0x40);
        for (i, row) in rows.iter().enumerate() {
            store(e, atoms + 0x10 * i as u32, *row);
        }
        atoms
    }
    fn cursor(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x100);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, buffer);
        (cursor, buffer)
    }
    fn data(e: &mut Engine, at_20: f32, at_24: f32) -> u32 {
        let first = body(e, [1.0, 0.0, 0.0], [1.0, 1.0, 1.0, 2.0]);
        let second = body(e, [0.0, 2.0, 0.0], [1.0, 1.0, 1.0, 3.0]);
        let data = e.mem.alloc(0x40);
        e.mem.set_f32(data + 0x20, at_20);
        e.mem.set_f32(data + 0x24, at_24);
        e.mem.set_u32(data + 0x30, first);
        e.mem.set_u32(data + 0x34, second);
        data
    }
    fn body(e: &mut Engine, position: [f32; 3], mass: Lanes) -> u32 {
        let body = e.mem.alloc(0x80);
        store(e, body + 0x30, mass);
        store(e, body + 0x40, [position[0], position[1], position[2], 0.0]);
        store(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }
    #[test]
    fn hk1d_linear_friction_build_jacobian() {
        Diff::new(entry!(
            0x00dc_f100,
            group_ops::hkp1dbilateralconstraintbuildjacobian::hk1d_linear_friction_build_jacobian(
                u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let data = data(e, 0.5, 4.0);
            e.mem.set_f32(data + 4, 6.0);
            let atoms = atoms(e, [[0.0; 4], [0.0, 0.0, 1.0, 0.0], [0.0; 4]]);

            let pointed = e.mem.alloc(0x10);
            e.mem.set_f32(pointed + 4, 3.0);
            e.mem.set_f32(atoms + 0x20, 2.0);
            e.mem.set_u32(atoms + 0x24, pointed);
            args![atoms, data, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_six_words_are_copied_to_the_two_offsets {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    fn source(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for i in 0..8 {
            e.mem.set_u32(at + 4 * i, 0x10 + i);
        }
        at
    }
    #[test]
    fn six_words_are_copied_to_the_two_offsets() {
        Diff::new(entry!(0x00dd_4b10, group_ops::support_98_six_words_are_copied_to_the_two_offsets::six_words_are_copied_to_the_two_offsets(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let src = source(e);
        let this = e.mem.alloc(0x60);
args![this, src].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const DETERMINANT_TOLERANCE: u32 = 0x0104_da4c;
    const FACING_LIMIT: u32 = 0x0109_afc4;
    const FAR_DISTANCE: u32 = 0x010b_9be8;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NEGATIVE_ZERO: u32 = 0x010c_4990;
    const PAIR_DOT_LIMIT: u32 = 0x0106_b9e8;
    const QUICK_SORT: u32 = 0x00dd_7d00;
    const SIDE_TOLERANCE: u32 = 0x010c_8440;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    const TIE_TOLERANCE: u32 = 0x0103_2980;
    const WINDOW: u32 = 0x0101_6408;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    const CONTAINER_FREE: u32 = 0x0076_0100;
    const HEAP_ALLOCATE: u32 = 0x0076_1100;
    const HEAP_FREE: u32 = 0x0076_1200;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    fn array(e: &mut Engine, data: u32, count: u32, capacity: u32) -> u32 {
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, capacity);
        at
    }
    fn plane_array(e: &mut Engine, planes: &[Vec4]) -> u32 {
        let data = e.mem.alloc(16 * planes.len() as u32 + 16);
        for (i, p) in planes.iter().enumerate() {
            store_vec4(e, data + 16 * i as u32, *p);
        }
        array(e, data, planes.len() as u32, planes.len() as u32)
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const CUBE: [Vec4; 6] = [
        [1.0, 0.0, 0.0, -1.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, -1.0],
        [0.0, -1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, -1.0],
        [0.0, 0.0, -1.0, 0.0],
    ];
    fn record_array(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(8 * 0x20);
        array(e, data, 0, 8)
    }
    fn vectors_array(e: &mut Engine, list: &[Vec4], capacity: u32) -> u32 {
        let data = e
            .mem
            .alloc(16 * list.len().max(capacity as usize).max(1) as u32);
        for (i, v) in list.iter().enumerate() {
            store_vec4(e, data + 16 * i as u32, *v);
        }
        array(e, data, list.len() as u32, capacity)
    }
    fn edge(e: &mut Engine, i1: u32, i2: u32, point: Vec4, direction: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        let vertex = e.mem.alloc(0x20);
        store_vec4(e, vertex, point);
        e.mem.set_u32(at, i1);
        e.mem.set_u32(at + 4, i2);
        e.mem.set_u32(at + 8, vertex);
        store_vec4(e, at + 0x10, direction);
        at
    }
    fn keyed_object(e: &mut Engine, keys: &[u32]) -> u32 {
        let this = e.mem.alloc(0x10);
        let key_data = e.mem.alloc(4 * keys.len() as u32 + 4);
        let records = e.mem.alloc(0x48 * keys.len() as u32 + 8);
        for (i, key) in keys.iter().enumerate() {
            e.mem.set_u32(key_data + 4 * i as u32, *key);
            e.mem.set_u32(records + 0x48 * i as u32, 0x1000 + *key);
            e.mem
                .set_u32(records + 0x48 * i as u32 + 0x44, 0x2000 + *key);
        }
        e.mem.set_u32(this, key_data);
        e.mem.set_u32(this + 4, records);
        e.mem.set_u32(this + 8, keys.len() as u32);
        this
    }
    fn free_list(e: &mut Engine, valid: bool) -> (u32, u32) {
        let this = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x10);
        let start = e.mem.alloc(0x100);
        e.mem.set_u32(block + 8, start);
        e.mem.set_u32(block + 0xc, 8);
        e.mem.set_u32(this + 4, 0x10);
        e.mem.set_u32(this + 0xc, block);
        e.mem.set_u32(this + 0x18, 8);
        e.put_vtable(0x0077_0000, &[0, 0, 0, 0x0077_0100]);
        let checker = e.mem.alloc(8);
        e.mem.set_u32(checker, 0x0077_0000);
        e.mem.set_u32(this + 0x30, checker);
        e.register_double(0x0077_0100, move |e, a| {
            e.mem.set_u8(a[1], u8::from(valid));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        (this, start)
    }
    #[test]
    fn the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side() {
        Diff::new(entry!(0x00dd_62e0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(u32, i32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(
            e,
            &[
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, -1.0, 0.0],
            ],
        );
        let out = e.mem.alloc(16);
args![planes, 0i32, 1i32, 2i32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn three_planes_meet_in_a_point_and_parallel_ones_do_not() {
        Diff::new(entry!(0x00dd_6380, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::three_planes_meet_in_a_point_and_parallel_ones_do_not(u32, i32, i32, i32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let out = e.mem.alloc(0x20);
args![planes, 0i32, 2i32, 4i32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_ends_of_an_edge_are_found_along_the_direction() {
        Diff::new(entry!(0x00dd_6510, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_two_ends_of_an_edge_are_found_along_the_direction(u32, u32, i32, i32, u32, u32) -> u32)).goes_by_address(&[0x00dd_6380]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let direction = e.mem.alloc(16);
        store_vec4(e, direction, [0.0, 0.0, 1.0, 0.0]);
        let out_a = e.mem.alloc(0x20);
        let out_b = e.mem.alloc(0x20);
args![direction, planes, 0i32, 2i32, out_b, out_a].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_nearest_plane_along_the_direction_gives_the_vertex_record() {
        Diff::new(entry!(0x00dd_66d0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_nearest_plane_along_the_direction_gives_the_vertex_record(u32, u32, u32, i32, i32, u32, u32) -> u32)).goes_by_address(&[0x00dd_6380,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let direction = e.mem.alloc(16);
        store_vec4(e, direction, [0.0, 0.0, 1.0, 0.0]);
        let point = e.mem.alloc(16);
        store_vec4(e, point, [0.5, 0.5, 0.5, 7.0]);
        let flag = e.mem.alloc(8);
        let results = record_array(e);
args![flag, direction, planes, 0i32, 2i32, point, results].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vertices_within_the_tolerance_of_a_kept_one_are_dropped() {
        Diff::new(entry!(0x00dd_68d0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::vertices_within_the_tolerance_of_a_kept_one_are_dropped(f32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let list = vectors_array(
            e,
            &[
                [0.0, 0.0, 0.0, 0.0],
                [0.001, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [1.002, 0.0, 0.0, 0.0],
                [5.0, 5.0, 5.0, 0.0],
            ],
            8,
        );
        let count = e.mem.alloc(4);
args![1e-4f32, list, count].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_known_edge_ends_the_walk_at_once() {
        Diff::new(entry!(0x00dd_6a10, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::a_known_edge_ends_the_walk_at_once(u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let known = edge(e, 5, 7, [0.0; 4], [0.0; 4]);
        let data = e.mem.alloc(8 * 0x20);
        let edges = array(e, data, 1, 8);
        for word in 0..8 {
            let value = e.mem.u32(known + 4 * word);
            e.mem.set_u32(data + 4 * word, value);
        }
        let results = vectors_array(e, &[], 8);
        let same_reversed = edge(e, 7, 5, [0.0; 4], [0.0; 4]);
args![same_reversed, planes, edges, results].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_first_edge_of_the_cube_is_found_from_the_planes() {
        Diff::new(entry!(0x00dd_6c10, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_first_edge_of_the_cube_is_found_from_the_planes(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00dd_6510]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let out_i = e.mem.alloc(4);
        let out_j = e.mem.alloc(4);
        let out_a = e.mem.alloc(0x20);
        let out_b = e.mem.alloc(0x20);
args![planes, out_i, out_j, out_a, out_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn compares_the_words_the_pointers_lead_to() {
        Diff::new(entry!(0x00dd_6ea0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::compares_the_words_the_pointers_lead_to(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let out = e.mem.alloc(8);
        let low = e.mem.alloc(8);
        let high = e.mem.alloc(8);
        e.mem.set_u32(low, 5);
        e.mem.set_u32(high, 0x8000_0000);
args![out, low, high].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_keyed_object_is_released_and_cleared() {
        Diff::new(entry!(0x00dd_6ec0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::the_keyed_object_is_released_and_cleared(u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let this = keyed_object(e, &[1, 2, 3]);
        let _keys = e.mem.u32(this);
        let _records = e.mem.u32(this + 4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keys_and_records_are_sorted_together() {
        Diff::new(entry!(0x00dd_6f20, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::keys_and_records_are_sorted_together(u32))).goes_by_address(&[0x00c8_5750,0x00dd_7d00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let this = keyed_object(e, &[30, 10, 20]);
        let _old_keys = e.mem.u32(this);
        let _old_records = e.mem.u32(this + 4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keys_found_in_the_other_object_are_cleared_after_sorting_both() {
        Diff::new(entry!(0x00dd_7090, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::keys_found_in_the_other_object_are_cleared_after_sorting_both(u32, u32))).goes_by_address(&[0x00dd_6f20]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let this = keyed_object(e, &[30, 10, 20, 40]);
        let other = keyed_object(e, &[20, 40, 50]);
args![this, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn compares_the_words_themselves() {
        Diff::new(entry!(0x00dd_70f0, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::compares_the_words_themselves(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let out = e.mem.alloc(8);
args![out, 5u32, 0x8000_0000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_chain_of_aligned_elements_in_a_block_is_accepted() {
        Diff::new(entry!(0x00dd_7140, group_ops::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side::a_chain_of_aligned_elements_in_a_block_is_accepted(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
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
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let (this, start) = free_list(e, true);

        e.mem.set_u32(this, start + 0x30);
        e.mem.set_u32(start + 0x30, start + 0x10);
        e.mem.set_u32(start + 0x10, start + 0x50);
        e.mem.set_u32(start + 0x50, 0);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 7);
args![this, out].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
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
    const CRITICAL_SECTION_CONSTRUCTOR: u32 = 0x00cf_6da0;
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
        // fixture fields // fixture fields // fixture fields
        log: Log,

        this: u32,
        archive: u32,
        section: u32,
        ok: Rc<Cell<bool>>,
    }
    const FREE_ARRAY: u32 = 0x007b_0300;
    const FREE_BLOCK: u32 = 0x007b_0200;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const HANDLER_INTERFACE_VTABLE: u32 = 0x010d_7d54;
    const HANDLER_VTABLE: u32 = 0x010d_7da8;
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
    const ARCHIVE_CONSTRUCTOR: u32 = 0x00d6_0b40;
    #[test]
    fn the_constructor_builds_the_section_and_the_destructor_deletes_it() {
        Diff::new(entry!(0x00dd_9cc0, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_constructor_builds_the_section_and_the_destructor_deletes_it(u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00cf_6da0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let log = Rc::clone(&env.log);
        let seen = Rc::clone(&log);
        e
            .register_double(CRITICAL_SECTION_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push(("section", a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        let this = e.mem.alloc(0x20);
args![this, 0xa0a0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_builds_the_section_and_the_destructor_deletes_it_ov2() {
        Diff::new(entry!(0x00dd_9d20, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_constructor_builds_the_section_and_the_destructor_deletes_it_ov2(u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let log = Rc::clone(&env.log);
        let seen = Rc::clone(&log);
        e
            .register_double(CRITICAL_SECTION_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push(("section", a.to_vec()));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        let this = e.mem.alloc(0x20);
        assert_eq!(e.call(0x00dd_9cc0, &args![this, 0xa0a0u32]).u32(), this);
        assert_eq!(e.mem.u16(this + 6), 1);
        assert_eq!(e.mem.u32(this), HANDLER_VTABLE);
        assert_eq!(e.mem.u32(this + 8), HANDLER_INTERFACE_VTABLE);
        assert_eq!(e.mem.u32(this + 0xc), 0xa0a0);
        let section = e.mem.u32(this + 0x10);
        assert_ne!(section, 0);
        assert_eq!(
            *log.borrow(),
            vec![c("allocate", &[0x18]), c("section", &[section, 1000])]
        );
        log.borrow_mut().clear();
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four() {
        Diff::new(entry!(0x00dd_9d70, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(u32) -> i32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let _env = Env{log,
            this: object + 8,
            archive,
            section,
            ok,
        };
        let array = element_array(e, &[3, 4, 5]);
args![array].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_geometry_array_is_written_inside_its_own_section_visit() {
        Diff::new(entry!(0x00dd_9da0, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_is_written_inside_its_own_section_visit(u32, u32))).goes_by_address(&[0x00dd_a8c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let array = element_array(e, &[10, 20]);
        let object = env.this - 8;
args![object, array].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_stream_constructor_runs_the_archive_constructor_with_a_cleared_flag_byte() {
        Diff::new(entry!(0x00dd_a690, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_stream_constructor_runs_the_archive_constructor_with_a_cleared_flag_byte(u32, u32) -> u32)).goes_by_address(&[0x00d6_0b40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let seen = Rc::clone(&env.log);
        e.register_double(ARCHIVE_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push(("archive", a.to_vec()));
            Ret::default()
        });

        let block = e.mem.alloc(0x100);
        let this = block + 0x5a;
args![this, 0x9000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn three_words_are_written_one_by_one() {
        Diff::new(entry!(0x00dd_a6b0, group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::three_words_are_written_one_by_one(u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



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
        let source = e.mem.alloc(16);
        for (i, v) in [7u32, 8, 9].into_iter().enumerate() {
            e.mem.set_u32(source + 4 * i as u32, v);
        }
args![env.archive, source].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_two_lists_are_written_as_vectors_then_as_three_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const ARCHIVE_WRITE_8: u32 = 0x00d6_05b0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const WRITE_THREE_WORDS: u32 = 0x00dd_a6b0;
    const WRITE_TRANSFORM: u32 = 0x00dd_a740;
    const WRITE_VECTOR: u32 = 0x00dd_a730;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    fn lists(e: &mut Engine, first: &[[u32; 4]], second: &[[u32; 4]]) -> u32 {
        let at = e.mem.alloc(0x20);
        for (offset, entries) in [(0u32, first), (0xc, second)] {
            let data = e.mem.alloc(16 * entries.len().max(1) as u32);
            for (i, record) in entries.iter().enumerate() {
                for (lane, w) in record.iter().enumerate() {
                    e.mem.set_u32(data + 16 * i as u32 + 4 * lane as u32, *w);
                }
            }
            e.mem.set_u32(at + offset, data);
            e.mem.set_u32(at + offset + 4, entries.len() as u32);
        }
        at
    }
    fn shape(e: &mut Engine, kind: u32) -> u32 {
        let shape = e.mem.alloc(0xa0);
        e.mem.set_u32(shape + 0x50, kind);
        e.mem.set_u32(shape + 0x10, 0x111);
        for (i, w) in [1u32, 2, 3, 0x7f80_0001].into_iter().enumerate() {
            e.mem.set_u32(shape + 0x60 + 4 * i as u32, w);
        }
        for (i, w) in [5u32, 6, 7, 8].into_iter().enumerate() {
            e.mem.set_u32(shape + 0x70 + 4 * i as u32, w);
        }
        e.mem.set_u32(shape + 0x74, 0x74);
        e.mem.set_u32(shape + 0x80, 0x7f80_0002);
        e.mem.set_u32(shape + 0x84, 0x84);
        e.mem.set_u32(shape + 0x88, 0x88);
        shape
    }
    const IARCHIVE_CONSTRUCTOR: u32 = 0x00dd_9130;
    #[test]
    fn the_two_lists_are_written_as_vectors_then_as_three_words() {
        Diff::new(entry!(0x00dd_a7c0, group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_two_lists_are_written_as_vectors_then_as_three_words(u32, u32))).goes_by_address(&[0x00dd_a730,0x00dd_a6b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let archive = e.mem.alloc(0x10);
        for (name, function) in [
            ("write8", ARCHIVE_WRITE_8),
            ("write32", ARCHIVE_WRITE_32),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            assert_eq!(a[0], archive);
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_THREE_WORDS, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("three", words));
            Ret::default()
        });
        let ( _log, archive) = (log, archive);
        let l = lists(e, &[[1, 2, 3, 4], [5, 6, 7, 8]], &[[9, 10, 11, 12]]);
args![archive, l].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_sizes_depend_on_the_type() {
        Diff::new(entry!(0x00dd_a830, group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_sizes_depend_on_the_type(u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let l = lists(e, &[[0; 4]; 2], &[[0; 4]; 3]);
args![l].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_first_types_write_their_transform_and_vectors() {
        Diff::new(entry!(0x00dd_a8c0, group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_first_types_write_their_transform_and_vectors(u32, u32))).goes_by_address(&[0x00d6_05b0,0x00dd_a740,0x00dd_a730]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let archive = e.mem.alloc(0x10);
        for (name, function) in [
            ("write8", ARCHIVE_WRITE_8),
            ("write32", ARCHIVE_WRITE_32),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            assert_eq!(a[0], archive);
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_THREE_WORDS, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("three", words));
            Ret::default()
        });
        let ( _log, archive) = (log, archive);
        let s = shape(e, 1);
args![archive, s].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_display_input_stream_constructor_clears_the_flag_byte() {
        Diff::new(entry!(0x00dd_abe0, group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_display_input_stream_constructor_clears_the_flag_byte(u32, u32) -> u32)).goes_by_address(&[0x00dd_9130]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(IARCHIVE_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let block = e.mem.alloc(0x100);
        let this = block + 0x5a;
args![this, 0x9000u32].to_vec()
}).run().assert_same();
    }
}

mod hkdisplayserializeistream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const AABB_CONSTRUCT: u32 = 0x00de_1190;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BOX_CONSTRUCT: u32 = 0x00de_1f50;
    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2dc0;
    const CONE_CONSTRUCT: u32 = 0x00de_53b0;
    const CONVEX_CONSTRUCT: u32 = 0x00de_1d20;
    const COPY_TRANSFORM: u32 = 0x00c6_cd60;
    const CYLINDER_CONSTRUCT: u32 = 0x00d5_8510;
    const GEOMETRY_CONSTRUCT: u32 = 0x00cc_e5e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PLANE_CONSTRUCT: u32 = 0x00de_4f20;
    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;
    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;
    const SEMICIRCLE_CONSTRUCT: u32 = 0x00de_49b0;
    const SPHERE_CONSTRUCT: u32 = 0x00e0_af50;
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
    fn install_constructors(e: &mut Engine, vectors: &'static [usize]) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        e.register(GEOMETRY_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(COPY_TRANSFORM, |_, _| Ret::default());
        e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
        for address in [
            CONVEX_CONSTRUCT,
            BOX_CONSTRUCT,
            AABB_CONSTRUCT,
            CONE_CONSTRUCT,
            SEMICIRCLE_CONSTRUCT,
            PLANE_CONSTRUCT,
            CAPSULE_CONSTRUCT,
            CYLINDER_CONSTRUCT,
            SPHERE_CONSTRUCT,
        ] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                let mut record = vec![address];
                record.extend_from_slice(a);
                for index in vectors {
                    record.extend((0..4).map(|lane| e.mem.u32(a[*index] + 4 * lane)));
                }
                log.borrow_mut().push(record);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        seen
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
    const ALLOCATE_DOUBLE: u32 = 0x4a00_0004;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    type Stream = Rc<RefCell<VecDeque<u8>>>;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_serialize_i_stream_read_display_geometry() {
        Diff::new(entry!(0x00dd_ada0, group_ops::hkdisplayserializeistream::hk_display_serialize_i_stream_read_display_geometry(Ptr, Ptr))).goes_by_address(&[0x00dd_8fe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let kind = [0u8, 10, 0xff][0];
            let vectors: &'static [usize] = &[];

        install_arrays(e);
        let _seen = install_constructors(e, vectors);


            install_reader(e, &[kind]);
            let out = e.mem.alloc(8);
            e.mem.set_u32(out, 0x1234_5678);
args![0x1000u32, out].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_normal_of_a_triangle_has_unit_length {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF: u32 = 0x0101_6248;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    fn corners(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(0x50);
        let at = block + 0x10;
        store_vec4(e, block, [8.0, 8.0, 8.0, 8.0]);
        store_vec4(e, at, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, at + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, at + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, at + 0x30, [7.0, 7.0, 7.0, 7.0]);
        at
    }
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    #[test]
    fn the_normal_of_a_triangle_has_unit_length() {
        Diff::new(entry!(0x00dd_d620, group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_normal_of_a_triangle_has_unit_length(u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);

        let a = vector(e, [0.0, 0.0, 0.0, 0.0]);
        let b = vector(e, [1.0, 0.0, 0.0, 0.0]);
        let c = vector(e, [0.0, 1.0, 0.0, 0.0]);
        let out = e.mem.alloc(16);
args![a, b, c, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn matching_corners_are_noted_and_new_ones_appended() {
        Diff::new(entry!(0x00dd_d6f0, group_ops::support_99_the_normal_of_a_triangle_has_unit_length::matching_corners_are_noted_and_new_ones_appended(u32, u32, i32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);

        let base = corners(e);
        let other = e.mem.alloc(0x30);
        store_vec4(e, other, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, other + 0x10, [5.0, 5.0, 5.0, 0.0]);
        store_vec4(e, other + 0x20, [1.0, 0.0, 0.0, 0.0]);
        let out = e.mem.alloc(0x80);
        let indices = e.mem.alloc(8);
        e.mem.set_u32(indices, 0xaaaa);
        e.mem.set_u32(indices + 4, 0xbbbb);
args![base, other, 0i32, out, indices].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_angle_comes_from_the_atan_approximation_of_the_two_dot_products() {
        Diff::new(entry!(0x00dd_d7e0, group_ops::support_99_the_normal_of_a_triangle_has_unit_length::the_angle_comes_from_the_atan_approximation_of_the_two_dot_products(u32, u32, u32) -> f64)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);

        let points = e.mem.alloc(0x40);
        for (k, v) in [
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            store_vec4(e, points + 0x10 * k as u32, v);
        }
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                st0: 0.5,
                ..Ret::default()
            }
        });
        let out = e.mem.alloc(8);
args![points, out, out + 4].to_vec()
}).run().assert_same();
    }
}

mod hkdisplayconvex {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    #[test]
    fn hk_display_convex_constructor() {
        Diff::new(entry!(0x00de_1d20, group_ops::hkdisplayconvex::hk_display_convex_constructor(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{




        let this = e.mem.alloc(0xa0);
        for offset in (0..0x60).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
args![this, 0x4455_6677u32].to_vec()
}).run().assert_same();
    }
}

mod hkkdtreebuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    const SCALE_FLOAT: u32 = 0x010c_d644;
    #[test]
    fn the_word_differences_become_floats() {
        Diff::new(entry!(
            0x00df_3170,
            group_ops::hkkdtreebuilder::the_word_differences_become_floats(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010c_d000, 0x1000);
            e.mem.set_f32(SCALE_FLOAT, 4.0);
            let source = e.mem.alloc(0x10);
            for (index, word) in [1u16, 2, 3, 4, 10, 20, 30, 40].into_iter().enumerate() {
                e.mem.set_u16(source + 2 * index as u32, word);
            }
            let destination = e.mem.alloc(0x10);
            args![source, destination].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcpumoppaabbjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUERY_AABB: u32 = 0x00dd_1da0;
    const ALLOCATOR: u32 = 0x0900_0000;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
        stream: u32,
        records: u32,
    }
    fn job(e: &mut Engine, entries: u32, count: u32) -> u32 {
        let job = e.mem.alloc(0x40);
        for word in 0..4 {
            e.mem.set_u32(job + 0x20 + 4 * word, 1 + word);
        }
        e.mem.set_u32(job + 0x30, 9);
        e.mem.set_u32(job + 0x38, entries);
        e.mem.set_u32(job + 0x3c, count);
        job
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_mopp_aabb_query_job() {
        Diff::new(entry!(0x00df_7010, group_ops::hkpcpumoppaabbjob::hk_cpu_mopp_aabb_query_job(u32, Ptr) -> u32)).goes_by_address(&[0x00dd_1da0,0x00c8_5750,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        let allocator = logging_object(e, &rig.log, ALLOCATOR);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, &rig.log, ARRAY_GROW, 0);
        let entries = e.mem.alloc(0x60);
        let buffers = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for (index, buffer) in buffers.iter().enumerate() {
            e.mem.set_u32(entries + 0x30 * index as u32 + 0x20, *buffer);
        }

        let sink = rig.log.clone();
        e.register_double(QUERY_AABB, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|word| e.mem.u32(a[1] + 0x10 + 4 * word)));
            words.extend([
                e.mem.u32(a[1] + 0x20),
                e.mem.u32(a[1] + 0x24),
                e.mem.u32(a[1] + 0x28),
            ]);
            words.push(u32::from(e.mem.u8(a[1] + 0x2c)));
            words.extend([e.mem.u32(a[3]), e.mem.u32(a[3] + 4), e.mem.u32(a[3] + 8)]);
            let first = sink.borrow().is_empty();
            sink.borrow_mut().push((QUERY_AABB, words));
            if first {
                let data = e.mem.u32(a[3]);
                e.mem.set_u32(data, 0x77);
                e.mem.set_u32(a[3] + 4, 1);
            }
            Ret::default()
        });
        let job = job(e, entries, 2);
args![0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpukdtreebuildjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_TREE: u32 = 0x00d9_d880;
    const SPLIT_TREE_BUILDING: u32 = 0x00df_37b0;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
        stream: u32,
        records: u32,
    }
    fn job_with_words(e: &mut Engine, words: &[(u32, u32)]) -> u32 {
        let job = e.mem.alloc(0x60);
        for (offset, value) in words {
            e.mem.set_u32(job + offset, *value);
        }
        job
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    const BUILDER_VECTOR: u32 = 0x0126_84d0;
    const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;
    const SPARSE_WRITER_CONSTRUCT: u32 = 0x00df_3110;
    const SPARSE_WRITER_FLUSH: u32 = 0x00df_3160;
    pub(crate) const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;
    const INITIALIZE_BUILD_SETUP_JOBS: u32 = 0x00e2_aa70;
    pub(crate) const LOCK_QUEUE: u32 = 0x00d0_4400;
    pub(crate) const UNLOCK_QUEUE: u32 = 0x00d0_4420;
    const COPIED: [u32; 12] = [
        0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
    ];
    #[test]
    fn hk_cpu_kd_tree_build_fast_distributed_job() {
        Diff::new(entry!(0x00df_7e20, group_ops::hkpcpukdtreebuildjob::hk_cpu_kd_tree_build_fast_distributed_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        let sink = rig.log.clone();
        e.register_double(BUILD_TREE, move |e, a| {
            let mut words = a.to_vec();
            words.extend([e.mem.u32(a[0]), e.mem.u32(a[0] + 4)]);
            sink.borrow_mut().push((BUILD_TREE, words));
            e.mem.set_u32(a[6], 0xabc);
            Ret::default()
        });
        log_double(e, &rig.log, SPLIT_TREE_BUILDING, 0);
        let results = e.mem.alloc(0x10);
        let job = job_with_words(
            e,
            &[
                (0x20, 1),
                (0x24, 2),
                (0x28, 3),
                (0x2c, 4),
                (0x30, results),
                (0x38, 7),
                (0x3c, 5),
                (0x40, 6),
            ],
        );
args![0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_cpu_kd_tree_build_fast_distributed_sub_job() {
        Diff::new(entry!(0x00df_8440, group_ops::hkpcpukdtreebuildjob::hk_cpu_kd_tree_build_fast_distributed_sub_job(u32, Ptr) -> u32)).goes_by_address(&[0x00df_3110,0x00d0_4e80,0x00df_3160]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        for lane in 0..4 {
            e.mem.set_u32(BUILDER_VECTOR + 4 * lane, 0x100 + lane);
        }
        log_double(e, &rig.log, SPARSE_WRITER_CONSTRUCT, 0);
        log_double(e, &rig.log, SPARSE_WRITER_FLUSH, 0);
        let sink = rig.log.clone();
        e.register_double(BUILD_TREE_RECURSIVE, move |e, a| {
            let mut words = a.to_vec();


            words.extend((0..20).map(|word| e.mem.u32(a[0] + 4 * word)));
            let pair = e.mem.u32(a[0]);
            words.extend([e.mem.u32(pair), e.mem.u32(pair + 4)]);
            words.extend([e.mem.u32(a[1]), e.mem.u32(a[3]), e.mem.u32(a[4])]);
            sink.borrow_mut().push((BUILD_TREE_RECURSIVE, words));
            Ret {
                eax: 40,
                ..Ret::default()
            }
        });
        let out = e.mem.alloc(4);
        let job = e.mem.alloc(0x60);
        for (offset, value) in [
            (0x20, 0x120),
            (0x24, 0x124),
            (0x28, 0x128),
            (0x2c, 0x12c),
            (0x30, 0x130),
            (0x34, 0x134),
            (0x38, 0x138),
            (0x40, 0x140),
            (0x44, 0x144),
            (0x48, 0x148),
            (0x4c, 0x14c),
            (0x50, out),
            (0x54, 0x154),
            (0x58, 0x158),
        ] {
            e.mem.set_u32(job + offset, value);
        }
args![0x99u32, job].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_cpu_kd_tree_build_coordinator_job() {
        Diff::new(entry!(0x00df_8570, group_ops::hkpcpukdtreebuildjob::hk_cpu_kd_tree_build_coordinator_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4400,0x00d0_4b00,0x00d0_4420,0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let rig = JobRig {
                log,
                stream,
                records,
            };
        let sink = rig.log.clone();
        e.register_double(INITIALIZE_BUILD_SETUP_JOBS, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..0x1c).map(|word| e.mem.u32(a[5] + 4 * word)));
            sink.borrow_mut().push((INITIALIZE_BUILD_SETUP_JOBS, words));
            Ret::default()
        });
        let sink = rig.log.clone();
        e.register_double(ADD_JOB_QUEUE_LOCKED, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..0x1c).map(|word| e.mem.u32(a[2] + 4 * word)));
            sink.borrow_mut().push((ADD_JOB_QUEUE_LOCKED, words));
            Ret::default()
        });
        log_double(e, &rig.log, LOCK_QUEUE, 0x66);
        log_double(e, &rig.log, UNLOCK_QUEUE, 0);
        let flag = e.mem.alloc(4);
        let job = e.mem.alloc(0x60);
        e.mem.set_u32(job + 0x14, flag);
        e.mem.set_u32(job + 0x38, 9);
        e.mem.set_u32(job + 0x50, 0x150);
        for offset in COPIED {
            if offset != 0x14 && offset != 0x38 {
                e.mem.set_u32(job + offset, 0x100 + offset);
            }
        }
args![0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod hkpcpushaperaycastjob {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[allow(dead_code)] // Keep the original job fixture handles together.
    pub(crate) struct JobRig {
        pub(crate) log: Log,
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
    pub(crate) const JOB_DONE: u32 = 0x00d0_4e80;
    #[test]
    fn hk_cpu_shape_ray_cast_job() {
        Diff::new(entry!(0x00df_94b0, group_ops::hkpcpushaperaycastjob::hk_cpu_shape_ray_cast_job(u32, Ptr) -> u32)).goes_by_address(&[0x00d0_4e80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        log_double(e, &log, JOB_DONE, 0x55);
        let (stream, records) = monitor(e, 0x200);
        let _rig = JobRig {
                log,
                stream,
                records,
            };
        let job = e.mem.alloc(0x40);
args![0x99u32, job].to_vec()
}).run().assert_same();
    }
}

mod support_102_hk_memory_resource_handle_external_link_finish_loaded_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;

    #[test]
    fn hk_memory_resource_handle_external_link_finish_loaded_object() {
        Diff::new(entry!(0x00df_b390, group_ops::support_102_hk_memory_resource_handle_external_link_finish_loaded_object::hk_memory_resource_handle_external_link_finish_loaded_object(Ptr, u32))).goes_by_address(&[0x00cb_0a70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(0x00cb_0a70, |_, _| Ret::default());

args![0x5000u32, 9u32].to_vec()
}).run().assert_same();
    }
}

mod support_102_releases_the_held_pointer_and_clears_the_slot {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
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
    fn releases_the_held_pointer_and_clears_the_slot() {
        Diff::new(entry!(0x00df_b9d0, group_ops::support_102_releases_the_held_pointer_and_clears_the_slot::releases_the_held_pointer_and_clears_the_slot(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00c9_05b0, 0);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, 0x5000);
args![slot].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppcodegenerator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_SET: u32 = 0x00cb_1280;
    const ALLOCATE_SLOT: u32 = 0x0900_0501;
    const FREE_SLOT: u32 = 0x0900_0502;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn hkp_mopp_code_generator_resize() {
        Diff::new(entry!(
            0x00e0_6490,
            group_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_resize(Ptr)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c8_5690,
            0x00cb_1280,
            0x00cb_1260,
            0x00c8_56c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                push(&sink, vec![1, a[1]]);
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                push(&sink, vec![2, a[1], a[2]]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(EASY_ALLOC, move |e, a| {
                push(&sink, vec![3, a[0], a[1]]);
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(EASY_FREE, move |_, a| {
                push(&sink, vec![4, a[0], a[1]]);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(MEM_SET, move |e, a| {
                push(&sink, vec![5, a[1], a[2]]);
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(MEM_COPY, move |e, a| {
                push(&sink, vec![6, a[2]]);
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                Ret::default()
            });
            let (_log, _allocator) = (log, allocator);
            let this = e.mem.alloc(0x40);
            let old = e.mem.alloc(8);
            for i in 0..8 {
                e.mem.set_u8(old + i, 0x10 + i as u8);
            }
            e.mem.set_u32(this + 8, 8);
            e.mem.set_u32(this + 0x10, old);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hktreebundleraycastutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Lanes = [f32; 4];
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem
                .set_u32(addr.wrapping_add(4 * lane as u32), value.to_bits());
        }
    }
    fn put_vec(e: &mut Engine, addr: u32, v: Lanes) {
        store(e, addr, v);
    }
    fn put_rays(e: &mut Engine) -> (u32, u32) {
        let starts = e.mem.alloc(0x40);
        let ends = e.mem.alloc(0x40);
        let rays = [
            ([0.0, 0.0, 0.0, 0.0], [10.0, 0.0, 0.0, 0.0]),
            ([0.0, 0.1, 0.0, 0.0], [10.0, 0.1, 0.0, 0.0]),
            ([0.0, 5.0, 0.0, 0.0], [0.0, 15.0, -10.0, 0.0]),
        ];
        for (index, (start, end)) in rays.iter().enumerate() {
            put_vec(e, starts + 16 * index as u32, *start);
            put_vec(e, ends + 16 * index as u32, *end);
        }
        (starts, ends)
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn memory_fixture(e: &mut Engine) -> (Log, Log) {
        e.map(ROUTER_OBJECT, 0x100);
        e.map(ALLOCATOR_OBJECT, 0x100);
        e.map(TEMP_STACK, 0x1_0000);
        e.mem.set_u32(ROUTER_OBJECT, TEMP_STACK);
        e.mem.set_u32(ROUTER_OBJECT + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[3] = ALLOC_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register(0x00c8_5750, |_, _| Ret {
            eax: ROUTER_OBJECT,
            ..Ret::default()
        });
        let allocs: Log = Rc::new(RefCell::new(Vec::new()));
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let log = allocs.clone();
        e.register_double(ALLOC_DOUBLE, move |e, words| {
            let size = e.mem.u32(words[1]);
            log.borrow_mut().push(vec![size]);
            Ret {
                eax: e.mem.alloc(size.max(4)),
                ..Ret::default()
            }
        });
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, words| {
            log.borrow_mut().push(vec![words[1], words[2]]);
            Ret::default()
        });
        (allocs, frees)
    }
    const ALLOCATOR_OBJECT: u32 = 0x0070_1000;
    const ALLOCATOR_TABLE: u32 = 0x0070_2000;
    const ALLOC_DOUBLE: u32 = 0x0070_3000;
    const FREE_DOUBLE: u32 = 0x0070_3010;
    const ROUTER_OBJECT: u32 = 0x0070_0000;
    const TEMP_STACK: u32 = 0x0072_0000;
    fn group_doubles(e: &mut Engine) -> Log {
        let cosines: Log = Rc::new(RefCell::new(Vec::new()));
        let log = cosines.clone();
        e.register_double(0x00ec_9f70, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                st0: -0.9,
                ..Ret::default()
            }
        });
        e.register(0x00ec_9b00, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.map(0x0101_1590, 8);
        e.mem.set_f64(0x0101_1590, 0.5);
        cosines
    }
    fn group_outputs(e: &mut Engine) -> [u32; 5] {
        [
            0x5000_0000,
            e.mem.alloc(0x80),
            e.mem.alloc(8),
            e.mem.alloc(0x300),
            e.mem.alloc(8),
        ]
    }
    fn job_fixture(e: &mut Engine) -> JobFixture {
        e.map(MONITOR_STREAM, 0x100);
        e.map(0x0126_835c, 4);
        e.mem.set_u32(0x0126_835c, TLS_INDEX);
        e.register(0x00fd_f044, |_, _| Ret {
            eax: MONITOR_STREAM,
            ..Ret::default()
        });
        e.mem.set_u32(MONITOR_STREAM + 4, MONITOR_STREAM + 0x20);
        e.mem.set_u32(MONITOR_STREAM + 0xc, MONITOR_STREAM + 0x20);
        let jobs: Log = Rc::new(RefCell::new(Vec::new()));
        let events: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let log = jobs.clone();
        let order = events.clone();
        e.register_double(0x00d0_4b90, move |e, a| {
            let words: Vec<u32> = (0..0x1c).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            assert_eq!(a[2], 1);
            order.borrow_mut().push("job".to_string());
            log.borrow_mut().push([vec![a[0]], words].concat());
            Ret::default()
        });
        let order = events.clone();
        e.register_double(0x00d0_4380, move |_, a| {
            order.borrow_mut().push(format!("acquire {:x}", a[0]));
            Ret::default()
        });
        let runner = e.mem.alloc(8);
        e.mem.set_u32(runner, 0x0073_0000);
        e.put_vtable(0x0073_0000, &[0, 0, 0, 0x0073_1000, 0x0073_1010]);
        let order = events.clone();
        e.register_double(0x0073_1000, move |_, a| {
            order
                .borrow_mut()
                .push(format!("run {:x} {:x}", a[1], a[2]));
            Ret::default()
        });
        let order = events.clone();
        e.register_double(0x0073_1010, move |_, _| {
            order.borrow_mut().push("wait".to_string());
            Ret::default()
        });
        let params = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(params + 4 * word, 0x1000 + word);
        }
        e.mem.set_u32(params + 0x10, 0x5e5a);
        e.mem.set_u32(params + 0x24, 0x0100_0000);
        e.mem.set_u32(params + 0x2c, 0x0200_0000);
        JobFixture {
            jobs,
            events,
            params,
            runner,
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct JobFixture {
        jobs: Log,
        events: Rc<RefCell<Vec<String>>>,
        params: u32,
        runner: u32,
    }
    const MONITOR_STREAM: u32 = 0x0070_4000;
    const TLS_INDEX: u32 = 7;
    #[test]
    fn the_ray_likeness_test_checks_the_dot_and_both_distances() {
        Diff::new(entry!(0x00e2_9920, group_ops::hktreebundleraycastutil::the_ray_likeness_test_checks_the_dot_and_both_distances(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = e.mem.alloc(0x60);
        let b = e.mem.alloc(0x60);
        let reset = |e: &mut Engine| {
            for (base, shift) in [(a, 0.0f32), (b, 0.0)] {
                put_vec(e, base, [shift, 0.0, 0.0, 0.0]);
                put_vec(e, base + 0x10, [shift + 1.0, 0.0, 0.0, 0.0]);
                put_vec(e, base + 0x20, [1.0, 0.0, 0.0, 0.0]);
            }
        };
reset(e);let (limit,distance)=(1.0f32,1.0f32);args![a,
                    a + 0x10,
                    a + 0x20,
                    b,
                    b + 0x10,
                    b + 0x20,
                    limit,
                    distance].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_bundle_writer_makes_single_and_group_records() {
        Diff::new(entry!(
            0x00e2_9a10,
            group_ops::hktreebundleraycastutil::the_bundle_writer_makes_single_and_group_records(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (starts, ends) = put_rays(e);

            let bundles = e.mem.alloc(0x40);
            e.mem.set_u32(bundles, 2);
            e.mem.set_u32(bundles + 0x10, 1);
            e.mem.set_u32(bundles + 0x14, 0);
            e.mem.set_u32(bundles + 0x18, 1);
            e.mem.set_u32(bundles + 0x24, 2);
            e.mem.set_u32(bundles + 0x28, 0);
            e.mem.set_u32(bundles + 0x2c, 0);
            e.mem.set_u32(bundles + 0x30, 0);
            e.mem.set_u32(bundles + 0x34, 0);
            let header = e.mem.alloc(0x10);
            e.mem.set_u32(header, bundles);
            e.mem.set_u32(header + 4, 3);
            let records = 0x5000_0000u32;
            let singles = e.mem.alloc(0x80);
            let groups = e.mem.alloc(0x300);
            e.mem.write(groups, &[0xee; 0x300]);
            let counts = e.mem.alloc(8);
            args![
                header,
                starts,
                ends,
                records,
                singles,
                counts,
                groups,
                counts + 4
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_tree_bundle_ray_cast_util_split_to_octant() {
        Diff::new(entry!(
            0x00e2_9b80,
            group_ops::hktreebundleraycastutil::hk_tree_bundle_ray_cast_util_split_to_octant(
                Ptr, Ptr, i32, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, _) = memory_fixture(e);
            e.map(0x0101_1590, 8);
            e.mem.set_f64(0x0101_1590, 0.5);
            e.register(0x00ec_9b00, |_, a| {
                let base = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                let exponent = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
                Ret {
                    st0: base * 10.0 + exponent,
                    ..Ret::default()
                }
            });
            let reserves: Log = Rc::new(RefCell::new(Vec::new()));
            let log = reserves.clone();
            e.register_double(0x00c9_08c0, move |e, a| {
                log.borrow_mut().push(a.to_vec());
                let data = e.mem.alloc(4 * a[2].max(1));
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let starts = e.mem.alloc(0x30);
            let ends = e.mem.alloc(0x30);
            let gaps = [
                [3.0f32, 4.0, 0.0, 1.0],
                [-3.0, 4.0, 0.0, 0.0],
                [3.0, -4.0, -12.0, 0.0],
            ];
            for (index, gap) in gaps.iter().enumerate() {
                put_vec(e, starts + 16 * index as u32, [1.0, 1.0, 1.0, 1.0]);
                let end: Lanes = std::array::from_fn(|lane| 1.0 + gap[lane]);
                put_vec(e, ends + 16 * index as u32, end);
            }
            let directions = e.mem.alloc(0x30);
            let lengths = e.mem.alloc(0x30);
            let octants = e.mem.alloc(96);
            for octant in 0..8u32 {
                e.mem.set_u32(octants + 12 * octant + 8, 0);
            }

            let roomy = e.mem.alloc(20);
            e.mem.set_u32(octants + 12, roomy);
            e.mem.set_u32(octants + 12 + 8, 5);
            let tight = e.mem.alloc(8);
            e.mem.set_u32(octants + 24, tight);
            e.mem.set_u32(octants + 24 + 8, 0x4000_0002);
            let counts = e.mem.alloc(0x20);
            e.mem.write(counts, &[0x77; 0x20]);
            args![starts, ends, 3i32, directions, lengths, octants, counts].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_indexed_builder_bundles_alike_rays() {
        Diff::new(entry!(
            0x00e2_9cd0,
            group_ops::hktreebundleraycastutil::the_indexed_builder_bundles_alike_rays(
                Ptr, i32, Ptr, Ptr, u32, f32, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e2_9920, 0x00e2_9a10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, _frees) = memory_fixture(e);
            let _cosines = group_doubles(e);
            let (starts, ends) = put_rays(e);
            let indices = e.mem.alloc(16);
            for (slot, ray) in [0u32, 1, 2].iter().enumerate() {
                e.mem.set_u32(indices + 4 * slot as u32, *ray);
            }
            let out = group_outputs(e);
            args![
                indices, 3i32, starts, ends, 0u32, 0.25f32, 2.0f32, out[0], out[1], out[2], out[3],
                out[4]
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_octant_builder_takes_only_the_rays_of_its_octant() {
        Diff::new(entry!(0x00e2_a010, group_ops::hktreebundleraycastutil::the_octant_builder_takes_only_the_rays_of_its_octant(i32, Ptr, Ptr, i32, f32, f32, u32, u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750,0x00e2_9920,0x00e2_9a10]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        memory_fixture(e);
        group_doubles(e);
        let (starts, ends) = put_rays(e);

        let out = group_outputs(e);
args![0i32, starts, ends, 3i32, 0.25f32, 2.0f32, out[0], out[1], out[2], out[3], out[4]].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs() {
        Diff::new(entry!(0x00e2_a390, group_ops::hktreebundleraycastutil::hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs(u32, u32, u32, f32, f32, Ptr, u32, Ptr, u32, bool))).goes_by_address(&[0x00d0_4b90,0x00d0_4380]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let fixture = job_fixture(e);
args![0x10u32,
                0x20u32,
                3u32,
                1.5f32,
                2.5f32,
                fixture.params,
                0x77u32,
                fixture.runner,
                0x99u32,
                true].to_vec()
}).run().assert_same();
    }
}

mod hkpvehiclelinearcastwheelcollide {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops::layouts::HkpVehicleLinearCastWheelCollide;
    use engine_typed::havok::{group_ops, HAVOK};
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
    fn new_instance(e: &mut Engine, wheels: u8) -> u32 {
        let n = u32::from(wheels).max(1);
        let instance = e.mem.alloc(0x80);
        let data = e.mem.alloc(0x100);
        e.mem.set_u8(data + 0x20, wheels);
        let params = e.mem.alloc(0x28 * n);
        e.mem.set_u32(data + 0x8c, params);
        let suspension = e.mem.alloc(0x20);
        let lengths = e.mem.alloc(0x30 * n);
        e.mem.set_u32(suspension + 8, lengths);
        let info = e.mem.alloc(0xe0 * n);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(instance + 0x18, body);
        e.mem.set_u32(instance + 0x1c, data);
        e.mem.set_u32(instance + 0x34, suspension);
        e.mem.set_u32(instance + 0x48, info);
        instance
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
    fn collide_wheels() {
        Diff::new(entry!(
            0x00e3_61b0,
            group_ops::hkpvehiclelinearcastwheelcollide::collide_wheels(
                Ptr<HkpVehicleLinearCastWheelCollide>,
                u32,
                Ptr,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (this, _) = collider(e, &log, &[]);
            let vehicle = new_instance(e, 2);
            let flag = e.mem.alloc(8);
            log_double(e, &log, SLOT_BASE + 0x40, flag);
            let records = e.mem.alloc(0xc0);
            let found = [1u8, 0][0];
            log.borrow_mut().clear();
            e.mem.set_u8(flag, found);
            args![this, 0x77u32, vehicle, records].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvehicleinstance {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x40);
        install_vtable(e, log, object, slots);
        object
    }
    fn slot_double(e: &mut Engine, log: &Log, slot: u32, eax: u32) {
        let sink = Rc::clone(log);
        let address = SLOT_BASE + slot;
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let data = e.mem.alloc(0x1a0);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x18, body);
        e.mem.set_u32(this + 0x1c, data);
        e.mem.set_u8(data + 0x20, wheels);
        (this, data)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn install_vtable(e: &mut Engine, log: &Log, at: u32, slots: &[u32]) {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(at, vtable);
        for &slot in slots {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            slot_double(e, log, slot, 0);
        }
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    fn vector_double(e: &mut Engine, log: &Log, address: u32, index: usize) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut logged = a[..index].to_vec();
            logged.extend(load_bits(e, a[index]));
            logged.extend_from_slice(&a[index + 1..]);
            sink.borrow_mut().push((address, logged));
            Ret::default()
        });
    }
    fn wheel_fixture(e: &mut Engine, log: &Log) -> (u32, u32, u32, u32, u32) {
        let (this, data) = vehicle(e, 1);
        let body = e.mem.u32(this + 0x18);
        let info = e.mem.alloc(0xe0);
        let entry = e.mem.alloc(0x28);
        let table = e.mem.alloc(8);
        let flags = e.mem.alloc(8);
        e.mem.set_u32(this + 0x48, info);
        e.mem.set_u32(this + 0xa0, flags);
        e.mem.set_u32(data + 0x8c, entry);
        e.mem.set_u32(data + 0x98, table);
        e.mem.set_u8(table, 2);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(0x0104_da4c, 1.192_092_9e-7f32);
        install_vtable(e, log, body + 0xe0, &[0x50]);
        log_callees(e, log, &[ENTITY_ACTIVATE]);
        (this, data, body, info, entry)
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
    pub(crate) fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
    }
    const MOTION_GET_MASS: u32 = 0x00c8_6430;
    const BUILD_ACCUMULATORS: u32 = 0x00d2_9830;
    const BUILD_AXLE_BASIS: u32 = 0x00d7_2030;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn vector_writer(e: &mut Engine, log: &Log, address: u32, value: Vec4) {
        let sink = Rc::clone(log);
        e.register_double(address, move |e, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            store_vec(e, a[0], value);
            Ret::default()
        });
    }
    const NEGATIVE_HALVES: u32 = 0x010c_71e0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn array_reserve(e: &mut Engine, log: &Log) {
        let sink = Rc::clone(log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(a[2].max(1) * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }
    fn memory(e: &mut Engine, log: &Log) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.put_vtable(
            0x0920_0000,
            &[0, ALLOCATOR_TAKE, 0, ALLOCATOR_EXACT, ALLOCATOR_FREE],
        );
        e.mem.set_u32(allocator, 0x0920_0000);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_TAKE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_EXACT, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        log_callees(e, log, &[ALLOCATOR_FREE]);
        (router, allocator)
    }
    const ALLOCATOR_EXACT: u32 = 0x0910_000c;
    const ALLOCATOR_FREE: u32 = 0x0910_0010;
    const ALLOCATOR_TAKE: u32 = 0x0910_0004;
    const UNARY_ACTION_CONSTRUCTOR: u32 = 0x00d2_b260;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const UNARY_ACTION_DESTRUCTOR: u32 = 0x00d2_b2b0;
    fn install_components(e: &mut Engine, log: &Log, this: u32) -> [u32; 7] {
        [0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38].map(|offset| {
            let component = object_with_slots(e, log, &[0xc]);
            e.mem.set_u32(this + offset, component);
            component
        })
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const RECORD_ASSIGN: u32 = 0x00e3_9300;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
    #[test]
    fn hkp_vehicle_instance_get_phantoms() {
        Diff::new(entry!(0x00e3_6f50, group_ops::hkpvehicleinstance::hkp_vehicle_instance_get_phantoms(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (this, _) = vehicle(e, 0);
        let wheel_collide = object_with_slots(e, &log, &[0x14]);
        slot_double(e, &log, 0x14, 0x1234);
        e.mem.set_u32(this + 0x3c, wheel_collide);
args![this, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn passes_the_flag_byte_through_the_block() {
        Diff::new(entry!(
            0x00e3_6f60,
            group_ops::hkpvehicleinstance::passes_the_flag_byte_through_the_block(Ptr, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x20, component);
            e.mem.set_u8(this + 0xb0, 1);
            e.mem.set_u32(this + 0x9c, 0x55);
            let block = e.mem.alloc(0x40);
            let sink = Rc::clone(&log);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                sink.borrow_mut().push((SLOT_BASE + 0xc, a.to_vec()));
                let seen = e.mem.u8(a[4] + 0xd);
                e.mem.set_u8(a[4] + 0xd, seen + 8);
                Ret::default()
            });
            args![this, 2.5f32, block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_state_through_the_block() {
        Diff::new(entry!(
            0x00e3_6fa0,
            group_ops::hkpvehicleinstance::copies_the_state_through_the_block(Ptr, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _data) = vehicle(e, 3);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x2c, component);
            for (k, byte) in [4u8, 5, 6].into_iter().enumerate() {
                e.mem.set_u8(this + 0xcc + k as u32, byte);
            }
            e.mem.set_f32(this + 0xd0, 1.5);
            let block = e.mem.alloc(0x40);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                let block = a[3];
                let bytes: Vec<u8> = (0xc..0x10).map(|k| e.mem.u8(block + k)).collect();
                sink.borrow_mut().push((bytes, e.mem.f32(block + 0x10)));
                for (k, byte) in [7u8, 8, 9].into_iter().enumerate() {
                    e.mem.set_u8(block + 0xd + k as u32, byte);
                }
                e.mem.set_f32(block + 0x10, 2.5);
                Ret::default()
            });
            args![this, 0.5f32, block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn round_trips_the_two_floats() {
        Diff::new(entry!(
            0x00e3_7020,
            group_ops::hkpvehicleinstance::round_trips_the_two_floats(Ptr, f32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x28, component);
            e.mem.set_f32(this + 0xb4, 1.0);
            e.mem.set_f32(this + 0xb8, 2.0);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                sink.borrow_mut()
                    .push((a.to_vec(), e.mem.f32(a[5]), e.mem.f32(a[5] + 4)));
                e.mem.set_f32(a[5], 3.0);
                e.mem.set_f32(a[5] + 4, 4.0);
                Ret::default()
            });
            args![this, 0.25f32, 0x11u32, 0x22u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_the_component_at_0x38() {
        Diff::new(entry!(
            0x00e3_7080,
            group_ops::hkpvehicleinstance::calls_the_component_at_0x38(Ptr, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x38, component);
            args![this, 1.5f32, 0x33u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn initialises_a_wheel_record() {
        Diff::new(entry!(
            0x00e3_70b0,
            group_ops::hkpvehicleinstance::initialises_a_wheel_record(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            store_vec(e, 0x0126_7e30, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, 0x010c_7190, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, 0x010c_71b0, [9.0, 10.0, 11.0, 12.0]);
            e.set_global(0x0101_2068, 1.0f32);
            e.set_global(0x0101_1d78, 0.25f32);
            let record = e.mem.alloc(0xe0);
            e.mem.write(record, &[0xff; 0xe0]);
            args![record].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_handle_fixed_ground_accum() {
        Diff::new(entry!(
            0x00e3_7160,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_handle_fixed_ground_accum(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let accum = e.mem.alloc(0x80);
            e.mem.write(accum, &[0xff; 0x80]);
            args![0u32, 0u32, accum].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn passes_the_referenced_word_on() {
        Diff::new(entry!(
            0x00e3_71a0,
            group_ops::hkpvehicleinstance::passes_the_referenced_word_on(Ptr, f32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x34, component);
            let reference = e.mem.alloc(8);
            e.mem.set_u32(reference, 0x99);
            args![this, 0.75f32, 0x44u32, reference].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_apply_suspension_forces_at_wheel() {
        Diff::new(entry!(
            0x00e3_71d0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_apply_suspension_forces_at_wheel(
                Ptr, f32, u32, f32
            )
        ))
        .goes_by_address(&[0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _body, info, _) = wheel_fixture(e, &log);
            vector_double(e, &log, SLOT_BASE + 0x50, 1);
            store_vec(e, info + 0x10, [0.0, 0.0, 1.0, 0.0]);
            args![this, 2.0f32, 0u32, 3.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_get_axle_params_from_wheel() {
        Diff::new(entry!(
            0x00e3_7350,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_get_axle_params_from_wheel(
                Ptr, u32, f32, f32, f32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _, info, entry) = wheel_fixture(e, &log);
            store_vec(e, info, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, info + 0x10, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0x20, 4.0);
            store_vec(e, info + 0xa0, [1.0, 0.0, 0.0, 0.0]);
            for (offset, value) in [(0xc, 3.0f32), (0x10, 5.0), (0x14, 7.0), (0x18, 11.0)] {
                e.mem.set_f32(entry + offset, value);
            }
            let flags = e.mem.u32(this + 0xa0);
            e.mem.set_u8(flags, 1);
            let output = e.mem.alloc(0x60);
            args![this, 0u32, 0.125f32, 0.25f32, 2.0f32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_per_wheel_behavior() {
        Diff::new(entry!(
            0x00e3_75a0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_per_wheel_behavior(
                Ptr, f32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e3_71d0, 0x00e3_7350])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, body, info, entry) = wheel_fixture(e, &log);
            let ground = e.mem.alloc(0x1c0);
            install_vtable(e, &log, ground + 0xe0, &[0x50]);
            vector_double(e, &log, SLOT_BASE + 0x50, 1);
            e.register(MOTION_GET_MASS, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            store_vec(e, body + 0x1b0, [3.0, 4.0, 0.0, 0.0]);
            store_vec(e, info, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, info + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, info + 0xa0, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(info + 0x20, 4.0);
            e.mem.set_u32(info + 0x24, ground);
            e.mem.set_f32(entry + 0x18, 2.0);
            let forces = e.mem.alloc(8);
            e.mem.set_f32(forces, 0.5);
            let forces_ref = e.mem.alloc(8);
            e.mem.set_u32(forces_ref, forces);
            let inputs = e.mem.alloc(8);
            e.mem.set_f32(inputs, 0.25);
            let inputs_ref = e.mem.alloc(8);
            e.mem.set_u32(inputs_ref, inputs);
            let grounds = e.mem.alloc(8);
            let output = e.mem.alloc(0x60);
            args![this, 1.0f32, forces_ref, inputs_ref, grounds, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adds_the_scaled_vector_unless_the_mass_is_zero() {
        Diff::new(entry!(
            0x00e3_76e0,
            group_ops::hkpvehicleinstance::adds_the_scaled_vector_unless_the_mass_is_zero(
                Ptr, f32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (this, data) = vehicle(e, 0);
            e.mem.set_f32(data + 0x6c, 2.0);
            e.mem.set_f32(this + 0xbc, 3.0);
            store_vec(e, data + 0x30, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, data + 0x180, [1.0, 1.0, 2.0, 2.0]);
            let output = e.mem.alloc(0x40);
            store_vec(e, output + 0x20, [1.0; 4]);
            args![this, 0.5f32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_prepare_friction_solver_params() {
        Diff::new(entry!(
            0x00e3_7740,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_prepare_friction_solver_params(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d2_9830, 0x00d7_2030, 0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            let sink = Rc::clone(&log);
            e.register_double(BUILD_ACCUMULATORS, move |e, a| {
                let mut logged = a.to_vec();
                logged.push(e.mem.u32(a[1]));
                sink.borrow_mut().push((BUILD_ACCUMULATORS, logged));
                Ret::default()
            });
            log_callees(e, &log, &[BUILD_AXLE_BASIS]);
            vector_double(e, &log, SET_ROTATED_DIR, 2);
            store_vec(e, body + 0x140, [5.0, 6.0, 7.0, 2.0]);
            store_vec(e, body + 0x130, [1.0, 2.0, 3.0, 0.0]);
            store_vec(e, body + 0x180, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, data + 0x180, [9.0; 4]);
            let output = e.mem.alloc(0x180);
            args![this, 0x1234u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_calc_kmph() {
        Diff::new(entry!(0x00e3_7820, group_ops::hkpvehicleinstance::hkp_vehicle_instance_calc_kmph(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });

        let (this, _) = vehicle(e, 0);
        let body = e.mem.u32(this + 0x18);
        store_vec(e, body + 0x1b0, [3.0, 4.0, 0.0, 0.0]);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f64(0x0101_2640, 3600.0);
        e.mem.set_f64(0x010e_b828, 1609.344);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_calc_mph() {
        Diff::new(entry!(0x00e3_7880, group_ops::hkpvehicleinstance::hkp_vehicle_instance_calc_mph(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });

        let (this, _) = vehicle(e, 0);
        let body = e.mem.u32(this + 0x18);
        store_vec(e, body + 0x1b0, [3.0, 4.0, 0.0, 0.0]);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        e.mem.set_f64(0x0101_2640, 3600.0);
        e.mem.set_f64(0x010e_b828, 1609.344);
        let kmph = e.call(0x00e3_7820, &args![this]).f32();
        assert_eq!(kmph, ((5.0f64 / 1000.0) * 3600.0) as f32);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_add_to_world() {
        Diff::new(entry!(
            0x00e3_78e0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_add_to_world(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_14d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let _body = e.mem.u32(this + 0x18);
            let wheel_collide = object_with_slots(e, &log, &[0x20]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            log_callees(e, &log, &[0x00c9_14d0]);
            args![this, 0x777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_remove_from_world() {
        Diff::new(entry!(
            0x00e3_7910,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_remove_from_world(Ptr)
        ))
        .goes_by_address(&[0x00c9_1620])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            e.mem.set_u32(body + 8, 0x888);
            let wheel_collide = object_with_slots(e, &log, &[0x24]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            log_callees(e, &log, &[0x00c9_1620]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_before_collision_detection() {
        Diff::new(entry!(
            0x00e3_7940,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_before_collision_detection(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f700, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _body, _info, entry) = wheel_fixture(e, &log);
            let tracker = e.mem.alloc(0x10);
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            e.mem.set_u32(this + 0x34, tracker);
            e.mem.set_f32(entries + 0x20, 1.5);
            e.mem.set_f32(entry, 0.5);
            let wheel_collide = object_with_slots(e, &log, &[0x18]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            vector_writer(e, &log, SET_ROTATED_DIR, [0.0, 1.0, 0.0, 0.0]);
            vector_writer(e, &log, SET_TRANSFORMED_POS, [10.0, 20.0, 30.0, 1.0]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_wheels() {
        Diff::new(entry!(
            0x00e3_7aa0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_wheels(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data, _body, _info, _) = wheel_fixture(e, &log);
            let tracker = e.mem.alloc(0x10);
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            e.mem.set_u32(this + 0x34, tracker);
            let scales = e.mem.alloc(8);
            e.mem.set_f32(scales, 2.0);
            e.mem.set_u32(this + 0xc0, scales);
            store_vec(e, entries + 0x10, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, data + 0x50, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f64(0x0101_1588, 0.5);
            store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
            vector_double(e, &log, SET_ROTATED_DIR, 2);
            let source = e.mem.alloc(0x60);
            store_vec(e, source, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, source + 0x10, [5.0, 6.0, 7.0, 8.0]);
            e.mem.set_f32(source + 0x20, 1.5);
            e.mem.set_u32(source + 0x24, 0xaaaa);
            e.mem.set_u32(source + 0x28, 0x1111);
            e.mem.set_u32(source + 0x44, 0x2222);
            e.mem.set_f32(source + 0x48, 0.75);
            args![this, 0u32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_get_axle_params() {
        Diff::new(entry!(
            0x00e3_7d60,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_get_axle_params(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, data, _, _, _) = wheel_fixture(e, &log);
            e.mem.set_i32(data + 0x9c, 1);
            let grounds = e.mem.alloc(8);
            let accumulators = e.mem.alloc(0x80);
            e.mem.write(accumulators, &[0xff; 0x80]);
            let bases = e.mem.alloc(0x80);
            let axles = e.mem.alloc(0x60);
            store_vec(e, axles + 0x10, [3.0, 0.0, 0.0, 0.0]);
            store_vec(e, axles + 0x20, [0.0, 0.0, 2.0, 0.0]);
            args![this, 0u32, grounds, accumulators, bases, axles].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn passes_the_step_floats_to_the_solver_call() {
        Diff::new(entry!(
            0x00e3_8080,
            group_ops::hkpvehicleinstance::passes_the_step_floats_to_the_solver_call(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _data) = vehicle(e, 0);
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 1.5);
            e.mem.set_f32(step_info + 0xc, 2.5);
            let sink = Rc::clone(&log);
            e.register_double(0x00e5_9a40, move |e, a| {
                let mut logged = a.to_vec();
                logged.extend([e.mem.u32(a[0]), e.mem.u32(a[0] + 4)]);
                sink.borrow_mut().push((0x00e5_9a40, logged));
                Ret::default()
            });
            args![this, step_info, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn combines_the_columns_and_calls_the_motion() {
        Diff::new(entry!(
            0x00e3_80c0,
            group_ops::hkpvehicleinstance::combines_the_columns_and_calls_the_motion(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            install_vtable(e, &log, body + 0xe0, &[0x44, 0x40]);
            vector_double(e, &log, SLOT_BASE + 0x44, 1);
            store_vec(e, body + 0xf0, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, body + 0x100, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, body + 0x110, [0.0, 0.0, 1.0, 0.0]);
            let vector = e.mem.alloc(0x40);
            store_vec(e, vector + 0x20, [1.0, 2.0, 3.0, 0.0]);
            args![this, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_apply_results_to_wheel_info() {
        Diff::new(entry!(
            0x00e3_8310,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_apply_results_to_wheel_info(
                Ptr, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, body, info, entry) = wheel_fixture(e, &log);
            vector_writer(e, &log, SET_ROTATED_DIR, [1.0, 0.0, 0.0, 0.0]);
            for (k, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(this + 0x54 + 4 * k as u32, value);
            }
            store_vec(e, body + 0x1b0, [2.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(entry, 1.5);
            e.mem.set_f32(info + 0xc4, 0.25);
            let axle_grounds = e.mem.alloc(8);
            let axle_records = e.mem.alloc(0x60);
            args![this, 0.5f32, axle_grounds, axle_records].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_calc_current_position_and_rotation() {
        Diff::new(entry!(
            0x00e3_84e0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_calc_current_position_and_rotation(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cb_2450, 0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 1);
            let info = e.mem.alloc(0xe0);
            e.mem.set_u32(this + 0x48, info);
            log_callees(e, &log, &[0x00cb_2450, 0x00c6_6320]);
            e.mem.set_f32(info + 0xc4, 0.5);
            e.mem.set_f32(info + 0x70, 2.0);
            store_vec(e, info + 0x80, [1.0, 1.0, 1.0, 0.0]);
            let frame = e.mem.alloc(0x180);
            store_vec(e, frame + 0xf0, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, frame + 0x100, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, frame + 0x110, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, frame + 0x120, [10.0, 20.0, 30.0, 1.0]);
            let entries = e.mem.alloc(0x10);
            let array = e.mem.alloc(0x30);
            e.mem.set_u32(entries + 8, array);
            store_vec(e, array, [1.0, 2.0, 3.0, 0.0]);
            let position = e.mem.alloc(0x10);
            let rotation = e.mem.alloc(0x10);
            args![this, frame, entries, 0u32, position, rotation].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_simulate_vehicle() {
        Diff::new(entry!(
            0x00e3_85e0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_simulate_vehicle(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c9_c1d0,
            0x00e3_75a0,
            0x00e3_7d60,
            0x00e3_7740,
            0x00e3_76e0,
            0x00e3_8080,
            0x00e3_80c0,
            0x00e3_8310,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
            let observer = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x44, observer);
            log_callees(
                e,
                &log,
                &[
                    ENTITY_ACTIVATE,
                    BUILD_ACCUMULATORS,
                    BUILD_AXLE_BASIS,
                    SET_ROTATED_DIR,
                    0x00e5_9a40,
                ],
            );
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.125);
            let vectors = e.mem.alloc(0x20);
            let forces_ref = e.mem.alloc(8);
            let inputs_ref = e.mem.alloc(8);
            args![this, step_info, vectors, forces_ref, inputs_ref].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn round_trips_the_wheel_flags_and_the_float() {
        Diff::new(entry!(
            0x00e3_8a30,
            group_ops::hkpvehicleinstance::round_trips_the_wheel_flags_and_the_float(
                Ptr, f32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            let component = object_with_slots(e, &log, &[0xc]);
            e.mem.set_u32(this + 0x30, component);
            let flags = e.mem.alloc(8);
            e.mem.write(flags, &[5, 6]);
            e.mem.set_u32(this + 0xa0, flags);
            e.mem.set_u32(this + 0xa4, 2);
            e.mem.set_f32(this + 0xac, 1.5);
            let target = e.mem.alloc(0x40);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                let bytes = e.mem.u32(a[4] + 0xc);
                sink.borrow_mut()
                    .push((a.to_vec(), e.mem.bytes(bytes, 2), e.mem.f32(a[4] + 0x18)));
                e.mem.write(bytes, &[8, 9]);
                e.mem.set_f32(a[4] + 0x18, 3.5);
                Ret::default()
            });
            args![this, 0.5f32, 0x66u32, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_constructor() {
        Diff::new(entry!(0x00e3_8b20, group_ops::hkpvehicleinstance::hkp_vehicle_instance_constructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        log_callees(e, &log, &[UNARY_ACTION_CONSTRUCTOR]);
        let this = e.mem.alloc(0x100);
        e.mem.write(this, &[0xff; 0x100]);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_destructor() {
        Diff::new(entry!(
            0x00e3_8bf0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d2_b2b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (_, _allocator) = memory(e, &log);
            log_callees(e, &log, &[REMOVE_REFERENCE, UNARY_ACTION_DESTRUCTOR]);
            let this = e.mem.alloc(0x100);
            let objects = [
                (0x1c, 0x11),
                (0x20, 0x12),
                (0x24, 0),
                (0x28, 0x14),
                (0x2c, 0x15),
                (0x30, 0),
                (0x34, 0x17),
                (0x38, 0x18),
                (0x3c, 0x19),
                (0x44, 0),
                (0x9c, 0x1b),
                (0x40, 0x1c),
            ];
            for (offset, object) in objects {
                e.mem.set_u32(this + offset, object);
            }
            for (array, buffer, size, capacity) in [
                (0xc0, 0x5000, 3, 4),
                (0xa0, 0x6000, 2, 0x8000_0008),
                (0x48, 0x7000, 1, 2),
            ] {
                e.mem.set_u32(this + array, buffer);
                e.mem.set_u32(this + array + 4, size);
                e.mem.set_u32(this + array + 8, capacity);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn round_trips_the_wheel_floats() {
        Diff::new(entry!(
            0x00e3_8d50,
            group_ops::hkpvehicleinstance::round_trips_the_wheel_floats(Ptr, f32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let (_, _allocator) = memory(e, &log);
            array_reserve(e, &log);
            let component = object_with_slots(e, &log, &[0x0c]);
            e.mem.set_u32(this + 0x24, component);
            let floats = e.mem.alloc(8);
            e.mem.set_f32(floats, 1.5);
            e.mem.set_f32(floats + 4, 2.5);
            e.mem.set_u32(this + 0xc0, floats);
            e.mem.set_u32(this + 0xc4, 2);
            e.mem.set_f32(this + 0xbc, 0.75);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                let local = a[4];
                let copy = e.mem.u32(local + 4);
                sink.borrow_mut().push((
                    a.to_vec(),
                    e.mem.f32(local),
                    e.mem.f32(copy),
                    e.mem.f32(copy + 4),
                ));
                e.mem.set_f32(local, 9.0);
                e.mem.set_f32(copy, 7.0);
                Ret::default()
            });
            args![this, 0.25f32, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_update_components() {
        Diff::new(entry!(
            0x00e3_8e60,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_update_components(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e3_7aa0,
            0x00e3_6f60,
            0x00e3_8d50,
            0x00e3_6fa0,
            0x00e3_7020,
            0x00e3_8a30,
            0x00e3_71a0,
            0x00e3_7080,
            0x00e3_9400,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _, _, _, entry) = wheel_fixture(e, &log);
            let (router, _) = memory(e, &log);
            array_reserve(e, &log);
            let components = install_components(e, &log, this);
            let top = e.mem.alloc(0x100);
            e.mem.set_f32(top, 1.0);
            e.mem.set_u32(router, top);

            let tracker = components[5];
            let entries = e.mem.alloc(0x30);
            e.mem.set_u32(tracker + 8, entries);
            store_vec(e, entries + 0x10, [0.0, 0.0, 1.0, 0.0]);
            e.mem.set_f64(0x0101_1588, 0.5);
            store_vec(e, NEGATIVE_HALVES, [-0.5; 4]);
            log_callees(e, &log, &[SET_ROTATED_DIR]);
            let scales = e.mem.alloc(8);
            e.mem.set_f32(scales, 2.0);
            e.mem.set_u32(this + 0xc0, scales);
            e.mem.set_u32(this + 0xc4, 1);
            e.mem.set_u32(this + 0xa4, 1);
            e.mem.set_f32(entry, 2.0);
            let result_component = components[4];
            let sink = Rc::clone(&log);
            let during = Rc::new(RefCell::new(0u32));
            let seen_top = Rc::clone(&during);
            e.register_double(SLOT_BASE + 0xc, move |e, a| {
                sink.borrow_mut().push((SLOT_BASE + 0xc, a.to_vec()));
                if a[0] == result_component {
                    let floats = e.mem.u32(a[4]);
                    e.mem.set_f32(floats, 3.0);
                    *seen_top.borrow_mut() = e.mem.u32(router);
                }
                Ret::default()
            });
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.5);
            let wheel_source = e.mem.alloc(0x60);
            let vectors = e.mem.alloc(0x20);
            let inputs_ref = e.mem.alloc(8);
            e.mem.set_u32(inputs_ref, 0x77);
            let outputs = e.mem.alloc(8);
            let outputs_ref = e.mem.alloc(8);
            e.mem.set_u32(outputs_ref, outputs);
            args![
                this,
                step_info,
                wheel_source,
                vectors,
                inputs_ref,
                outputs_ref
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_step_vehicle_using_wheel_collide_output() {
        Diff::new(entry!(0x00e3_9030, group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(Ptr, u32, u32))).goes_by_address(&[0x00e3_8e60,0x00e3_85e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (this, _) = vehicle(e, 0);
        let body = e.mem.u32(this + 0x18);
        memory(e, &log);
        array_reserve(e, &log);
        let _components = install_components(e, &log, this);
        install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
        log_callees(
            e,
            &log,
            &[
                ENTITY_ACTIVATE,
                BUILD_ACCUMULATORS,
                BUILD_AXLE_BASIS,
                SET_ROTATED_DIR,
                0x00e5_9a40,
            ],
        );
        let step_info = e.mem.alloc(0x10);
        e.mem.set_f32(step_info + 8, 0.25);
        let collision = e.mem.alloc(0x60);
        let _frame = e.next_stack_local(0xc4);
args![this, step_info, collision].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_step_vehicle() {
        Diff::new(entry!(
            0x00e3_9190,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_step_vehicle(Ptr, u32)
        ))
        .goes_by_address(&[0x00e3_7940, 0x00c8_5750, 0x00e3_9030])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, _) = vehicle(e, 0);
            let body = e.mem.u32(this + 0x18);
            let (router, _) = memory(e, &log);
            e.mem.set_u32(router, 0x2000);
            array_reserve(e, &log);
            install_components(e, &log, this);
            let wheel_collide = object_with_slots(e, &log, &[0x10, 0x18]);
            e.mem.set_u32(this + 0x3c, wheel_collide);
            install_vtable(e, &log, body + 0xe0, &[0x5c, 0x60, 0x44, 0x40]);
            log_callees(
                e,
                &log,
                &[
                    ENTITY_ACTIVATE,
                    BUILD_ACCUMULATORS,
                    BUILD_AXLE_BASIS,
                    SET_ROTATED_DIR,
                    0x00e5_9a40,
                ],
            );
            let step_info = e.mem.alloc(0x10);
            e.mem.set_f32(step_info + 8, 0.25);
            args![this, step_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_clone() {
        Diff::new(entry!(0x00e3_9210, group_ops::hkpvehicleinstance::hkp_vehicle_instance_clone(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00e3_8b20,0x00e3_9480]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (this, _) = vehicle(e, 0);
        memory(e, &log);
        log_callees(e, &log, &[0x00e3_9480, ADD_REFERENCE]);
        let sink = Rc::clone(&log);
        e.register_double(0x00e3_8b20, move |e, a| {
            sink.borrow_mut().push((0x00e3_8b20, a.to_vec()));
            let offsets = [0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x44, 0x40];
            for (k, offset) in offsets.into_iter().enumerate() {
                e.mem.set_u32(a[0] + offset, 0x100 + k as u32);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let wheel_collide = object_with_slots(e, &log, &[0x1c]);
        let cloned = e.mem.alloc(0x10);
        slot_double(e, &log, 0x1c, cloned);
        e.mem.set_u32(this + 0x3c, wheel_collide);
        let component = object_with_slots(e, &log, &[0xc]);
        slot_double(e, &log, 0xc, 0x1234);
        e.mem.set_u32(this + 0x9c, component);
        let middle = e.mem.alloc(8);
        e.mem.set_u32(middle, 0x5000);
        let holder = e.mem.alloc(8);
        e.mem.set_u32(holder, middle);
args![this, holder, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_instance_apply_action() {
        Diff::new(entry!(
            0x00e3_92f0,
            group_ops::hkpvehicleinstance::hkp_vehicle_instance_apply_action(Ptr, u32)
        ))
        .goes_by_address(&[0x00e3_9190])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            log_callees(e, &log, &[0x00e3_9190]);
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn frees_both_arrays() {
        Diff::new(entry!(
            0x00e3_9400,
            group_ops::hkpvehicleinstance::frees_both_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let log = Rc::new(RefCell::new(Vec::new()));
            let (_, _allocator) = memory(e, &log);
            let this = e.mem.alloc(0x40);
            for (array, buffer, size, capacity) in [(0xc, 0x5000, 5, 7), (0, 0x6000, 3, 3)] {
                e.mem.set_u32(this + array, buffer);
                e.mem.set_u32(this + array + 4, size);
                e.mem.set_u32(this + array + 8, capacity);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_instance_state() {
        Diff::new(entry!(0x00e3_9480, group_ops::hkpvehicleinstance::copies_the_instance_state(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00e3_9300]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_, _allocator) = memory(e, &log);
        array_reserve(e, &log);
        log_callees(e, &log, &[STRING_PTR_ASSIGN, RECORD_ASSIGN]);
        let source = e.mem.alloc(0x100);
        let this = e.mem.alloc(0x100);
        e.mem.set_u16(source + 4, 0x1111);
        e.mem.set_u16(source + 6, 0x2222);
        for (k, offset) in [8u32, 0xc, 0x10].into_iter().enumerate() {
            e.mem.set_u32(source + offset, 0x100 + k as u32);
        }
        for k in 0..12u32 {
            e.mem.set_u32(source + 0x18 + 4 * k, 0x200 + k);
        }
        let records = e.mem.alloc(0x1c0);
        e.mem.set_u32(records + 0xe0, 0xabcd);
        e.mem.set_u32(records + 0xe0 + 0xdc, 0xdcba);
        e.mem.set_u32(source + 0x48, records);
        e.mem.set_u32(source + 0x4c, 2);
        e.mem.set_u32(source + 0x50, 2);
        for k in 0..0x12u32 {
            e.mem.set_u32(source + 0x54 + 4 * k, 0x300 + k);
        }
        e.mem.set_u32(source + 0x9c, 0x9c9c);
        let flags = e.mem.alloc(8);
        e.mem.write(flags, &[7, 8, 9]);
        e.mem.set_u32(source + 0xa0, flags);
        e.mem.set_u32(source + 0xa4, 3);
        for (offset, value) in [
            (0xac, 1.5f32),
            (0xb4, 2.5),
            (0xb8, 3.5),
            (0xbc, 4.5),
            (0xd0, 6.5),
        ] {
            e.mem.set_f32(source + offset, value);
        }
        e.mem.set_u8(source + 0xb0, 4);
        let floats = e.mem.alloc(8);
        e.mem.set_f32(floats, 1.25);
        e.mem.set_f32(floats + 4, 2.25);
        e.mem.set_u32(source + 0xc0, floats);
        e.mem.set_u32(source + 0xc4, 2);
        e.mem.write(source + 0xcc, &[1, 2, 3]);
        let own = e.mem.alloc(0xe0);
        e.mem.set_u32(this + 0x48, own);
        e.mem.set_u32(this + 0x4c, 1);
        e.mem.set_u32(this + 0x50, 1);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod hkainterleaveduncompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    use std::rc::Rc;
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const ONES: u32 = 0x010e_c7f0;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    const SAMPLE_SLOT: u32 = 0x0900_0010;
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
    fn transforms() -> Vec<[Vec4; 3]> {
        let upright: Vec4 = [0.0, 0.0, 0.0, 1.0];
        let sideways: Vec4 = [0.0, 0.0, 1.0, 0.0];
        let one: Vec4 = [1.0; 4];
        let two: Vec4 = [2.0; 4];
        vec![
            [[0.0; 4], upright, one],
            [[0.0; 4], upright, one],
            [[4.0, 8.0, 12.0, 16.0], upright, one],
            [[1.0, 2.0, 3.0, 4.0], upright, one],
            [[8.0, 16.0, 24.0, 32.0], upright, two],
            [[5.0, 6.0, 7.0, 8.0], sideways, two],
        ]
    }
    pub(crate) type Vec4 = [f32; 4];
    const TOTAL_FLOATS: u32 = 0x38;
    const TOTAL_TRANSFORMS: u32 = 0x2c;
    const FLOATS: u32 = 0x34;
    const GET_FRAME_AND_DELTA: u32 = 0x00e2_f7c0;
    const QUATERNION_STEP: u32 = 0x0056_11c0;
    const TRANSFORMS: u32 = 0x28;
    fn answer_frame(e: &mut Engine, calls: &Calls, frame: u32, delta: f32) {
        let log = Rc::clone(calls);
        e.register_double(GET_FRAME_AND_DELTA, move |e, a| {
            log.borrow_mut().push((GET_FRAME_AND_DELTA, a.to_vec()));
            e.mem.set_u32(a[2], frame);
            e.mem.set_f32(a[3], delta);
            Ret::default()
        });
    }
    fn output(e: &mut Engine, words: u32) -> u32 {
        let at = e.mem.alloc(4 * words);
        for word in 0..words {
            e.mem.set_u32(at + 4 * word, UNTOUCHED);
        }
        at
    }
    fn quaternion_step(e: &mut Engine, calls: &Calls) {
        let log = Rc::clone(calls);
        e.register_double(QUATERNION_STEP, move |e, a| {
            let seen = load_vec(e, a[0]);
            log.borrow_mut()
                .push((QUATERNION_STEP, seen.map(f32::to_bits).to_vec()));
            e.mem.set_f32(a[0], seen[0] + 100.0);
            Ret::default()
        });
    }
    fn samples(e: &mut Engine, anim: u32, transforms: &[[Vec4; 3]], floats: &[f32]) -> (u32, u32) {
        let transform_array = e.mem.alloc(48 * transforms.len() as u32 + 16);
        for (index, parts) in transforms.iter().enumerate() {
            for (part, vector) in parts.iter().enumerate() {
                store_vec(
                    e,
                    transform_array + 48 * index as u32 + 16 * part as u32,
                    *vector,
                );
            }
        }
        let float_array = e.mem.alloc(4 * floats.len() as u32 + 64);
        for (index, value) in floats.iter().enumerate() {
            e.mem.set_f32(float_array + 4 * index as u32, *value);
        }
        e.mem.set_u32(anim + TRANSFORMS, transform_array);
        e.mem
            .set_u32(anim + TOTAL_TRANSFORMS, transforms.len() as u32);
        e.mem.set_u32(anim + FLOATS, float_array);
        e.mem.set_u32(anim + TOTAL_FLOATS, floats.len() as u32);
        (transform_array, float_array)
    }
    fn track_list(e: &mut Engine, tracks: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * tracks.len() as u32);
        for (index, track) in tracks.iter().enumerate() {
            e.mem.set_u16(at + 2 * index as u32, *track);
        }
        at
    }
    const UNTOUCHED: u32 = 0x4242_4242;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn chunk_records(e: &mut Engine, anim: u32, transform_array: u32, floats: &[f32]) -> u32 {
        let chunks = e.mem.alloc(0x30);
        e.mem.set_u32(chunks, anim);
        e.mem.set_u32(chunks + 0xc, transform_array + 2 * 48);
        let block = e.mem.alloc(4 * floats.len() as u32 + 16);
        let data = block + 8;
        for (index, value) in floats.iter().enumerate() {
            e.mem.set_f32(data + 4 * index as u32, *value);
        }
        e.mem.set_u32(chunks + 0x18, data & !0xf);
        e.mem.set_u8(chunks + 0x20, (data & 0xf) as u8);
        chunks
    }
    const DURATION: u32 = 0xc;
    fn partial_scene(e: &mut Engine) -> u32 {
        let anim = animation(e, 2, 3);
        e.mem.set_f32(anim + DURATION, 2.0);
        let floats = [
            1.0,
            2.0,
            3.0,
            10.0,
            20.0,
            30.0,
            f32::from_bits(0x7f80_0001),
            24.0,
            34.0,
        ];
        samples(e, anim, &transforms(), &floats);
        anim
    }
    fn profile(e: &mut Engine) -> (u32, u32) {
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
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
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    #[test]
    fn sample_tracks() {
        Diff::new(entry!(
            0x00e3_f920,
            group_ops::hkainterleaveduncompressedanimation::sample_tracks(Ptr, f32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            let log = Rc::clone(&calls);
            e.register_double(SAMPLE_SLOT, move |_, a| {
                log.borrow_mut().push((SAMPLE_SLOT, a.to_vec()));
                Ret::default()
            });
            let anim = animation(e, 2, 3);
            args![
                anim,
                f32::from_bits(0x7f80_0001),
                0x1000u32,
                0x2000u32,
                0x3000u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_max_size_of_combined_data_chunks() {
        Diff::new(entry!(0x00e3_f970, group_ops::hkainterleaveduncompressedanimation::get_max_size_of_combined_data_chunks(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }

        for (transforms, floats, chunks) in [
            (0u32, 0u32, 1u32),
            (2, 0, 2),
            (0, 3, 2),
            (2, 3, 3),
            (u32::MAX, u32::MAX, 1),
        ] {
            let anim = animation(e, transforms, floats);
            let got = e.call(0x00e3_f950, &args![anim, 0u32, 0u32]).u32();
            assert_eq!(got, chunks, "{transforms} {floats}");
        }
        let anim = animation(e, 2, 3);

args![anim].to_vec()
}).run().assert_same();
    }

    #[test]
    fn get_num_original_frames() {
        Diff::new(entry!(0x00e3_f990, group_ops::hkainterleaveduncompressedanimation::get_num_original_frames(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }

        let anim = animation(e, 4, 3);
        e.mem.set_u32(anim + TOTAL_TRANSFORMS, 42);
        e.mem.set_u32(anim + TOTAL_FLOATS, 100);
args![anim].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sample_individual_transform_tracks() {
        Diff::new(entry!(
            0x00e3_f9b0,
            group_ops::hkainterleaveduncompressedanimation::sample_individual_transform_tracks(
                Ptr, f32, Ptr, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00e2_f7c0, 0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            quaternion_step(e, &calls);
            answer_frame(e, &calls, 1, 0.25);
            let anim = animation(e, 2, 0);
            samples(e, anim, &transforms(), &[]);
            let tracks = track_list(e, &[1, 0xffff, 5, 0]);
            let out = output(e, 4 * 12);
            args![anim, 1.5f32, tracks, 4u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_individual_float_tracks() {
        Diff::new(entry!(
            0x00e3_fb60,
            group_ops::hkainterleaveduncompressedanimation::sample_individual_float_tracks(
                Ptr, f32, Ptr, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00e2_f7c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            answer_frame(e, &calls, 1, 0.25);
            let anim = animation(e, 0, 3);
            samples(
                e,
                anim,
                &[],
                &[1.0, 2.0, 3.0, 10.0, 20.0, 30.0, 14.0, 24.0, 34.0],
            );

            let tracks = track_list(e, &[1, 0, 0xffff, 7, 2]);
            let out = output(e, 5);
            args![anim, 1.5f32, tracks, 5u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_data_chunks() {
        Diff::new(entry!(
            0x00e3_fd20,
            group_ops::hkainterleaveduncompressedanimation::get_data_chunks(
                Ptr, u32, u32, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let anim = animation(e, 2, 3);
            e.mem.set_u32(anim + TRANSFORMS, 0x0123_4560);
            e.mem.set_u32(anim + FLOATS, 0x0123_4568);
            let out = e.mem.alloc(0x30);
            for offset in [8, 0x14, 0x20] {
                e.mem.set_u8(out + offset, 0xaa);
            }
            args![anim, 3u32, 0u32, out, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_partial_with_data_chunks() {
        Diff::new(entry!(
            0x00e3_fda0,
            group_ops::hkainterleaveduncompressedanimation::sample_partial_with_data_chunks(
                u32, f32, u32, u32, u32, u32, Ptr, u32
            )
        ))
        .goes_by_address(&[0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            quaternion_step(e, &calls);
            let anim = animation(e, 2, 3);
            let (transform_array, _) = samples(e, anim, &transforms(), &[]);
            let chunks = chunk_records(
                e,
                anim,
                transform_array,
                &[10.0, 20.0, 30.0, 14.0, 24.0, 34.0, 40.0, 50.0],
            );
            let transforms_out = output(e, 24);
            let floats_out = output(e, 6);
            args![
                7u32,
                0.25f32,
                2u32,
                transforms_out,
                5u32,
                floats_out,
                chunks,
                3u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_partial_tracks() {
        Diff::new(entry!(
            0x00e3_ffc0,
            group_ops::hkainterleaveduncompressedanimation::sample_partial_tracks(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            answer_frame(e, &calls, 0, 0.0);
            let (_stream, _records) = profile(e);
            let anim = partial_scene(e);
            let transform_array = e.mem.u32(anim + TRANSFORMS);
            e.mem.set_u32(transform_array + 4 * 48 + 0x10, 0x7f80_0001);
            let time = [3.0f32, 2.0][0];
            let transforms_out = output(e, 24);
            let floats_out = output(e, 5);
            args![anim, time, 2u32, transforms_out, 4u32, floats_out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvehicleraycastwheelcollide {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PHANTOM_SET_AABB: u32 = 0x00cf_24a0;
    const SLOT_BASE: u32 = 0x0900_0000;
    fn object_with_slots(e: &mut Engine, log: &Log, slots: &[u32]) -> u32 {
        let object = e.mem.alloc(0x400);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(object, table);
        for &slot in slots {
            e.mem.set_u32(table + slot, SLOT_BASE + slot);
            log_callees(e, log, &[SLOT_BASE + slot]);
        }
        object
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn log_callees(e: &mut Engine, log: &Log, addresses: &[u32]) {
        for &address in addresses {
            let sink = Rc::clone(log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
    }
    const PHANTOM_CAST_RAY: u32 = 0x00cf_26b0;
    const WORLD_ADD_PHANTOM: u32 = 0x00c9_36a0;
    const WORLD_REMOVE_PHANTOM: u32 = 0x00c9_2c70;
    const ADD_OVERLAP_LISTENER: u32 = 0x00d0_7de0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;
    fn memory(e: &mut Engine, log: &Log, block: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = object_with_slots(e, log, &[4]);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SLOT_BASE + 4, move |_, a| {
            sink.borrow_mut().push((SLOT_BASE + 4, a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (router, allocator)
    }
    fn vehicle(e: &mut Engine, wheels: u8) -> (u32, u32, u32) {
        let vehicle = e.mem.alloc(0x80);
        let data = e.mem.alloc(0xa0);
        let infos = e.mem.alloc(0xe0 * 4);
        e.mem.set_u8(data + 0x20, wheels);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(vehicle + 0x48, infos);
        (vehicle, data, infos)
    }
    const REJECT_CHASSIS_LISTENER_DESTRUCTOR: u32 = 0x00e3_60f0;
    const REMOVE_OVERLAP_LISTENER: u32 = 0x00d0_7c80;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    const NEGATIVE_ONE: u32 = 0x0101_a6b0;
    fn output_vehicle(e: &mut Engine) -> (u32, u32, u32, u32) {
        let (vehicle, data, infos) = vehicle(e, 2);
        let holder = e.mem.alloc(0x10);
        let rests = e.mem.alloc(0x100);
        e.mem.set_u32(holder + 8, rests);
        e.mem.set_f32(rests + 0x30 + 0x20, 0.25);
        e.mem.set_u32(vehicle + 0x34, holder);
        let parameters = e.mem.alloc(0x80);
        e.mem.set_f32(parameters + 0x28, 0.5);
        e.mem.set_u32(data + 0x8c, parameters);
        e.mem.set_f32(data + 0x84, 0.5);
        let body = e.mem.alloc(0x200);
        e.mem.set_u32(vehicle + 0x18, body);
        let info = infos + 0xe0;
        store_vec(e, info + 0x50, [10.0, 20.0, 30.0, 1.0]);
        store_vec(e, info + 0x60, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, info + 0x80, [0.0, -1.0, 0.0, 0.0]);
        (vehicle, data, info, body)
    }
    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection() {
        Diff::new(entry!(0x00e4_1e70, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection(Ptr, u32))).goes_by_address(&[0x00cf_24a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let this = object_with_slots(e, &log, &[0x34]);
        e.mem.set_u32(this + 0x10, 0x6000);
        let sink = Rc::clone(&log);
        e.register_double(SLOT_BASE + 0x34, move |e, a| {
            sink.borrow_mut().push((SLOT_BASE + 0x34, a.to_vec()));
            e.mem.set_u32(a[2], 0xabcd);
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(PHANTOM_SET_AABB, move |e, a| {
            let mut logged = a.to_vec();
            logged.push(e.mem.u32(a[1]));
            sink.borrow_mut().push((PHANTOM_SET_AABB, logged));
            Ret::default()
        });
args![this, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel() {
        Diff::new(entry!(0x00e4_1eb0, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel(Ptr, u32, u32))).goes_by_address(&[0x00cf_26b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, 0x77);
        e.mem.set_u32(this + 0x10, 0x6000);
        let wheel = e.mem.alloc(0x80);
        for k in 0..8u32 {
            e.mem.set_u32(wheel + 0x50 + 4 * k, 0x100 + k);
        }
        let sink = Rc::clone(&log);
        e.register_double(PHANTOM_CAST_RAY, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend((0..8).map(|k| e.mem.u32(a[1] + 4 * k)));
            logged.push(u32::from(e.mem.u8(a[1] + 0x20)));
            logged.push(e.mem.u32(a[1] + 0x24));
            sink.borrow_mut().push((PHANTOM_CAST_RAY, logged));
            Ret::default()
        });
args![this, wheel, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_add_to_world() {
        Diff::new(entry!(0x00e4_1ef0, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_add_to_world(Ptr, u32))).goes_by_address(&[0x00c9_36a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        log_callees(e, &log, &[WORLD_ADD_PHANTOM]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x10, 0x6000);
args![this, 0x7777u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_remove_from_world() {
        Diff::new(entry!(0x00e4_1f00, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_remove_from_world(Ptr))).goes_by_address(&[0x00c9_2c70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        log_callees(e, &log, &[WORLD_REMOVE_PHANTOM]);
        let this = e.mem.alloc(0x20);
        let phantom = e.mem.alloc(0x20);
        e.mem.set_u32(phantom + 8, 0x7777);
        e.mem.set_u32(this + 0x10, phantom);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_init() {
        Diff::new(entry!(
            0x00e4_1f30,
            group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_init(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_2cb0, 0x00d0_7de0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let this = object_with_slots(e, &log, &[0x34]);
            e.mem.set_u32(this + 0xc, 0x66);
            let block = e.mem.alloc(0x100);
            let (_, _allocator) = memory(e, &log, block);
            let sink = Rc::clone(&log);
            e.register_double(SLOT_BASE + 0x34, move |e, a| {
                sink.borrow_mut().push((SLOT_BASE + 0x34, a.to_vec()));
                e.mem.set_u32(a[2], 0xabcd);
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(PHANTOM_CONSTRUCT, move |e, a| {
                let mut logged = a.to_vec();
                logged.push(e.mem.u32(a[1]));
                sink.borrow_mut().push((PHANTOM_CONSTRUCT, logged));
                Ret {
                    eax: 0x6000,
                    ..Ret::default()
                }
            });
            log_callees(e, &log, &[ADD_OVERLAP_LISTENER]);
            let vehicle = e.mem.alloc(0x40);
            e.mem.set_u32(vehicle + 0x18, 0x8000);
            args![this, vehicle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_destructor() {
        Diff::new(entry!(
            0x00e4_1fc0,
            group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_destructor(
                Ptr
            )
        ))
        .goes_by_address(&[0x00d0_7c80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            log_callees(
                e,
                &log,
                &[
                    REMOVE_OVERLAP_LISTENER,
                    REMOVE_REFERENCE,
                    REJECT_CHASSIS_LISTENER_DESTRUCTOR,
                ],
            );
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x10, 0x6000);
            e.mem.set_u32(this + 0x20, 0x8010);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb() {
        Diff::new(entry!(0x00e4_2010, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb(Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _data, infos) = vehicle(e, 3);
        let rays: [([f32; 4], [f32; 4]); 3] = [
            ([1.0, 5.0, 3.0, 9.0], [2.0, 4.0, 6.0, 0.0]),
            ([0.0, 7.0, 3.0, 1.0], [3.0, 3.0, 3.0, 3.0]),
            ([-1.0, 2.0, 2.0, 2.0], [2.0, 2.0, 10.0, 2.0]),
        ];
        for (k, (start, end)) in rays.into_iter().enumerate() {
            store_vec(e, infos + 0xe0 * k as u32 + 0x50, start);
            store_vec(e, infos + 0xe0 * k as u32 + 0x60, end);
        }
        let aabb = e.mem.alloc(0x20);
args![0u32, vehicle, aabb].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_collide_wheels() {
        Diff::new(entry!(0x00e4_20c0, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_collide_wheels(Ptr, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let this = object_with_slots(e, &log, &[0x38, 0x3c, 0x40, 0x2c]);
        let (vehicle, _data, infos) = vehicle(e, 2);
        let sink = Rc::clone(&log);
        e.register_double(SLOT_BASE + 0x38, move |e, a| {
            let mut logged = a.to_vec();
            logged.extend([0x10, 0x14, 0x20, 0x40].map(|k| e.mem.u32(a[2] + k)));
            sink.borrow_mut().push((SLOT_BASE + 0x38, logged));
            if a[1] == infos {
                e.mem.set_u32(a[2] + 0x50, 0x1234);
            }
            Ret::default()
        });
        let outputs = e.mem.alloc(0x200);
args![this, 0u32, vehicle, outputs].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result() {
        Diff::new(entry!(0x00e4_2190, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result(Ptr, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _data, _, body) = output_vehicle(e);
        e.mem.set_f64(NEGATIVE_ONE, -1.0);
        let owner = e.mem.alloc(0x200);
        let collidable = owner + 0x20;
        e.mem.set_u8(collidable + 0x18, 1);
        e.mem.set_u8(collidable + 0x10, 0xe0);
        e.mem.set_f32(owner + 0x90, 7.5);
        store_vec(e, body + 0x140, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, body + 0x1c0, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, body + 0x1b0, [1.0, 0.0, 0.0, 0.0]);
        let cast = e.mem.alloc(0x80);
        store_vec(e, cast, [0.0, 1.0, 0.0, 9.0]);
        e.mem.set_f32(cast + 0x10, 0.5);
        for k in 0..8u32 {
            e.mem.set_u32(cast + 0x20 + 4 * k, 0x100 + k);
        }
        e.mem.set_u32(cast + 0x50, collidable);
        let output = e.mem.alloc(0x60);
        e.mem.set_u32(output + 0x1c, 0xdead);
args![0u32, vehicle, 1u32, cast, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit() {
        Diff::new(entry!(0x00e4_23d0, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit(Ptr, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (vehicle, _, info, _) = output_vehicle(e);
        store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
        store_vec(e, info + 0x80, [0.0, -1.0, 2.0, 3.0]);
        let output = e.mem.alloc(0x60);
        for k in 0..0x18u32 {
            e.mem.set_u32(output + 4 * k, 0xdead);
        }
args![0u32, vehicle, 1u32, output].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands() {
        Diff::new(entry!(0x00e4_2460, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands(Ptr, u32, u32, u32, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let phantom = object_with_slots(e, &log, &[0x28]);
        e.mem.set_u32(phantom + 0xd0, 0xd0d0);
        e.mem.set_u32(phantom + 0xd4, 3);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, 0x66);
        e.mem.set_u32(this + 0x10, phantom);
        let (vehicle, _data, infos) = vehicle(e, 2);
        for k in 0..2u32 {
            store_vec(e, infos + 0xe0 * k + 0x50, [k as f32, 1.0, 2.0, 3.0]);
            store_vec(e, infos + 0xe0 * k + 0x60, [4.0, 5.0, k as f32, 6.0]);
        }
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x20, 0x99);
        let commands = e.mem.alloc(0x100);
args![this, vehicle, info, 0x55u32, commands, 0x1000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn initialises_the_object() {
        Diff::new(entry!(0x00e4_2550, group_ops::hkpvehicleraycastwheelcollide::initialises_the_object(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        for k in 0..0x10u32 {
            e.mem.set_u32(this + 4 * k, 0xaaaa_aaaa);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_clone() {
        Diff::new(entry!(0x00e4_2590, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_clone(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00e4_2550,0x00d0_7c80,0x00d0_7de0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let block = e.mem.alloc(0x40);
        let (_, _allocator) = memory(e, &log, block);
        log_callees(
            e,
            &log,
            &[ADD_REFERENCE, REMOVE_OVERLAP_LISTENER, ADD_OVERLAP_LISTENER],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x31);
        let cell = e.mem.alloc(8);
        e.mem.set_u32(cell, 0x7000);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, cell);
args![this, 0x8000u32, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_wheel_collide_get_phantoms() {
        Diff::new(entry!(0x00e4_2610, group_ops::hkpvehicleraycastwheelcollide::hkp_vehicle_ray_cast_wheel_collide_get_phantoms(Ptr, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_, _allocator) = memory(e, &log, 0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x10, 0x6000);
        let data = e.mem.alloc(8);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 1);
        e.mem.set_u32(array + 8, 2);
        e.mem.set_u32(data, 0x5000);
        let grown = e.mem.alloc(0x20);
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_GROW, move |e, a| {
            sink.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let old = e.mem.u32(a[1]);
            for k in 0..2 {
                let word = e.mem.u32(old + 4 * k);
                e.mem.set_u32(grown + 4 * k, word);
            }
            e.mem.set_u32(a[1], grown);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
args![this, array].to_vec()
}).run().assert_same();
    }
}

mod hkpvehicleraycastbatchingmanager {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const JOB_PREPARE: u32 = 0x00e5_cee0;
    const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;
    fn manager(e: &mut Engine, log: &Log, built: &[u32]) -> (u32, Vec<u32>, Vec<u32>) {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, built.len() as u32);
        e.mem.set_u16(this + 0x14, 4);
        let vtable = e.mem.alloc(0x100);
        for slot in [0x30u32, 0x3c, 0x40, 0x2c] {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            let sink = Rc::clone(log);
            let returns = built.to_vec();
            let mut known: Vec<u32> = Vec::new();
            e.register_double(SLOT_BASE + slot, move |_, a| {
                sink.borrow_mut().push((SLOT_BASE + slot, a.to_vec()));
                if !known.contains(&a[0]) {
                    known.push(a[0]);
                }
                let k = known.iter().position(|object| *object == a[0]).unwrap();
                Ret {
                    eax: if slot == 0x30 { returns[k] } else { 0 },
                    ..Ret::default()
                }
            });
        }
        let mut vehicles = Vec::new();
        let mut wheel_collides = Vec::new();
        for k in 0..built.len() as u32 {
            let vehicle = e.mem.alloc(0x40);
            let wheel_collide = e.mem.alloc(0x10);
            e.mem.set_u32(wheel_collide, vtable);
            e.mem.set_u32(vehicle + 0x3c, wheel_collide);
            e.mem.set_u32(array + 4 * k, vehicle);
            vehicles.push(vehicle);
            wheel_collides.push(wheel_collide);
        }
        (this, vehicles, wheel_collides)
    }
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const SLOT_BASE: u32 = 0x0900_0000;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STEP_VEHICLE_USING_OUTPUT: u32 = 0x00e3_9030;
    #[test]
    fn hkp_vehicle_ray_cast_batching_manager_get_buffer_size() {
        Diff::new(entry!(0x00e4_2ac0, group_ops::hkpvehicleraycastbatchingmanager::hkp_vehicle_ray_cast_batching_manager_get_buffer_size(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });

        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 0x14, 3);
        e.mem.set_u32(this + 0xc, 0x21);
args![this, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn lays_out_the_buffer() {
        Diff::new(entry!(
            0x00e4_2b00,
            group_ops::hkpvehicleraycastbatchingmanager::lays_out_the_buffer(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let this = e.mem.alloc(0x40);
            e.mem.set_u16(this + 0x14, 3);
            e.mem.set_u32(this + 0xc, 0x21);
            let layout = e.mem.alloc(0x10);
            args![this, 0x1000u32, 0u32, layout].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs() {
        Diff::new(entry!(0x00e4_2b50, group_ops::hkpvehicleraycastbatchingmanager::hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs(Ptr, u32, u32, i32, u32, u32, u32) -> i32)).goes_by_address(&[0x00e4_2b00,0x00e5_cee0,0x00d0_4b90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let built: [u32; 2] = [3, 0];
let max_jobs: i32 = 2;


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let (this, _vehicles, _wheel_collides) = manager(e, &log, &built);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x78, 0x7878);
        e.mem.set_u32(info + 0x7c, 0x7c7c);
        let buffer = e.mem.alloc(0x4000);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(JOB_PREPARE, move |_, a| {
            sink.borrow_mut().push((JOB_PREPARE, a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        let jobs = Rc::clone(&seen);
        e.register_double(JOB_QUEUE_ADD_JOB, move |e, a| {
            sink.borrow_mut().push((JOB_QUEUE_ADD_JOB, a.to_vec()));
            let mut fields = vec![
                u32::from(e.mem.u8(a[1])),
                u32::from(e.mem.u8(a[1] + 1)),
                u32::from(e.mem.u8(a[1] + 2)),
                u32::from(e.mem.u16(a[1] + 4)),
                u32::from(e.mem.u16(a[1] + 6)),
            ];
            fields.extend([0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28].map(|k| e.mem.u32(a[1] + k)));
            jobs.borrow_mut().push(fields);
            Ret::default()
        });
args![this, info, 0x55u32, max_jobs, 0x9000u32, 0x66u32, buffer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results() {
        Diff::new(entry!(0x00e4_2da0, group_ops::hkpvehicleraycastbatchingmanager::hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results(Ptr, u32, u32, u32))).goes_by_address(&[0x00e4_2b00,0x00c8_5750,0x00e3_9030]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let stream = e.mem.alloc(0x10);
        e.set_global(PROFILE_SLOT, 5u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        let vehicle = e.mem.alloc(0x40);
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0x20, 2);
        e.mem.set_u32(vehicle + 0x1c, data);
        e.mem.set_u32(array, vehicle);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, 1);
        e.mem.set_u16(this + 0x14, 2);
        let vtable = e.mem.alloc(0x100);
        let wheel_collide = e.mem.alloc(0x10);
        e.mem.set_u32(wheel_collide, vtable);
        e.mem.set_u32(vehicle + 0x3c, wheel_collide);
        for slot in [0x3cu32, 0x40, 0x2c] {
            e.mem.set_u32(vtable + slot, SLOT_BASE + slot);
            let sink = Rc::clone(&log);
            e.register_double(SLOT_BASE + slot, move |_, a| {
                sink.borrow_mut().push((SLOT_BASE + slot, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(STEP_VEHICLE_USING_OUTPUT, move |_, a| {
            sink.borrow_mut()
                .push((STEP_VEHICLE_USING_OUTPUT, a.to_vec()));
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        let top = e.mem.alloc(0x800);
        e.mem.set_u32(router, top);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let buffer = e.mem.alloc(0x400);

        let counts = buffer + 0xa0 + 0xc0;
        e.mem.set_u8(counts, 1);
        e.mem.set_u32(buffer + 0x48, 0x1111);
        e.mem.set_u32(buffer + 0x40, 0x2222);
args![this, 0x4444u32, 0xaabb_ccddu32, buffer].to_vec()
}).run().assert_same();
    }
}

mod support_116_empty_virtual_and_clear_function {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{group_ops, HAVOK};

    #[test]
    fn empty_virtual_and_clear_function() {
        Diff::new(entry!(0x00e4_6e80, group_ops::support_116_empty_virtual_and_clear_function::empty_virtual_and_clear_function(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0010_0000);

        e.call(0x00e4_6e70, &args![0u32, 1u32]);
        let this = e.mem.alloc(0x20);
        for word in 0..8u32 {
            e.mem.set_u32(this + 4 * word, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod signedquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_ops;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn put_quaternion(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = e.mem.alloc(16);
        for (lane, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        Ptr::new(at)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    fn unit(values: [f32; 4]) -> [f32; 4] {
        let length = values.iter().map(|v| v * v).sum::<f32>().sqrt();
        values.map(|v| v / length)
    }
    #[test]
    fn pack_40_and_its_unpacker_round_trip() {
        Diff::new(entry!(
            0x00e5_2c30,
            group_ops::signedquaternion::pack_40_and_its_unpacker_round_trip(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let values = [
                [0.5, 0.5, 0.5, 0.5],
                [-0.1, 0.7, -0.3, 0.64],
                [0.2, -0.3, 0.8, -0.5],
                [0.3, 0.2, -0.4, -0.8],
                [-0.9, 0.1, 0.2, 0.3],
            ][0];

            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let values = unit(values);
            let quat = put_quaternion(e, values);
            let packed = alloc_ptr(e, 8);
            e.call(0x00e5_2590, &args![quat, packed]);
            let back = alloc_ptr(e, 16);
            args![packed, back].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pack_48_and_its_unpacker_round_trip() {
        Diff::new(entry!(
            0x00e5_2d90,
            group_ops::signedquaternion::pack_48_and_its_unpacker_round_trip(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let values = [
                [0.5, 0.5, 0.5, 0.5],
                [-0.1, 0.7, -0.3, 0.64],
                [0.2, -0.3, 0.8, -0.5],
                [0.3, 0.2, -0.4, -0.8],
                [-0.9, 0.1, 0.2, 0.3],
            ][0];

            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let values = unit(values);
            let quat = put_quaternion(e, values);
            let packed = alloc_ptr(e, 8);
            e.call(0x00e5_26f0, &args![quat, packed]);
            let back = alloc_ptr(e, 16);
            args![packed, back].to_vec()
        })
        .run()
        .assert_same();
    }
}
