//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod support_116_invert_two_by_two {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{matrix_inverse_ops, HAVOK};

    #[test]
    fn invert_two_by_two() {
        Diff::new(entry!(
            0x00e5_9340,
            matrix_inverse_ops::support_116_invert_two_by_two::invert_two_by_two(
                u32, u32, u32, f32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let ok = e.mem.alloc(4);
            let matrix = e.mem.alloc(16);
            let inverse = e.mem.alloc(16);
            e.mem.set_f32(matrix, 5.0);
            e.mem.set_f32(matrix + 4, 2.0);
            e.mem.set_f32(matrix + 8, 3.0);
            e.mem.set_f32(matrix + 12, 4.0);
            args![ok, matrix, inverse, 0.01f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
