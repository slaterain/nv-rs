//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), a pixel of a 24-bit bitmap of the game's
//! folder (`GetPixelFromBMP`): its red, green and blue put in the calling script's variables
//! named by the command. The file is read through the mods' files seam
//! ([`super::paths::game_folder_file`]).

use super::paths::{game_folder_file, MAX_PATH};
use crate::commands::Handlers;
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_PIXEL_FROM_BMP, get_pixel_from_bmp, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_PIXEL_FROM_BMP: u32 = 0x310d;

/// The variable name buffers (`char RED[64]` and the others).
const NAME_BUFFER: usize = 64;
/// The header JohnnyGuitar reads (`char info[54]`), with the width (+18) and height (+22) in it.
const HEADER_SIZE: usize = 54;
const HEADER_WIDTH: usize = 18;
const HEADER_HEIGHT: usize = 22;
/// The script's variable list (`Script::varList`, +0x4C: the head node, its data +0 and next +4)
/// and a `VariableInfo`'s index (+0) and name (`BSString` +0x18: the text, its length +0x1C).
const SCRIPT_VAR_LIST: u32 = 0x4c;
const VAR_INFO_NAME: u32 = 0x18;
/// A `ScriptLocal`'s value (+8, a double).
const LOCAL_DATA: u32 = 8;

/// The byte at `at` in the file, 0 past its end.
fn byte(file: &[u8], at: i64) -> u8 {
    usize::try_from(at)
        .ok()
        .and_then(|at| file.get(at).copied())
        .unwrap_or(0)
}

/// The little-endian `int` at `at` in the header.
fn header_int(file: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(std::array::from_fn(|i| byte(file, (at + i) as i64)))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/misc.cpp: ReadBMP24.
/// The pixel at column `x`, row `y` from the top of a bottom-up 24-bit bitmap: blue, green, red
/// as it stores them. `None` when the width or the height (`int`s, compared as unsigned with the
/// `unsigned long` column and row) is below the column or row. The row is
/// `height - (y + 1)` from the bottom, rows `(width * 3 + 3) & !3` bytes apart: JohnnyGuitar seeks
/// that far past the header from where its read of the header left off (an `fseek` before the
/// file's start fails and leaves it there) and reads one row; the pixel is `x * 3` into it. A byte
/// past the end of the file or of the row read (a column equal to the width) is 0 here, where
/// 5.28 reads what its buffers held.
fn read_bmp24(file: &[u8], x: u32, y: u32) -> Option<[u8; 3]> {
    let width = header_int(file, HEADER_WIDTH);
    let height = header_int(file, HEADER_HEIGHT);
    if (width as u32) < x || (height as u32) < y {
        return None;
    }
    let padding = width.wrapping_mul(3).wrapping_add(3) & !3;
    let row = (height as u32).wrapping_sub(y.wrapping_add(1));
    let skip = (padding as u32).wrapping_mul(row) as i32;
    let after_header = file.len().min(HEADER_SIZE) as i64;
    let start = match after_header + i64::from(skip) {
        at if at < 0 => after_header,
        at => at,
    };
    let column = i64::from(x.wrapping_mul(3));
    let row_byte = |i: i64| {
        let at = column + i;
        if at < i64::from(padding) {
            byte(file, start + at)
        } else {
            0
        }
    };
    Some([row_byte(0), row_byte(1), row_byte(2)])
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/misc/misc.cpp: setVarByName.
/// The script's variables in its list's order: the first whose name (its `BSString`'s length of
/// text) is `name` and whose local the event list holds gets `value` (a float, kept as the
/// local's double); a variable without a local is passed over.
fn set_var_by_name(e: &mut Engine, a: &CommandArgs, name: &[u8], value: f32) {
    let mut node = a.script + SCRIPT_VAR_LIST;
    while node != 0 {
        let info = e.mem.u32(node);
        if info != 0 {
            let text = e.mem.u32(info + VAR_INFO_NAME);
            let length = match e.mem.u16(info + VAR_INFO_NAME + 4) {
                u16::MAX => e.mem.cstr(text).len() as u32,
                length => u32::from(length),
            };
            let named = (0..length)
                .map(|i| e.mem.u8(text + i))
                .eq(name.iter().copied());
            if named {
                let local = nvse::args::event_list_variable(e, a.event_list, e.mem.u32(info));
                if local != 0 {
                    e.mem.set_f64(local + LOCAL_DATA, f64::from(value));
                    return;
                }
            }
        }
        node = e.mem.u32(node + 4);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_GetPixelFromBMP_Execute.
/// A bitmap's path in the game's folder (a `MAX_PATH` buffer), the names of three variables of the
/// calling script (64-byte buffers) and a column and row. With the read and a path, a file the
/// seam gives and a pixel [`read_bmp24`] answers: its red, green and blue put in the named
/// variables ([`set_var_by_name`]). The result is never set.
fn get_pixel_from_bmp(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let command = "GetPixelFromBMP";
    let path = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, command);
    let names: [Vec<u8>; 3] = std::array::from_fn(|i| {
        nvse::commands::arg_in_buffer(e, &read, i + 1, NAME_BUFFER, command)
    });
    if !read.ok || path.is_empty() {
        return handled(true);
    }
    let (x, y) = (read.int(4, 0), read.int(5, 0));
    let Some(file) = game_folder_file(e, &path, command) else {
        return handled(true);
    };
    if let Some([blue, green, red]) = read_bmp24(&file, x, y) {
        for (name, value) in names.iter().zip([red, green, blue]) {
            set_var_by_name(e, &a, name, f32::from(value));
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "bitmap_tests.rs"]
mod tests;
