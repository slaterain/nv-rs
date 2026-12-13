use super::layouts::BhkForceController;
use engine_core::prelude::*;
const APPLY_TARGET_RTTI: u32 = 0x0126_7e64;
const APPLY_TO_TARGET: u32 = 0x0063_1100;
const FORCE_SCALE: u32 = 0x0101_6410;
const IS_KIND_OF: u32 = 0x0065_3290;
// Typed from 00cb9290
pub fn bhk_force_controller_apply_force(e: &mut Engine, this: Ptr) {
    let target = e
        .get(
            this.cast::<BhkForceController>(),
            BhkForceController::target,
        )
        .addr();
    if target == 0 {
        return;
    }
    let inner = e.mem.u32(target + 0x1c);
    if inner == 0 {
        return;
    }
    let cast = e.call(IS_KIND_OF, &args![inner, APPLY_TARGET_RTTI]).u32();
    if cast == 0 {
        return;
    }
    let limit = x87_quiet(e.mem.f32(cast + 0x18));
    let below_one = 1.0 > limit;
    if !below_one {
        return;
    }
    let middle = e.mem.u32(cast + 0x10);
    if middle == 0 {
        return;
    }
    let receiver = e.mem.u32(middle + 8);
    if receiver == 0 {
        return;
    }
    let scale = e.mem.f32(FORCE_SCALE);
    let time = x87_quiet(e.get(
        this.cast::<BhkForceController>(),
        BhkForceController::time_left,
    ));
    e.with_stack(0x10, |e, product| {
        for lane in 0..4 {
            let component = e.mem.f32(this.addr() + 0x40 + 4 * lane);
            e.mem.set_f32(product.addr() + 4 * lane, scale * component);
        }
        e.call(APPLY_TO_TARGET, &args![receiver, time, product]);
    });
}
