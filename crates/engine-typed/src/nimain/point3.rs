//! `NiPoint3`'s viewer string: `"<name> = (x,y,z)"`, each component widened to a double as the
//! x87 `FLD dword`/`FSTP qword` does.

use super::layout::NiPoint3;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `00aa1070` (unnamed, `cdecl`, one word): allocates the text of a viewer string.
const ALLOCATE_TEXT: u32 = 0x00aa_1070;
/// `NiSprintf` (`00a305b0`, `cdecl`: buffer, size, format, then the format's arguments).
const NI_SPRINTF: u32 = 0x00a3_05b0;
/// `"%s = (%g,%g,%g)"`.
const FORMAT_POINT: u32 = 0x0109_aff4;

/// `FLD dword` as a value: the float widened to a double, a signalling NaN quieted.
#[inline]
fn widen(bits: u32) -> f64 {
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits)))
}

// Typed from 00a59af0
/// `NiPoint3::GetViewerString` (Xbox PDB): `"<name> = (x,y,z)"` (format `0109aff4`, each
/// `%g`) in a text of `strlen(name) + 0x40` bytes from `00aa1070`, written by `NiSprintf`
/// with each float widened to a `double`. Answers the text.
pub fn get_viewer_string(e: &mut Engine, this: Ptr<NiPoint3>, name: Ptr) -> Ptr {
    let length = u32::try_from(e.mem.cstr(name.addr()).len()).unwrap_or(u32::MAX);
    let size = length.wrapping_add(0x40);
    let text = e.call(ALLOCATE_TEXT, &args![size]).u32();
    let at = this.addr();
    let z = widen(e.mem.u32(at + 8));
    let y = widen(e.mem.u32(at + 4));
    let x = widen(e.mem.u32(at));
    e.call(NI_SPRINTF, &args![text, size, FORMAT_POINT, name, x, y, z]);
    Ptr::new(text)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a5_9af0,
        get_viewer_string(Ptr<NiPoint3>, Ptr) -> Ptr
    )]
}
