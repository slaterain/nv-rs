//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpsimplecontactconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::contact_callbacks_ops;
    const DEFAULT_MAX_IMPULSE: u32 = 0x0104_da48;
    const DISABLED_CONTACT_VALUE: u32 = 0x010c_c3b0;
    const ESTIMATE_IMPULSE: u32 = 0x00df_2510;
    const FIRE_CONTACT_IMPULSE_LIMIT_BREACHED: u32 = 0x00d0_1700;
    const FIRE_CONTACT_POINT_CALLBACK: u32 = 0x00d0_0ca0;
    const FIRE_ENTITY_CONTACT_POINT_CALLBACK: u32 = 0x00cf_ff00;
    const IMPULSE_FACTOR: u32 = 0x010c_c8d8;
    const INVERSE_MASS_EPSILON: u32 = 0x0109_cc78;
    const LIMIT_TABLE: u32 = 0x010c_7948;
    const RESTITUTION_LIMIT: u32 = 0x0101_7870;
    const RESTITUTION_SCALE: u32 = 0x010c_c8d0;
    const SOLVE_SINGLE_CONTACT: u32 = 0x00d9_ee50;
    const VELOCITY_FACTOR: u32 = 0x010d_3dc0;
    #[test]
    fn hk_simple_contact_constraint_data_fire_callbacks() {
        Diff::new(entry!(0x00d9_2900, contact_callbacks_ops::hkpsimplecontactconstraintdata::hk_simple_contact_constraint_data_fire_callbacks(Ptr, Ptr, Ptr, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(RESTITUTION_SCALE, 1.0 / 128.0);
                e.mem.set_f32(RESTITUTION_LIMIT, 0.3);
                e.mem.set_f64(INVERSE_MASS_EPSILON, 1.0);
                e.mem.set_f64(IMPULSE_FACTOR, -0.25);
                e.mem.set_f64(VELOCITY_FACTOR, -1.5);
                e.mem.set_u32(DISABLED_CONTACT_VALUE, 0x7f80_0005);
                e.mem.set_f32(DEFAULT_MAX_IMPULSE, 1000.0);
                for index in 0..4u32 {
                    e.mem.set_f32(LIMIT_TABLE + 4 * index, 10.0 * index as f32);
                }
                let count = 3u16;
                let owner_bits = 0x0fu8;
                e.register_double(ESTIMATE_IMPULSE, |_, _| Ret {
                    st0: 2.0,
                    ..Ret::default()
                });
                for addr in [
                    FIRE_CONTACT_POINT_CALLBACK,
                    FIRE_ENTITY_CONTACT_POINT_CALLBACK,
                    FIRE_CONTACT_IMPULSE_LIMIT_BREACHED,
                ] {
                    e.register_double(addr, |_, _| Ret::default());
                }
                e.register_double(SOLVE_SINGLE_CONTACT, |e, a| {
                    e.mem.set_u8(a[2] + 0x18, 0);
                    Ret::default()
                });
                let tolerances = e.mem.alloc(0x80);
                e.mem.set_f32(tolerances + 0x70, 1.0);
                let collision_input = e.mem.alloc(0x80);
                e.mem.set_u32(collision_input + 0x68, tolerances);
                let world = e.mem.alloc(0x100);
                e.mem.set_u32(world + 0x78, collision_input);
                let entity_a = e.mem.alloc(0x210);
                let entity_b = e.mem.alloc(0x210);
                e.mem.set_u32(entity_a + 8, world);
                e.mem.set_u16(entity_a + 0x204, 1);
                e.mem.set_f32(entity_a + 0x1ac, 1.0);
                e.mem.set_f32(entity_b + 0x1ac, 2.0);
                let owner_flags = e.mem.alloc(0x20);
                e.mem.set_u8(owner_flags + 0x12, owner_bits);
                let owner = e.mem.alloc(0x40);
                e.mem.set_u32(owner + 0x14, entity_a);
                e.mem.set_u32(owner + 0x18, entity_b);
                e.mem.set_u32(owner + 0x30, owner_flags);
                let info = e.mem.alloc(0x70);
                e.mem.set_f32(info, 2.0);
                e.mem.set_u32(info + 0x30, 0x3000);
                e.mem.set_u32(info + 0x34, 0x3400);
                e.mem.set_u32(info + 0x60, owner);
                let atom = e.mem.alloc(0x100);
                e.mem.set_u16(atom + 4, count);
                e.mem.set_u16(atom + 6, 3);
                e.mem.set_u8(atom + 0xa, 0x18);
                let data = e.mem.alloc(0x40);
                let point0 = atom + 0x30;
                let properties0 = atom + 0x90;
                let properties1 = properties0 + 0x18;
                let properties2 = properties1 + 0x18; // The first contact: active, restitution 64 / 128, its `+0xe` set for the next one.
                e.mem.set_u8(properties0 + 0xf, 1);
                e.mem.set_u8(properties0 + 0xd, 0x40);
                e.mem.set_u8(properties0 + 0xe, 1);
                e.mem.set_f32(point0 + 0x1c, 0.5);

                e.mem.set_u8(properties1 + 0xf, 0x0b);
                e.mem.set_u8(properties2 + 0xf, 0x02);

                args![data, info, atom, 0x77u32].to_vec()
            })
            .goes_by_address(&[0x00df_2510,0x00d9_2820,0x00d0_0ca0,0x00cf_ff00]).run()
            .assert_same();
    }
}
