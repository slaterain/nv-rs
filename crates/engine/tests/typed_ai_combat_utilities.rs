//! Differential tests for `engine_typed::ai::combat_utilities` (55 functions, `009a64d0`..`009a9f20`)
//! against `engine_fallout_ai::units::fallout_ai::combatutilities`.

use engine as _;
use engine_core::prelude::*;
use engine_core::x87::{
    x87_fadd, x87_fcom, x87_fdiv, x87_quiet_bits, X87Ext, X87_STATUS_C0, X87_STATUS_C3,
};

#[path = "typed_ai_combat_utilities/facing.rs"]
mod facing;
#[path = "typed_ai_combat_utilities/los.rs"]
mod los;
#[path = "typed_ai_combat_utilities/projection.rs"]
mod projection;
#[path = "typed_ai_combat_utilities/sectors.rs"]
mod sectors;

/// Faithful `GetUnclampedZAngleFromVector` (`004b1550`) stand-in shared by `facing`, `los`, and
/// `projection`: follows `004b1550..004b15db` and `004b1460..004b147e` (`x / y`, `atan`, `+ pi`
/// when `y < 0`, `pi/2` / `3*pi/2` when `y == 0`), rounding each dword store under the guest x87
/// control word via `X87Ext::store32`.
pub(crate) fn unclamped_z_angle_from_vector_stand_in(e: &mut Engine, a: &[u32]) -> Ret {
    const DOUBLE_PI_BITS: u64 = 0x4009_21fb_6000_0000;
    const HALF_PI_BITS: u32 = 0x3fc9_0fdb;
    const THREE_HALVES_PI_BITS: u32 = 0x4096_cbe4;

    let x_bits = e.mem.u32(a[0]);
    let y_bits = e.mem.u32(a[0].wrapping_add(4));
    let x_ext = X87Ext::load32(x_bits);
    let y_ext = X87Ext::load32(y_bits);
    let zero = X87Ext::load64(0.0);

    let angle_bits = if x87_fcom(y_ext, zero) == X87_STATUS_C3 {
        if x87_fcom(x_ext, zero) == 0 {
            HALF_PI_BITS
        } else {
            THREE_HALVES_PI_BITS
        }
    } else {
        let ratio_bits = x87_fdiv(x_ext, y_ext).store32();
        let ratio = f64::from(f32::from_bits(x87_quiet_bits(ratio_bits)));
        let mut bits = X87Ext::load64(ratio.atan()).store32();
        if x87_fcom(y_ext, zero) == X87_STATUS_C0 {
            bits = x87_fadd(
                X87Ext::load32(bits),
                X87Ext::load64(f64::from_bits(DOUBLE_PI_BITS)),
            )
            .store32();
        }
        bits
    };
    Ret {
        st0: f64::from(f32::from_bits(x87_quiet_bits(angle_bits))),
        ..Ret::default()
    }
}
