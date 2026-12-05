//! A script command's parameter table: the test `00681600` makes on a parameter's type.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The parameter count of a script command (`00682270`, `cdecl`, the compiled command; 0 for null).
const COMMAND_PARAMETER_COUNT: u32 = 0x0068_2270;
/// The size of one command record and of one parameter entry (its type word at +4).
const COMMAND_RECORD_SIZE: u32 = 0x28;
const PARAMETER_SIZE: u32 = 0xc;

// Typed from 00682320
/// Whether parameter `index` of the command `command` exists (below `00682270`'s count, unsigned)
/// and has type 4 or 6 (the word at +4 of its 12-byte entry in the command's parameter table, the
/// table at +0x14 of the record the command's first `u16` selects). False for a null command.
pub fn parameter_takes_target(e: &mut Engine, command: Ptr, index: u32) -> bool {
    if command.is_null() {
        return false;
    }
    let count = e.call(COMMAND_PARAMETER_COUNT, &args![command]).u32();
    if index >= count {
        return false;
    }
    let opcode = u32::from(e.mem.u16(command.addr()));
    let table = e.mem.u32(
        e.script_tables()
            .start
            .wrapping_add(0x14)
            .wrapping_add(opcode.wrapping_mul(COMMAND_RECORD_SIZE)),
    );
    let kind = e.mem.u32(
        table
            .wrapping_add(index.wrapping_mul(PARAMETER_SIZE))
            .wrapping_add(4),
    );
    kind == 4 || kind == 6
}
