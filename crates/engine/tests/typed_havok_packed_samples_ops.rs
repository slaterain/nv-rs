//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkaexpandreal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{packed_samples_ops, HAVOK};

    #[test]
    fn hk_expand_real() {
        Diff::new(entry!(
            0x00e5_1660,
            packed_samples_ops::hkaexpandreal::hk_expand_real(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(0x0126_ef84, 1);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f32(0x010e_c8a0, 1.0 / 255.0);
            let header = e.mem.alloc(16);
            e.mem.set_u8(header, 8);
            e.mem.set_u8(header + 1, 1);
            e.mem.set_f32(header + 4, 3.0);
            e.mem.set_f32(header + 8, -2.0);
            let source = e.mem.alloc(16);
            e.mem.set_f32(source, 1.5);
            e.mem.set_u32(source + 4, 0xff80_0100);
            let out = e.mem.alloc(32);
            args![source, header, out, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkablockdecode {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{packed_samples_ops, HAVOK};

    #[test]
    fn hk_block_decode() {
        Diff::new(entry!(0x00e5_1a60, packed_samples_ops::hkablockdecode::hk_block_decode(u32, Ptr, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let source = e.mem.alloc(32);
                e.mem.set_u32(source, 0x3f80_0000);
                e.mem.set_u8(source + 4, 0x52);
                e.mem.set_u32(source + 5, 0xa54c_3281);
                let header = e.mem.alloc(16);
                e.mem.set_u32(header, 4);
                e.mem.set_u32(header + 4, 3);
                e.mem.set_u32(header + 8, 1);
                let dest = e.mem.alloc(64);
                args![source, header, dest, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkadelta {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{packed_samples_ops, HAVOK};

    #[test]
    fn hk_inverse_delta_transform() {
        Diff::new(entry!(
            0x00e5_92a0,
            packed_samples_ops::hkadelta::hk_inverse_delta_transform(Ptr, u32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let values = e.mem.alloc(48);
            for (i, v) in (0u32..).zip([1.0f32, 0.5, -1.0, 2.0, 3.0, -0.5, 6.0]) {
                e.mem.set_f32(values + 4 * i, v);
            }
            // Exercise both operand orders with signaling NaNs and equal payloads.
            for (i, bits) in (7u32..).zip([
                0xffc0_0002,
                0x7f80_1234,
                0x7fc0_0002,
                0xffc0_2222,
                0x7fc0_2222,
            ]) {
                e.mem.set_u32(values + 4 * i, bits);
            }
            args![values, 12u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
