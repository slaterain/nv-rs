//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_ops;

    #[test]
    fn hk_data_array_dict_create() {
        Diff::new(entry!(0x00dc_7de0, dictionary_ops::hkdataobjectdict::hk_data_array_dict_create(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let vt = e.mem.alloc(8);
                e.mem.set_u32(vt + 4, 0x0900_0004);
                let allocator = e.mem.alloc(4);
                e.mem.set_u32(allocator, vt);
                let router = e.mem.alloc(0x24);
                e.mem.set_u32(router + 16, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x0900_0004, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(0x00dc_a1c0, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                args![1u32, 0u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00dc_a1c0]).run()
            .assert_same();
    }

    #[test]
    fn clear_class_name() {
        Diff::new(entry!(
            0x00dc_8f20,
            dictionary_ops::hkdataobjectdict::clear_class_name(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let record = e.mem.alloc(16);
            e.mem.set_u32(record + 8, 0x9100);
            e.register_double(0x00d8_7800, move |_, a| Ret {
                eax: if a[0] == this { 0x9200 } else { record },
                ..Ret::default()
            });
            e.register_double(0x00d8_7820, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00d8_74d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, 0x9100u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d8_7800, 0x00d8_7820, 0x00d8_74d0])
        .run()
        .assert_same();
    }

    #[test]
    fn remove_empty_class_tree() {
        Diff::new(entry!(
            0x00dc_a890,
            dictionary_ops::hkdataobjectdict::remove_empty_class_tree(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let class = e.mem.alloc(16);
            let vt = e.mem.alloc(12);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            e.mem.set_u32(class, vt);
            e.register_double(0x0900_0008, |_, _| Ret {
                eax: 0x9100,
                ..Ret::default()
            });
            e.register_double(0x00d8_7800, |_, _| Ret {
                eax: 0x9200,
                ..Ret::default()
            });
            e.register_double(0x00dc_8e30, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });

            args![this, class].to_vec()
        })
        .goes_by_address(&[0x00d8_7800, 0x00dc_8e30])
        .run()
        .assert_same();
    }

    #[test]
    fn reparent_class() {
        Diff::new(entry!(
            0x00dc_aaf0,
            dictionary_ops::hkdataobjectdict::reparent_class(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let object = e.mem.alloc(0x40);
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(object, vt);
            let entries = e.mem.alloc(8);
            e.mem.set_u32(entries, object);
            e.mem.set_u32(entries + 4, u32::MAX);
            e.register_double(0x00dc_8e30, |_, _| Ret::default());
            e.register_double(0x00dc_b4b0, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });
            e.register_double(0x00dc_9ec0, |e, a| {
                let data = e.mem.u32(a[0]);
                e.mem.set_u32(data, e.mem.u32(a[2]));
                Ret::default()
            });
            e.mem.set_u32(this + 16, entries);
            e.mem.set_u32(vt + 16, 0x0900_0010);
            e.register_double(0x0900_0010, |_, _| Ret {
                eax: 0x9200,
                ..Ret::default()
            });

            args![this, 0x9100u32, object].to_vec()
        })
        .goes_by_address(&[0x00dc_8e30, 0x00dc_b4b0, 0x00dc_9ec0])
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_retract_casted_object() {
        Diff::new(entry!(
            0x00dc_ab50,
            dictionary_ops::hkdataobjectdict::object_tracker_retract_casted_object(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let object = e.mem.alloc(0x40);
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(object, vt);
            let entries = e.mem.alloc(8);
            e.mem.set_u32(entries, object);
            e.mem.set_u32(entries + 4, u32::MAX);
            e.register_double(0x00dc_8e30, |_, _| Ret::default());
            e.register_double(0x00dc_b4b0, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });
            e.register_double(0x00dc_9ec0, |e, a| {
                let data = e.mem.u32(a[0]);
                e.mem.set_u32(data, e.mem.u32(a[2]));
                Ret::default()
            });
            e.mem.set_u32(this + 48, entries);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            e.register_double(0x0900_0008, |_, _| Ret {
                eax: 0x9100,
                ..Ret::default()
            });

            args![this, object, 0x9200u32].to_vec()
        })
        .goes_by_address(&[0x00dc_8e30, 0x00dc_b4b0, 0x00dc_9ec0])
        .run()
        .assert_same();
    }
}
