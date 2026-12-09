//! `bhkVelocityConstraintMotor`: its RTTI, the two stream functions that move its three fields
//! through the stream's file object, and its viewer strings. The base-class stream functions
//! run first, then each field is transferred, and the file's byte counter grows by what was
//! transferred.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope, stream_transfer};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The base-class functions the two stream functions run first (cdecl `(stream, motor)`).
const BASE_LOAD: u32 = 0x00d8_6100;
const BASE_SAVE: u32 = 0x00d8_6160;
/// The viewer string of a type description (`00a7d330`, one word) and the global holding the
/// type description word it is given.
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_TYPE: u32 = 0x0126_8738;

// Typed from 00cf43f0
/// `bhkVelocityConstraintMotor::GetRTTI` (Xbox PDB): takes no arguments and returns the
/// constant 0x0126_8738.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_8738
}

// Typed from 00cf4400
/// No map name. `ECX` = the motor, stack `(stream)`: the base-class load (`00d86100`), then the
/// fields at `+0x14` (4 bytes), `+0x18` (4 bytes) and `+0x1C` (1 byte) read through the file at
/// `[stream + 0x24C]` (looked up again for every field).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.call(BASE_LOAD, &args![stream, me]);
    for (field, size) in [(0x14, 4), (0x18, 4), (0x1c, 1)] {
        let file = e.mem.u32(stream + 0x24c);
        stream_transfer(e, file, 8, me + field, size, Some(size), 1);
    }
}

// Typed from 00cf4490
/// No map name. `ECX` = the motor, stack `(stream)`: the base-class save (`00d86160`), then the
/// same three fields written through the file at `[stream + 0x250]` (slot `+0xC`).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.call(BASE_SAVE, &args![stream, me]);
    for (field, size) in [(0x14, 4), (0x18, 4), (0x1c, 1)] {
        let file = e.mem.u32(stream + 0x250);
        stream_transfer(e, file, 0xc, me + field, size, Some(size), 1);
    }
}

// Typed from 00cf4520
/// `bhkVelocityConstraintMotor::GetViewerStrings` (Xbox PDB), stack word `(list)`: in the
/// allocation scope (`TLS + 0x2b4` = 0x10), appends the viewer string of the type description
/// `01268738` to the viewer string list.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn get_viewer_strings(e: &mut Engine, _this: u32, list: u32) {
    let old = enter_scope(e);
    let description = e.global::<u32>(VIEWER_TYPE);
    let text = e.call(VIEWER_STRING, &args![description]).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, old);
}
