//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpgenericconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::generic_constraints_ops;
    const LINEAR_BILATERAL: u32 = 0x00dc_f280;
    const ANGULAR_BILATERAL: u32 = 0x00dc_ee80;
    const LINEAR_LIMIT: u32 = 0x00dc_fa30;
    const FOUR_VECTOR_BUILD: u32 = 0x00dc_fec0;
    const ANGULAR_FRICTION: u32 = 0x00dc_efb0;
    const LINEAR_FRICTION: u32 = 0x00dc_f100;
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_6248;
    const MINUS_PI: u32 = 0x0101_ff58;
    const ONE: u32 = 0x0101_2070;
    const PI: u32 = 0x0101_ff40;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TABLE_A: u32 = 0x011b_5a90;
    const TWO_PI: u32 = 0x0101_ff48;
    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }
    fn scheme(e: &mut Engine, ops: &[u32], floats: &[f32], objects: &[u32]) -> Scheme {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let float_values = e.mem.alloc(0x200);
        put_floats(e, float_values, floats);
        let object_list = e.mem.alloc(4 * objects.len() as u32 + 4);
        put_words(e, object_list, objects);
        let schema = e.mem.alloc(0x60);
        e.mem.set_u32(schema + 0x10, float_values);
        e.mem.set_u32(schema + 0x1c, ops_address);
        e.mem.set_u32(schema + 0x28, object_list);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let info = e.mem.alloc(0x100);
        let matrix_a = e.mem.alloc(0x30);
        let matrix_b = e.mem.alloc(0x30);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x38, matrix_a);
        e.mem.set_u32(info + 0x3c, matrix_b);
        e.mem.set_u32(info + 0x64, table);
        Scheme {
            schema,
            info,
            matrix_a,
            matrix_b,
        }
    }
    struct Scheme {
        matrix_a: u32,
        matrix_b: u32,
        schema: u32,
        info: u32,
    }
    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * n as u32, *value);
        }
    }
    const ATAN2: u32 = 0x00cb_ff80;
    const BLOCK_BUILD: u32 = 0x00d6_cb30;
    fn rig(e: &mut Engine, ops: &[u32], floats: &[f32]) -> Rig {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, ops_address);
        let float_values = e.mem.alloc(0x100);
        put_floats(e, float_values, floats);
        let floats_cell = e.mem.alloc(4);
        e.mem.set_u32(floats_cell, float_values);
        let schema = e.mem.alloc(0x60);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let data = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x64, table);
        let extra = e.mem.alloc(8);
        e.mem.set_u32(extra, 0x77);
        Rig {
            cursor,
            floats: floats_cell,
            schema,
            data,
            info,
            extra,
            table,
            motors,
        }
    }
    struct Rig {
        cursor: u32,
        floats: u32,
        schema: u32,
        data: u32,
        info: u32,
        extra: u32,
        table: u32,
        motors: u32,
    }
    const ANGULAR_MOTOR_BEGIN: u32 = 0x00d6_cd70;
    const ANGULAR_MOTOR_COMMIT: u32 = 0x00d6_ce70;
    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;
    const FLOAT_TO_INT: u32 = 0x00ec_62c0;
    fn motor_rig(e: &mut Engine, ops: &[u32], motor: u32, previous: f32, turns: f32) -> Rig {
        e.register_double(FLOAT_TO_INT, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let r = rig(e, ops, &[1.0, previous, turns, 9.9]);
        e.mem.set_u32(r.motors + 4, motor);

        e.mem.set_u32(r.data + 0xb8, 1);
        put_words(e, r.table + 8, &[0xaaaa, 0xbbbb]);
        r
    }
    #[test]
    fn hatch_scheme() {
        Diff::new(entry!(
            0x00d5_0640,
            generic_constraints_ops::hkpgenericconstraintdata::hatch_scheme(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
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
            e.register_double(SET_TRANSFORMED_POS, |_, _| Ret::default());
            for address in [
                LINEAR_BILATERAL,
                ANGULAR_BILATERAL,
                LINEAR_LIMIT,
                FOUR_VECTOR_BUILD,
                ANGULAR_FRICTION,
                LINEAR_FRICTION,
                BLOCK_BUILD,
                FLOAT_TO_INT,
                ATAN2,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            let ops = [
                1, 2, 10, 11, 6, 0, 7, 0xc, 0, 0xd, 0xe, 0, 0xf, 0, 0x10, 0, 0x11, 0, 0x12, 0,
                0x13, 0, 0, 0x14, 0, 0x15, 0, 0,
            ];
            let s = scheme(e, &ops, &[0.0; 40], &[]);
            put_floats(
                e,
                s.matrix_a,
                &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            );
            put_floats(
                e,
                s.matrix_b,
                &[0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            );

            args![0x5000u32, s.schema, s.info, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c7_f640,
            0x00dc_f280,
            0x00dc_ee80,
            0x00cb_ff80,
            0x00dc_fa30,
            0x00d5_0450,
            0x00d6_cb30,
            0x00dc_fec0,
            0x00dc_efb0,
            0x00dc_f100,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn angular_limit() {
        Diff::new(entry!(
            0x00d5_1170,
            generic_constraints_ops::hkpgenericconstraintdata::angular_limit(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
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
            let angle = 0.25f32;
            let limit = 0.5f32;
            e.register_double(BLOCK_BUILD, |_, _| Ret::default());
            e.register_double(ATAN2, move |_, _| Ret {
                st0: f64::from(angle),
                ..Ret::default()
            });
            let r = rig(e, &[0x11, 0], &[0.25, 0.75, limit, 0.0]);
            put_floats(e, r.data + 0x50, &[1.0, 2.0, 3.0, 4.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00d5_0450, 0x00d6_cb30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_angular_motor_w() {
        Diff::new(entry!(
            0x00d5_1410,
            generic_constraints_ops::hkpgenericconstraintdata::set_angular_motor_w(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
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
            let motor = 0x1234u32;
            let previous = 0.1f32;
            let turns = 1.0f32;
            e.register_double(ANGULAR_MOTOR_BEGIN, |_, _| Ret::default());
            e.register_double(ANGULAR_MOTOR_COMMIT, |_, _| Ret::default());
            e.register_double(CALC_MOTOR_DATA, |_, _| Ret::default());
            e.register_double(ATAN2, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            let r = motor_rig(e, &[0xe, 1], motor, previous, turns);

            put_floats(e, r.data + 0x60, &[1.0, 2.0, 0.0, 0.0]);
            put_floats(e, r.data + 0xa0, &[3.0, 4.0, 0.0, 0.0]);
            put_floats(e, r.data + 0x90, &[5.0, 6.0, 0.0, 0.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00cb_ff80, 0x00d6_cd70, 0x00dc_fff0, 0x00d6_ce70])
        .run()
        .assert_same();
    }
}
