//! The save game's sized values (`fallout_misc/bgssaveloaddefines.rs`): a size type (0, 1, 2:
//! one, two or four bytes) chosen by the value, and the variable-sized value whose low two bits
//! are its size type, each followed by a `|` separator in a buffer; the file wrappers and the
//! warning they and the location lookup go through.
//!
//! Each function keeps the translation's body and call structure. Integer and pointer work only:
//! every function is exact.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine, Ret};

/// `BGSSaveLoadFile::Write` and `::Read` (`thiscall`: data, size; the count moved).
const SAVE_LOAD_FILE_WRITE: u32 = 0x0084_6330;
const SAVE_LOAD_FILE_READ: u32 = 0x0084_6300;
/// The game's `memcpy` wrapper (`00401460`, `cdecl`: destination, source, count).
const MEMCPY: u32 = 0x0040_1460;
/// The bytes of each size type (`011a2040`, three words: 1, 2, 4).
const SIZE_TYPE_SIZES: u32 = 0x011a_2040;
/// The save/load error report (`cdecl`: format, ...).
const SAVE_LOAD_ERROR: u32 = 0x0084_5cc0;
/// The error formats for a value too large to save and for a missing separator.
const FORMAT_VALUE_TOO_LARGE: u32 = 0x0107_ee00;
const FORMAT_NO_SEPARATOR: u32 = 0x0107_ee40;
/// The separator after each value.
const SEPARATOR: u8 = b'|';
/// The save/load game singleton pointer (`011ddf38`).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// `BGSSaveLoadGame::SaveGameWarningFunction` (`0084ab00`, `thiscall`, `RET 8`: format, the
/// argument list).
const SAVE_GAME_WARNING_FUNCTION: u32 = 0x0084_ab00;
/// `00401170` (`thiscall`): the form's type.
const FORM_TYPE: u32 = 0x0040_1170;

// Typed from 00845d00
/// `SaveGameDataToFileFunction` (engine map), `cdecl`: `BGSSaveLoadFile::Write(data, size)` on
/// `file`; its result is left in `EAX` and returned.
pub fn save_game_data_to_file_function(e: &mut Engine, file: u32, data: u32, size: u32) -> u32 {
    e.call(SAVE_LOAD_FILE_WRITE, &args![file, data, size]).u32()
}

// Typed from 00845d20
/// `LoadGameDataFromFileFunction` (engine map), `cdecl`: `BGSSaveLoadFile::Read(destination,
/// size)` on `file`; its result is left in `EAX` and returned.
pub fn load_game_data_from_file_function(
    e: &mut Engine,
    file: u32,
    destination: u32,
    size: u32,
) -> u32 {
    e.call(SAVE_LOAD_FILE_READ, &args![file, destination, size])
        .u32()
}

// Typed from 00845d40
/// `GetSizeTypeForSize` (engine map), `cdecl`: 0 for a value up to `0xff`, 1 up to `0xffff`,
/// else 2.
pub fn get_size_type_for_size(_e: &mut Engine, size: u32) -> u32 {
    if size <= 0xff {
        0
    } else if size <= 0xffff {
        1
    } else {
        2
    }
}

// Typed from 00845d70
/// `GetSizeTypeSize` (engine map), `cdecl`: the bytes of size type `size_type`, from the table
/// at `011a2040` (read past it as the exe does for other types).
pub fn get_size_type_size(e: &mut Engine, size_type: u32) -> u32 {
    e.global::<u32>(SIZE_TYPE_SIZES.wrapping_add(size_type.wrapping_mul(4)))
}

// Typed from 00845d80
/// `SaveGameSizeToFile` (engine map), `cdecl`: writes `value` to `file` as one, two or four
/// bytes for size type 0, 1 or 2 (nothing for others).
pub fn save_game_size_to_file(e: &mut Engine, file: u32, value: u32, size_type: u32) {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let size = match size_type {
            0 => {
                e.mem.set_u8(local, value as u8);
                1u32
            }
            1 => {
                e.mem.set_u16(local, value as u16);
                2
            }
            2 => {
                e.mem.set_u32(local, value);
                4
            }
            _ => return,
        };
        e.call(SAVE_LOAD_FILE_WRITE, &args![file, local, size]);
    });
}

// Typed from 00845de0
/// `SaveGameSizeToBuffer` (engine map), `cdecl`: copies `value` into `buffer` as one, two or four
/// bytes for size type 0, 1 or 2 (nothing for others).
pub fn save_game_size_to_buffer(e: &mut Engine, buffer: u32, value: u32, size_type: u32) {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let size = match size_type {
            0 => {
                e.mem.set_u8(local, value as u8);
                1u32
            }
            1 => {
                e.mem.set_u16(local, value as u16);
                2
            }
            2 => {
                e.mem.set_u32(local, value);
                4
            }
            _ => return,
        };
        e.call(MEMCPY, &args![buffer, local, size]);
    });
}

// Typed from 00845e50
/// `LoadGameSizeFromFile` (engine map; cdecl): reads a value of size type 0, 1 or 2 (one, two or
/// four bytes, `BGSSaveLoadFile::Read`) from `file` into the word at `output` (zero-extended) and
/// answers its byte count; 0 (nothing read) for any other size type.
pub fn load_game_size_from_file(e: &mut Engine, file: u32, output: Ptr, size_type: u32) -> u32 {
    match size_type {
        0 => {
            let value = e.with_stack(4, |e, local| {
                e.mem.set_u8(local.addr(), 0);
                e.call(SAVE_LOAD_FILE_READ, &args![file, local, 1u32]);
                e.mem.u8(local.addr())
            });
            e.mem.set_u32(output.addr(), u32::from(value));
            1
        }
        1 => {
            let value = e.with_stack(4, |e, local| {
                e.mem.set_u16(local.addr(), 0);
                e.call(SAVE_LOAD_FILE_READ, &args![file, local, 2u32]);
                e.mem.u16(local.addr())
            });
            e.mem.set_u32(output.addr(), u32::from(value));
            2
        }
        2 => {
            e.call(SAVE_LOAD_FILE_READ, &args![file, output, 4u32]);
            4
        }
        _ => 0,
    }
}

// Typed from 00845ee0
/// `LoadGameSizeFromBuffer` (engine map), `cdecl`: reads one, two or four bytes from `buffer` for
/// size type 0, 1 or 2 into the word at `output` (zero-extended) and returns that count; 0 for
/// other types.
pub fn load_game_size_from_buffer(e: &mut Engine, buffer: u32, output: Ptr, size_type: u32) -> u32 {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        match size_type {
            0 => {
                e.mem.set_u8(local, 0);
                e.call(MEMCPY, &args![local, buffer, 1u32]);
                let value = u32::from(e.mem.u8(local));
                e.mem.set_u32(output.addr(), value);
                1
            }
            1 => {
                e.mem.set_u16(local, 0);
                e.call(MEMCPY, &args![local, buffer, 2u32]);
                let value = u32::from(e.mem.u16(local));
                e.mem.set_u32(output.addr(), value);
                2
            }
            2 => {
                e.call(MEMCPY, &args![output, buffer, 4u32]);
                4
            }
            _ => 0,
        }
    })
}

// Typed from 00845f70
/// No map name, `cdecl`: the bytes a variable-sized `value` takes with its separator: 2 below
/// `0x40`, 3 below `0x4000`, 5 below `0x40000000`, else 1 (such a value cannot be saved).
pub fn fn_00845f70(_e: &mut Engine, value: u32) -> u32 {
    let size = if value < 0x40 {
        1
    } else if value < 0x4000 {
        2
    } else if value < 0x4000_0000 {
        4
    } else {
        0
    };
    size + 1
}

// Typed from 00845fc0
/// `SaveVariableSizedValueToBuffer` (engine map), `cdecl`: writes `value` shifted left by two
/// with its size type in the low bits (one byte below `0x40`, two below `0x4000`, four below
/// `0x40000000`), then the `|` separator; a larger value is reported (`00845cc0`) and only the
/// separator is written, at `buffer`.
pub fn save_variable_sized_value_to_buffer(e: &mut Engine, buffer: u32, value: u32) {
    let size = e.with_stack(4, |e, local| {
        let local = local.addr();
        if value < 0x40 {
            e.mem.set_u8(local, (value << 2) as u8);
            e.call(MEMCPY, &args![buffer, local, 1u32]);
            1
        } else if value < 0x4000 {
            e.mem.set_u16(local, (value << 2 | 1) as u16);
            e.call(MEMCPY, &args![buffer, local, 2u32]);
            2
        } else if value < 0x4000_0000 {
            e.mem.set_u32(local, value << 2 | 2);
            e.call(MEMCPY, &args![buffer, local, 4u32]);
            4
        } else {
            e.call(SAVE_LOAD_ERROR, &args![FORMAT_VALUE_TOO_LARGE, value]);
            0
        }
    });
    e.mem.set_u8(buffer.wrapping_add(size), SEPARATOR);
}

// Typed from 00846080
/// `LoadVariableSizedValueFromBuffer` (engine map), `cdecl`: reads a variable-sized value (its
/// low two bits give one, two or four bytes; 3 reads nothing) into the word at `output`, shifted
/// right by two, checks the `|` after it (reporting `00845cc0` when it is not there) and returns
/// the bytes taken with the separator.
pub fn load_variable_sized_value_from_buffer(e: &mut Engine, buffer: u32, output: Ptr) -> u32 {
    let tag = e.mem.u8(buffer) & 3;
    let size = e.with_stack(4, |e, local| {
        let local = local.addr();
        match tag {
            0 => {
                e.mem.set_u8(local, 0);
                e.call(MEMCPY, &args![local, buffer, 1u32]);
                let value = e.mem.u8(local) >> 2;
                e.mem.set_u32(output.addr(), u32::from(value));
                1
            }
            1 => {
                e.mem.set_u16(local, 0);
                e.call(MEMCPY, &args![local, buffer, 2u32]);
                let value = e.mem.u16(local) >> 2;
                e.mem.set_u32(output.addr(), u32::from(value));
                2
            }
            2 => {
                e.mem.set_u32(local, 0);
                e.call(MEMCPY, &args![local, buffer, 4u32]);
                let value = e.mem.u32(local) >> 2;
                e.mem.set_u32(output.addr(), value);
                4
            }
            _ => 0,
        }
    });
    if e.mem.u8(buffer.wrapping_add(size)) != SEPARATOR {
        e.call(SAVE_LOAD_ERROR, &args![FORMAT_NO_SEPARATOR]);
    }
    size + 1
}

// Typed from 00846190
/// `GetLocationCellOrWorld` (engine map; cdecl): false for a null form; a form of type 0x41 is
/// stored at `type_41_out`, one of type 0x39 at `type_39_out` (true); false for any other type.
pub fn get_location_cell_or_world(
    e: &mut Engine,
    form: u32,
    type_39_out: Ptr,
    type_41_out: Ptr,
) -> bool {
    if form == 0 {
        return false;
    }
    if e.call(FORM_TYPE, &args![form]).u32() == 0x41 {
        e.mem.set_u32(type_41_out.addr(), form);
        return true;
    }
    if e.call(FORM_TYPE, &args![form]).u32() == 0x39 {
        e.mem.set_u32(type_39_out.addr(), form);
        return true;
    }
    false
}

// Typed from 00845cc0
/// `SaveGameWarning` (engine map; cdecl with variable arguments): with a save/load game
/// (`011ddf38`), hands it `format` and the address of the argument words after it
/// (`BGSSaveLoadGame::SaveGameWarningFunction`).
pub fn save_game_warning(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        !words.is_empty(),
        "SaveGameWarning needs the format, got no argument words"
    );
    let format = words[0];
    let arguments = &words[1..];
    let list = e.mem.alloc(4 * arguments.len().max(1) as u32);
    for (i, word) in arguments.iter().enumerate() {
        e.mem.set_u32(list + 4 * i as u32, *word);
    }
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    if game != 0 {
        e.call(SAVE_GAME_WARNING_FUNCTION, &args![game, format, list]);
    }
    e.mem.free(list);
    Ret::default()
}
