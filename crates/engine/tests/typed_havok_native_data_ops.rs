//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkstringmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_ops::layouts::HkCachedHashMap;
    use engine_typed::havok::{native_data_ops, HAVOK};

    #[test]
    fn hk_cached_hash_map_insert() {
        Diff::new(entry!(
            0x00d8_74d0,
            native_data_ops::hkstringmap::hk_cached_hash_map_insert(Ptr<HkCachedHashMap>, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            let other = e.mem.alloc(4);
            e.mem.set_u32(other, 73);
            args![table, other, 456u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_existing_string() {
        Diff::new(entry!(
            0x00d8_7580,
            native_data_ops::hkstringmap::find_existing_string(Ptr<HkCachedHashMap>, Ptr) -> i32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            e.register_double(0x00cb_0fa0, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            args![table, key].to_vec()
        })
        .goes_by_address(&[0x00cb_0fa0])
        .run()
        .assert_same();
    }

    #[test]
    fn erase_and_relocate() {
        Diff::new(entry!(
            0x00d8_76a0,
            native_data_ops::hkstringmap::erase_and_relocate(Ptr<HkCachedHashMap>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            e.mem.set_u32(table + 4, 2);
            e.mem.set_u32(data + 8, 73);
            e.mem.set_u32(data + 40, 0x1234);
            e.mem.set_u32(data + 72, 456);
            args![table, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn expand_string_table() {
        Diff::new(entry!(
            0x00d8_7860,
            native_data_ops::hkstringmap::expand_string_table(Ptr<HkCachedHashMap>, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            let vt = e.mem.alloc(12);
            e.mem.set_u32(vt + 4, 0x0900_0004);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            let alloc = e.mem.alloc(4);
            e.mem.set_u32(alloc, vt);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 16, alloc);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0004, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(0x0900_0008, |_, _| Ret::default());
            e.register_double(0x00cb_1280, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, 0xff);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            args![table, 16u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00cb_1280, 0x00d8_74d0])
        .run()
        .assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_ops::layouts::{HkDataArrayNative, HkDataObjectNative};
    use engine_typed::havok::{native_data_ops, HAVOK};

    #[test]
    fn hk_data_array_native_as_int() {
        Diff::new(entry!(
            0x00db_bcf0,
            native_data_ops::hkdataobjectnative::hk_data_array_native_as_int(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, 0x8765_fff0);
            let array = e.mem.alloc(0x2c);
            e.mem.set_u32(array + 16, data);
            e.mem.set_u32(array + 20, 1);
            e.mem.set_u32(array + 24, 4);
            e.mem.set_u32(array + 28, 3);
            args![array, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_string() {
        Diff::new(entry!(
            0x00db_c310,
            native_data_ops::hkdataobjectnative::hk_data_object_native_as_string(
                Ptr<HkDataObjectNative>,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 29);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 0x9001);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7220, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7220])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_int() {
        Diff::new(entry!(
            0x00db_c370,
            native_data_ops::hkdataobjectnative::hk_data_object_native_as_int(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u64
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 7);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 0x8765_fff0);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7270, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7270])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_real() {
        Diff::new(entry!(
            0x00db_c5c0,
            native_data_ops::hkdataobjectnative::hk_data_object_native_as_real(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> f32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 11);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 1.5f32.to_bits());
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7250, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7250])
        .run()
        .assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_ops;

    #[test]
    fn create_new_node() {
        Diff::new(entry!(0x00e0_d100, native_data_ops::hkmonitorstreamanalyzer::create_new_node(u32, u32, u32, u8) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let parent = e.mem.alloc(0x60);
                let child = e.mem.alloc(0x60);
                let list = e.mem.alloc(4);
                e.mem.set_u32(parent + 0x30, list);
                e.mem.set_u32(parent + 0x34, 1);
                e.mem.set_u32(list, child);
                let name = e.mem.alloc(4);
                e.mem.set_u32(name, 0x4142);
                e.mem.set_u32(child + 0x4c, name);
                e.register_double(0x00cb_0fa0, |_, a| Ret {
                    eax: u32::from(a[0] != a[1]),
                    ..Ret::default()
                });
                args![parent, name, 1u32, 1u32].to_vec()
            })
            .goes_by_address(&[0x00cb_0fa0]).run()
            .assert_same();
    }
}
