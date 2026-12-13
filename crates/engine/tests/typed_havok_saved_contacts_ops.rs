//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpsavecontactpointsutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{saved_contacts_ops, HAVOK};

    #[test]
    fn hkp_save_contact_points_util_serialize_entry() {
        Diff::new(entry!(0x00dc_d550, saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_serialize_entry(Ptr, u8, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let entry = e.mem.alloc(64);
                let outputs = e.mem.alloc(16);
                let context = e.mem.alloc(8);
                let data = e.mem.alloc(0x1800);
                e.mem.set_u32(context, data);
                e.mem.set_u8(entry, 2);
                e.mem.set_u8(entry + 1, 3);
                e.mem.set_u8(entry + 3, 40);
                e.mem.set_u32(data + 0x17cc, 0x405000);
                e.mem.set_u32(outputs + 8, u32::MAX);
                e.register_double(0x00dc_d4d0, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });

                args![entry, 1u8, context, outputs, outputs + 4, outputs + 8, 0u32].to_vec()
            })
            .goes_by_address(&[0x00dc_d4d0]).run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_serialize_collision_entry() {
        Diff::new(entry!(0x00dc_d720, saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_serialize_collision_entry(Ptr, Ptr, Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let entry = e.mem.alloc(64);
                let object = e.mem.alloc(64);
                let table = e.mem.alloc(64);
                let record = e.mem.alloc(160);
                e.mem.set_u32(entry + 8, object);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + 0x34, 0x0300_0014);
                e.mem.set_u8(entry, 6);
                let header = e.mem.alloc(16);
                e.mem.set_u32(object + 60, header);
                e.mem.set_u16(header + 4, 1);
                e.register_double(0x0300_0014, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, entry, 0u32, record].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_deserialize_collision_entry() {
        Diff::new(entry!(0x00dc_e180, saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_deserialize_collision_entry(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let options = e.mem.alloc(8);
                let saved = e.mem.alloc(160);
                let first = e.mem.alloc(256);
                let second = e.mem.alloc(256);
                let context = e.mem.alloc(32);
                let agent = e.mem.alloc(64);
                let island = e.mem.alloc(32);
                e.mem.set_u32(first + 204, island);
                e.mem.set_u32(second + 204, island);
                e.mem.set_u8(saved + 25, 4);
                e.register_double(0x00dc_d6a0, |_, _| Ret {
                    eax: 1,
                    ..Ret::default()
                });

                args![options, saved, first, second, context, agent].to_vec()
            })
            .goes_by_address(&[0x00dc_d6a0]).run()
            .assert_same();
    }

    #[test]
    fn hkp_save_contact_points_util_load_contact_points_internal() {
        Diff::new(entry!(0x00dc_ea10, saved_contacts_ops::hkpsavecontactpointsutil::hkp_save_contact_points_util_load_contact_points_internal(Ptr, Ptr, Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let world = e.mem.alloc(256);
                let group = e.mem.alloc(96);
                let converter = e.mem.alloc(16);
                let selector = e.mem.alloc(16);
                for offset in [0x8c, 0x90, 0xa4] {
                    e.mem.set_u32(world + offset, 1);
                }
                e.register_double(0x00c9_1120, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_1140, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![converter, group, world, selector].to_vec()
            })
            .goes_by_address(&[0x00c9_1120,0x00c9_1140]).run()
            .assert_same();
    }
}
