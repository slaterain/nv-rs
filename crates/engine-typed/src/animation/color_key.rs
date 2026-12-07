//! `NiColorKey`: the colour keys' shared interpolation (the Xbox PDB's NiAnimation source unit).
//! `GenInterp` finds the keys around a time with the key search every `GenInterp` inlines
//! ([`crate::anim_keys::search`]) and calls the key type's interpolation function from the table
//! at `011f3cd8` between them, with the ratio of the time in the interval.
//!
//! The floats go through the x87 as the exe's do (`engine_core::x87`): key times are loaded with
//! `FLD dword` (a signalling NaN quieted), the ratio is `FSUB`, `FSUB` and `FDIV` (each rounded by
//! the running thread's control word) then `FSTP dword`, and the first-key test compares the
//! loaded time with the double at `010241b0` (`-FLT_MAX`). The table's functions are called by
//! address.

use crate::anim_keys::{search, Keys};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, Engine};

/// The colour keys' interpolation functions, one word per key type (`011f3cd8`; each `cdecl
/// (ratio, key, next key, &result)`).
const COLOR_KEY_INTERPOLATIONS: u32 = 0x011f_3cd8;

// Typed from 00a296c0
/// `NiColorKey::GenInterp` (Xbox PDB; `cdecl`, the colour returned through `result`): with one
/// key, or at time `-FLT_MAX` (the double at `010241b0`; a NaN is not equal), the first key's
/// colour (+4, four words) into `result`. Otherwise the key search between the keys `index` and
/// `next_index`, the ratio `(time - previous) / (next - previous)` stored as a float, and the key
/// type's interpolation function (`011f3cd8`) with them into a local colour (cleared to 0.0
/// first) copied to `result`; the last index becomes `index`. Answers `result`.
#[allow(clippy::too_many_arguments)]
pub fn gen_interp(
    e: &mut Engine,
    result: Ptr,
    time: f32,
    keys: Ptr,
    key_type: u32,
    num_keys: u32,
    last_index: Ptr,
    key_size: u8,
) -> Ptr {
    let first = keys.addr().wrapping_add(4);
    if num_keys == 1 || x87_load32(time.to_bits()) == f64::from(search::LOWEST_TIME) {
        for word in 0..4u32 {
            let value = e.mem.u32(first.wrapping_add(4 * word));
            e.mem.set_u32(result.addr().wrapping_add(4 * word), value);
        }
        return result;
    }
    let time = x87_load32(time.to_bits());
    let size = u32::from(key_size);
    let last = e.mem.u32(last_index.addr());
    let found = search::search(e, time, Keys::new(keys.addr(), size), num_keys, last);
    let elapsed = x87_sub(time, found.previous_time);
    let span = x87_sub(found.next_time, found.previous_time);
    let ratio = x87_quiet_bits(x87_store32(x87_div(elapsed, span)));
    let key = keys.addr().wrapping_add(size.wrapping_mul(found.index));
    let next_key = keys
        .addr()
        .wrapping_add(size.wrapping_mul(found.next_index));
    let function = e
        .mem
        .u32(COLOR_KEY_INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    e.with_stack(16, |e, color| {
        for word in 0..4u32 {
            e.mem.set_u32(color.addr() + 4 * word, 0.0f32.to_bits());
        }
        e.call(function, &args![ratio, key, next_key, color]);
        e.mem.set_u32(last_index.addr(), found.index);
        for word in 0..4u32 {
            let value = e.mem.u32(color.addr() + 4 * word);
            e.mem.set_u32(result.addr().wrapping_add(4 * word), value);
        }
    });
    result
}
