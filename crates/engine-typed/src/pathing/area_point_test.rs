//! The obstacle area's point test over the elements of its array.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

use super::{obstacle_build, FAMILY};

/// The point test's two float constants, 200 and 32.
const FLOAT_200: u32 = 0x0102_226c;
const FLOAT_32: u32 = 0x0101_e340;

// Typed from 006bf2d0
/// Once per element of the array at `[this + 8] + 0x20` (the index is not used),
/// `006c3570(point, this + 4, 200, 32)`; true at the first that answers true, else false.
pub fn any_element_contains(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    let mut index = 0u32;
    loop {
        let array = e.mem.u32(this.addr() + 8).wrapping_add(0x20);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            return false;
        }
        let low = f32::from_bits(x87_quiet_bits(e.global::<u32>(FLOAT_200)));
        let high = f32::from_bits(x87_quiet_bits(e.global::<u32>(FLOAT_32)));
        let slot = this.addr() + 4;
        if typed_call!(
            FAMILY,
            0x006c_3570,
            obstacle_build::contains_point(e, point.addr(), slot, low, high)
        ) {
            return true;
        }
        index += 1;
    }
}
