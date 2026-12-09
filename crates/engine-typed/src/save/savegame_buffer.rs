//! `BGSSaveGameBuffer` (`fallout_misc/bgssavegamebuffer.rs`): the buffer a save writes its
//! records into - construction, destruction, the positioned write with its separator, the
//! append wrappers, the variable-sized value's placeholder, and the rotation record.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. Integer and pointer work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `BGSSaveGameBuffer` fields (Xbox PDB; PC fields verified in 00865bd0).
const BUFFER_P_BUFFER: u32 = 0x04;
const BUFFER_SIZE: u32 = 0x08;
const BUFFER_POSITION: u32 = 0x0c;
const BUFFER_DEBUG_OVERHEAD: u32 = 0x10;
/// The vtable the constructor and destructor store.
const SAVE_GAME_BUFFER_VTABLE: u32 = 0x0108_2324;
/// The game's `free` (`00401030`, cdecl, one word).
const FREE: u32 = 0x0040_1030;
/// `008660b0` (`thiscall`): grows the buffer.
const GROW: u32 = 0x0086_60b0;
/// The save-load mode object the code asks (`011de134`) and its query (`00424940`,
/// `thiscall`, a `bool` in AL; non-zero while only sizing).
const SAVE_LOAD_MODE: u32 = 0x011d_e134;
const MODE_SIZING_ONLY: u32 = 0x0042_4940;
/// `00401460` (`cdecl`: destination, source, count): the game's `memcpy` wrapper.
const MEMCPY: u32 = 0x0040_1460;
/// `00865570` (`thiscall`: source, size, a byte flag): the append wrapper.
const APPEND: u32 = 0x0086_5570;
/// `008661e0` (`cdecl`: destination, capacity, source, count): the overlapping move.
const MOVE_MEMORY: u32 = 0x0086_61e0;
/// `SaveGameDataToFileFunction` (`00845d00`, cdecl: file, source, size).
const SAVE_DATA_TO_FILE: u32 = 0x0084_5d00;
/// `strlen` (`00ec6130`, cdecl).
const STRLEN: u32 = 0x00ec_6130;
/// `SaveGameWarning` (`00845cc0`, cdecl, a format and its words).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// "SAVELOAD: Variable-sized value %08X is too large to be stored."
const VALUE_TOO_LARGE_FORMAT: u32 = 0x0107_ee00;
/// `NiQuaternion::FromRotation` (`00a6df40`, `thiscall`, `RET 4`: the matrix).
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;

// Typed from 00865bd0
/// `BGSSaveGameBuffer::BGSSaveGameBuffer` (Xbox PDB): installs the PC vtable and initializes all
/// four data words to zero; returns this.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, SAVE_GAME_BUFFER_VTABLE);
    for offset in [
        BUFFER_P_BUFFER,
        BUFFER_SIZE,
        BUFFER_POSITION,
        BUFFER_DEBUG_OVERHEAD,
    ] {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00865c10
/// `BGSSaveGameBuffer::~BGSSaveGameBuffer` (Xbox PDB): the class's vtable, then frees the buffer
/// (`00401030(pBuffer)`, also when null).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SAVE_GAME_BUFFER_VTABLE);
    let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER_P_BUFFER));
    e.call(FREE, &args![buffer]);
}

// Typed from 00865c40
/// `BGSSaveGameBuffer::Save` (Xbox PDB): writes the buffer's position (the 4 bytes of
/// `iBufferPosition`) to `file` through `SaveGameDataToFileFunction`, then the buffer's first
/// `iBufferPosition` bytes (`Save_ov2`).
pub fn save(e: &mut Engine, this: Ptr, file: Ptr) {
    e.call(
        SAVE_DATA_TO_FILE,
        &args![file, this.addr().wrapping_add(BUFFER_POSITION), 4u32],
    );
    let size = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
    save_ov2(e, this, file, size);
}

// Typed from 00865c80
/// `BGSSaveGameBuffer::Save_ov2` (Xbox PDB): writes `size` bytes of the buffer to `file`
/// (`BGSSaveLoadFile::Write`). While the save-load mode says sizing only (`00424940` on
/// `011de134`) the source is null and only a non-zero size is written; otherwise both the buffer
/// and the size must be non-zero.
pub fn save_ov2(e: &mut Engine, this: Ptr, file: Ptr, size: u32) {
    let mode = e.global::<u32>(SAVE_LOAD_MODE);
    if e.call(MODE_SIZING_ONLY, &args![mode]).u32() & 0xff != 0 {
        if size != 0 {
            e.call(0x0084_6330, &args![file, 0u32, size]);
        }
    } else {
        let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER_P_BUFFER));
        if buffer != 0 && size != 0 {
            e.call(0x0084_6330, &args![file, buffer, size]);
        }
    }
}

// Typed from 00865ce0
/// Writes at an explicit position, optionally appending the native '|' separator.
/// Capacity/position comparisons are unsigned with wrapping arithmetic. Mode and buffer fields
/// are reloaded across callbacks.
pub fn write_at(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    size: u32,
    position: u32,
    no_separator: u8,
) {
    let t = this.addr();
    let end = position
        .wrapping_add(size)
        .wrapping_add(u32::from(no_separator == 0));
    while end > e.mem.u32(t.wrapping_add(BUFFER_SIZE)) {
        e.call(GROW, &args![this]);
    }
    let state = e.mem.u32(SAVE_LOAD_MODE);
    if e.call(MODE_SIZING_ONLY, &args![state]).u8() == 0 {
        let destination = e
            .mem
            .u32(t.wrapping_add(BUFFER_P_BUFFER))
            .wrapping_add(position);
        e.call(MEMCPY, &args![destination, source, size]);
    }
    if no_separator == 0 {
        let state = e.mem.u32(SAVE_LOAD_MODE);
        if e.call(MODE_SIZING_ONLY, &args![state]).u8() == 0 {
            let buffer = e.mem.u32(t.wrapping_add(BUFFER_P_BUFFER));
            e.mem
                .set_u8(buffer.wrapping_add(position).wrapping_add(size), b'|');
        }
        if position == e.mem.u32(t.wrapping_add(BUFFER_POSITION)) {
            let overhead = e
                .mem
                .u32(t.wrapping_add(BUFFER_DEBUG_OVERHEAD))
                .wrapping_add(1);
            e.mem
                .set_u32(t.wrapping_add(BUFFER_DEBUG_OVERHEAD), overhead);
        }
    }
    if e.mem.u32(t.wrapping_add(BUFFER_POSITION)) < end {
        e.mem.set_u32(t.wrapping_add(BUFFER_POSITION), end);
    }
}

// Typed from 00865e50
/// Saves with a separator. PC consumes three stack words (RET 0xc), ignores the third, and
/// always forwards zero to the append wrapper.
pub fn save_bytes(e: &mut Engine, this: Ptr, source: Ptr, size: u32, _unused: u32) {
    e.call(APPEND, &args![this, source, size, 0u8]);
}

// Typed from 00865e70
/// `BGSSaveGameBuffer::SaveString` (Xbox PDB; `RET 8`, the second word unused): the string's
/// length (`strlen`, 0 for null) as a 16-bit count, then, when that count is non-zero, that many
/// bytes of the string, each through the append wrapper (`00865570`, flag 0).
pub fn save_string(e: &mut Engine, this: Ptr, text: Ptr, _unused_2: u32) {
    let length = if text.is_null() {
        0
    } else {
        e.call(STRLEN, &args![text]).u32()
    };
    let count = length as u16;
    e.with_stack(4, |e, local| {
        e.mem.set_u16(local.addr(), count);
        e.call(APPEND, &args![this, local, 2u32, 0u8]);
    });
    if count != 0 {
        e.call(APPEND, &args![this, text, u32::from(count), 0u8]);
    }
}

// Typed from 00865ee0
/// `BGSSaveGameBuffer::SaveData` (Xbox PDB) for a rotation (`thiscall`, `RET 0xc`; only the first
/// word is read): the matrix `rotation` as a 16-byte quaternion (`NiQuaternion::FromRotation` on a
/// local), saved with `00865e50` (16 bytes, 0).
pub fn bgs_save_game_buffer_save_data(
    e: &mut Engine,
    this: Ptr,
    rotation: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    e.with_stack(0x10, |e, quaternion| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
        e.call(QUATERNION_FROM_ROTATION, &args![quaternion, rotation]);
        save_bytes(e, this, quaternion, 0x10, 0);
    });
}

// Typed from 00865f20
/// `BGSSaveGameBuffer::StartVariableSizedValue` (Xbox PDB): writes '#|' and returns the position
/// captured before writing.
pub fn start_variable_value(e: &mut Engine, this: Ptr) -> u32 {
    let start = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
    e.with_stack(4, |e, marker| {
        e.mem.set_u8(marker.addr(), b'#');
        let position = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
        write_at(e, this, marker, 1, position, 0);
    });
    start
}

// Typed from 00865f60
/// `BGSSaveGameBuffer::SaveVariableSizedValue` (Xbox PDB): appends `value` tagged in its two low
/// bits: one byte (`value << 2`) below 0x40, two bytes (`value << 2 | 1`) below 0x4000, four bytes
/// (`value << 2 | 2`) below 0x40000000; larger values only give the save-game warning.
pub fn save_variable_sized_value(e: &mut Engine, this: Ptr, value: u32) {
    if value < 0x40 {
        e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), (value << 2) as u8);
            e.call(APPEND, &args![this, local, 1u32, 0u8]);
        });
    } else if value < 0x4000 {
        e.with_stack(4, |e, local| {
            e.mem.set_u16(local.addr(), ((value << 2) | 1) as u16);
            e.call(APPEND, &args![this, local, 2u32, 0u8]);
        });
    } else if value < 0x4000_0000 {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), (value << 2) | 2);
            e.call(APPEND, &args![this, local, 4u32, 0u8]);
        });
    } else {
        e.call(SAVE_GAME_WARNING, &args![VALUE_TOO_LARGE_FORMAT, value]);
    }
}

// Typed from 00865ff0
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (Xbox PDB): patches the placeholder using
/// one, two or four tagged bytes followed by '|'.
pub fn finish_variable_value(e: &mut Engine, this: Ptr, value: u32, start: u32) {
    e.with_stack(4, |e, encoded| {
        if value < 0x40 {
            e.mem.set_u8(encoded.addr(), (value << 2) as u8);
            write_at(e, this, encoded, 1, start, 0);
        } else if value < 0x4000 {
            insert_space(e, this, start, 1);
            e.mem.set_u16(encoded.addr(), ((value << 2) | 1) as u16);
            write_at(e, this, encoded, 2, start, 0);
        } else if value < 0x4000_0000 {
            insert_space(e, this, start, 3);
            e.mem.set_u32(encoded.addr(), (value << 2) | 2);
            write_at(e, this, encoded, 4, start, 0);
        } else {
            e.call(SAVE_GAME_WARNING, &args![VALUE_TOO_LARGE_FORMAT, value]);
        }
    });
}

// Typed from 00866140
/// Inserts space before existing bytes. The PC uses signed comparisons here, unlike write_at, and
/// retains the original end across callbacks.
pub fn insert_space(e: &mut Engine, this: Ptr, position: u32, extra: u32) {
    let t = this.addr();
    let end = e
        .mem
        .u32(t.wrapping_add(BUFFER_POSITION))
        .wrapping_add(extra);
    if end as i32 <= 0 {
        return;
    }
    while (end as i32) > (e.mem.u32(t.wrapping_add(BUFFER_SIZE)) as i32) {
        e.call(GROW, &args![this]);
    }
    let state = e.mem.u32(SAVE_LOAD_MODE);
    if e.call(MODE_SIZING_ONLY, &args![state]).u8() == 0 {
        let buffer = e.mem.u32(t.wrapping_add(BUFFER_P_BUFFER));
        let source = buffer.wrapping_add(position);
        let destination = source.wrapping_add(extra);
        let capacity = e
            .mem
            .u32(t.wrapping_add(BUFFER_SIZE))
            .wrapping_sub(position.wrapping_add(extra));
        let size = e
            .mem
            .u32(t.wrapping_add(BUFFER_POSITION))
            .wrapping_sub(position);
        e.call(MOVE_MEMORY, &args![destination, capacity, source, size]);
    }
    e.mem.set_u32(t.wrapping_add(BUFFER_POSITION), end);
}
