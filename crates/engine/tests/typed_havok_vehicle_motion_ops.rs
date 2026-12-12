//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkptrisampledheightfieldbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_motion_ops::layouts::HkpTriSampledHeightFieldBvTreeShape;
    use engine_typed::havok::{vehicle_motion_ops, HAVOK};

    #[test]
    fn calc_size_for_spu() {
        Diff::new(entry!(
            0x00d2_68b0,
            vehicle_motion_ops::hkptrisampledheightfieldbvtreeshape::calc_size_for_spu(
                Ptr<HkpTriSampledHeightFieldBvTreeShape>,
                u32,
                u32,
            )
                -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(0x20);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, table);
            e.mem.set_u32(table + 0x18, 0x0800_0010);
            let shape = e.mem.alloc(0x40);
            e.mem.set_u32(shape + 0x18, object);
            e.register_double(0x0800_0010, |_, _| Ret {
                eax: 0x88,
                ..Ret::default()
            });

            args![shape, 0x77u32, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvelocityconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_motion_ops;
    use engine_typed::havok::vehicle_motion_ops::layouts::HkpVelocityConstraintMotor;

    #[test]
    fn clone() {
        Diff::new(entry!(
            0x00d8_61c0,
            vehicle_motion_ops::hkpvelocityconstraintmotor::clone(
                Ptr<HkpVelocityConstraintMotor>,
            ) -> Ptr<
                HkpVelocityConstraintMotor,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(0x20);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, table);
            e.mem.set_u32(table + 4, 0x0800_0010);
            let router = e.mem.alloc(32);
            e.mem.set_u32(router + 16, object);
            let block = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x0800_0010, move |_, _| block.into_ret());
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 8, 3);
            e.mem.set_f32(this + 0xc, -10.0);

            e.mem.set_u32(this + 0x10, 0x7f80_0001);
            e.mem.set_f32(this + 0x14, 0.25);
            e.mem.set_f32(this + 0x18, 2.5);
            e.mem.set_u8(this + 0x1c, 1);

            args![this].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkpvehicledefaultbrake {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_motion_ops::layouts::HkpVehicleDefaultBrake;
    use engine_typed::havok::{vehicle_motion_ops, HAVOK};

    #[test]
    fn calc_breaking_info() {
        Diff::new(entry!(
            0x00e3_98c0,
            vehicle_motion_ops::hkpvehicledefaultbrake::calc_breaking_info(
                Ptr<HkpVehicleDefaultBrake>,
                f32,
                Ptr,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let min_time = 0.25f32;
            let timer = 1.0f32;
            let this = e.mem.alloc(0x18);
            let properties = e.mem.alloc(0x18);
            e.mem.set_f32(properties, 100.0);
            e.mem.set_f32(properties + 4, 0.25);
            e.mem.set_u8(properties + 8, 1);
            e.mem.set_f32(properties + 0xc, 1.0);
            e.mem.set_f32(properties + 0xc + 4, 0.4);
            e.mem.set_u32(this + 8, properties);
            e.mem.set_f32(this + 0x14, min_time);
            let data = e.mem.alloc(0xa0);
            e.mem.set_u8(data + 0x20, 2);
            let parameters = e.mem.alloc(0x50);
            e.mem.set_f32(parameters, 2.0);
            e.mem.set_f32(parameters + 4, 5.0);
            e.mem.set_f32(parameters + 0x28, 1.0);
            e.mem.set_f32(parameters + 0x28 + 4, 1.0);
            e.mem.set_u32(data + 0x8c, parameters);
            let infos = e.mem.alloc(0x1c0);
            e.mem.set_f32(infos + 0xc0, 3.0);
            e.mem.set_f32(infos + 0xe0 + 0xc0, -1.0);
            let instance = e.mem.alloc(0x60);
            e.mem.set_u32(instance + 0x1c, data);
            e.mem.set_u32(instance + 0x48, infos);
            let input = e.mem.alloc(0x10);
            e.mem.set_f32(input + 4, 0.5);
            e.mem.set_u8(input + 0xc, 1);
            let torques = e.mem.alloc(8);
            let blocked = e.mem.alloc(8);
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output, torques);
            e.mem.set_u32(output + 0xc, blocked);
            e.mem.set_f32(output + 0x18, timer);

            args![this, 0.5f32, instance, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpvehicledata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::vehicle_motion_ops;
    const TRANSFORM_SIZE: u32 = 0x30;
    const WHEEL_AXLE: u32 = 0x24;
    const WHEEL_SIZE: u32 = 0x28;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn hkp_vehicle_data_init() {
        Diff::new(entry!(
            0x00e3_9ab0,
            vehicle_motion_ops::hkpvehicledata::hkp_vehicle_data_init(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_7000, 0x1000);
            for i in 0..4u32 {
                e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
            }
            let wheels = &[(0i8, 1.0f32, 0.5f32), (1i8, 1.5f32, 0.8f32)];
            let size = 2u32;
            let capacity = 4u32;
            let router = e.mem.alloc(32);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00c8_6430, |_, _| Ret {
                st0: 4.0,
                ..Ret::default()
            });
            e.register_double(0x00cd_5610, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00e5_93f0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x1a0);
            e.mem.set_u8(this + 0x20, wheels.len() as u8);
            let records = e.mem.alloc(WHEEL_SIZE * wheels.len() as u32 + 4);
            let blocks = e.mem.alloc(TRANSFORM_SIZE * wheels.len() as u32 + 4);
            for (index, (axle, first, second)) in wheels.iter().enumerate() {
                let wheel = records + WHEEL_SIZE * index as u32;
                e.mem.set_f32(wheel, *first);
                e.mem.set_f32(wheel + 4, *second);
                e.mem.set_u8(wheel + WHEEL_AXLE, *axle as u8);

                let transform = blocks + TRANSFORM_SIZE * index as u32;
                store_vec(e, transform, [index as f32 + 1.0, 2.0, 3.0, 4.0]);
                store_vec(e, transform + 0x10, [10.0, 20.0, 30.0, 40.0]);
                e.mem.set_f32(transform + 0x20, 2.0);
            }
            e.mem.set_u32(this + 0x8c, records);
            let storage = e.mem.alloc(16);
            for index in 0..16 {
                e.mem.set_u8(storage + index, 0xee);
            }
            e.mem.set_u32(this + 0x98, storage);
            e.mem.set_u32(this + 0x9c, size);
            e.mem.set_u32(this + 0xa0, capacity);
            store_vec(e, this + 0x30, [1.0, -2.0, 3.0, 0.5]);
            store_vec(e, this + 0x40, [-1.0, 2.0, -3.0, 1.0]);
            store_vec(e, this + 0x50, [2.0, -1.0, -0.0, 4.0]);
            e.mem.set_f32(this + 0x60, 6.0);
            e.mem.set_f32(this + 0x64, 9.0);
            e.mem.set_f32(this + 0x68, 8.0);
            e.mem.set_f32(this + 0x74, 2.0);
            e.mem.set_f32(this + 0x78, 3.0);
            e.mem.set_f32(this + 0x7c, 3.0);
            e.mem.set_f32(this + 0x80, 0.75);
            let chassis = e.mem.alloc(0x1c0);
            store_vec(e, chassis + 0xf0, [1.0, 2.0, 3.0, 4.0]);
            store_vec(e, chassis + 0x100, [5.0, 6.0, 7.0, 8.0]);
            store_vec(e, chassis + 0x110, [9.0, 10.0, 11.0, 12.0]);
            store_vec(e, chassis + 0x170, [0.5, 1.5, 2.5, 3.5]);
            e.mem.set_f32(chassis + 0x1ac, 7.0);
            let transforms = e.mem.alloc(4);
            e.mem.set_u32(transforms, blocks);

            args![this, transforms, chassis].to_vec()
        })
        .goes_by_address(&[0x00c8_6430, 0x00cd_5610, 0x00e5_93f0])
        .run()
        .assert_same();
    }
}
