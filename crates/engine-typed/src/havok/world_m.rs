//! `bhkWorldM`: the RTTI, constructor and deleting destructor of the world class, the unnamed
//! vector wrap and position check it keeps, and its viewer strings. Runs on the main and AI
//! threads; the unnamed functions do their float arithmetic in `f64` and round each store to
//! `f32`, as the translation does.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, Engine};

/// The class vtable the constructor and the destructor store.
const WORLD_M_VTABLE: u32 = 0x010c_69f4;
/// `bhkWorld` constructor (`00c69010`, `(this, info)`), destructor body (`00c6aca0`) and
/// `GetViewerStrings` (`00c69240`, `(this, strings)`).
const WORLD_CONSTRUCT: u32 = 0x00c6_9010;
const WORLD_DESTRUCT: u32 = 0x00c6_aca0;
const WORLD_GET_VIEWER_STRINGS: u32 = 0x00c6_9240;
/// `MemoryManager::Deallocate` (`00aa4060`, `this` = the manager, `(pointer)`).
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// Handles the position that the position check has wrapped (`00c66c00`, `(this, position)`).
const WORLD_APPLY_POSITION: u32 = 0x00c6_6c00;
/// The 16-byte mask `ANDPS` clears the sign bits with and the float the lanes are compared with.
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
const POSITION_TOLERANCE: u32 = 0x0101_6248;
/// The word holding the class name `GetViewerStrings` lists first, and the two names of the
/// vectors it lists.
const CLASS_NAME_POINTER: u32 = 0x0126_81e8;
const NAME_FIRST_VECTOR: u32 = 0x010c_6adc;
const NAME_SECOND_VECTOR: u32 = 0x010c_6ad0;
/// The viewer string of a word (`00a7d330`), the `NiPoint3` one (`00a59af0`) and the copy of a
/// Havok vector into a `NiPoint3` (`00458620`, cdecl `(point, vector)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const VECTOR_TO_POINT: u32 = 0x0045_8620;

/// Copies the 16 bytes at `from` to `to` (`MOVAPS` load and store).
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

// Typed from 00c99fe0
/// `bhkWorldM::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_81e8.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_81e8
}

// Typed from 00c99ff0
/// `bhkWorldM` constructor (no PDB name): runs the `bhkWorld` constructor (`00c69010`) on
/// `(this, info)`, stores the class vtable, copies the 16 bytes at `first` to `+0xA0`, the 16
/// bytes at `second` to `+0xB0` and the 16 bytes at `info + 0x40` to `+0xC0`. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, info: u32, first: u32, second: u32) -> Ptr {
    e.call(WORLD_CONSTRUCT, &args![this, info]);
    e.mem.set_u32(this.addr(), WORLD_M_VTABLE);
    copy_vector(e, first, this.addr() + 0xa0);
    copy_vector(e, second, this.addr() + 0xb0);
    copy_vector(e, info + 0x40, this.addr() + 0xc0);
    this
}

// Typed from 00c9a040
/// `bhkWorldM::_scalar_deleting_destructor_` (Xbox PDB): stores the class vtable, runs the
/// `bhkWorld` destructor body (`00c6aca0`) and, when bit 0 of `flags` is set, frees the block
/// the object was allocated in: the byte before the object is the distance back to the
/// block, handed to `MemoryManager::Deallocate` (`00aa4060`). Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), WORLD_M_VTABLE);
    e.call(WORLD_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        let distance = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        let block = this.addr().wrapping_sub(distance);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    this
}

// Typed from 00c9a070
/// Unnamed (`thiscall`, one argument): adjusts the three floats at `vector` one after the
/// other by the span between the world's `+0xC0` and `+0xA0` vectors. For each lane, with
/// `x` the float (through the x87 stack), `sign` = -1 when `x < 0` and 1 otherwise (a NaN
/// gives 1), `span` = `[+0xC0 + 4 * lane] - [+0xA0 + 4 * lane]` and `u` = `x + sign * span`
/// (stored as a float): when `sign * u > 0` the float becomes `x - u`. All the arithmetic is
/// in `f64`, rounded to `f32` at each store.
pub fn wrap(e: &mut Engine, this: Ptr, vector: u32) {
    for lane in 0..3 {
        let address = vector + 4 * lane;
        let value = x87_quiet(e.mem.f32(address));
        let high = f64::from(x87_quiet(e.mem.f32(this.addr() + 0xc0 + 4 * lane)));
        let low = f64::from(x87_quiet(e.mem.f32(this.addr() + 0xa0 + 4 * lane)));
        let sign: f32 = if value < 0.0 { -1.0 } else { 1.0 };
        let span = (high - low) * f64::from(sign);
        let moved = crate::native::to_float(f64::from(value) + span);
        if 0.0 < f64::from(sign) * f64::from(moved) {
            let current = f64::from(e.mem.f32(address));
            e.mem
                .set_f32(address, crate::native::to_float(current - f64::from(moved)));
        }
    }
}

// Typed from 00c9a1f0
/// Unnamed (`thiscall`, one argument, answers a `bool` in `AL`): takes the 16-byte vector at
/// `position`, subtracts the world's vector at `+0x60` and compares the absolute value of
/// each of the first three lanes with the lane of the vector at `+0xB0` (x87 compare after a
/// float round trip, so a signalling NaN is quieted; a NaN never counts as outside). When
/// no lane has `bound <= |difference|` the answer is false. Otherwise a local copy of the
/// vector is wrapped by [`wrap`], the local copy minus the `+0x60` vector gets the sign
/// bits cleared (mask at `01017d10`) and when any of the three lanes is not `<=` the
/// tolerance float at `01016248` (a NaN is not) the world's `00c66c00` is run on `(this,
/// local copy)` and the answer is true; otherwise false.
pub fn bounds(e: &mut Engine, this: Ptr, position: u32) -> bool {
    let base: [f32; 4] = [0u32, 4, 8, 12].map(|lane| e.mem.f32(this.addr() + 0x60 + lane));
    let given: [f32; 4] = [0u32, 4, 8, 12].map(|lane| e.mem.f32(position + lane));
    let difference: [f32; 4] = std::array::from_fn(|lane| given[lane] - base[lane]);
    let outside = (0..3u32).any(|lane| {
        let magnitude =
            f32::from_bits(x87_quiet_bits(difference[lane as usize].to_bits()) & 0x7fff_ffff);
        let bound = x87_quiet(e.mem.f32(this.addr() + 0xb0 + 4 * lane));
        bound <= magnitude
    });
    if !outside {
        return false;
    }
    e.with_stack(16, |e, local| {
        copy_vector(e, position, local.addr());
        wrap(e, this, local.addr());
        let tolerance = e.mem.f32(POSITION_TOLERANCE);
        let farther = (0..3u32).any(|lane| {
            let moved = e.mem.f32(local.addr() + 4 * lane) - base[lane as usize];
            let magnitude = f32::from_bits(moved.to_bits() & e.mem.u32(ABSOLUTE_MASK + 4 * lane));
            // Not `<=`: a NaN counts as farther.
            magnitude > tolerance || magnitude.is_nan()
        });
        if farther {
            e.call(WORLD_APPLY_POSITION, &args![this, local]);
        }
        farther
    })
}

// Typed from 00c9a2c0
/// `bhkWorldM::GetViewerStrings` (Xbox PDB), with the allocation scope word set to 0x10: runs
/// `bhkWorld::GetViewerStrings` (`00c69240`) on `(this, strings)`, then appends to the array
/// the string `NiGetViewerString` makes of the word at `012681e8` and the two `NiPoint3`
/// strings of the vectors at `+0xA0` (name `010c6adc`) and `+0xB0` (name `010c6ad0`), each
/// vector copied into a temporary point by `00458620`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let saved = enter_scope(e);
    e.call(WORLD_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add_viewer_string(e, strings, text);
    e.with_stack(12, |e, point| {
        for (offset, name) in [(0xa0, NAME_FIRST_VECTOR), (0xb0, NAME_SECOND_VECTOR)] {
            e.call(VECTOR_TO_POINT, &args![point, this.addr() + offset]);
            let text = e
                .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                .u32();
            add_viewer_string(e, strings, text);
        }
    });
    leave_scope(e, saved);
}
