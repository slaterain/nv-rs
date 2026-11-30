//! The bool keys (the Xbox PDB's `NiBoolKey` source unit): `NiBoolKey::GenInterp`, the visibility
//! keys' value at a time, and the step function the key-type table at `011f3d08` holds for them.
//! The search and the ratio are the other keys' ([`search`]); a known table word is done in place,
//! any other called by address as the exe does.

use super::search::{ratio, search, LOWEST_TIME};
use super::Keys;
use crate::native::float_precision;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The bool key types' interpolation functions, one word per key type (`cdecl`, (ratio, key, next
/// key, &result), the result's low byte written).
const INTERPOLATIONS: u32 = 0x011f_3d08;
/// The step function the table holds for key type 5 (`00a2bde0`'s registration).
const STEP: u32 = 0x00a2_cc40;
/// A key's value byte.
const VALUE: u32 = 4;

/// The key the step keys pick: the first while 1.0 is above `t` (a NaN takes the second).
fn step_key(t: f32, key: u32, next: u32) -> u32 {
    if 1.0 > t {
        key
    } else {
        next
    }
}

/// [`gen_interp`] on plain words (the key size its low byte), for a caller that does it in place
/// with the call noted: the value byte.
pub(crate) fn gen_interp_at(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: u32,
    key_size: u32,
) -> u8 {
    if count == 1 || time == LOWEST_TIME {
        return e.mem.u8(keys.wrapping_add(VALUE));
    }
    let keys = Keys::new(keys, key_size & 0xff);
    let wide = f64::from(time);
    let found = search(e, wide, keys, count, e.mem.u32(last_index));
    let t = if float_precision() {
        ratio::<f32>(wide, &found)
    } else {
        ratio::<f64>(wide, &found)
    };
    let (key, next) = (keys.at(found.index), keys.at(found.next_index));
    let function = e
        .mem
        .u32(INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    let value = if function == STEP {
        let chosen = step_key(f32::from_bits(t), key, next);
        e.mem.u8(chosen.wrapping_add(VALUE))
    } else {
        e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), t);
            e.call(function, &args![t, key, next, out]);
            e.mem.u8(out.addr())
        })
    };
    e.mem.set_u32(last_index, found.index);
    value
}

// Typed from 00a29250
/// `NiBoolKey::GenInterp` (engine map; `cdecl`, the value in `AL`): with one key, or at time
/// `-FLT_MAX`, the first key's value byte (+4), the last index not written. Otherwise the key
/// search (the other keys', from the last index), and the key type's function (the table at
/// `011f3d08`) between the keys it found with the ratio (at the running thread's precision), into a
/// stack word holding the ratio whose low byte is the value; even a search that ran off the end
/// hands it the key past the array, as the exe does. The last index becomes the earlier key's.
pub fn gen_interp(
    e: &mut Engine,
    time: f32,
    keys: Ptr,
    key_type: u32,
    count: u32,
    last_index: Ptr,
    key_size: u8,
) -> u8 {
    let size = u32::from(key_size);
    gen_interp_at(
        e,
        time,
        keys.addr(),
        key_type,
        count,
        last_index.addr(),
        size,
    )
}

// Typed from 00a2cc40
/// The step bool keys' function (no Xbox PDB name; `cdecl`, (ratio, key, next key, &result)): the
/// value byte (+4) of the key, while 1.0 is above the ratio, else of the next key, into the
/// result's low byte.
pub fn step(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    let chosen = step_key(t, key.addr(), next.addr());
    let value = e.mem.u8(chosen.wrapping_add(VALUE));
    e.mem.set_u8(result.addr(), value);
}
