//! `NiPlane`'s viewer string: `"(%g,%g,%g), %g"` of the normal and the constant, each widened
//! to a double as the x87 `FLD dword`/`FSTP qword` does; the name prefix is only measured.

use super::layout::NiPlane;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// The `cdecl` allocation (`00aa1070`: size), `NiSprintf` (`00a305b0`, cdecl: buffer, size,
/// format, values) and `"(%g,%g,%g), %g"` (`0109c380`).
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const VIEWER_FORMAT: u32 = 0x0109_c380;

/// `FLD dword` as a value: the float widened to a double, a signalling NaN quieted.
#[inline]
fn widen(bits: u32) -> f64 {
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits)))
}

// Typed from 00a69a60
/// `NiPlane::GetViewerString` (engine map; thiscall, one word): a new block of
/// `strlen(prefix) + 0x38` bytes (`00aa1070`) holding the normal and the constant as
/// `"(%g,%g,%g), %g"` (`NiSprintf`, each float widened to a `double`); the prefix itself is
/// not printed. Answers the block.
pub fn get_viewer_string(e: &mut Engine, this: Ptr<NiPlane>, prefix: u32) -> u32 {
    let mut at = prefix;
    while e.mem.u8(at) != 0 {
        at = at.wrapping_add(1);
    }
    let size = at.wrapping_sub(prefix).wrapping_add(0x38);
    let block = e.call(NI_ALLOC, &args![size]).u32();
    let base = this.addr();
    let constant = widen(e.mem.u32(base + 0xc));
    let z = widen(e.mem.u32(base + 8));
    let y = widen(e.mem.u32(base + 4));
    let x = widen(e.mem.u32(base));
    e.call(
        NI_SPRINTF,
        &args![block, size, VIEWER_FORMAT, x, y, z, constant],
    );
    block
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a6_9a60,
        get_viewer_string(Ptr<NiPlane>, u32) -> u32
    )]
}
