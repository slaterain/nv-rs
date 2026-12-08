//! Gamebryo's paths (the Xbox PDB's `NiSystem` units `nipath` and `nipath_xenon`): `NiPath`'s
//! `Standardize`, `RemoveSlashDotSlash`, `RemoveDotDots`, `ConvertToAbsolute`,
//! `StripAbsoluteBase`, `IsRelative` and `GetCurrentWorkingDirectory`; `NiSearchPath`'s
//! (unit `nisearchpath`) `Reset`, deleting destructor, `SetFilePath` and `GetNextSearchPath`; and
//! `NiFilename`'s constructor with the runtime's `_splitpath_s` it calls (unit `nifilename`).
//!
//! Any thread that opens a file runs these. The runtime's string routines (`strstr`, `strrchr`,
//! `strchr`, `toupper`, `_strcpy_s`, `_strcat_s`, `_strncpy_s`, `_ismbblead`, `_getcwd`, `_errno`,
//! `_invalid_parameter`), `NiStrnicmp`, `NiFilename`'s join, the memory manager's deallocate
//! (overridable) are called by address.
//!
//! No floats.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SLASH: u8 = b'/';
const BACKSLASH: u8 = b'\\';
const DOT: u8 = b'.';
const COLON: u8 = b':';
/// `"\.\"` and `"\.."` as the words the exe stores in a stack local for `strstr`.
const SLASH_DOT_SLASH: u32 = 0x005c_2e5c;
const SLASH_DOT_DOT: u32 = 0x002e_2e5c;
/// `"\..\"` is four characters; the part after `"\.."` starts three on.
const SLASH_DOT_DOT_LENGTH: u32 = 3;
/// `"\\"` (`010a2564`), `"\"` (`01013444`) and `""` (`01011584`).
const DOUBLE_BACKSLASH_TEXT: u32 = 0x010a_2564;
const BACKSLASH_TEXT: u32 = 0x0101_3444;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// The runtime's routines, `cdecl`.
const STRSTR: u32 = 0x00ec_7750;
const STRRCHR: u32 = 0x00ec_6e30;
const STRCHR: u32 = 0x00ec_7690;
/// The memory manager and its deallocate (`thiscall`, the block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `EINVAL` and `ERANGE`.
const EINVAL: i32 = 0x16;
const ERANGE: i32 = 0x22;
/// A drive (`"C:"`) and the drive buffer's least size.
const DRIVE_LENGTH: u32 = 2;
const DRIVE_SIZE: u32 = 3;
/// `toupper`'s result less `'A'`, unsigned, is at most this for a letter.
const LAST_LETTER: u8 = b'Z' - b'A';

/// `NiSearchPath` (Xbox PDB): `m_uiNextPath` (+4), `m_acFilePath` (+8, 0x104 bytes) and
/// `m_acReferencePath` (+0x10c); its vtable.
const NEXT_PATH: u32 = 0x4;
const FILE_PATH: u32 = 0x8;
const FILE_PATH_SIZE: u32 = 0x104;
const REFERENCE_PATH: u32 = 0x10c;
const SEARCH_PATH_VTABLE: u32 = 0x010a_2554;
/// `NiSearchPath::ms_acDefPath` (Xbox PDB).
const DEFAULT_PATH: u32 = 0x011f_6120;
/// `NiFilename` (Xbox PDB), 0x404 bytes: `m_acDir` (+0), `m_acDrive` (+0x100, 3 bytes),
/// `m_acExt` (+0x103), `m_acFname` (+0x203) and `m_acSubDir` (+0x303), each else 0x100 bytes.
const FILENAME_SIZE: u32 = 0x404;
const DIR: u32 = 0x0;
const DRIVE: u32 = 0x100;
const EXT: u32 = 0x103;
const FNAME: u32 = 0x203;
const SUB_DIR: u32 = 0x303;
const PART_SIZE: u32 = 0x100;
/// `GetNextSearchPath`'s frame: two `NiFilename`s.
const SEARCH_FRAME: u32 = 2 * FILENAME_SIZE;
/// The bit of a deleting destructor's flags that frees the object.
const DELETE_FLAG: u32 = 1;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_2500, search_path_reset(Ptr)),
        entry!(0x00aa_2510, search_path_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_2540, search_path_set_file_path(Ptr, Ptr)),
        entry!(0x00aa_2580, search_path_get_next_search_path(Ptr, Ptr, u32) -> bool),
        entry!(0x00aa_27d0, filename_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00aa_2a00, standardize(Ptr) -> bool),
        entry!(0x00aa_2a70, remove_slash_dot_slash(Ptr)),
        entry!(0x00aa_2ac0, remove_dot_dots(Ptr)),
        entry!(0x00aa_2ba0, convert_to_absolute(Ptr, u32, u32, u32) -> u32),
        entry!(0x00aa_2c50, strip_absolute_base(Ptr) -> Ptr),
        entry!(0x00aa_2cc0, is_relative(Ptr) -> bool),
        entry!(0x00aa_2d10, get_current_working_directory(Ptr, u32) -> u32),
        entry!(0x00ec_7f1e, splitpath_s(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32),
    ]
}

/// The length of the C string at `text`, as the inlined loops count it.
fn length(e: &Engine, text: u32) -> u32 {
    let mut at = text;
    while e.mem.u8(at) != 0 {
        at = at.wrapping_add(1);
    }
    at.wrapping_sub(text)
}

// Typed from 00aa2a00
/// `NiPath::Standardize` (`cdecl`): true when it changed or dropped a character.
pub fn standardize(e: &mut Engine, path: Ptr) -> bool {
    let path = path.addr();
    if path == 0 {
        return false;
    }
    let count = length(e, path);
    let mut changed = false;
    let mut out = 0u32;
    let mut after_backslash = false;
    for index in 0..count {
        let mut c = e.mem.u8(path.wrapping_add(index));
        if c == SLASH {
            changed = true;
            c = BACKSLASH;
        }
        let is_backslash = c == BACKSLASH;
        // A leading `\\` (a network path) keeps both.
        if is_backslash && after_backslash && index > 1 {
            changed = true;
        } else {
            e.mem.set_u8(path.wrapping_add(out), c);
            after_backslash = is_backslash;
            out += 1;
        }
    }
    e.mem.set_u8(path.wrapping_add(out), 0);
    changed
}

// Typed from 00aa2a70
/// `NiPath::RemoveSlashDotSlash` (`cdecl`).
pub fn remove_slash_dot_slash(e: &mut Engine, path: Ptr) {
    e.with_stack(4, |e, pattern| {
        let pattern = pattern.addr();
        e.mem.set_u32(pattern, SLASH_DOT_SLASH);
        let mut found = e.call(STRSTR, &args![path, pattern]).u32();
        while found != 0 {
            let size = length(e, found);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    Ptr::new(found),
                    size,
                    Ptr::new(found.wrapping_add(2))
                )
            );
            found = e.call(STRSTR, &args![path, pattern]).u32();
        }
    });
}

// Typed from 00aa2ac0
/// `NiPath::RemoveDotDots` (`cdecl`). Each `\..` drops the component before it by moving the
/// rest down byte by byte, up to the end of the text as it was before the first drop.
pub fn remove_dot_dots(e: &mut Engine, path: Ptr) {
    typed_call!(FAMILY, 0x00aa_2a00, standardize(e, path));
    typed_call!(FAMILY, 0x00aa_2a70, remove_slash_dot_slash(e, path));
    let mut start = path.addr();
    if typed_call!(FAMILY, 0x00aa_2cc0, is_relative(e, path)) {
        if start == 0 {
            return;
        }
        loop {
            let c = e.mem.u8(start);
            if c != DOT && c != BACKSLASH {
                break;
            }
            start = start.wrapping_add(1);
            if start == 0 {
                return;
            }
        }
    } else {
        start = typed_call!(FAMILY, 0x00aa_2c50, strip_absolute_base(e, path)).addr();
    }
    if start == 0 {
        return;
    }
    let end = length(e, start).wrapping_add(start).wrapping_add(1);
    e.with_stack(4, |e, pattern| {
        let pattern = pattern.addr();
        e.mem.set_u32(pattern, SLASH_DOT_DOT);
        let mut found = e.call(STRSTR, &args![start, pattern]).u32();
        while found != 0 {
            e.mem.set_u8(found, 0);
            let slash = e.call(STRRCHR, &args![start, u32::from(BACKSLASH)]).u32();
            let after = found.wrapping_add(SLASH_DOT_DOT_LENGTH);
            let (mut to, from) = if slash != 0 {
                (slash, after)
            } else if after != 0 {
                (start, after.wrapping_add(1))
            } else {
                (start, 0)
            };
            let mut count = end.wrapping_sub(from) as i32;
            let distance = from.wrapping_sub(to);
            while count > 0 {
                let byte = e.mem.u8(to.wrapping_add(distance));
                e.mem.set_u8(to, byte);
                to = to.wrapping_add(1);
                count -= 1;
            }
            found = e.call(STRSTR, &args![start, pattern]).u32();
        }
    });
}

// Typed from 00aa2ba0
/// `NiPath::ConvertToAbsolute` (`cdecl`: the buffer, its size, the relative path, the base):
/// answers the result's length, or 0 when it does not fit.
pub fn convert_to_absolute(e: &mut Engine, out: Ptr, size: u32, relative: u32, base: u32) -> u32 {
    let base_length = length(e, base);
    let relative_length = length(e, relative);
    let needs_slash = e.mem.u8(base.wrapping_add(base_length).wrapping_sub(1)) != BACKSLASH;
    let needed = u32::from(needs_slash)
        .wrapping_add(relative_length)
        .wrapping_add(base_length)
        .wrapping_add(1);
    if size < needed {
        if size != 0 {
            e.mem.set_u8(out.addr(), 0);
        }
        return 0;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, out, size, Ptr::new(base))
    );
    if needs_slash {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6bd2,
            crate::crt::string::strcat_s(e, out.addr(), size, BACKSLASH_TEXT)
        );
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bd2,
        crate::crt::string::strcat_s(e, out.addr(), size, relative)
    );
    typed_call!(FAMILY, 0x00aa_2ac0, remove_dot_dots(e, out));
    length(e, out.addr())
}

/// The low byte of `toupper` of the path's first character (sign-extended, as `MOVSX` passes it),
/// less `'A'`.
fn letter_index(e: &mut Engine, path: u32) -> u8 {
    let c = e.mem.u8(path) as i8 as i32;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_a7f4,
        crate::crt::string::toupper(e, c as u32)
    )
    .to_le_bytes()[0]
        .wrapping_sub(b'A')
}

// Typed from 00aa2c50
/// `NiPath::StripAbsoluteBase` (`cdecl`): the path past its network share, root or drive.
pub fn strip_absolute_base(e: &mut Engine, path: Ptr) -> Ptr {
    let path = path.addr();
    if typed_call!(
        crate::crt::FAMILY,
        0x00aa_1370,
        crate::crt::ni_system::ni_strnicmp(e, path, DOUBLE_BACKSLASH_TEXT, 2u32)
    ) == 0
    {
        let found = e
            .call(STRCHR, &args![path.wrapping_add(2), u32::from(BACKSLASH)])
            .u32();
        return Ptr::new(found.wrapping_add(1));
    }
    if typed_call!(
        crate::crt::FAMILY,
        0x00aa_1370,
        crate::crt::ni_system::ni_strnicmp(e, path, BACKSLASH_TEXT, 1u32)
    ) == 0
    {
        return Ptr::new(path.wrapping_add(1));
    }
    let letter = letter_index(e, path);
    if e.mem.u8(path.wrapping_add(1)) != COLON || letter > LAST_LETTER {
        return Ptr::new(path);
    }
    let after = path.wrapping_add(2);
    if e.mem.u8(after) == BACKSLASH {
        Ptr::new(after.wrapping_add(1))
    } else {
        Ptr::new(after)
    }
}

// Typed from 00aa2cc0
/// `NiPath::IsRelative` (`cdecl`).
pub fn is_relative(e: &mut Engine, path: Ptr) -> bool {
    let path = path.addr();
    if length(e, path) < 2 {
        return true;
    }
    let first = e.mem.u8(path);
    if first == BACKSLASH || first == SLASH {
        return false;
    }
    let letter = letter_index(e, path);
    e.mem.u8(path.wrapping_add(1)) != COLON || letter > LAST_LETTER
}

// Typed from 00aa2d10
/// `NiPath::GetCurrentWorkingDirectory` (`cdecl`: the buffer and its size): 1 when `_getcwd`
/// answers a pointer.
pub fn get_current_working_directory(e: &mut Engine, buffer: Ptr, size: u32) -> u32 {
    u32::from(
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_cbdc,
            crate::crt::misc3::getcwd(e, buffer.addr(), size)
        ) != 0,
    )
}

// Typed from 00aa2500
/// `NiSearchPath::Reset` (`thiscall`).
pub fn search_path_reset(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(NEXT_PATH), 0);
}

// Typed from 00aa2510
/// `NiSearchPath`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags).
pub fn search_path_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), SEARCH_PATH_VTABLE);
    if flags & DELETE_FLAG != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa2540
/// `NiSearchPath::SetFilePath` (`thiscall`, `RET 4`: the path).
pub fn search_path_set_file_path(e: &mut Engine, this: Ptr, path: Ptr) {
    let file_path = this.addr().wrapping_add(FILE_PATH);
    if path.addr() != 0 && e.mem.u8(path.addr()) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(
                e,
                file_path,
                FILE_PATH_SIZE,
                path.addr(),
                FILE_PATH_SIZE - 1
            )
        );
        typed_call!(FAMILY, 0x00aa_2a00, standardize(e, Ptr::new(file_path)));
        return;
    }
    e.mem.set_u8(file_path, 0);
}

// Typed from 00aa2580
/// `NiSearchPath::GetNextSearchPath` (`thiscall`, `RET 8`: the buffer and its size): the file path split, then by `m_uiNextPath` 0 as it is, 1 without drive and
/// directory, 2 and 3 in the reference path (2 with the file path's own directory as the
/// subdirectory), 4 in the default path when there is one. The exe's /GS stack cookie (frame +0x808, checked
/// through `00ec408c`) is not part of this, as in the translation.
pub fn search_path_get_next_search_path(e: &mut Engine, this: Ptr, out: Ptr, size: u32) -> bool {
    let t = this.addr();
    let file_path = t.wrapping_add(FILE_PATH);
    let reference = t.wrapping_add(REFERENCE_PATH);
    e.with_stack(SEARCH_FRAME, |e, frame| {
        let frame = frame.addr();
        let first = frame;
        let second = frame.wrapping_add(FILENAME_SIZE);
        typed_call!(
            FAMILY,
            0x00aa_27d0,
            filename_construct(e, Ptr::new(first), Ptr::new(file_path))
        );
        let empty_drive = |e: &mut Engine| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    Ptr::new(first + DRIVE),
                    DRIVE_SIZE,
                    Ptr::new(EMPTY_TEXT)
                )
            );
        };
        let found = match e.mem.u32(t.wrapping_add(NEXT_PATH)) {
            0 => true,
            1 => {
                empty_drive(e);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + DIR),
                        PART_SIZE,
                        Ptr::new(EMPTY_TEXT)
                    )
                );
                true
            }
            2 => {
                empty_drive(e);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + DIR),
                        PART_SIZE,
                        Ptr::new(reference)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00aa_27d0,
                    filename_construct(e, Ptr::new(second), Ptr::new(file_path))
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + SUB_DIR),
                        PART_SIZE,
                        Ptr::new(second + DIR)
                    )
                );
                true
            }
            3 => {
                empty_drive(e);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + DIR),
                        PART_SIZE,
                        Ptr::new(reference)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + SUB_DIR),
                        PART_SIZE,
                        Ptr::new(EMPTY_TEXT)
                    )
                );
                true
            }
            4 if e.mem.u8(DEFAULT_PATH) != 0 => {
                empty_drive(e);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        Ptr::new(first + DIR),
                        PART_SIZE,
                        Ptr::new(DEFAULT_PATH)
                    )
                );
                true
            }
            _ => false,
        };
        if found {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_29d0,
                crate::crt::ni_system::join_filename_jump(e, Ptr::new(first), out, size)
            );
            typed_call!(FAMILY, 0x00aa_2a00, standardize(e, out));
            let next = e.mem.u32(t.wrapping_add(NEXT_PATH)).wrapping_add(1);
            e.mem.set_u32(t.wrapping_add(NEXT_PATH), next);
        }
        found
    })
}

// Typed from 00aa27d0
/// `NiFilename::NiFilename` (`thiscall`, `RET 4`: the path): the path split into the parts; the
/// split's result is not used.
pub fn filename_construct(e: &mut Engine, this: Ptr, path: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u8(t + SUB_DIR, 0);
    typed_call!(
        FAMILY,
        0x00ec_7f1e,
        splitpath_s(
            e,
            path.addr(),
            t + DRIVE,
            DRIVE_SIZE,
            t + DIR,
            PART_SIZE,
            t + FNAME,
            PART_SIZE,
            t + EXT,
            PART_SIZE,
        )
    );
    this
}

/// One of `_splitpath_s`'s four output buffers.
#[derive(Clone, Copy)]
struct Part {
    buffer: u32,
    size: u32,
}

impl Part {
    /// A null buffer needs size 0, a buffer a size above 0.
    fn valid(self) -> bool {
        (self.buffer == 0) == (self.size == 0)
    }

    /// Copies `count` bytes from `source`; false when they and a terminator do not fit.
    fn copy(self, e: &mut Engine, source: u32, count: u32) -> bool {
        if self.buffer == 0 {
            return true;
        }
        if self.size <= count {
            return false;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(e, self.buffer, self.size, source, count)
        );
        true
    }

    fn empty(self, e: &mut Engine) {
        if self.buffer != 0 {
            e.mem.set_u8(self.buffer, 0);
        }
    }
}

// Typed from 00ec7f1e
/// The runtime's `_splitpath_s` (`cdecl`, nine words: the path, then each part's buffer and size:
/// drive, directory, file name, extension). Answers 0, `EINVAL` or `ERANGE`; an error empties every
/// sized buffer and sets `errno`.
#[allow(clippy::too_many_arguments)]
pub fn splitpath_s(
    e: &mut Engine,
    path: u32,
    drive: u32,
    drive_size: u32,
    dir: u32,
    dir_size: u32,
    fname: u32,
    fname_size: u32,
    ext: u32,
    ext_size: u32,
) -> i32 {
    let parts = [
        Part {
            buffer: drive,
            size: drive_size,
        },
        Part {
            buffer: dir,
            size: dir_size,
        },
        Part {
            buffer: fname,
            size: fname_size,
        },
        Part {
            buffer: ext,
            size: ext_size,
        },
    ];
    let invalid = path == 0 || !parts.iter().all(|p| p.valid());
    let mut current = path;
    if !invalid && split(e, &mut current, parts) {
        return 0;
    }
    for part in parts {
        if part.buffer != 0 && part.size != 0 {
            e.mem.set_u8(part.buffer, 0);
        }
    }
    let errno = typed_call!(crate::crt::FAMILY, 0x00ec_85e3, crate::crt::math::errno(e)).addr();
    if current == 0 || invalid {
        e.mem.set_i32(errno, EINVAL);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c30,
            crate::crt::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        EINVAL
    } else {
        e.mem.set_i32(errno, ERANGE);
        ERANGE
    }
}

/// `_splitpath_s`'s body after its checks: false on a part that does not fit. `path` moves past
/// the drive and the directory as the exe's argument word does.
fn split(e: &mut Engine, path: &mut u32, [drive, dir, fname, ext]: [Part; 4]) -> bool {
    // The second character, or the terminator of a shorter path.
    let mut cursor = *path;
    if e.mem.u8(cursor) != 0 {
        cursor = cursor.wrapping_add(1);
    }
    if e.mem.u8(cursor) == COLON {
        if drive.buffer != 0 && drive.size < DRIVE_SIZE {
            return false;
        }
        drive.copy(e, *path, DRIVE_LENGTH);
        *path = cursor.wrapping_add(1);
    } else {
        drive.empty(e);
    }

    let mut cursor = *path;
    let mut after_slash = 0u32;
    let mut dot = 0u32;
    if e.mem.u8(cursor) != 0 {
        loop {
            let c = e.mem.u8(cursor) as i8 as i32;
            if typed_call!(
                crate::crt::FAMILY,
                0x00ed_5c8d,
                crate::crt::stat::ismbblead(e, c as u32)
            ) != 0
            {
                // A double-byte character: its second byte is skipped, even a terminator.
                cursor = cursor.wrapping_add(1);
            } else {
                match e.mem.u8(cursor) {
                    SLASH | BACKSLASH => after_slash = cursor.wrapping_add(1),
                    DOT => dot = cursor,
                    _ => {}
                }
            }
            cursor = cursor.wrapping_add(1);
            if e.mem.u8(cursor) == 0 {
                break;
            }
        }
    }
    if after_slash != 0 {
        if !dir.copy(e, *path, after_slash.wrapping_sub(*path)) {
            return false;
        }
        *path = after_slash;
    } else {
        dir.empty(e);
    }

    if dot == 0 || dot < *path {
        if !fname.copy(e, *path, cursor.wrapping_sub(*path)) {
            return false;
        }
        ext.empty(e);
        return true;
    }
    fname.copy(e, *path, dot.wrapping_sub(*path)) && ext.copy(e, dot, cursor.wrapping_sub(dot))
}
