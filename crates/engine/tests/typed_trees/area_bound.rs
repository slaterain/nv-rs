//! `LoadedAreaBound`.

use super::*;
use engine_typed::havok::area_bound;

#[test]
fn area_bound_scale_by() {
    Diff::new(entry!(0x0062_7920, area_bound::scale_by(Ptr, Ptr)))
        .trees()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .local_at(0x0056_1240, 1, 0x10)
        .setup(|e, case| {
            world(e);
            let value = dirty(e, 0x10);
            for lane in 0..4 {
                e.mem.set_f32(value + 4 * lane, case.f32(lane as usize));
            }
            let factor = dirty(e, 0x10);
            e.mem.set_f32(factor, case.f32(4));
            vec![value, factor]
        })
        .run()
        .assert_same();
}
