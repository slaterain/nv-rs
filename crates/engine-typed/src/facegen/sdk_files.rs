//! The FaceGen SDK's binary files, TRI/EGM/EGT readers and utilities (fgE).
//!
//! - The binary files: `FutBinaryFileC` (a file name string +0x04, an 8-character file id string
//!   such as `"FRCTL001"` +0x20, a C `FILE*` +0x3c; its open, close, header and seek members over
//!   the C runtime's `fopen` family) and the game's `BSFaceGenBinaryFile` over it (an `NiFile`
//!   +0x40 that the file finder opens or a `LoadedFile` +0x44 shares; its open, read and close),
//!   with the destructors and the `std::vector<char>` copy the header checks make.
//! - The readers built on them: the control file (`fanReadCtlFile`, `.ctl`), the morph file
//!   (`fffReadEgmFile`, `.egm`), the texture morph file (`fffReadEgtFile`, `.egt`), the triangle
//!   mesh file (`fffReadTriFile`, `fffWriteTriFile` and its body, `.tri`) and the checks whether a
//!   named file is an EGM or TRI file; the mesh's assignment and its named and weighted points.
//! - The SDK's utilities: `fr2Assert`, `fr2Error`, the last error (`futSetLastError` and its
//!   readers), the random draws, the bit, path, hex and saturating helpers.
//!
//! This build keeps the C++ library's debug checks: a failed check calls `_invalid_parameter_noinfo`
//! (`00ec7c56`) and the code goes on, so every check is made where the exe makes it. The
//! library's `std::string` is 0x1c bytes: its characters inline at +4 while the capacity (+0x18) is
//! below 0x10, else at the pointer at +4; its length at +0x14. A string passed by value is seven
//! argument words ([`StringArg`]); the callee keeps it in a local of its own and destroys it. The
//! library's `std::vector` is 0x18 bytes: its container proxy (+0x00) and its first and last
//! pointers (+0x0c, +0x10).
//!
//! What stays by address: the C runtime, the strings, the vectors and their elements' members (other
//! units of the face family), the memory manager, the file finder and the loaded files. A virtual
//! call stays one unless its slot holds this module's own function. Three resizes take their value
//! in the argument area the caller builds it in (`00abb700`, `00abbae0`, `00ab3130`): the value is
//! built in a local and their bodies (in [`record_vectors`] and [`vectors`]) run over that local
//! itself, as the translations do, so the proxies of the value's vectors still name it.
//!
//! **Floats.** Only the random draws, the points' sum and scale and the TRI files' morph offsets
//! have float maths; they run on whichever thread reads or makes a face. A result that is one
//! operation on two floats, stored, is plain `f32` (the same float at either precision); a chain is
//! written over [`Real`] at the running thread's precision, with its double constants (32768, 2,
//! -1, -2, 32767, 0.5) floats exactly. The normal draw with a mean (`00ac62b0`) works on doubles the
//! caller holds, and both normal draws multiply by the square root's double as `sqrt` leaves it in
//! `ST0`; no float can stand for those at a float's precision, so the steps on them are the x87's
//! own operations at the running precision.

use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_div, x87_load64, x87_mul, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::{record_vectors, vectors, FAMILY};
use crate::native::{float_precision, round_to_24_bits, to_float, Real};

/// The string's length (+0x14) and capacity (+0x18).
const STRING_LENGTH: u32 = 0x14;
const STRING_CAPACITY: u32 = 0x18;
/// The string's members: its tidy (`0044a730`: `(0, 0)` makes it empty, `(1, 0)` destroys it), the
/// assign from part of another (`0044a580`: source, offset, count), from characters (`0044a7f0`:
/// characters, count), the construction from a C string (`0044a4c0`) and the copy construction
/// (`0044a500`), the erase (`0044a690`: offset, count), the append of copies of a character
/// (`00aadeb0`: count, character) and of characters (`00a0c430`: characters, count), the compare
/// (`00ac6100`: offset, count, characters, length), the resize (`00aba370`: size, character),
/// `rfind` (`00a0c300`: text, position, count) and `substr` (`007ab000`: result, position,
/// count), all `thiscall`; the concatenations (`00ad4210`: result, string, text; `00ad42e0`:
/// result, string, string; `cdecl`); and `npos` (`.rdata`).
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_ASSIGN_CHARS: u32 = 0x0044_a7f0;
const STRING_FROM_C: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_ERASE: u32 = 0x0044_a690;
const STRING_APPEND_COPIES: u32 = 0x00aa_deb0;
const STRING_APPEND_CHARS: u32 = 0x00a0_c430;
const STRING_COMPARE: u32 = 0x00ac_6100;
const STRING_RESIZE: u32 = 0x00ab_a370;
const STRING_RFIND: u32 = 0x00a0_c300;
const STRING_SUBSTR: u32 = 0x007a_b000;
const STRING_PLUS_TEXT: u32 = 0x00ad_4210;
const STRING_PLUS_STRING: u32 = 0x00ad_42e0;
const STRING_NPOS: u32 = 0x0101_73f0;

/// The C runtime: `_invalid_parameter_noinfo`, `fopen` (name, mode), `fclose`, `fread` and
/// `fwrite` (buffer, size, count, file), `fseek` (file, offset, origin), `strlen`, `memcpy`,
/// `memset`, `memmove_s` (destination, size, source, count), `strchr`, `strpbrk`, `sprintf`,
/// `_ftol2` (the value in `ST0`), `_exit`, `_time64`, `srand`, `rand`, `_fabs`, `log`, `sqrt` and `floor`
/// (`00eca920`, `00ec6054`, `00ec6940`: a `double` in two argument words, answered in `ST0`); all
/// `cdecl`.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const FOPEN: u32 = 0x00ec_9a47;
const FCLOSE: u32 = 0x00ec_9907;
const FREAD: u32 = 0x00ec_b3a8;
const FWRITE: u32 = 0x00ec_b086;
const FSEEK: u32 = 0x00ec_b65a;
const STRLEN: u32 = 0x00ec_6130;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const STRCHR: u32 = 0x00ec_7690;
const STRPBRK: u32 = 0x00ec_bf20;
const SPRINTF: u32 = 0x00ec_623a;
const FTOL2: u32 = 0x00ec_62c0;
const EXIT: u32 = 0x00ec_cec5;
const TIME64: u32 = 0x00ec_adda;
const SRAND: u32 = 0x00ec_ada6;
const RAND: u32 = 0x00ec_adb8;
const FABS: u32 = 0x00ec_6cde;
const LOG: u32 = 0x00ec_a920;
const SQRT: u32 = 0x00ec_6054;
const FLOOR: u32 = 0x00ec_6940;

/// The memory manager (`011f6238`): its allocation (`00aa3e40`, the size) and free (`00aa4060`,
/// the block), `thiscall` on it.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

/// The texts: `""`, the open modes `"rb"`, `"wb"`, `"r+b"`, `"a+b"` and `"r"`, the file ids
/// `"FRCTL001"`, `"FREGM002"`, `"FREGT003"` and `"FRTRI003"`, `"Invalid morph data during TRI
/// file save."`, the path texts `"\\"`, `"/"`, `":"`, `"."`, `"\\/"`, `"%d"`, and the last error's
/// `" : "`, `"FUT System"` and `"Error"`.
const TEXT_EMPTY: u32 = 0x0101_1584;
const MODE_READ: u32 = 0x0106_e79c;
const MODE_WRITE: u32 = 0x0106_e798;
const MODE_UPDATE: u32 = 0x010a_2dd8;
const MODE_APPEND: u32 = 0x010a_2ddc;
const MODE_TEXT_READ: u32 = 0x0108_2cb8;
const CONTROL_FILE_ID: u32 = 0x010a_2c10;
const MORPH_FILE_ID: u32 = 0x010a_2d24;
const TEXTURE_MORPH_FILE_ID: u32 = 0x010a_2d3c;
const TRI_FILE_ID: u32 = 0x010a_2d54;
const TEXT_INVALID_MORPHS: u32 = 0x010a_2d60;
const TEXT_BACKSLASH: u32 = 0x0101_3444;
const TEXT_SLASH: u32 = 0x0106_3cbc;
const TEXT_COLON: u32 = 0x0106_3a14;
const TEXT_DOT: u32 = 0x0104_4c28;
const TEXT_SEPARATORS: u32 = 0x010a_2f88;
const TEXT_DECIMAL: u32 = 0x0102_0764;
const TEXT_SEPARATOR: u32 = 0x0104_df70;
const TEXT_FUT_SYSTEM: u32 = 0x010a_2f3c;
const TEXT_ERROR: u32 = 0x0104_df38;

/// `fr2Assert`'s and `fr2Error`'s printer (`005b5e40`, `cdecl`: a format and its arguments) and
/// their formats; the source file names of the binary file, the last error and the algorithms.
const PRINT: u32 = 0x005b_5e40;
const ASSERT_FORMAT: u32 = 0x010a_2c9c;
const ERROR_FORMAT: u32 = 0x010a_2cdc;
const BINARY_FILE_SOURCE: u32 = 0x010a_2d98;
const LAST_ERROR_SOURCE: u32 = 0x010a_2de0;
const ALGS_SOURCE: u32 = 0x010a_2f50;

/// The last error code (0: none yet) and its message (0x100 bytes).
const LAST_ERROR: u32 = 0x011f_6c88;
const LAST_ERROR_MESSAGE: u32 = 0x011f_6c8c;

/// `FutBinaryFileC` (Xbox PDB), 0x40 bytes: its vtable, `m_fname` (+0x04), `fileId` (+0x20, its
/// length at +0x34) and `fptr` (+0x3c). `BSFaceGenBinaryFile` (Xbox PDB), 0x48 bytes: a
/// `FutBinaryFileC` with `pFile` (+0x40, an `NiFile`) and `pLoadedFile` (+0x44).
const FUT_BINARY_FILE_VTABLE: u32 = 0x010a_2c20;
const BS_FACE_GEN_BINARY_FILE_VTABLE: u32 = 0x010a_2c38;
const FILE_NAME: u32 = 0x04;
const FILE_ID: u32 = 0x20;
const FILE_ID_LENGTH: u32 = 0x34;
const FILE_POINTER: u32 = 0x3c;
const GAME_FILE: u32 = 0x40;
const LOADED_FILE: u32 = 0x44;
/// The binary files' virtual `write` (slot +0x0c, `FutBinaryFileC::write` `00ac5340`) and `read`
/// (slot +0x10, `BSFaceGenBinaryFile::read` `00ac5cf0`).
const SLOT_WRITE: u32 = 0x0c;
const SLOT_READ: u32 = 0x10;

/// The loaded-file map (may be null) and its lookup (`004483a0`, `thiscall`: the name), a
/// `LoadedFile`'s reference taken (`0044b0f0`) and given back (`0044b180`), its `BSFile` (+0x08)
/// and used byte (+0x0d); the file finder (`00afdf20`, `cdecl`: name, 0, buffer size, mode).
const LOADED_FILE_MAP: u32 = 0x011c_3b3c;
const LOADED_FILE_LOOKUP: u32 = 0x0044_83a0;
const LOADED_FILE_ADD_REF: u32 = 0x0044_b0f0;
const LOADED_FILE_RELEASE: u32 = 0x0044_b180;
const LOADED_FILE_FILE: u32 = 0x08;
const LOADED_FILE_USED: u32 = 0x0d;
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
/// `NiBinaryStream` (Xbox PDB): its position (+0x04), its read function (+0x08, `cdecl`: the
/// stream, buffer, bytes, the address of the element size, 1), its virtual +0x44 (buffer, bytes)
/// and seek (+0x14: offset, origin), with the origin word `00ac5e90` passes.
const STREAM_POSITION: u32 = 0x04;
const STREAM_READ_FUNCTION: u32 = 0x08;
const STREAM_SHORTS: u32 = 0x44;
const STREAM_SEEK: u32 = 0x14;
const SEEK_ORIGIN: u32 = 0x010a_2480;

/// The vector's container proxy (+0x00), first (+0x0c) and last (+0x10) pointers.
const VECTOR_PROXY: u32 = 0x00;
const VECTOR_FIRST: u32 = 0x0c;
const VECTOR_LAST: u32 = 0x10;
/// The byte vector's construction of a size (`00aba0d0`), its elements' tidy (`00abc0a0`) and its
/// proxy's free (`00abc120`), the vector base's construction (`00ad33c0`: the allocator word) and
/// its buy (`00ac03a0`: the count; a byte), all `thiscall`.
const BYTE_VECTOR_CONSTRUCT: u32 = 0x00ab_a0d0;
const BYTE_VECTOR_TIDY: u32 = 0x00ab_c0a0;
const BYTE_VECTOR_FREE_PROXY: u32 = 0x00ab_c120;
const VECTOR_BASE_CONSTRUCT: u32 = 0x00ad_33c0;
const VECTOR_BUY: u32 = 0x00ac_03a0;

/// A `std::string` passed by value: its seven words, in memory order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StringArg(pub [u32; 7]);

impl StringArg {
    /// The seven words of the string at `at`.
    fn load(e: &Engine, at: u32) -> StringArg {
        let mut words = [0u32; 7];
        for (word, i) in words.iter_mut().zip(0u32..) {
            *word = e.mem.u32(at.wrapping_add(4 * i));
        }
        StringArg(words)
    }

    /// The words written at `at`.
    fn store(self, e: &mut Engine, at: u32) {
        for (word, i) in self.0.iter().zip(0u32..) {
            e.mem.set_u32(at.wrapping_add(4 * i), *word);
        }
    }
}

impl Arg for StringArg {
    const WORDS: usize = 7;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut out = [0u32; 7];
        for word in &mut out {
            *word = u32::take(words, i);
        }
        StringArg(out)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// The address of a string's characters.
fn string_chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(STRING_CAPACITY)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// A string's length.
fn string_length(e: &Engine, string: u32) -> u32 {
    e.mem.u32(string.wrapping_add(STRING_LENGTH))
}

/// `npos`.
fn npos(e: &Engine) -> u32 {
    e.global(STRING_NPOS)
}

/// `assign(source, 0, npos)` of the string at `to`.
fn assign_string(e: &mut Engine, to: u32, source: u32) {
    let npos = npos(e);
    e.call(STRING_ASSIGN, &args![to, source, 0u32, npos]);
}

/// The string at `string` destroyed (`0044a730(1, 0)`).
fn destroy_string(e: &mut Engine, string: u32) {
    e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
}

/// A by-value copy of the string at `source`, built in a local as the callers build one in the
/// callee's argument area: made empty, then assigned the whole source.
fn string_copy_arg(e: &mut Engine, source: u32) -> StringArg {
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        e.call(STRING_TIDY, &args![block, 0u32, 0u32]);
        assign_string(e, block, source);
        StringArg::load(e, block)
    })
}

/// A string made from the C string `text` in a local, as its by-value words.
fn string_from_text_arg(e: &mut Engine, text: u32) -> StringArg {
    e.with_stack(0x1c, |e, block| {
        e.call(STRING_FROM_C, &args![block, text]);
        StringArg::load(e, block.addr())
    })
}

/// Runs `f` with a by-value string argument in a local of its own, at the address `f` gets.
fn with_string_arg<R>(
    e: &mut Engine,
    string: StringArg,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(0x1c, |e, block| {
        string.store(e, block.addr());
        f(e, block.addr())
    })
}

/// A library check: `_invalid_parameter_noinfo` when `ok` is false.
#[inline(always)]
fn check(e: &mut Engine, ok: bool) {
    if !ok {
        e.call(INVALID_PARAMETER, &[]);
    }
}

/// A vector's byte span (last - first).
fn vector_bytes(e: &Engine, vector: u32) -> u32 {
    e.mem
        .u32(vector.wrapping_add(VECTOR_LAST))
        .wrapping_sub(e.mem.u32(vector.wrapping_add(VECTOR_FIRST)))
}

/// A vector's count of `size`-byte elements: its span over `size`, signed (`CDQ; IDIV`).
fn count_div(e: &Engine, vector: u32, size: u32) -> u32 {
    let bytes = i32::from_ne_bytes(vector_bytes(e, vector).to_ne_bytes());
    let size = i32::from_ne_bytes(size.to_ne_bytes());
    u32::from_ne_bytes(bytes.wrapping_div(size).to_ne_bytes())
}

/// A vector's count of `1 << shift`-byte elements: its span shifted right, signed (`SAR`).
fn count_sar(e: &Engine, vector: u32, shift: u32) -> u32 {
    let bytes = i32::from_ne_bytes(vector_bytes(e, vector).to_ne_bytes());
    u32::from_ne_bytes((bytes >> shift).to_ne_bytes())
}

/// The address of element `index` of `size` bytes, after the check that `index` is below `count`.
fn element(e: &mut Engine, vector: u32, index: u32, count: u32, size: u32) -> u32 {
    check(e, index < count);
    index
        .wrapping_mul(size)
        .wrapping_add(e.mem.u32(vector.wrapping_add(VECTOR_FIRST)))
}

/// The address of a vector's first element, after the check that it has one (`count`).
fn first_element(e: &mut Engine, vector: u32, count: u32) -> u32 {
    check(e, count != 0);
    e.mem.u32(vector.wrapping_add(VECTOR_FIRST))
}

/// A byte vector's elements tidied, then its proxy freed (`00abc120`).
fn tidy_byte_vector(e: &mut Engine, vector: u32) {
    e.call(BYTE_VECTOR_TIDY, &args![vector]);
    e.call(BYTE_VECTOR_FREE_PROXY, &args![vector]);
}

/// A byte vector's elements tidied, then its proxy freed through the memory manager (inline).
fn free_byte_vector(e: &mut Engine, vector: u32) {
    e.call(BYTE_VECTOR_TIDY, &args![vector]);
    let proxy = e.mem.u32(vector.wrapping_add(VECTOR_PROXY));
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
}

/// A `double` as its two argument words, low first.
fn double_words(value: f64) -> [u32; 2] {
    let b = value.to_le_bytes();
    [
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u32::from_le_bytes([b[4], b[5], b[6], b[7]]),
    ]
}

// ---- fr2Assert, fr2Error and the last error ----

// Typed from 00aafb90
/// `fr2Assert` (engine map; `cdecl`: the source file name and the line): the printer `005b5e40`
/// with `"DEFAULT: FR2 ASSERT violation in %s line %i. Code may crash."`, the file and the line.
pub fn fr2_assert(e: &mut Engine, file: u32, line: u32) {
    e.call(PRINT, &args![ASSERT_FORMAT, file, line]);
}

// Typed from 00aafbb0
/// `fr2Error` (engine map; `cdecl`: the source file name, the line and a message): the printer
/// `005b5e40` with `"DEFAULT: FR2 ERROR in %s line %i : '%s'. Code may crash."` and the three.
pub fn fr2_error(e: &mut Engine, file: u32, line: u32, message: u32) {
    e.call(PRINT, &args![ERROR_FORMAT, file, line, message]);
}

/// `fr2Assert(file, line)`.
fn assert_at(e: &mut Engine, file: u32, line: u32) {
    typed_call!(FAMILY, 0x00aa_fb90, fr2_assert(e, file, line));
}

// Typed from 00ac6430
/// `futSetLastError` (Xbox PDB; `cdecl`: the code and a string by value): only the first error is
/// kept. When none is set yet, the code and the string's characters (at most 0xff, with
/// `fr2Assert(lastError source, 0x41)` for a longer one) are copied to the last-error globals
/// (`memcpy`) with a terminating zero. The library's check of a negative length can never fail
/// (an unsigned compare with 0), so it is not made. The string is destroyed either way.
pub fn fut_set_last_error(e: &mut Engine, code: u32, message: StringArg) {
    with_string_arg(e, message, |e, string| {
        if e.global::<u32>(LAST_ERROR) == 0 {
            let length = string_length(e, string);
            e.set_global(LAST_ERROR, code);
            if length >= 0x100 {
                assert_at(e, LAST_ERROR_SOURCE, 0x41);
            }
            let length = length.min(0xff);
            let source = string_chars(e, string);
            e.call(MEMCPY, &args![LAST_ERROR_MESSAGE, source, length]);
            e.mem.set_u8(LAST_ERROR_MESSAGE + length, 0);
        }
        destroy_string(e, string);
    });
}

/// `futSetLastError(code, <a copy of the string at name>)`.
fn set_last_error(e: &mut Engine, code: u32, name: u32) {
    let copy = string_copy_arg(e, name);
    typed_call!(FAMILY, 0x00ac_6430, fut_set_last_error(e, code, copy));
}

/// The text of an error code (the exe's `switch`): `"No errors"`, `"File corrupt"`, `"File of
/// incorrect type"`, `"File not found"`, `"File not readable"`, `"File not writeable"`, `"File
/// write error"`, `"File seek error"`, `"OpenGL initialization error"`, `"Cannot load incompatible
/// model"`, `"Out of memory"`, `"Error"`, `"Dimension of the image is not power of 2"`, and
/// `"Undocumented error"` past 12.
fn error_text(code: u32) -> u32 {
    const TEXTS: [u32; 13] = [
        0x010a_2f30,
        0x010a_2f20,
        0x010a_2f08,
        0x010a_2ef8,
        0x010a_2ee4,
        0x010a_2ed0,
        0x010a_2ebc,
        0x010a_2eac,
        0x010a_2e90,
        0x010a_2e70,
        0x010a_2e60,
        TEXT_ERROR,
        0x010a_2e34,
    ];
    TEXTS.get(code as usize).copied().unwrap_or(0x010a_2e20)
}

// Typed from 00ac6510
/// Unnamed in the engine map (`cdecl`, the address of a string): the string becomes the last
/// error's message (`strlen`, `0044a7f0`); answers the last error code.
pub fn fn_00ac6510(e: &mut Engine, string: u32) -> u32 {
    let length = e.call(STRLEN, &args![LAST_ERROR_MESSAGE]).u32();
    e.call(
        STRING_ASSIGN_CHARS,
        &args![string, LAST_ERROR_MESSAGE, length],
    );
    e.global(LAST_ERROR)
}

// Typed from 00ac6540
/// `futGetLastErrorMessage` (engine map; `cdecl`, the address of a string): the string becomes
/// the text of the last error code (`0044a7f0`). Without an error the answer is true; otherwise a
/// non-empty last-error message is appended after `" : "` (`00a0c430`) and the answer is false.
pub fn fut_get_last_error_message(e: &mut Engine, string: u32) -> bool {
    let text = error_text(e.global(LAST_ERROR));
    let length = e.call(STRLEN, &args![text]).u32();
    e.call(STRING_ASSIGN_CHARS, &args![string, text, length]);
    if e.global::<u32>(LAST_ERROR) == 0 {
        return true;
    }
    if e.call(STRLEN, &args![LAST_ERROR_MESSAGE]).u32() != 0 {
        let length = e.call(STRLEN, &args![TEXT_SEPARATOR]).u32();
        e.call(STRING_APPEND_CHARS, &args![string, TEXT_SEPARATOR, length]);
        let length = e.call(STRLEN, &args![LAST_ERROR_MESSAGE]).u32();
        e.call(
            STRING_APPEND_CHARS,
            &args![string, LAST_ERROR_MESSAGE, length],
        );
    }
    false
}

// Typed from 00ac6830
/// Unnamed in the engine map (no arguments): clears the last error (an empty message, code 0).
pub fn fn_00ac6830(e: &mut Engine) {
    e.mem.set_u8(LAST_ERROR_MESSAGE, 0);
    e.set_global(LAST_ERROR, 0u32);
}

// Typed from 00ac6850
/// `futPrintLastError` (engine map; no arguments): a local string gets the last error's message
/// (`futGetLastErrorMessage`), `fr2Error("FUT System", 0, "Error")` reports it (the message itself
/// is not passed) and the string is destroyed.
pub fn fut_print_last_error(e: &mut Engine) {
    e.with_stack(0x1c, |e, string| {
        let string = string.addr();
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        typed_call!(FAMILY, 0x00ac_6540, fut_get_last_error_message(e, string));
        typed_call!(
            FAMILY,
            0x00aa_fbb0,
            fr2_error(e, TEXT_FUT_SYSTEM, 0, TEXT_ERROR)
        );
        destroy_string(e, string);
    });
}

// ---- FutBinaryFileC ----

// Typed from 00ac3df0
/// `FutBinaryFileC`'s constructor (`thiscall`, the file id string by value): sets the vtable, makes
/// the name and the id empty strings, assigns the id, asserts its length is 8
/// (`fr2Assert(binaryFile source, 0x22)`), clears the file pointer, sets the id's character 5 (the
/// version) to `'0'` after the library's length check and destroys the argument. Returns `this`.
pub fn fut_construct(e: &mut Engine, this: Ptr, file_id: StringArg) -> Ptr {
    let base = this.addr();
    with_string_arg(e, file_id, |e, id| {
        e.mem.set_u32(base, FUT_BINARY_FILE_VTABLE);
        e.call(STRING_TIDY, &args![base + FILE_NAME, 0u32, 0u32]);
        e.call(STRING_TIDY, &args![base + FILE_ID, 0u32, 0u32]);
        assign_string(e, base + FILE_ID, id);
        if string_length(e, base + FILE_ID) != 8 {
            assert_at(e, BINARY_FILE_SOURCE, 0x22);
        }
        e.mem.set_u32(base + FILE_POINTER, 0);
        check(e, string_length(e, base + FILE_ID) >= 5);
        let chars = string_chars(e, base + FILE_ID);
        e.mem.set_u8(chars.wrapping_add(5), b'0');
        destroy_string(e, id);
    });
    this
}

// Typed from 00ac3f40
/// Sets a `FutBinaryFileC`'s file id (`thiscall`, the address of a string): asserts the id's length
/// is 8 (`fr2Assert(binaryFile source, 0x30)`) and that no file is open (line 0x31), assigns the id,
/// and sets its character 5 (the version) to `'0'` after the library's length check.
pub fn fut_set_id(e: &mut Engine, this: Ptr, file_id: u32) {
    let base = this.addr();
    if string_length(e, file_id) != 8 {
        assert_at(e, BINARY_FILE_SOURCE, 0x30);
    }
    if e.mem.u32(base + FILE_POINTER) != 0 {
        assert_at(e, BINARY_FILE_SOURCE, 0x31);
    }
    assign_string(e, base + FILE_ID, file_id);
    check(e, string_length(e, base + FILE_ID) >= 5);
    let chars = string_chars(e, base + FILE_ID);
    e.mem.set_u8(chars.wrapping_add(5), b'0');
}

// Typed from 00ac3fe0
/// Whether the file a string names (`thiscall`, its address) starts with this `FutBinaryFileC`'s
/// id. Opens it (`fopen` `"rb"`; failing: `futSetLastError(4, name)`, false), reads the id's length
/// of bytes into a byte vector one longer (`00aba0d0`; a short read: closes,
/// `futSetLastError(1, name)`, frees the vector, false), ends them with 0, closes the file, copies
/// the id's version character (5) over the read one and compares the id with them (`00ac6100`,
/// the read text's `strlen`): true when equal. The vector is freed on every way out; the exe's
/// second close of a file it has already closed and cleared is never made.
pub fn fut_check_file(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let base = this.addr();
    let path = string_chars(e, name);
    let file = e.call(FOPEN, &args![path, MODE_READ]).u32();
    if file == 0 {
        set_last_error(e, 4, name);
        return false;
    }
    e.with_stack(0x18, |e, buffer| {
        let buffer = buffer.addr();
        let length = e.mem.u32(base + FILE_ID_LENGTH);
        e.call(
            BYTE_VECTOR_CONSTRUCT,
            &args![buffer, length.wrapping_add(1)],
        );
        let length = e.mem.u32(base + FILE_ID_LENGTH);
        check(e, vector_bytes(e, buffer) != 0);
        let data = e.mem.u32(buffer + VECTOR_FIRST);
        if e.call(FREAD, &args![data, length, 1u32, file]).u32() != 1 {
            e.call(FCLOSE, &args![file]);
            set_last_error(e, 1, name);
            tidy_byte_vector(e, buffer);
            return false;
        }
        let length = e.mem.u32(base + FILE_ID_LENGTH);
        check(e, length < vector_bytes(e, buffer));
        let data = e.mem.u32(buffer + VECTOR_FIRST);
        e.mem.set_u8(data.wrapping_add(length), 0);
        e.call(FCLOSE, &args![file]);
        let id = base + FILE_ID;
        check(e, string_length(e, id) >= 5);
        let chars = string_chars(e, id);
        check(e, vector_bytes(e, buffer) > 5);
        let data = e.mem.u32(buffer + VECTOR_FIRST);
        let version = e.mem.u8(chars.wrapping_add(5));
        e.mem.set_u8(data.wrapping_add(5), version);
        check(e, vector_bytes(e, buffer) != 0);
        let text = e.mem.u32(buffer + VECTOR_FIRST);
        let text_length = e.call(STRLEN, &args![text]).u32();
        let id_length = string_length(e, id);
        let same = e
            .call(
                STRING_COMPARE,
                &args![id, 0u32, id_length, text, text_length],
            )
            .u32()
            == 0;
        e.call(BYTE_VECTOR_TIDY, &args![buffer]);
        if same {
            let proxy = e.mem.u32(buffer + VECTOR_PROXY);
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, proxy]);
        } else {
            e.call(BYTE_VECTOR_FREE_PROXY, &args![buffer]);
        }
        same
    })
}

// Typed from 00ac5430
/// `FutBinaryFileC::close` (Xbox PDB): closes the C file when open (`fclose`), empties the file
/// name (`0044a7f0` with `""` and its `strlen`) and clears the file pointer.
pub fn fut_binary_file_c_close(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let file = e.mem.u32(base + FILE_POINTER);
    if file != 0 {
        e.call(FCLOSE, &args![file]);
    }
    let length = e.call(STRLEN, &args![TEXT_EMPTY]).u32();
    e.call(
        STRING_ASSIGN_CHARS,
        &args![base + FILE_NAME, TEXT_EMPTY, length],
    );
    e.mem.set_u32(base + FILE_POINTER, 0);
}

/// `FutBinaryFileC::close` of `this`.
fn close(e: &mut Engine, this: u32) {
    typed_call!(
        FAMILY,
        0x00ac_5430,
        fut_binary_file_c_close(e, Ptr::new(this))
    );
}

/// `writeHeader` and `readHeader`: without a file false; fewer than `count` elements moved by
/// `function` (`fwrite`, `fread`) sets `futSetLastError(code, m_fname)`, closes the file and
/// answers false.
fn transfer(
    e: &mut Engine,
    this: u32,
    function: u32,
    code: u32,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    let file = e.mem.u32(this + FILE_POINTER);
    if file == 0 {
        return false;
    }
    if e.call(function, &args![buffer, size, count, file]).u32() == count {
        return true;
    }
    set_last_error(e, code, this + FILE_NAME);
    close(e, this);
    false
}

// Typed from 00ac5220
/// `FutBinaryFileC::writeHeader` (Xbox PDB; `thiscall`: buffer, size, count): `fwrite` to the C
/// file; fewer than `count` written sets `futSetLastError(6, m_fname)` and closes. False without
/// a file.
pub fn fut_binary_file_c_write_header(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    transfer(e, this.addr(), FWRITE, 6, buffer, size, count)
}

// Typed from 00ac52b0
/// `FutBinaryFileC::readHeader` (Xbox PDB; `thiscall`: buffer, size, count): `fread` from the C
/// file; fewer than `count` read sets `futSetLastError(1, m_fname)` and closes. False without a
/// file.
pub fn fut_binary_file_c_read_header(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    transfer(e, this.addr(), FREAD, 1, buffer, size, count)
}

// Typed from 00ac5340
/// `FutBinaryFileC::write` (Xbox PDB; `thiscall`: buffer, size, count): `writeHeader`.
pub fn fut_binary_file_c_write(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    typed_call!(
        FAMILY,
        0x00ac_5220,
        fut_binary_file_c_write_header(e, this, buffer, size, count)
    )
}

// Typed from 00ac5370
/// `FutBinaryFileC::read` (Xbox PDB; `thiscall`: buffer, size, count): `readHeader`.
pub fn fut_binary_file_c_read(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    typed_call!(
        FAMILY,
        0x00ac_52b0,
        fut_binary_file_c_read_header(e, this, buffer, size, count)
    )
}

// Typed from 00ac53a0
/// `FutBinaryFileC::seek` (Xbox PDB; `thiscall`, the offset): `fseek(file, offset, 0)`; a failure
/// sets `futSetLastError(7, m_fname)`, closes and answers false. False without a file.
pub fn fut_binary_file_c_seek(e: &mut Engine, this: Ptr, offset: u32) -> bool {
    let base = this.addr();
    let file = e.mem.u32(base + FILE_POINTER);
    if file == 0 {
        return false;
    }
    if e.call(FSEEK, &args![file, offset, 0u32]).u32() == 0 {
        return true;
    }
    set_last_error(e, 7, base + FILE_NAME);
    close(e, base);
    false
}

/// The header check the open functions share: character 5 of the file id (its length checked) is
/// copied into `vector`'s bytes (more than 5 checked), and the id is compared (`00ac6100` from
/// offset 0, the whole id) with the vector's C string (`strlen`). Answers the compare's result.
fn compare_with_id(e: &mut Engine, this: u32, vector: u32) -> i32 {
    let id = this + FILE_ID;
    check(e, string_length(e, id) >= 5);
    let chars = string_chars(e, id);
    check(e, vector_bytes(e, vector) > 5);
    let first = e.mem.u32(vector + VECTOR_FIRST);
    let version = e.mem.u8(chars.wrapping_add(5));
    e.mem.set_u8(first.wrapping_add(5), version);
    check(e, vector_bytes(e, vector) != 0);
    let first = e.mem.u32(vector + VECTOR_FIRST);
    let length = e.call(STRLEN, &args![first]).u32();
    let id_length = string_length(e, id);
    e.call(STRING_COMPARE, &args![id, 0u32, id_length, first, length])
        .i32()
}

/// The header vector made (the id's length plus one bytes, `00aba0d0`) and the header read into it
/// (`readHeader(first, length, 1)`, its size checked first). Whether the read succeeded.
fn read_header_into(e: &mut Engine, this: u32, header: u32) -> bool {
    let length = e.mem.u32(this + FILE_ID_LENGTH);
    e.call(
        BYTE_VECTOR_CONSTRUCT,
        &args![header, length.wrapping_add(1)],
    );
    let length = e.mem.u32(this + FILE_ID_LENGTH);
    check(e, vector_bytes(e, header) != 0);
    let first = e.mem.u32(header + VECTOR_FIRST);
    typed_call!(
        FAMILY,
        0x00ac_52b0,
        fut_binary_file_c_read_header(e, Ptr::new(this), first, length, 1)
    )
}

/// The copy of the header vector (`00ac5f00`) into `copy`.
fn copy_bytes(e: &mut Engine, copy: u32, header: u32) {
    typed_call!(
        FAMILY,
        0x00ac_5f00,
        fn_00ac5f00(e, Ptr::new(copy), Ptr::new(header))
    );
}

/// `fopen(<the name's characters>, mode)` after `close`, stored as the file pointer; whether a
/// file was opened.
fn reopen(e: &mut Engine, this: u32, name: u32, mode: u32) -> bool {
    close(e, this);
    let chars = string_chars(e, name);
    let file = e.call(FOPEN, &args![chars, mode]).u32();
    e.mem.set_u32(this + FILE_POINTER, file);
    e.mem.u32(this + FILE_POINTER) != 0
}

// Typed from 00ac43b0
/// `FutBinaryFileC::openForRead` (Xbox PDB; `thiscall`, the file name string by value). Closes the
/// file and opens the name with `fopen(name, "rb")`; without a file `futSetLastError(4, name)`,
/// false. The header is read into a byte vector of the id's length plus one (a failed read answers
/// false). A copy of it (`00ac5f00`) gets character 5 of the id and must equal the id as a C
/// string, else `futSetLastError(2, name)`, `close`, false. When the header's character 5 (the
/// version) is above `'0'` it must equal the id's, else `futSetLastError(4, name)`, `close`,
/// false. Otherwise the id takes the header's version, the name becomes `m_fname`, true. Every way
/// out frees the vectors it made and destroys the name.
pub fn fut_binary_file_c_open_for_read(e: &mut Engine, this: Ptr, name: StringArg) -> bool {
    let this = this.addr();
    with_string_arg(e, name, |e, name| {
        if !reopen(e, this, name, MODE_READ) {
            set_last_error(e, 4, name);
            destroy_string(e, name);
            return false;
        }
        e.with_stack(0x30, |e, vectors| {
            let header = vectors.addr();
            let copy = header + 0x18;
            if !read_header_into(e, this, header) {
                tidy_byte_vector(e, header);
                destroy_string(e, name);
                return false;
            }
            copy_bytes(e, copy, header);
            let fail = |e: &mut Engine, code: u32| {
                set_last_error(e, code, name);
                close(e, this);
                tidy_byte_vector(e, copy);
                tidy_byte_vector(e, header);
                destroy_string(e, name);
                false
            };
            if compare_with_id(e, this, copy) != 0 {
                return fail(e, 2);
            }
            if !version_matches(e, this, header) {
                return fail(e, 4);
            }
            take_version(e, this, header);
            assign_string(e, this + FILE_NAME, name);
            tidy_byte_vector(e, copy);
            free_byte_vector(e, header);
            destroy_string(e, name);
            true
        })
    })
}

/// The header's version check of the opens for reading: when the header's character 5 (checked)
/// is above `'0'`, it must equal the id's (both checked again).
fn version_matches(e: &mut Engine, this: u32, header: u32) -> bool {
    let id = this + FILE_ID;
    check(e, vector_bytes(e, header) > 5);
    let first = e.mem.u32(header + VECTOR_FIRST);
    if i32::from(e.mem.i8(first.wrapping_add(5))) <= 0x30 {
        return true;
    }
    check(e, string_length(e, id) >= 5);
    let chars = string_chars(e, id);
    check(e, vector_bytes(e, header) > 5);
    let first = e.mem.u32(header + VECTOR_FIRST);
    e.mem.i8(chars.wrapping_add(5)) == e.mem.i8(first.wrapping_add(5))
}

/// The id takes the header's version (character 5 of each, checked).
fn take_version(e: &mut Engine, this: u32, header: u32) {
    let id = this + FILE_ID;
    check(e, vector_bytes(e, header) > 5);
    let first = e.mem.u32(header + VECTOR_FIRST);
    check(e, string_length(e, id) >= 5);
    let chars = string_chars(e, id);
    let version = e.mem.u8(first.wrapping_add(5));
    e.mem.set_u8(chars.wrapping_add(5), version);
}

// Typed from 00ac4910
/// `FutBinaryFileC::openForOverwrite` (Xbox PDB; `thiscall`, the file name string by value). Closes
/// the file and opens the name with `fopen(name, "wb")`; without a file `futSetLastError(5, name)`,
/// false. Then the id's characters are written as the header (`writeHeader(id, length, 1)`); a
/// failed write sets `futSetLastError(5, name)`, closes and answers false. Otherwise the name
/// becomes `m_fname`, true. The name is destroyed on every way out.
pub fn fut_binary_file_c_open_for_overwrite(e: &mut Engine, this: Ptr, name: StringArg) -> bool {
    let this = this.addr();
    with_string_arg(e, name, |e, name| {
        if !reopen(e, this, name, MODE_WRITE) {
            set_last_error(e, 5, name);
            destroy_string(e, name);
            return false;
        }
        let length = e.mem.u32(this + FILE_ID_LENGTH);
        let chars = string_chars(e, this + FILE_ID);
        let written = typed_call!(
            FAMILY,
            0x00ac_5220,
            fut_binary_file_c_write_header(e, Ptr::new(this), chars, length, 1)
        );
        if !written {
            set_last_error(e, 5, name);
            close(e, this);
            destroy_string(e, name);
            return false;
        }
        assign_string(e, this + FILE_NAME, name);
        destroy_string(e, name);
        true
    })
}

// Typed from 00ac4b00
/// `FutBinaryFileC`'s open for update (`thiscall`, the address of the file name string). Closes
/// the file and opens the name with `fopen(name, "r+b")`; without a file `futSetLastError(4,
/// name)`, false. The header is read into a byte vector (a failed read answers false); a copy of it
/// (`00ac5f00`) gets character 5 of the id and must equal the id as a C string, else
/// `futSetLastError(2, name)`, `close`, false. Otherwise the id's character 5 becomes `'0'`, the
/// name becomes `m_fname`, true.
pub fn fut_open_for_update(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let this = this.addr();
    if !reopen(e, this, name, MODE_UPDATE) {
        set_last_error(e, 4, name);
        return false;
    }
    e.with_stack(0x30, |e, vectors| {
        let header = vectors.addr();
        let copy = header + 0x18;
        if !read_header_into(e, this, header) {
            free_byte_vector(e, header);
            return false;
        }
        copy_bytes(e, copy, header);
        if compare_with_id(e, this, copy) != 0 {
            set_last_error(e, 2, name);
            close(e, this);
            free_byte_vector(e, copy);
            free_byte_vector(e, header);
            return false;
        }
        let id = this + FILE_ID;
        check(e, string_length(e, id) >= 5);
        let chars = string_chars(e, id);
        e.mem.set_u8(chars.wrapping_add(5), b'0');
        assign_string(e, this + FILE_NAME, name);
        tidy_byte_vector(e, copy);
        free_byte_vector(e, header);
        true
    })
}

// Typed from 00ac4f00
/// `FutBinaryFileC`'s open for appending (`thiscall`, the address of the file name string). Closes
/// the file and opens the name with `fopen(name, "a+b")`; without a file `futSetLastError(4,
/// name)`, false. The header is read into a byte vector (a failed read answers false), which gets
/// character 5 of the id and must equal the id as a C string, else `futSetLastError(2, name)`,
/// `close`, false. Otherwise the name becomes `m_fname`, true.
pub fn fut_open_for_append(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let this = this.addr();
    if !reopen(e, this, name, MODE_APPEND) {
        set_last_error(e, 4, name);
        return false;
    }
    e.with_stack(0x18, |e, header| {
        let header = header.addr();
        if !read_header_into(e, this, header) {
            free_byte_vector(e, header);
            return false;
        }
        if compare_with_id(e, this, header) != 0 {
            set_last_error(e, 2, name);
            close(e, this);
            tidy_byte_vector(e, header);
            return false;
        }
        assign_string(e, this + FILE_NAME, name);
        free_byte_vector(e, header);
        true
    })
}

// Typed from 00ac5ed0
/// A `FILE*` holder's destructor (`thiscall`; the signature matcher names it after a destructor
/// with the same code): `fclose` of the word at +0 when it is set.
pub fn close_file_holder(e: &mut Engine, this: Ptr) {
    let file = e.mem.u32(this.addr());
    if file != 0 {
        e.call(FCLOSE, &args![file]);
    }
}

// Typed from 00ac5f00
/// `std::vector<char>`'s copy constructor (`thiscall`, the source vector). Builds the vector base
/// (`00ad33c0`, given `this` as the allocator word the code pushes) and buys room for the source's
/// count (`00ac03a0`). When that succeeds, the source's end and begin iterators are checked (each
/// must lie within the source) and the bytes copied to the new first pointer (`00ac61c0`); its
/// answer becomes the last pointer. Returns `this`.
pub fn fn_00ac5f00(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let base = this.addr();
    let source = source.addr();
    e.call(VECTOR_BASE_CONSTRUCT, &args![base, base]);
    let count = vector_bytes(e, source);
    if e.call(VECTOR_BUY, &args![base, count]).u8() == 0 {
        return this;
    }
    let within = |e: &Engine, pointer: u32| {
        source != 0
            && e.mem.u32(source + VECTOR_FIRST) <= pointer
            && pointer <= e.mem.u32(source + VECTOR_LAST)
    };
    let end = e.mem.u32(source + VECTOR_LAST);
    check(e, within(e, end));
    let end_proxy = e.mem.u32(source + VECTOR_PROXY);
    let begin = e.mem.u32(source + VECTOR_FIRST);
    check(e, within(e, begin));
    let begin_proxy = e.mem.u32(source + VECTOR_PROXY);
    let destination = e.mem.u32(base + VECTOR_FIRST);
    let last = typed_call!(
        FAMILY,
        0x00ac_61c0,
        fn_00ac61c0(e, begin_proxy, begin, end_proxy, end, destination, base + 8)
    );
    e.mem.set_u32(base + VECTOR_LAST, last);
    this
}

// Typed from 00ac61c0
/// The byte copy of the vector copy (`cdecl`, six words: the first iterator's proxy and pointer,
/// the last iterator's proxy and pointer, the destination and the allocator; only the two
/// pointers and the destination are read): `memmove_s` of the bytes from first to last (when
/// there are any); answers the destination's end.
pub fn fn_00ac61c0(
    e: &mut Engine,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
) -> u32 {
    let count = last.wrapping_sub(first);
    if count != 0 {
        e.call(MEMMOVE_S, &args![destination, count, first, count]);
    }
    destination.wrapping_add(count)
}

// ---- BSFaceGenBinaryFile ----

// Typed from 00ac5490
/// `BSFaceGenBinaryFile::BSFaceGenBinaryFile` (Xbox PDB; `thiscall`, the file id string by value):
/// constructs the `FutBinaryFileC` (`00ac3df0`) with a copy of the id, sets the class's vtable,
/// clears the file and the loaded file, and destroys the id. Returns `this`.
pub fn bs_face_gen_binary_file_constructor(e: &mut Engine, this: Ptr, file_id: StringArg) -> Ptr {
    let base = this.addr();
    with_string_arg(e, file_id, |e, id| {
        let copy = string_copy_arg(e, id);
        typed_call!(FAMILY, 0x00ac_3df0, fut_construct(e, this, copy));
        e.mem.set_u32(base, BS_FACE_GEN_BINARY_FILE_VTABLE);
        e.mem.set_u32(base + GAME_FILE, 0);
        e.mem.set_u32(base + LOADED_FILE, 0);
        destroy_string(e, id);
    });
    this
}

// Typed from 00ac5540
/// `BSFaceGenBinaryFile::openForRead` (Xbox PDB; `thiscall`: the file name string by value and a
/// byte). The open mode is 1, or 0x100 when the byte is set. With a loaded-file map the name is
/// looked up there (`004483a0`); a loaded file found takes a reference (`0044b0f0`), becomes
/// `pLoadedFile` with a second reference, is marked used and its `BSFile` becomes `pFile`;
/// otherwise the file finder opens the file (`00afdf20(name, 0, 0x2800, mode)`). Without a file:
/// `futSetLastError(4, name)`, false.
///
/// Then the header (the id's length plus one bytes) is read (`readHeader`, a failure answering
/// false), and checked as `FutBinaryFileC::openForRead` checks it, the game file closed
/// (`00ac5c00`) on a mismatch (`futSetLastError` 2 or 4, false). Otherwise the id takes the
/// header's version, the name becomes `m_fname`, and the answer is whether there is a file. Every
/// way out frees the vectors, gives back the loaded file's first reference and destroys the name.
pub fn bs_face_gen_binary_file_open_for_read(
    e: &mut Engine,
    this: Ptr,
    name: StringArg,
    shared: u8,
) -> bool {
    let this = this.addr();
    with_string_arg(e, name, |e, name| {
        let mode: u32 = if shared != 0 { 0x100 } else { 1 };
        let map = e.global::<u32>(LOADED_FILE_MAP);
        let loaded = if map != 0 {
            let chars = string_chars(e, name);
            e.call(LOADED_FILE_LOOKUP, &args![map, chars]).u32()
        } else {
            0
        };
        if loaded != 0 {
            e.call(LOADED_FILE_ADD_REF, &args![loaded]);
            e.mem.set_u32(this + LOADED_FILE, loaded);
            let shared_file = e.mem.u32(this + LOADED_FILE);
            e.call(LOADED_FILE_ADD_REF, &args![shared_file]);
            let shared_file = e.mem.u32(this + LOADED_FILE);
            e.mem.set_u8(shared_file.wrapping_add(LOADED_FILE_USED), 1);
            let file = e.mem.u32(shared_file.wrapping_add(LOADED_FILE_FILE));
            e.mem.set_u32(this + GAME_FILE, file);
        } else {
            let chars = string_chars(e, name);
            let file = e
                .call(FILE_FINDER_GET_FILE, &args![chars, 0u32, 0x2800u32, mode])
                .u32();
            e.mem.set_u32(this + GAME_FILE, file);
        }
        let release_and_destroy = |e: &mut Engine| {
            if loaded != 0 {
                e.call(LOADED_FILE_RELEASE, &args![loaded]);
            }
            destroy_string(e, name);
        };
        if e.mem.u32(this + GAME_FILE) == 0 {
            set_last_error(e, 4, name);
            release_and_destroy(e);
            return false;
        }
        e.with_stack(0x30, |e, vectors| {
            let header = vectors.addr();
            let copy = header + 0x18;
            let length = e.mem.u32(this + FILE_ID_LENGTH);
            e.call(
                BYTE_VECTOR_CONSTRUCT,
                &args![header, length.wrapping_add(1)],
            );
            let length = e.mem.u32(this + FILE_ID_LENGTH);
            check(e, vector_bytes(e, header) != 0);
            let first = e.mem.u32(header + VECTOR_FIRST);
            let read = typed_call!(
                FAMILY,
                0x00ac_5e00,
                bs_face_gen_binary_file_read_header(e, Ptr::new(this), first, length, 1)
            );
            if !read {
                tidy_byte_vector(e, header);
                release_and_destroy(e);
                return false;
            }
            copy_bytes(e, copy, header);
            let fail = |e: &mut Engine, code: u32| {
                set_last_error(e, code, name);
                close_game_file(e, this);
                tidy_byte_vector(e, copy);
                tidy_byte_vector(e, header);
                release_and_destroy(e);
                false
            };
            if compare_with_id(e, this, copy) != 0 {
                return fail(e, 2);
            }
            if !version_matches(e, this, header) {
                return fail(e, 4);
            }
            take_version(e, this, header);
            assign_string(e, this + FILE_NAME, name);
            let opened = e.mem.u32(this + GAME_FILE) != 0;
            free_byte_vector(e, copy);
            free_byte_vector(e, header);
            release_and_destroy(e);
            opened
        })
    })
}

// Typed from 00ac5c00
/// Closes the game's file (`thiscall`). With a loaded file, `pFile` is cleared, the loaded file's
/// reference given back (`0044b180`) and `pLoadedFile` cleared; otherwise the file (when set) is
/// deleted through its scalar deleting destructor (vtable slot 0, flag 1) and `pFile` cleared.
pub fn close_game_file_of(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + LOADED_FILE) != 0 {
        e.mem.set_u32(base + GAME_FILE, 0);
        let loaded = e.mem.u32(base + LOADED_FILE);
        e.call(LOADED_FILE_RELEASE, &args![loaded]);
        e.mem.set_u32(base + LOADED_FILE, 0);
        return;
    }
    let file = e.mem.u32(base + GAME_FILE);
    if file != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
    e.mem.set_u32(base + GAME_FILE, 0);
}

/// `00ac5c00` on `this`.
fn close_game_file(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x00ac_5c00, close_game_file_of(e, Ptr::new(this)));
}

// Typed from 00ac5c70
/// The 16-bit values of a morph (`thiscall`: buffer, count): `count * 2` bytes between `buffer`
/// and the game file through the file's virtual +0x44, whose answer is added to the stream's
/// position; whether all of them were moved. False without a file.
pub fn read_shorts(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base + GAME_FILE) == 0 {
        return false;
    }
    let bytes = count.wrapping_shl(1);
    let file = e.mem.u32(base + GAME_FILE);
    let moved = e.vcall(file, STREAM_SHORTS, &args![buffer, bytes]).u32();
    let file = e.mem.u32(base + GAME_FILE);
    let position = e.mem.u32(file.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        file.wrapping_add(STREAM_POSITION),
        position.wrapping_add(moved),
    );
    bytes == moved
}

// Typed from 00ac5cf0
/// `BSFaceGenBinaryFile::read` (Xbox PDB; `thiscall`: buffer, element size, count): `size * count`
/// bytes through the stream's read function (+0x08), which gets the address of the element size
/// (the argument's slot) for its byte swapping, and whose answer is added to the stream's
/// position. Sizes 1, 2 and 4 are passed as they are; any other becomes 4 when it is a multiple of
/// 4 (0 included), else 1 after `fr2Assert(binaryFile source, 0x1fc)`. Whether every byte was read;
/// false without a file.
pub fn bs_face_gen_binary_file_read(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    let base = this.addr();
    if e.mem.u32(base + GAME_FILE) == 0 {
        return false;
    }
    let bytes = size.wrapping_mul(count);
    let read = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, size);
        if !(size != 0 && (size <= 2 || size == 4)) {
            if size % 4 == 0 {
                e.mem.set_u32(slot, 4);
            } else {
                assert_at(e, BINARY_FILE_SOURCE, 0x1fc);
                e.mem.set_u32(slot, 1);
            }
        }
        let stream = e.mem.u32(base + GAME_FILE);
        let function = e.mem.u32(stream.wrapping_add(STREAM_READ_FUNCTION));
        let read = e
            .call(function, &args![stream, buffer, bytes, slot, 1u32])
            .u32();
        let position = e.mem.u32(stream.wrapping_add(STREAM_POSITION));
        e.mem.set_u32(
            stream.wrapping_add(STREAM_POSITION),
            position.wrapping_add(read),
        );
        read
    });
    bytes == read
}

/// `read(buffer, size, count)` of the binary file at `file` through its vtable's slot +0x10: when
/// the slot holds `BSFaceGenBinaryFile::read` (`00ac5cf0`), that one.
fn virtual_read(e: &mut Engine, file: u32, buffer: u32, size: u32, count: u32) -> bool {
    if crate::slot_target(e, file, SLOT_READ) == 0x00ac_5cf0 {
        typed_call!(
            FAMILY,
            0x00ac_5cf0,
            bs_face_gen_binary_file_read(e, Ptr::new(file), buffer, size, count)
        )
    } else {
        e.vcall(file, SLOT_READ, &args![buffer, size, count]).u8() != 0
    }
}

// Typed from 00ac5e00
/// `BSFaceGenBinaryFile::readHeader` (Xbox PDB; `thiscall`: buffer, size, count): `size * count`
/// bytes through the virtual `read` with an element size of 1. A failed read sets
/// `futSetLastError(1, m_fname)`, closes the game file (`00ac5c00`) and answers false; false
/// without a file.
pub fn bs_face_gen_binary_file_read_header(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    count: u32,
) -> bool {
    let base = this.addr();
    if e.mem.u32(base + GAME_FILE) == 0 {
        return false;
    }
    if virtual_read(e, base, buffer, 1, size.wrapping_mul(count)) {
        return true;
    }
    set_last_error(e, 1, base + FILE_NAME);
    close_game_file(e, base);
    false
}

// Typed from 00ac5e90
/// `BSFaceGenBinaryFile`'s seek (`thiscall`, the offset): without a game file false; otherwise the
/// file's seek (its vtable slot +0x14) gets the offset and the origin word at `010a2480`; true.
pub fn seek_game_file(e: &mut Engine, this: Ptr, offset: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base + GAME_FILE) == 0 {
        return false;
    }
    let origin: u32 = e.global(SEEK_ORIGIN);
    let file = e.mem.u32(base + GAME_FILE);
    e.vcall(file, STREAM_SEEK, &args![offset, origin]);
    true
}

// Typed from 00aaaa80
/// `FutBinaryFileC`'s destructor (`thiscall`): sets its vtable, closes the file
/// (`FutBinaryFileC::close`) and destroys the file id and the name.
pub fn fut_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, FUT_BINARY_FILE_VTABLE);
    close(e, base);
    destroy_string(e, base + FILE_ID);
    destroy_string(e, base + FILE_NAME);
}

/// `FutBinaryFileC`'s destructor (`00aaaa80`) on `this`.
fn destruct_fut(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x00aa_aa80, fut_destruct(e, Ptr::new(this)));
}

/// `BSFaceGenBinaryFile`'s destructor where the exe has it inline: its vtable, the game file's
/// close (`00ac5c00`), then `FutBinaryFileC`'s destructor (`00aaaa80`).
fn destroy_binary_file(e: &mut Engine, file: u32) {
    e.mem.set_u32(file, BS_FACE_GEN_BINARY_FILE_VTABLE);
    close_game_file(e, file);
    destruct_fut(e, file);
}

// Typed from 00aaab30
/// `BSFaceGenBinaryFile`'s destructor (`thiscall`): sets its vtable, closes the game file
/// (`00ac5c00`) and runs `FutBinaryFileC`'s destructor (`00aaaa80`).
pub fn bs_destruct(e: &mut Engine, this: Ptr) {
    destroy_binary_file(e, this.addr());
}

/// `BSFaceGenBinaryFile`'s destructor (`00aaab30`) on `this`.
fn destruct_bs(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x00aa_ab30, bs_destruct(e, Ptr::new(this)));
}

// Typed from 00aaab00
/// `FutBinaryFileC::` scalar deleting destructor (Xbox PDB; `thiscall`, the flags): the destructor
/// (`00aaaa80`), then, with flag bit 0, the memory manager's free of the object. Returns `this`.
pub fn fut_binary_file_c_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_fut(e, this.addr());
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aaab90
/// `BSFaceGenBinaryFile::` scalar deleting destructor (Xbox PDB; `thiscall`, the flags): the
/// inlined destructor (vtable, `00ac5c00`, `00aaaa80`), then, with flag bit 0, the memory
/// manager's free of the object. Returns `this`.
pub fn bs_face_gen_binary_file_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    destroy_binary_file(e, this.addr());
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

/// A `BSFaceGenBinaryFile` at `file` made with the id `text` (a string made from the text by value,
/// `00ac5490`) and opened on a copy of the name string at `name` (`openForRead`, the byte
/// `shared`): whether it opened.
fn make_and_open(e: &mut Engine, file: u32, text: u32, name: u32, shared: u8) -> bool {
    let id = string_from_text_arg(e, text);
    typed_call!(
        FAMILY,
        0x00ac_5490,
        bs_face_gen_binary_file_constructor(e, Ptr::new(file), id)
    );
    let copy = string_copy_arg(e, name);
    typed_call!(
        FAMILY,
        0x00ac_5540,
        bs_face_gen_binary_file_open_for_read(e, Ptr::new(file), copy, shared)
    )
}

/// `BSFaceGenBinaryFile::readHeader(buffer, 1, size)`.
fn read_header(e: &mut Engine, file: u32, buffer: u32, size: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00ac_5e00,
        bs_face_gen_binary_file_read_header(e, Ptr::new(file), buffer, 1, size)
    )
}

/// `BSFaceGenBinaryFile::read(buffer, size, count)`, called directly.
fn read(e: &mut Engine, file: u32, buffer: u32, size: u32, count: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00ac_5cf0,
        bs_face_gen_binary_file_read(e, Ptr::new(file), buffer, size, count)
    )
}

// ---- The control file ----

// Typed from 00aaa720
/// An empty `thiscall` the control file reader calls on its header.
pub fn control_header_done(_e: &mut Engine, _this: Ptr) {}

/// A linear control (0x3c bytes): an `FR2MatrixVTC<float>` (its rows and columns at +0x18, +0x1c)
/// and its label string (+0x20). The control vector's resize (`00aadde0`: the count), the float
/// vector's resize with a value (`0060b410`: count, value) and its element pointer (`0060b370`: an
/// out word and the index; answers the out word's address), all `thiscall`; the control groups'
/// reader (`FanGenCtlsGrpC::readFromFile`, `00aaaf10`, `thiscall`: the file and the 2x2 count
/// table).
const CONTROL_SIZE: u32 = 0x3c;
const CONTROL_ROWS: u32 = 0x18;
const CONTROL_COLUMNS: u32 = 0x1c;
const CONTROL_LABEL: u32 = 0x20;
const CONTROL_VECTOR_RESIZE: u32 = 0x00aa_dde0;
const FLOAT_VECTOR_RESIZE: u32 = 0x0060_b410;
const FLOAT_VECTOR_POINTER: u32 = 0x0060_b370;
const CONTROL_GROUPS_READ: u32 = 0x00aa_af10;

// Typed from 00aaa7d0
/// `fanReadCtlFile` (Xbox PDB; `cdecl`, six words: the address of the file name string, two out
/// words, the 2x2 out table, the linear control groups and the control groups). Makes a
/// `BSFaceGenBinaryFile` with the id `"FRCTL001"` and opens the name (`openForRead`, the byte 1);
/// reads the 0x18-byte header (`readHeader(header, 1, 0x18)`), passes it to `00aaa720`, and
/// stores its first two words in the out words and the 2x2 table after them in `table`. Then the
/// linear controls (`00aaac10` on `linear`) and the control groups
/// (`FanGenCtlsGrpC::readFromFile` on `groups`) are read with the file and `table`. Every way out
/// destroys the file; the answer is whether all of it was read.
pub fn fan_read_ctl_file(
    e: &mut Engine,
    name: u32,
    first: u32,
    second: u32,
    table: u32,
    linear: u32,
    groups: u32,
) -> bool {
    e.with_stack(0x48 + 0x18, |e, frame| {
        let file = frame.addr();
        let header = file + 0x48;
        if !make_and_open(e, file, CONTROL_FILE_ID, name, 1) || !read_header(e, file, header, 0x18)
        {
            destroy_binary_file(e, file);
            return false;
        }
        typed_call!(
            FAMILY,
            0x00aa_a720,
            control_header_done(e, Ptr::new(header))
        );
        let word = e.mem.u32(header);
        e.mem.set_u32(first, word);
        let word = e.mem.u32(header + 4);
        e.mem.set_u32(second, word);
        for cell in 0..4u32 {
            let value = e.mem.u32(header + 8 + 4 * cell);
            e.mem.set_u32(table.wrapping_add(4 * cell), value);
        }
        let read = typed_call!(
            FAMILY,
            0x00aa_ac10,
            read_linear_controls(e, Ptr::new(linear), Ptr::new(file), table)
        );
        if !read {
            destroy_binary_file(e, file);
            return false;
        }
        let read = e
            .call(CONTROL_GROUPS_READ, &args![groups, file, table])
            .u8()
            != 0;
        destroy_binary_file(e, file);
        read
    })
}

/// The `index`-th control of the vector at `vector`, after the bounds check (`index` below its
/// count, a signed division compared unsigned).
fn checked_control(e: &mut Engine, vector: u32, index: u32) -> u32 {
    let count = count_div(e, vector, CONTROL_SIZE);
    element(e, vector, index, count, CONTROL_SIZE)
}

// Typed from 00aaac10
/// Reads the 2x2 groups of linear controls (`thiscall`: the file and the 2x2 count table). `this`
/// holds 2x2 vectors of 0x3c-byte controls (row `i` at `i * 0x30`, column `j` at `j * 0x18`). For
/// each group a word count is read and the vector resized to it (`00aadde0`); each control becomes
/// a 1 by `table[i][j]` matrix whose floats are resized to that many zeros (`0060b410`) and read,
/// then its label's length is read, the label cut (`0044a690`) or padded with zero characters
/// (`00aadeb0`) to it and its characters read. Every access to a control is checked; the label's
/// "length >= 0" check of the exe is an unsigned compare with 0, which never fails, and is not
/// made. Reads go through the file's virtual `read`. Any failed read answers false.
pub fn read_linear_controls(e: &mut Engine, this: Ptr, file: Ptr, table: u32) -> bool {
    let file = file.addr();
    e.with_stack(0x10, |e, locals| {
        let count_slot = locals.addr();
        let length_slot = count_slot + 4;
        let out_slot = count_slot + 8;
        for group in 0..4u32 {
            let vector = this
                .addr()
                .wrapping_add((group / 2) * 0x30 + (group % 2) * 0x18);
            let cell = table.wrapping_add(4 * group);
            if !virtual_read(e, file, count_slot, 4, 1) {
                return false;
            }
            let count = e.mem.u32(count_slot);
            e.call(CONTROL_VECTOR_RESIZE, &args![vector, count]);
            let mut index = 0u32;
            while index < e.mem.u32(count_slot) {
                let control = checked_control(e, vector, index);
                let columns = e.mem.u32(cell);
                e.mem.set_u32(control.wrapping_add(CONTROL_ROWS), 1);
                e.mem
                    .set_u32(control.wrapping_add(CONTROL_COLUMNS), columns);
                e.call(
                    FLOAT_VECTOR_RESIZE,
                    &args![control, columns, 0.0f32.to_bits()],
                );
                let control = checked_control(e, vector, index);
                let pointer = e
                    .call(FLOAT_VECTOR_POINTER, &args![control, out_slot, 0u32])
                    .u32();
                let floats = e.mem.u32(pointer);
                let columns = e.mem.u32(cell);
                if !virtual_read(e, file, floats, 4, columns) {
                    return false;
                }
                if !virtual_read(e, file, length_slot, 4, 1) {
                    return false;
                }
                let label = checked_control(e, vector, index).wrapping_add(CONTROL_LABEL);
                let length = e.mem.u32(length_slot);
                if length <= string_length(e, label) {
                    let npos = npos(e);
                    e.call(STRING_ERASE, &args![label, length, npos]);
                } else {
                    let missing = length.wrapping_sub(string_length(e, label));
                    e.call(STRING_APPEND_COPIES, &args![label, missing, 0u32]);
                }
                let label = checked_control(e, vector, index).wrapping_add(CONTROL_LABEL);
                let chars = string_chars(e, label);
                let length = e.mem.u32(length_slot);
                if !virtual_read(e, file, chars, 1, length) {
                    return false;
                }
                index = index.wrapping_add(1);
            }
        }
        true
    })
}

// ---- The morph file (EGM) ----

// Typed from 00aafbd0
/// An empty `thiscall` the morph file reader calls on its header.
pub fn egm_header_done(_e: &mut Engine, _this: Ptr) {}

/// The morph vector's clear (`0065cd70`), its resize (`00ab0a30`: the count) and the 6-byte
/// element vector's resize with a value (`00ab0b60`: the count and the value's two words), all
/// `thiscall`. A morph is 0x1c bytes: its float scale (+0) and its vector of 6-byte elements (+4).
const MORPH_VECTOR_CLEAR: u32 = 0x0065_cd70;
const MORPH_VECTOR_RESIZE: u32 = 0x00ab_0a30;
const SIX_VECTOR_RESIZE: u32 = 0x00ab_0b60;
const MORPH_SIZE: u32 = 0x1c;
const MORPH_ELEMENTS: u32 = 0x04;

/// The address of element `index` of the 6-byte vector at `vector`, checked.
fn checked_six(e: &mut Engine, vector: u32, index: u32) -> u32 {
    let count = count_div(e, vector, 6);
    element(e, vector, index, count, 6)
}

/// The read 16-bit values (three a vertex) copied into the morph's 6-byte elements: four vertices
/// at a time (the four element addresses checked first), then one value at a time with a check
/// before each.
fn store_vertices(e: &mut Engine, morph: u32, header: u32, buffer: u32) {
    let vector = morph.wrapping_add(MORPH_ELEMENTS);
    let mut vertex = 0u32;
    while vertex.wrapping_add(3) < e.mem.u32(header) {
        let mut elements = [0u32; 4];
        for (element, i) in elements.iter_mut().zip(0u32..) {
            *element = checked_six(e, vector, vertex.wrapping_add(i));
        }
        for (element, i) in elements.iter().zip(0u32..) {
            let source = buffer.wrapping_add(vertex.wrapping_add(i).wrapping_mul(6));
            for half in 0..3u32 {
                let value = e.mem.u16(source.wrapping_add(2 * half));
                e.mem.set_u16(element.wrapping_add(2 * half), value);
            }
        }
        vertex = vertex.wrapping_add(4);
    }
    while vertex < e.mem.u32(header) {
        let source = buffer.wrapping_add(vertex.wrapping_mul(6));
        for half in 0..3u32 {
            let element = checked_six(e, vector, vertex);
            let value = e.mem.u16(source.wrapping_add(2 * half));
            e.mem.set_u16(element.wrapping_add(2 * half), value);
        }
        vertex = vertex.wrapping_add(1);
    }
}

// Typed from 00aafc80
/// `fffReadEgmFile` (Xbox PDB; `cdecl`, four words: the address of the file name string, an out
/// word, the symmetric and the asymmetric morph vectors). Makes a `BSFaceGenBinaryFile` with the id
/// `"FREGM002"` and opens the name (`openForRead`, the byte 0); reads the 0x38-byte header and
/// passes it to `00aafbd0`; stores its word at +0xc in the out word; clears both vectors
/// (`0065cd70`) and sizes them to the counts at +4 and +8 (`00ab0a30`). A buffer of `vertex count *
/// 6` bytes (the count at +0) comes from the memory manager. Every morph's element vector is
/// resized to the vertex count (`00ab0b60`, three zero halves), then its float scale is read and
/// stored, then `vertex count * 3` 16-bit values (`00ac5c70`) are copied into its elements. The
/// symmetric morphs check their index three times, the asymmetric ones once. The buffer is freed
/// at the end only (a failed read leaves it); every way out destroys the file; the answer is
/// whether all of it was read.
pub fn fff_read_egm_file(
    e: &mut Engine,
    name: u32,
    out: u32,
    symmetric: Ptr,
    asymmetric: Ptr,
) -> bool {
    e.with_stack(0x48 + 0x38 + 4, |e, frame| {
        let file = frame.addr();
        let header = file + 0x48;
        let scale = header + 0x38;
        if !make_and_open(e, file, MORPH_FILE_ID, name, 0) || !read_header(e, file, header, 0x38) {
            destroy_binary_file(e, file);
            return false;
        }
        typed_call!(FAMILY, 0x00aa_fbd0, egm_header_done(e, Ptr::new(header)));
        let word = e.mem.u32(header + 0xc);
        e.mem.set_u32(out, word);
        e.call(MORPH_VECTOR_CLEAR, &args![symmetric]);
        e.call(MORPH_VECTOR_CLEAR, &args![asymmetric]);
        let count = e.mem.u32(header + 4);
        e.call(MORPH_VECTOR_RESIZE, &args![symmetric, count]);
        let count = e.mem.u32(header + 8);
        e.call(MORPH_VECTOR_RESIZE, &args![asymmetric, count]);
        let bytes = e.mem.u32(header).wrapping_mul(6);
        let buffer = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
            .u32();
        for (vector, count_at, symmetric) in [
            (symmetric.addr(), header + 4, true),
            (asymmetric.addr(), header + 8, false),
        ] {
            let mut index = 0u32;
            while index < e.mem.u32(count_at) {
                let checked_morph = |e: &mut Engine| {
                    let count = count_div(e, vector, MORPH_SIZE);
                    element(e, vector, index, count, MORPH_SIZE)
                };
                let morph = checked_morph(e);
                if symmetric {
                    let count = count_div(e, vector, MORPH_SIZE);
                    check(e, index < count);
                }
                let vertices = e.mem.u32(header);
                e.call(
                    SIX_VECTOR_RESIZE,
                    &args![morph.wrapping_add(MORPH_ELEMENTS), vertices, 0u32, 0u32],
                );
                if !read(e, file, scale, 4, 1) {
                    destroy_binary_file(e, file);
                    return false;
                }
                let target = if symmetric { checked_morph(e) } else { morph };
                let value = x87_quiet_bits(e.mem.u32(scale));
                e.mem.set_u32(target, value);
                let shorts = e.mem.u32(header).wrapping_mul(3);
                let read = typed_call!(
                    FAMILY,
                    0x00ac_5c70,
                    read_shorts(e, Ptr::new(file), buffer, shorts)
                );
                if !read {
                    destroy_binary_file(e, file);
                    return false;
                }
                store_vertices(e, morph, header, buffer);
                index = index.wrapping_add(1);
            }
        }
        if buffer != 0 {
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, buffer]);
        }
        destroy_binary_file(e, file);
        true
    })
}

// ---- The texture morph file (EGT) ----

// Typed from 00ab2630
/// An empty `thiscall` the texture morph file reader calls on its header.
pub fn egt_header_done(_e: &mut Engine, _this: Ptr) {}

/// The texture morph vector's clear (`0065cef0`), a texture morph's constructor (`00ab2e40`), the
/// byte vector's resize with a value (`00ab2f50`: count, value) and its checked element address
/// (`0065cc70`: the index), all `thiscall`. A texture morph (0x58 bytes): its scale word, the row
/// width, the row count and the row padding, then three byte vectors (0x18 bytes each) from +0x10.
const TEXTURE_MORPH_VECTOR_CLEAR: u32 = 0x0065_cef0;
const TEXTURE_MORPH_CONSTRUCT: u32 = 0x00ab_2e40;
const BYTE_VECTOR_RESIZE: u32 = 0x00ab_2f50;
const BYTE_ADDRESS: u32 = 0x0065_cc70;
const TEXTURE_MORPH_SIZE: u32 = 0x58;
const TEXTURE_MORPH_PLANES: u32 = 0x10;
const PLANE_SIZE: u32 = 0x18;

/// The address of morph `index` of the texture morph vector at `vector`, checked.
fn checked_texture_morph(e: &mut Engine, vector: u32, index: u32) -> u32 {
    let count = count_div(e, vector, TEXTURE_MORPH_SIZE);
    element(e, vector, index, count, TEXTURE_MORPH_SIZE)
}

/// Reads the texture morphs of one set (`count` at `count_at`): every morph's scale word, its
/// width, row count and padding, and its three planes (each resized to the plane size with zeros by
/// `00ab2f50`, then read row by row from the last padded row back). The symmetric morphs check
/// the plane offset inline, the asymmetric ones get the row from `0065cc70`; a failed row read of
/// an asymmetric morph runs the destructor (`00aaab30`), every other failed read its inlined copy.
/// Answers false when a read failed.
#[allow(clippy::too_many_arguments)]
fn read_texture_morphs(
    e: &mut Engine,
    file: u32,
    header: u32,
    count_at: u32,
    vector: u32,
    (padding, stride, plane): (u32, u32, u32),
    symmetric: bool,
) -> bool {
    let mut index = 0u32;
    while index < e.mem.u32(count_at) {
        let morph = checked_texture_morph(e, vector, index);
        if !read(e, file, morph, 4, 1) {
            destroy_binary_file(e, file);
            return false;
        }
        let morph = checked_texture_morph(e, vector, index);
        let width = e.mem.u32(header + 4);
        e.mem.set_u32(morph.wrapping_add(4), width);
        let morph = checked_texture_morph(e, vector, index);
        let rows = e.mem.u32(header);
        e.mem.set_u32(morph.wrapping_add(8), rows);
        let morph = checked_texture_morph(e, vector, index);
        e.mem.set_u32(morph.wrapping_add(0xc), padding);
        for k in 0..3u32 {
            let morph = checked_texture_morph(e, vector, index);
            let bytes = morph.wrapping_add(TEXTURE_MORPH_PLANES + k * PLANE_SIZE);
            e.call(BYTE_VECTOR_RESIZE, &args![bytes, plane, 0u32]);
            let morph = checked_texture_morph(e, vector, index);
            let offset = plane.wrapping_sub(stride);
            let bytes = morph.wrapping_add(TEXTURE_MORPH_PLANES + k * PLANE_SIZE);
            let mut row = if symmetric {
                check(e, offset < vector_bytes(e, bytes));
                e.mem.u32(bytes + VECTOR_FIRST).wrapping_add(offset)
            } else {
                e.call(BYTE_ADDRESS, &args![bytes, offset]).u32()
            };
            let mut line = 0u32;
            while line < e.mem.u32(header) {
                let width = e.mem.u32(header + 4);
                if !read(e, file, row, 1, width) {
                    if symmetric {
                        destroy_binary_file(e, file);
                    } else {
                        destruct_bs(e, file);
                    }
                    return false;
                }
                let step = e.mem.u32(header + 4).wrapping_add(padding);
                row = row.wrapping_sub(step);
                line = line.wrapping_add(1);
            }
        }
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 00ab2640
/// `fffReadEgtFile` (Xbox PDB; `cdecl`, four words: the address of the file name string, an out
/// word, the symmetric and the asymmetric texture morph vectors). Makes a `BSFaceGenBinaryFile`
/// with the id `"FREGT003"` and opens the name (`openForRead`, the byte 0); reads the 0x38-byte
/// header and passes it to `00ab2630`; stores its word at +0x10 in the out word and clears both
/// vectors (`0065cef0`). The padding rounds the row width (+4) up to a multiple of 8, the padded row
/// is `width + padding` and the plane `padded row * rows` (+0). Each vector is resized to its count
/// (+8, +0xc) with a default morph built in a local (`00ab2e40`, then `00ab3130` over that
/// local), then its morphs are read. The successful end runs the destructor (`00aaab30`). The
/// answer is whether all of it was read.
pub fn fff_read_egt_file(
    e: &mut Engine,
    name: u32,
    out: u32,
    symmetric: Ptr,
    asymmetric: Ptr,
) -> bool {
    e.with_stack(0x48 + 0x38, |e, frame| {
        let file = frame.addr();
        let header = file + 0x48;
        if !make_and_open(e, file, TEXTURE_MORPH_FILE_ID, name, 0)
            || !read_header(e, file, header, 0x38)
        {
            destroy_binary_file(e, file);
            return false;
        }
        typed_call!(FAMILY, 0x00ab_2630, egt_header_done(e, Ptr::new(header)));
        let word = e.mem.u32(header + 0x10);
        e.mem.set_u32(out, word);
        e.call(TEXTURE_MORPH_VECTOR_CLEAR, &args![symmetric]);
        e.call(TEXTURE_MORPH_VECTOR_CLEAR, &args![asymmetric]);
        let width = e.mem.u32(header + 4);
        let padding = (width.wrapping_add(7) & 0xffff_fff8).wrapping_sub(e.mem.u32(header + 4));
        let stride = e.mem.u32(header + 4).wrapping_add(padding);
        let plane = stride.wrapping_mul(e.mem.u32(header));
        for (count_at, vector, set_symmetric) in [
            (header + 8, symmetric.addr(), true),
            (header + 0xc, asymmetric.addr(), false),
        ] {
            let count = e.mem.u32(count_at);
            e.with_stack(TEXTURE_MORPH_SIZE, |e, value| {
                e.call(TEXTURE_MORPH_CONSTRUCT, &args![value]);
                vectors::resize_texture_morphs_from_slot(e, Ptr::new(vector), count, value.addr());
            });
            let layout = (padding, stride, plane);
            if !read_texture_morphs(e, file, header, count_at, vector, layout, set_symmetric) {
                return false;
            }
        }
        destruct_bs(e, file);
        true
    })
}

// ---- The triangle mesh (TRI) ----

/// The mesh's resizes with a value (`thiscall`: the count and the value's words): 12-byte
/// elements (`00aba7b0`, three words), 16-byte (`00abaaa0`, four), 8-byte (`00abad80`, two), 4-byte
/// (`00aba5d0`, one) and 0x2c-byte (`00abb3c0`, eleven), the 0x34- and 0x38-byte ones (`00abb700`,
/// `00abbae0`) running in place ([`Pass::InPlace`]); the 0x20-byte element vector's
/// `resize(count)` (`00ab9eb0`); the clears of the 12- and 16-byte vectors (`00ab9cd0`,
/// `00ab9dc0`) and the 12-byte `push_back` (`00ab9bc0`, the value's address); a word vector's
/// element address (`006578b0`: the index).
const RESIZE_12: u32 = 0x00ab_a7b0;
const RESIZE_16: u32 = 0x00ab_aaa0;
const RESIZE_8: u32 = 0x00ab_ad80;
const RESIZE_4: u32 = 0x00ab_a5d0;
const RESIZE_2C: u32 = 0x00ab_b3c0;
const RESIZE_20: u32 = 0x00ab_9eb0;
const CLEAR_12: u32 = 0x00ab_9cd0;
const CLEAR_16: u32 = 0x00ab_9dc0;
const PUSH_BACK_12: u32 = 0x00ab_9bc0;
const WORD_AT: u32 = 0x0065_78b0;
/// The element iterators: made from a pointer and its container (`00abbeb0`: pointer, container),
/// compared (`00abbf00`: the other; a byte) and dereferenced (`00abbf50`; the element's address);
/// the `++` of the 0x20-, 0x2c-, 0x34- and 0x38-byte element iterators (`00ab9f10`, `00ab9f80`,
/// `00ab9ff0`, `00aba060`); all `thiscall`.
const MAKE_ITERATOR: u32 = 0x00ab_beb0;
const ITERATORS_EQUAL: u32 = 0x00ab_bf00;
const DEREFERENCE: u32 = 0x00ab_bf50;
const INCREMENT_20: u32 = 0x00ab_9f10;
const INCREMENT_2C: u32 = 0x00ab_9f80;
const INCREMENT_34: u32 = 0x00ab_9ff0;
const INCREMENT_38: u32 = 0x00ab_a060;
/// `FffTriFileDataS::numModelVtx` (Xbox PDB, `0065a5a0`, `thiscall` on the mesh).
const NUM_MODEL_VERTICES: u32 = 0x0065_a5a0;
/// The offsets' scale and rounding: `32767.0` and `0.5` (`double`s).
const OFFSET_RANGE: u32 = 0x0102_9790;
const HALF: u32 = 0x0101_1588;

/// The mesh's vectors (`FffTriFileDataS`): vertices (+0x00, 12 bytes), triangles (+0x18, three
/// indices), quads (+0x30, four indices), 8-, 12- and 16-byte texture data (+0x48, +0x60, +0x78),
/// then four vectors of named elements: 0x20 bytes (+0x90: a vertex index, the name), 0x2c bytes
/// (+0xa8: a face index, three weights, the name), 0x34 bytes (+0xc0: the name, 12-byte offsets at
/// +0x1c) and 0x38 bytes (+0xd8: the name, the first vertex at +0x1c, indices at +0x20).
const VERTICES: u32 = 0x00;
const TRIANGLES: u32 = 0x18;
const QUADS: u32 = 0x30;
const NAMED_20: u32 = 0x90;
const WEIGHTED_POINTS: u32 = 0xa8;
const NAMED_34: u32 = 0xc0;
const NAMED_38: u32 = 0xd8;

// Typed from 00aba220
/// The 0x2c-byte element's constructor (`thiscall`): its three floats (+4, +8, +0xc) become 0.0
/// and its string (+0x10) is made empty. Returns `this`.
pub fn construct_weighted(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [4u32, 8, 0xc] {
        e.mem.set_u32(base.wrapping_add(offset), 0.0f32.to_bits());
    }
    e.call(STRING_TIDY, &args![base.wrapping_add(0x10), 0u32, 0u32]);
    this
}

// Typed from 00aba270
/// The 0x34-byte element's constructor (`thiscall`): its string (+0) is made empty, then
/// `0065c630` constructs its 12-byte vector (+0x1c). Returns `this`.
pub fn construct_named_34(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(STRING_TIDY, &args![this, 0u32, 0u32]);
    e.call(0x0065_c630, &args![this.addr().wrapping_add(0x1c)]);
    this
}

// Typed from 00aba2f0
/// The 0x38-byte element's constructor (`thiscall`): its string (+0) is made empty, then
/// `00aba4f0` constructs its word vector (+0x20). Returns `this`.
pub fn construct_named_38(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(STRING_TIDY, &args![this, 0u32, 0u32]);
    e.call(0x00ab_a4f0, &args![this.addr().wrapping_add(0x20)]);
    this
}

/// How a default element reaches its vector's resize: by its words, to the resize at that address,
/// while the local it was built in is still there or after it is given back; or in place, where the
/// exe builds it in its outgoing argument area (`SUB ESP; MOV ECX,ESP`) and that area stays the
/// resize's own (`00abb700`, `00abbae0`): the resize's body over the local itself, so the proxy of
/// the element's vector still names the value the resize copies and destroys.
#[derive(Clone, Copy)]
enum Pass {
    StillThere(u32),
    GivenBack(u32),
    InPlace(fn(&mut Engine, Ptr, u32, u32)),
}

/// A default element made by `make` (one of the three above, `00aba220`, `00aba270`, `00aba2f0`)
/// in a local of `words` words and passed to its resize with `vector` and `count` as `pass` says.
fn resize_with_default(
    e: &mut Engine,
    (vector, count): (u32, u32),
    make: fn(&mut Engine, u32),
    (words, pass): (u32, Pass),
) {
    let call = e.with_stack(4 * words, |e, value| {
        make(e, value.addr());
        if let Pass::InPlace(resize_in_place) = pass {
            resize_in_place(e, Ptr::new(vector), count, value.addr());
            return None;
        }
        let mut call = vec![vector, count];
        for i in 0..words {
            call.push(e.mem.u32(value.addr() + 4 * i));
        }
        if let Pass::StillThere(resize) = pass {
            e.call(resize, &call);
            return None;
        }
        Some(call)
    });
    if let (Pass::GivenBack(resize), Some(call)) = (pass, call) {
        e.call(resize, &call);
    }
}

fn make_weighted(e: &mut Engine, at: u32) {
    typed_call!(FAMILY, 0x00ab_a220, construct_weighted(e, Ptr::new(at)));
}

fn make_named_34(e: &mut Engine, at: u32) {
    typed_call!(FAMILY, 0x00ab_a270, construct_named_34(e, Ptr::new(at)));
}

fn make_named_38(e: &mut Engine, at: u32) {
    typed_call!(FAMILY, 0x00ab_a2f0, construct_named_38(e, Ptr::new(at)));
}

/// One vector of plain elements copied as the code copies it: resized to the source's count with a
/// value of `zeros` zero words, then the source's elements copied over (`memcpy` of this vector's
/// new count, each start checked).
fn copy_plain(
    e: &mut Engine,
    vector: u32,
    source: u32,
    count_of: Count,
    size: u32,
    resize: u32,
    zeros: usize,
) {
    let count = count_of(e, source);
    let mut words = vec![vector, count];
    words.resize(2 + zeros, 0);
    e.call(resize, &words);
    let count = count_of(e, vector);
    let from = first_element(e, source, count_of(e, source));
    let to = first_element(e, vector, count_of(e, vector));
    e.call(MEMCPY, &args![to, from, count.wrapping_mul(size)]);
}

/// A vector's element count as the exe computes it for one element size.
type Count = fn(&Engine, u32) -> u32;

fn count_12(e: &Engine, vector: u32) -> u32 {
    count_div(e, vector, 12)
}

fn count_16(e: &Engine, vector: u32) -> u32 {
    count_sar(e, vector, 4)
}

fn count_8(e: &Engine, vector: u32) -> u32 {
    count_sar(e, vector, 3)
}

fn count_4(e: &Engine, vector: u32) -> u32 {
    count_sar(e, vector, 2)
}

/// Walks this vector and the source's together from their starts until this one's iterator equals
/// its end (`00abbeb0`, `00abbf00`), calling `body` with the two iterators and then advancing both
/// (`increment`).
fn for_each_pair(
    e: &mut Engine,
    vector: u32,
    source: u32,
    increment: u32,
    mut body: impl FnMut(&mut Engine, u32, u32),
) {
    e.with_stack(0x18, |e, iterators| {
        let target = iterators.addr();
        let from = target + 8;
        let end = target + 0x10;
        let first = e.mem.u32(vector + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![target, first, vector]);
        let first = e.mem.u32(source + VECTOR_FIRST);
        e.call(MAKE_ITERATOR, &args![from, first, source]);
        loop {
            let last = e.mem.u32(vector + VECTOR_LAST);
            e.call(MAKE_ITERATOR, &args![end, last, vector]);
            if e.call(ITERATORS_EQUAL, &args![target, end]).u8() != 0 {
                break;
            }
            body(e, target, from);
            e.call(increment, &args![target]);
            e.call(increment, &args![from]);
        }
    });
}

/// The element an iterator names (`00abbf50`).
fn deref(e: &mut Engine, iterator: u32) -> u32 {
    e.call(DEREFERENCE, &args![iterator]).u32()
}

/// The element vector at `offset` inside the elements of a [`for_each_pair`] walk: this one resized
/// to the source's count (`resize`, `zeros` zero words), then the source's elements copied over.
#[allow(clippy::too_many_arguments)]
fn copy_inner(
    e: &mut Engine,
    target: u32,
    from: u32,
    offset: u32,
    count_of: Count,
    size: u32,
    resize: u32,
    zeros: usize,
) {
    let source = deref(e, from).wrapping_add(offset);
    let count = count_of(e, source);
    let vector = deref(e, target).wrapping_add(offset);
    let mut words = vec![vector, count];
    words.resize(2 + zeros, 0);
    e.call(resize, &words);
    let vector = deref(e, target).wrapping_add(offset);
    let count = count_of(e, vector);
    let source = deref(e, from).wrapping_add(offset);
    let source_first = first_element(e, source, count_of(e, source));
    let vector = deref(e, target).wrapping_add(offset);
    let target_first = first_element(e, vector, count_of(e, vector));
    e.call(
        MEMCPY,
        &args![target_first, source_first, count.wrapping_mul(size)],
    );
}

// Typed from 00ab46f0
/// The mesh's assignment from another (`thiscall`, the source mesh). The six plain vectors are
/// resized to the source's counts (zero values) and their elements copied (`memcpy`). The four
/// vectors of named elements are resized to the source's counts (`00ab9eb0`; the others with a
/// default element built by `00aba220`, `00aba270` or `00aba2f0`) and walked together with the
/// source's: the 0x20-byte elements get the word and the name (+4); the 0x2c-byte ones four words
/// and the name (+0x10); the 0x34-byte ones the name and their 12-byte vector at +0x1c (resized
/// and copied); the 0x38-byte ones the name, the word at +0x1c and their 4-byte vector at +0x20
/// (resized and copied).
pub fn assign_mesh(e: &mut Engine, this: Ptr, source: Ptr) {
    let mesh = this.addr();
    let other = source.addr();
    let plain: [(u32, Count, u32, u32, usize); 6] = [
        (VERTICES, count_12, 12, RESIZE_12, 3),
        (TRIANGLES, count_12, 12, RESIZE_12, 3),
        (QUADS, count_16, 16, RESIZE_16, 4),
        (0x48, count_8, 8, RESIZE_8, 2),
        (0x60, count_12, 12, RESIZE_12, 3),
        (0x78, count_16, 16, RESIZE_16, 4),
    ];
    for (offset, count_of, size, resize, zeros) in plain {
        copy_plain(
            e,
            mesh + offset,
            other + offset,
            count_of,
            size,
            resize,
            zeros,
        );
    }

    let vector = mesh + NAMED_20;
    let from = other + NAMED_20;
    let count = count_sar(e, from, 5);
    e.call(RESIZE_20, &args![vector, count]);
    for_each_pair(e, vector, from, INCREMENT_20, |e, target, from| {
        let target = deref(e, target);
        let source = deref(e, from);
        let word = e.mem.u32(source);
        e.mem.set_u32(target, word);
        assign_string(e, target.wrapping_add(4), source.wrapping_add(4));
    });

    let vector = mesh + WEIGHTED_POINTS;
    let from = other + WEIGHTED_POINTS;
    let count = count_div(e, from, 0x2c);
    resize_with_default(
        e,
        (vector, count),
        make_weighted,
        (11, Pass::StillThere(RESIZE_2C)),
    );
    for_each_pair(e, vector, from, INCREMENT_2C, |e, target, from| {
        let target = deref(e, target);
        let source = deref(e, from);
        for i in 0..4u32 {
            let word = e.mem.u32(source.wrapping_add(4 * i));
            e.mem.set_u32(target.wrapping_add(4 * i), word);
        }
        assign_string(e, target.wrapping_add(0x10), source.wrapping_add(0x10));
    });

    let vector = mesh + NAMED_34;
    let from = other + NAMED_34;
    let count = count_div(e, from, 0x34);
    resize_with_default(
        e,
        (vector, count),
        make_named_34,
        (13, Pass::InPlace(record_vectors::resize_34_from_slot)),
    );
    for_each_pair(e, vector, from, INCREMENT_34, |e, target, from| {
        let source = deref(e, from);
        let name = deref(e, target);
        assign_string(e, name, source);
        copy_inner(e, target, from, 0x1c, count_12, 12, RESIZE_12, 3);
    });

    let vector = mesh + NAMED_38;
    let from = other + NAMED_38;
    let count = count_div(e, from, 0x38);
    resize_with_default(
        e,
        (vector, count),
        make_named_38,
        (14, Pass::InPlace(record_vectors::resize_38_from_slot)),
    );
    for_each_pair(e, vector, from, INCREMENT_38, |e, target, from| {
        let source = deref(e, from);
        let name = deref(e, target);
        assign_string(e, name, source);
        let source = deref(e, from);
        let word_target = deref(e, target);
        let word = e.mem.u32(source.wrapping_add(0x1c));
        e.mem.set_u32(word_target.wrapping_add(0x1c), word);
        copy_inner(e, target, from, 0x20, count_4, 4, RESIZE_4, 1);
    });
}

// Typed from 00ac10c0
/// An `NiPoint3` sum (`thiscall`: the result, the other point): each coordinate `other + this`,
/// stored as a float, written to the result. Returns `result`.
pub fn point_add(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let mut sum = [0f32; 3];
    for (value, i) in sum.iter_mut().zip(0u32..) {
        *value = e.mem.f32(other.addr().wrapping_add(4 * i))
            + e.mem.f32(this.addr().wrapping_add(4 * i));
    }
    for (value, i) in sum.iter().zip(0u32..) {
        e.mem.set_f32(result.addr().wrapping_add(4 * i), *value);
    }
    result
}

// Typed from 00ac1120
/// An `NiPoint3` scaled by a float (`thiscall`: the result, the scale): each coordinate `scale *
/// this`, stored as a float, written to the result. Returns `result`. On main the x87 rounds the
/// product to 24 bits with its own exponent before the store rounds it to a float, so a denormal
/// product rounds twice there.
pub fn point_scale(e: &mut Engine, this: Ptr, result: Ptr, scale: f32) -> Ptr {
    let single = float_precision();
    let mut product = [0f32; 3];
    for (value, i) in product.iter_mut().zip(0u32..) {
        let exact = f64::from(scale) * f64::from(e.mem.f32(this.addr().wrapping_add(4 * i)));
        *value = to_float(if single {
            round_to_24_bits(exact)
        } else {
            exact
        });
    }
    for (value, i) in product.iter().zip(0u32..) {
        e.mem.set_f32(result.addr().wrapping_add(4 * i), *value);
    }
    result
}

// Typed from 00ab5720
/// The mesh's weighted points (`thiscall`, a vector of 12-byte points to fill). The vector is
/// cleared (`00ab9cd0`); for each 0x2c-byte element of +0xa8 whose face index is below the
/// triangles plus twice the quads, the face's three vertex indices are found (a triangle; for a
/// quad `k = face - triangles`, quad `k >> 1`'s indices 0, 1, 2 when `k` is even and 2, 3, 0 when
/// odd, a quad index past the quads skipping the element) and the point
/// `v[a] * w0 + v[b] * w1 + v[c] * w2` (`00ac1120`, `00ac10c0`; the element's three floats) is
/// appended (`00ab9bc0`). Every index is checked against its vector.
pub fn weighted_points(e: &mut Engine, this: Ptr, points: u32) {
    let mesh = this.addr();
    e.call(CLEAR_12, &args![points]);
    let triangles = count_12(e, mesh + TRIANGLES);
    let quads = count_16(e, mesh + QUADS);
    let faces = triangles.wrapping_add(quads.wrapping_mul(2));
    let quad_word = |e: &mut Engine, quad: u32, word: u32| {
        let count = count_16(e, mesh + QUADS);
        let at = element(e, mesh + QUADS, quad, count, 16);
        e.mem.u32(at.wrapping_add(4 * word))
    };
    let weighted = |e: &mut Engine, index: u32| {
        let count = count_div(e, mesh + WEIGHTED_POINTS, 0x2c);
        element(e, mesh + WEIGHTED_POINTS, index, count, 0x2c)
    };
    e.with_stack(0x3c, |e, temporaries| {
        let scaled_c = temporaries.addr();
        let scaled_b = scaled_c + 0xc;
        let scaled_a = scaled_c + 0x18;
        let partial = scaled_c + 0x24;
        let total = scaled_c + 0x30;
        let mut index = 0u32;
        while index < count_div(e, mesh + WEIGHTED_POINTS, 0x2c) {
            let point = weighted(e, index);
            let face = e.mem.u32(point);
            if face >= faces {
                index = index.wrapping_add(1);
                continue;
            }
            let corners = if face < triangles {
                let count = count_12(e, mesh + TRIANGLES);
                let at = element(e, mesh + TRIANGLES, face, count, 12);
                [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
            } else {
                let k = face.wrapping_sub(triangles);
                let quad = (k as i32) >> 1;
                if quad >= quads as i32 {
                    index = index.wrapping_add(1);
                    continue;
                }
                let quad = quad as u32;
                let words = if k & 1 != 0 {
                    [0u32, 3, 2]
                } else {
                    [2u32, 1, 0]
                };
                let a = quad_word(e, quad, words[0]);
                let b = quad_word(e, quad, words[1]);
                let c = quad_word(e, quad, words[2]);
                [c, b, a]
            };
            let weights = weighted(e, index).wrapping_add(4);
            let vertex = |e: &mut Engine, corner: u32| {
                let count = count_12(e, mesh + VERTICES);
                element(e, mesh + VERTICES, corner, count, 12)
            };
            let third = vertex(e, corners[2]);
            let second = vertex(e, corners[1]);
            let first = vertex(e, corners[0]);
            let weight = |e: &Engine, i: u32| {
                f32::from_bits(x87_quiet_bits(e.mem.u32(weights.wrapping_add(4 * i))))
            };
            let scale = |e: &mut Engine, point: u32, result: u32, w: f32| {
                typed_call!(
                    FAMILY,
                    0x00ac_1120,
                    point_scale(e, Ptr::new(point), Ptr::new(result), w)
                )
                .addr()
            };
            let add = |e: &mut Engine, point: u32, result: u32, other: u32| {
                typed_call!(
                    FAMILY,
                    0x00ac_10c0,
                    point_add(e, Ptr::new(point), Ptr::new(result), Ptr::new(other))
                )
                .addr()
            };
            let w2 = weight(e, 2);
            let c = scale(e, third, scaled_c, w2);
            let w1 = weight(e, 1);
            let b = scale(e, second, scaled_b, w1);
            let w0 = weight(e, 0);
            let a = scale(e, first, scaled_a, w0);
            let ab = add(e, a, partial, b);
            let abc = add(e, ab, total, c);
            e.call(PUSH_BACK_12, &args![points, abc]);
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00ab5ce0
/// The mesh's named points (`thiscall`, a vector of 12-byte points to fill). The vector is cleared
/// (`00ab9cd0`); for each 0x20-byte element of +0x90 whose first word is a vertex index below the
/// vertex count, that vertex is appended (`00ab9bc0`). Every index is checked against its vector.
pub fn named_points(e: &mut Engine, this: Ptr, points: u32) {
    let mesh = this.addr();
    e.call(CLEAR_12, &args![points]);
    let named = |e: &mut Engine, index: u32| {
        let count = count_sar(e, mesh + NAMED_20, 5);
        element(e, mesh + NAMED_20, index, count, 0x20)
    };
    let mut index = 0u32;
    while index < count_sar(e, mesh + NAMED_20, 5) {
        let entry = named(e, index);
        if e.mem.u32(entry) < count_12(e, mesh + VERTICES) {
            let entry = named(e, index);
            let vertex = e.mem.u32(entry);
            let count = count_12(e, mesh + VERTICES);
            let at = element(e, mesh + VERTICES, vertex, count, 12);
            e.call(PUSH_BACK_12, &args![points, at]);
        }
        index = index.wrapping_add(1);
    }
}

/// Whether the file named by the string at `name` has the id `text`: a `FutBinaryFileC` made in a
/// local with it (`00ac3df0`, a string made from the text by value) checks the name (`00ac3fe0`)
/// and is destroyed (`00aaaa80`).
fn is_file_of(e: &mut Engine, text: u32, name: u32) -> u8 {
    e.with_stack(0x40, |e, file| {
        let id = string_from_text_arg(e, text);
        typed_call!(FAMILY, 0x00ac_3df0, fut_construct(e, file, id));
        let found = typed_call!(FAMILY, 0x00ac_3fe0, fut_check_file(e, file, name));
        destruct_fut(e, file.addr());
        u8::from(found)
    })
}

// Typed from 00aafbe0
/// Whether a file is an EGM file (`cdecl`, the address of a file name string): its id is
/// `"FREGM002"`.
pub fn is_egm_file(e: &mut Engine, name: u32) -> u8 {
    is_file_of(e, MORPH_FILE_ID, name)
}

// Typed from 00ab5e20
/// Whether a file is a TRI file (`cdecl`, the address of a file name string): its id is
/// `"FRTRI003"`.
pub fn is_tri_file(e: &mut Engine, name: u32) -> u8 {
    is_file_of(e, TRI_FILE_ID, name)
}

// Typed from 00ab46e0
/// An empty `thiscall` the TRI file reader calls on its header.
pub fn tri_header_done(_e: &mut Engine, _this: Ptr) {}

/// Where a name goes: the string of entry `index` of the vector at `mesh + vector`, `string` bytes
/// into the entry, the entry's size and how the exe computes the count (`shift`: by a shift, else
/// a division).
#[derive(Clone, Copy)]
struct NameSlot {
    vector: u32,
    size: u32,
    shift: Option<u32>,
    string: u32,
}

impl NameSlot {
    fn address(self, e: &mut Engine, mesh: u32, index: u32) -> u32 {
        let vector = mesh.wrapping_add(self.vector);
        let count = match self.shift {
            Some(shift) => count_sar(e, vector, shift),
            None => count_div(e, vector, self.size),
        };
        element(e, vector, index, count, self.size).wrapping_add(self.string)
    }
}

/// The early failure: the file's vtable put back, the game file closed and the `FutBinaryFileC`
/// destroyed; false.
fn give_up(e: &mut Engine, file: u32) -> bool {
    destroy_binary_file(e, file);
    false
}

/// Reads a name of `length` bytes into the slot's string through the byte vector `buffer` (made of
/// `length` bytes, `00aba0d0`): the string resized to `length - 1` (`00aba370`) and either every
/// character copied (`copy_each`, the morph loops) or only the one at `length - 1` after the exe's
/// empty counting loop (the named entries and modifiers). A length of 1 assigns `""` through a
/// string made in `temporary`. False after [`give_up`] when the read fails.
#[allow(clippy::too_many_arguments)]
fn read_name(
    e: &mut Engine,
    file: u32,
    mesh: u32,
    slot: NameSlot,
    index: u32,
    length: u32,
    buffer: u32,
    temporary: u32,
    copy_each: bool,
) -> bool {
    e.call(BYTE_VECTOR_CONSTRUCT, &args![buffer, length]);
    let first = first_element(e, buffer, vector_bytes(e, buffer));
    if !read(e, file, first, 1, length) {
        tidy_byte_vector(e, buffer);
        return give_up(e, file);
    }
    if length > 1 {
        let string = slot.address(e, mesh, index);
        e.call(STRING_RESIZE, &args![string, length - 1, 0u32]);
        let copy = |e: &mut Engine, k: u32| {
            check(e, k < vector_bytes(e, buffer));
            let source = e.mem.u32(buffer + VECTOR_FIRST).wrapping_add(k);
            let string = slot.address(e, mesh, index);
            check(e, k <= string_length(e, string));
            let text = string_chars(e, string);
            let c = e.mem.u8(source);
            e.mem.set_u8(text.wrapping_add(k), c);
        };
        if copy_each {
            for k in 0..length - 1 {
                copy(e, k);
            }
        } else {
            copy(e, length - 1);
        }
    } else {
        let empty = e.call(STRING_FROM_C, &args![temporary, TEXT_EMPTY]).u32();
        let string = slot.address(e, mesh, index);
        assign_string(e, string, empty);
        destroy_string(e, temporary);
    }
    tidy_byte_vector(e, buffer);
    true
}

/// `read` of `count` elements of `size` bytes into the first element of the vector at `vector`
/// (its count `count_of` gives, checked non-empty).
fn read_elements(
    e: &mut Engine,
    file: u32,
    vector: u32,
    count_of: Count,
    size: u32,
    count: u32,
) -> bool {
    let first = first_element(e, vector, count_of(e, vector));
    read(e, file, first, size, count)
}

// Typed from 00ab5ec0
/// `fffReadTriFile` (Xbox PDB; `cdecl`: the address of the file name string, the mesh): reads a
/// `.tri` file (`"FRTRI003"`) into the mesh: the 0x38-byte header (vertex, triangle, quad,
/// named-entry, modifier, extra-texture and flag counts, the differential and statistical morph
/// counts, the extra vertex count), then the vertices (with room for the extra ones), triangles,
/// quads, the named entries (a word and a name each), the modifiers (a word, a point and a name),
/// the texture data when the flag's bit 0 is set, the differential morphs (a name, a scale and
/// three `short`s a vertex scaled into the points) and the statistical morphs (a name, the first
/// vertex index, the vertex indices). Every vector is sized first (`00aba7b0`, `00abaaa0`,
/// `00ab9eb0`, and with default elements `00abb3c0`, `00abb700`, `00abbae0`). A failed read before
/// the statistical indices destroys the file inline, those and the end through `00aaab30`; a vertex
/// count that does not add up sets `futSetLastError(1, name)`. Answers whether all of it was read.
pub fn fff_read_tri_file(e: &mut Engine, name: Ptr, mesh: u32) -> bool {
    let name = name.addr();
    e.with_stack(0x4d0, |e, frame| {
        let ebp = frame.addr() + 0x4d0;
        let local = |offset: u32| ebp - offset;
        let header = local(0x48);
        let file = local(0x94);
        let h = |e: &Engine, offset: u32| e.mem.u32(header + offset);
        e.call(MEMSET, &args![header, 0u32, 0x38u32]);
        if !make_and_open(e, file, TRI_FILE_ID, name, 0) || !read_header(e, file, header, 0x38) {
            return give_up(e, file);
        }
        typed_call!(FAMILY, 0x00ab_46e0, tri_header_done(e, Ptr::new(header)));
        let zero = 0.0f32.to_bits();
        let vertices = h(e, 0).wrapping_add(h(e, 0x24));
        e.call(RESIZE_12, &args![mesh, vertices, zero, zero, zero]);
        e.call(
            RESIZE_12,
            &args![mesh + TRIANGLES, h(e, 4), 0u32, 0u32, 0u32],
        );
        e.call(
            RESIZE_16,
            &args![mesh + QUADS, h(e, 8), 0u32, 0u32, 0u32, 0u32],
        );
        e.call(RESIZE_20, &args![mesh + NAMED_20, h(e, 0xc)]);
        let n = h(e, 0x10);
        resize_with_default(
            e,
            (mesh + WEIGHTED_POINTS, n),
            make_weighted,
            (11, Pass::GivenBack(RESIZE_2C)),
        );
        let n = h(e, 0x1c);
        resize_with_default(
            e,
            (mesh + NAMED_34, n),
            make_named_34,
            (13, Pass::InPlace(record_vectors::resize_34_from_slot)),
        );
        let n = h(e, 0x20);
        resize_with_default(
            e,
            (mesh + NAMED_38, n),
            make_named_38,
            (14, Pass::InPlace(record_vectors::resize_38_from_slot)),
        );
        let all = h(e, 0).wrapping_add(h(e, 0x24));
        if all != 0 && !read_elements(e, file, mesh, count_12, 0xc, all) {
            return give_up(e, file);
        }
        if h(e, 4) != 0 && !read_elements(e, file, mesh + TRIANGLES, count_12, 0xc, h(e, 4)) {
            return give_up(e, file);
        }
        if h(e, 8) != 0 && !read_elements(e, file, mesh + QUADS, count_16, 0x10, h(e, 8)) {
            return give_up(e, file);
        }
        let named = NameSlot {
            vector: NAMED_20,
            size: 0x20,
            shift: Some(5),
            string: 4,
        };
        let mut i = 0u32;
        while i < h(e, 0xc) {
            let entry = named.address(e, mesh, i).wrapping_sub(4);
            if !read(e, file, entry, 4, 1) || !read(e, file, local(0xa0), 4, 1) {
                return give_up(e, file);
            }
            let length = e.mem.u32(local(0xa0));
            if length != 0
                && !read_name(
                    e,
                    file,
                    mesh,
                    named,
                    i,
                    length,
                    local(0xb8),
                    local(0x158),
                    false,
                )
            {
                return false;
            }
            i += 1;
        }
        let modifiers = NameSlot {
            vector: WEIGHTED_POINTS,
            size: 0x2c,
            shift: None,
            string: 0x10,
        };
        let mut i = 0u32;
        while i < h(e, 0x10) {
            let entry = modifiers.address(e, mesh, i).wrapping_sub(0x10);
            if !read(e, file, entry, 4, 1) {
                return give_up(e, file);
            }
            let entry = modifiers.address(e, mesh, i).wrapping_sub(0x10);
            if !read(e, file, entry.wrapping_add(4), 0xc, 1) || !read(e, file, local(0xc0), 4, 1) {
                return give_up(e, file);
            }
            let length = e.mem.u32(local(0xc0));
            if length != 0
                && !read_name(
                    e,
                    file,
                    mesh,
                    modifiers,
                    i,
                    length,
                    local(0xd8),
                    local(0x178),
                    false,
                )
            {
                return false;
            }
            i += 1;
        }
        if h(e, 0x18) & 1 != 0 {
            if h(e, 0x14) == 0 {
                e.call(RESIZE_8, &args![mesh + 0x48, h(e, 0), zero, zero]);
                if h(e, 0) != 0 && !read_elements(e, file, mesh + 0x48, count_8, 8, h(e, 0)) {
                    return give_up(e, file);
                }
                e.call(CLEAR_12, &args![mesh + 0x60]);
                e.call(CLEAR_16, &args![mesh + 0x78]);
            } else {
                e.call(RESIZE_8, &args![mesh + 0x48, h(e, 0x14), zero, zero]);
                if h(e, 0x14) != 0 && !read_elements(e, file, mesh + 0x48, count_8, 8, h(e, 0x14)) {
                    return give_up(e, file);
                }
                e.call(RESIZE_12, &args![mesh + 0x60, h(e, 4), 0u32, 0u32, 0u32]);
                if h(e, 4) != 0 && !read_elements(e, file, mesh + 0x60, count_12, 0xc, h(e, 4)) {
                    return give_up(e, file);
                }
                e.call(
                    RESIZE_16,
                    &args![mesh + 0x78, h(e, 8), 0u32, 0u32, 0u32, 0u32],
                );
                if h(e, 8) != 0 && !read_elements(e, file, mesh + 0x78, count_16, 0x10, h(e, 8)) {
                    return give_up(e, file);
                }
            }
        }
        let differential = NameSlot {
            vector: NAMED_34,
            size: 0x34,
            shift: None,
            string: 0,
        };
        let mut i = 0u32;
        while i < h(e, 0x1c) {
            if !read(e, file, local(0xe4), 4, 1) {
                return give_up(e, file);
            }
            let length = e.mem.u32(local(0xe4));
            if length != 0
                && !read_name(
                    e,
                    file,
                    mesh,
                    differential,
                    i,
                    length,
                    local(0xfc),
                    local(0x19c),
                    true,
                )
            {
                return false;
            }
            let scale = local(0xe0);
            if !read(e, file, scale, 4, 1) {
                return give_up(e, file);
            }
            let morph = differential.address(e, mesh, i);
            e.call(RESIZE_12, &args![morph + 0x1c, h(e, 0), zero, zero, zero]);
            let offsets = local(0x10c);
            let mut j = 0u32;
            while j < h(e, 0) {
                if !read(e, file, offsets, 2, 3) {
                    return give_up(e, file);
                }
                let factor = e.mem.f32(scale);
                let scaled = |e: &Engine, at: u32| {
                    x87_quiet_bits((factor * f32::from(e.mem.i16(offsets + at))).to_bits())
                };
                let (z, y, x) = (scaled(e, 4), scaled(e, 2), scaled(e, 0));
                let points = differential.address(e, mesh, i).wrapping_add(0x1c);
                let count = count_12(e, points);
                let point = element(e, points, j, count, 12);
                e.mem.set_u32(point, x);
                e.mem.set_u32(point.wrapping_add(4), y);
                e.mem.set_u32(point.wrapping_add(8), z);
                j += 1;
            }
            i += 1;
        }
        let statistical = NameSlot {
            vector: NAMED_38,
            size: 0x38,
            shift: None,
            string: 0,
        };
        let count_slot = local(0x110);
        let mut offset = h(e, 0);
        let mut i = 0u32;
        while i < h(e, 0x20) {
            if !read(e, file, count_slot, 4, 1) {
                return give_up(e, file);
            }
            let length = e.mem.u32(count_slot);
            if length != 0
                && !read_name(
                    e,
                    file,
                    mesh,
                    statistical,
                    i,
                    length,
                    local(0x128),
                    local(0x1cc),
                    true,
                )
            {
                return false;
            }
            let morph = statistical.address(e, mesh, i);
            e.mem.set_u32(morph.wrapping_add(0x1c), offset);
            if !read(e, file, count_slot, 4, 1) {
                return give_up(e, file);
            }
            let morph = statistical.address(e, mesh, i);
            let n = e.mem.u32(count_slot);
            e.call(RESIZE_4, &args![morph.wrapping_add(0x20), n, 0u32]);
            if e.mem.u32(count_slot) != 0 {
                let morph = statistical.address(e, mesh, i);
                let indices = e
                    .call(WORD_AT, &args![morph.wrapping_add(0x20), 0u32])
                    .u32();
                let n = e.mem.u32(count_slot);
                if !read(e, file, indices, 4, n) {
                    destruct_bs(e, file);
                    return false;
                }
            }
            offset = offset.wrapping_add(e.mem.u32(count_slot));
            i += 1;
        }
        if offset != h(e, 0).wrapping_add(h(e, 0x24)) {
            let copy = e.with_stack(0x1c, |e, text| {
                e.call(STRING_COPY, &args![text, name]);
                StringArg::load(e, text.addr())
            });
            typed_call!(FAMILY, 0x00ac_6430, fut_set_last_error(e, 1, copy));
            destruct_bs(e, file);
            return false;
        }
        destruct_bs(e, file);
        true
    })
}

// Typed from 00ab7e30
/// `fffWriteTriFile` (Xbox PDB; `cdecl`: the address of the file name string, the mesh): a
/// `FutBinaryFileC` in a local with the id `"FRTRI003"` (`00ac3df0`), opened for overwriting
/// (`openForOverwrite`, a copy of the name); when that works, the mesh is written
/// (`fffWriteTriFile_ov2`). The file is destroyed (`00aaaa80`) either way. Whether it was opened
/// and written.
pub fn fff_write_tri_file(e: &mut Engine, name: Ptr, mesh: u32) -> bool {
    e.with_stack(0x48, |e, file| {
        let id = string_from_text_arg(e, TRI_FILE_ID);
        typed_call!(FAMILY, 0x00ac_3df0, fut_construct(e, file, id));
        let copy = string_copy_arg(e, name.addr());
        let opened = typed_call!(
            FAMILY,
            0x00ac_4910,
            fut_binary_file_c_open_for_overwrite(e, file, copy)
        );
        let written =
            opened && typed_call!(FAMILY, 0x00ab_7f40, fff_write_tri_file_ov2(e, file, mesh));
        destruct_fut(e, file.addr());
        written
    })
}

/// The file's virtual `write(buffer, size, count)` (slot +0x0c): when the slot holds
/// `FutBinaryFileC::write` (`00ac5340`), that one. Whether it worked.
fn write(e: &mut Engine, file: u32, buffer: u32, size: u32, count: u32) -> bool {
    if crate::slot_target(e, file, SLOT_WRITE) == 0x00ac_5340 {
        typed_call!(
            FAMILY,
            0x00ac_5340,
            fut_binary_file_c_write(e, Ptr::new(file), buffer, size, count)
        )
    } else {
        e.vcall(file, SLOT_WRITE, &args![buffer, size, count]).u8() != 0
    }
}

/// Writes a name: its characters (from the string `string` bytes into the entry `entry` gives, the
/// entry's check made again for each character) into the byte vector `buffer` made of `length`
/// bytes (`00aba0d0`), a 0 at `length - 1`, then the bytes (`write`, size 1, count `length`).
/// Whether the write worked; the vector is left for the caller.
fn write_name(
    e: &mut Engine,
    file: u32,
    buffer: u32,
    length: u32,
    string: u32,
    entry: &dyn Fn(&mut Engine) -> u32,
) -> bool {
    e.call(BYTE_VECTOR_CONSTRUCT, &args![buffer, length]);
    let last = length.wrapping_sub(1);
    for k in 0..last {
        let text = entry(e).wrapping_add(string);
        check(e, k <= string_length(e, text));
        let chars = string_chars(e, text);
        check(e, k < vector_bytes(e, buffer));
        let c = e.mem.u8(chars.wrapping_add(k));
        let data = e.mem.u32(buffer + VECTOR_FIRST);
        e.mem.set_u8(data.wrapping_add(k), c);
    }
    check(e, last < vector_bytes(e, buffer));
    let data = e.mem.u32(buffer + VECTOR_FIRST);
    e.mem.set_u8(data.wrapping_add(last), 0);
    let data = first_element(e, buffer, vector_bytes(e, buffer));
    write(e, file, data, 1, length)
}

/// `write` of `count` elements of `size` bytes from the first element of the vector at `vector`
/// (its count `count_of` gives, checked non-empty).
fn write_elements(
    e: &mut Engine,
    file: u32,
    vector: u32,
    count_of: Count,
    size: u32,
    count: u32,
) -> bool {
    let first = first_element(e, vector, count_of(e, vector));
    write(e, file, first, size, count)
}

/// A differential morph's offsets written as `short`s: the scale, the largest coordinate magnitude
/// over the model vertices (`_fabs` of each, stored as a float) over 32767, is written, then each
/// coordinate `* (1 / scale) + 0.5` goes through `00ec6940` and `_ftol2` into three `short`s a
/// vertex, written. Whether every write worked.
fn write_offsets<R: Real>(
    e: &mut Engine,
    file: u32,
    vertices: u32,
    point: &dyn Fn(&mut Engine, u32) -> u32,
    scale_slot: u32,
    shorts: u32,
) -> bool {
    let range = R::narrow(e.global::<f64>(OFFSET_RANGE));
    let half = R::narrow(e.global::<f64>(HALF));
    let magnitude = |e: &mut Engine, v: u32, at: u32| {
        let p = point(e, v);
        let value = f64::from(e.mem.f32(p.wrapping_add(at)));
        let absolute = e.call(FABS, &double_words(value)).f64();
        f32::from_bits(x87_quiet_bits(to_float(absolute).to_bits()))
    };
    let mut scale = 0.0f32;
    for v in 0..vertices {
        for at in [0u32, 4, 8] {
            if magnitude(e, v, at) > scale {
                scale = magnitude(e, v, at);
            }
        }
    }
    let scale = (R::load(scale.to_bits()) / range).store();
    e.mem.set_u32(scale_slot, scale);
    if !write(e, file, scale_slot, 4, 1) {
        return false;
    }
    let inverse = (R::ONE / R::load(e.mem.u32(scale_slot))).store();
    e.mem.set_u32(scale_slot, inverse);
    for v in 0..vertices {
        for (k, at) in (0u32..).zip([0u32, 4, 8]) {
            let p = point(e, v);
            let value =
                R::load(e.mem.u32(p.wrapping_add(at))) * R::load(e.mem.u32(scale_slot)) + half;
            let rounded = e.call(FLOOR, &double_words(value.wide())).f64();
            let whole = e.call(FTOL2, &double_words(rounded)).u32();
            let [low, high, ..] = whole.to_le_bytes();
            e.mem
                .set_u16(shorts + 2 * k, u16::from_le_bytes([low, high]));
        }
        if !write(e, file, shorts, 2, 3) {
            return false;
        }
    }
    true
}

// Typed from 00ab7f40
/// `fffWriteTriFile_ov2` (Xbox PDB; `cdecl`: the open `FutBinaryFileC`, the mesh): writes a `.tri`
/// file. The header (0x38 bytes, `writeHeader`): the model vertex count (`numModelVtx`), the
/// triangle, quad, named-entry, modifier, differential and statistical morph counts, the texture
/// count and flag bit 0 (set with no texture data, with texture pairs for the model vertices, or
/// with all three texture vectors matching the vertex, triangle and quad counts, the texture count
/// then the pairs'), and the extra vertex count. Then the vertices, triangles, quads, the named
/// entries (a word, the name), the modifiers (a word, a point, the name), the texture data, each
/// differential morph (its name and its offsets, [`write_offsets`]) and each statistical morph (its
/// name, its index count and indices). The statistical index counts must add up to the extra
/// vertex count, else `futSetLastError(0xb, "Invalid morph data during TRI file save.")`. Every
/// write (the file's virtual `write`) that fails answers false; the name vectors are freed on
/// every way out.
pub fn fff_write_tri_file_ov2(e: &mut Engine, file: Ptr, mesh: u32) -> bool {
    let file = file.addr();
    e.with_stack(0x100, |e, frame| {
        let header = frame.addr();
        let length = header + 0x38;
        let shorts = header + 0x3c;
        let scale_slot = header + 0x44;
        let buffer = header + 0x48;
        let h = |e: &Engine, offset: u32| e.mem.u32(header + offset);
        e.call(MEMSET, &args![header, 0u32, 0x38u32]);
        let model = e.call(NUM_MODEL_VERTICES, &args![mesh]).u32();
        e.mem.set_u32(header, model);
        let counts = [
            (4u32, count_12(e, mesh + TRIANGLES)),
            (8, count_16(e, mesh + QUADS)),
            (0xc, count_sar(e, mesh + NAMED_20, 5)),
            (0x10, count_div(e, mesh + WEIGHTED_POINTS, 0x2c)),
            (0x1c, count_div(e, mesh + NAMED_34, 0x34)),
            (0x20, count_div(e, mesh + NAMED_38, 0x38)),
        ];
        for (offset, count) in counts {
            e.mem.set_u32(header + offset, count);
        }
        let vertices = count_12(e, mesh);
        let model = e.call(NUM_MODEL_VERTICES, &args![mesh]).u32();
        e.mem.set_u32(header + 0x24, vertices.wrapping_sub(model));
        let flags = h(e, 0x18);
        if count_8(e, mesh + 0x48) == h(e, 0)
            && count_12(e, mesh + 0x60) == 0
            && count_16(e, mesh + 0x78) == 0
        {
            e.mem.set_u32(header + 0x18, flags | 1);
            e.mem.set_u32(header + 0x14, 0);
        } else if count_8(e, mesh + 0x48) != 0
            && count_12(e, mesh + 0x60) == h(e, 4)
            && count_16(e, mesh + 0x78) == h(e, 8)
        {
            e.mem.set_u32(header + 0x18, flags | 1);
            let pairs = count_8(e, mesh + 0x48);
            e.mem.set_u32(header + 0x14, pairs);
        } else {
            e.mem.set_u32(header + 0x18, flags & !1);
            e.mem.set_u32(header + 0x14, 0);
        }
        let written = typed_call!(
            FAMILY,
            0x00ac_5220,
            fut_binary_file_c_write_header(e, Ptr::new(file), header, 0x38, 1)
        );
        if !written {
            return false;
        }
        let all = h(e, 0).wrapping_add(h(e, 0x24));
        if all != 0 && !write_elements(e, file, mesh, count_12, 0xc, all) {
            return false;
        }
        if h(e, 4) != 0 && !write_elements(e, file, mesh + TRIANGLES, count_12, 0xc, h(e, 4)) {
            return false;
        }
        if h(e, 8) != 0 && !write_elements(e, file, mesh + QUADS, count_16, 0x10, h(e, 8)) {
            return false;
        }
        let mut i = 0u32;
        while i < h(e, 0xc) {
            let named = move |e: &mut Engine| {
                let count = count_sar(e, mesh + NAMED_20, 5);
                element(e, mesh + NAMED_20, i, count, 0x20)
            };
            let entry = named(e);
            if !write(e, file, entry, 4, 1) {
                return false;
            }
            let name = named(e).wrapping_add(4);
            let n = string_length(e, name).wrapping_add(1);
            e.mem.set_u32(length, n);
            if !write(e, file, length, 4, 1) {
                return false;
            }
            let n = e.mem.u32(length);
            let written = write_name(e, file, buffer, n, 4, &named);
            tidy_byte_vector(e, buffer);
            if !written {
                return false;
            }
            i += 1;
        }
        let mut i = 0u32;
        while i < h(e, 0x10) {
            let modifier = move |e: &mut Engine| {
                let count = count_div(e, mesh + WEIGHTED_POINTS, 0x2c);
                element(e, mesh + WEIGHTED_POINTS, i, count, 0x2c)
            };
            let entry = modifier(e);
            if !write(e, file, entry, 4, 1) {
                return false;
            }
            let entry = modifier(e);
            if !write(e, file, entry.wrapping_add(4), 0xc, 1) {
                return false;
            }
            let name = modifier(e).wrapping_add(0x10);
            let n = string_length(e, name).wrapping_add(1);
            e.mem.set_u32(length, n);
            if !write(e, file, length, 4, 1) {
                return false;
            }
            let n = e.mem.u32(length);
            let written = write_name(e, file, buffer, n, 0x10, &modifier);
            tidy_byte_vector(e, buffer);
            if !written {
                return false;
            }
            i += 1;
        }
        if h(e, 0x18) & 1 != 0 {
            if h(e, 0x14) == 0 {
                if !write_elements(e, file, mesh + 0x48, count_8, 8, h(e, 0)) {
                    return false;
                }
            } else if !write_elements(e, file, mesh + 0x48, count_8, 8, h(e, 0x14))
                || !write_elements(e, file, mesh + 0x60, count_12, 0xc, h(e, 4))
                || !write_elements(e, file, mesh + 0x78, count_16, 0x10, h(e, 8))
            {
                return false;
            }
        }
        let mut i = 0u32;
        while i < h(e, 0x1c) {
            let morph = move |e: &mut Engine| {
                let count = count_div(e, mesh + NAMED_34, 0x34);
                element(e, mesh + NAMED_34, i, count, 0x34)
            };
            let name = morph(e);
            let n = string_length(e, name).wrapping_add(1);
            e.mem.set_u32(length, n);
            if !write(e, file, length, 4, 1) {
                return false;
            }
            let n = e.mem.u32(length);
            if !write_name(e, file, buffer, n, 0, &morph) {
                tidy_byte_vector(e, buffer);
                return false;
            }
            let point = move |e: &mut Engine, v: u32| {
                let points = morph(e).wrapping_add(0x1c);
                let count = count_12(e, points);
                element(e, points, v, count, 12)
            };
            let vertices = h(e, 0);
            let written = if float_precision() {
                write_offsets::<f32>(e, file, vertices, &point, scale_slot, shorts)
            } else {
                write_offsets::<f64>(e, file, vertices, &point, scale_slot, shorts)
            };
            free_byte_vector(e, buffer);
            if !written {
                return false;
            }
            i += 1;
        }
        let mut total = 0u32;
        let mut i = 0u32;
        while i < h(e, 0x20) {
            let morph = move |e: &mut Engine| {
                let count = count_div(e, mesh + NAMED_38, 0x38);
                element(e, mesh + NAMED_38, i, count, 0x38)
            };
            let name = morph(e);
            let n = string_length(e, name).wrapping_add(1);
            e.mem.set_u32(length, n);
            if !write(e, file, length, 4, 1) {
                return false;
            }
            let n = e.mem.u32(length);
            if !write_name(e, file, buffer, n, 0, &morph) {
                tidy_byte_vector(e, buffer);
                return false;
            }
            let indices = morph(e).wrapping_add(0x20);
            let count = count_4(e, indices);
            e.mem.set_u32(length, count);
            let mut written = write(e, file, length, 4, 1);
            let count = e.mem.u32(length);
            if written && count != 0 {
                let indices = morph(e).wrapping_add(0x20);
                written = write_elements(e, file, indices, count_4, 4, count);
            }
            if !written {
                free_byte_vector(e, buffer);
                return false;
            }
            total = total.wrapping_add(e.mem.u32(length));
            free_byte_vector(e, buffer);
            i += 1;
        }
        if total != h(e, 0x24) {
            let text = string_from_text_arg(e, TEXT_INVALID_MORPHS);
            typed_call!(FAMILY, 0x00ac_6430, fut_set_last_error(e, 0xb, text));
            return false;
        }
        true
    })
}

// ---- The random draws ----

/// The byte set once the C generator is seeded, and the scale `32768.0`, `2.0`, `-1.0` and `-2.0`
/// (`double`s; floats exactly).
const SEEDED: u32 = 0x011f_6c78;
const RAND_SCALE: u32 = 0x0103_1140;
const TWO: u32 = 0x0101_1590;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MINUS_TWO: u32 = 0x0106_d4c8;

/// [`uniform_draw`] at the running precision.
fn uniform_in<R: Real>(e: &mut Engine) -> R {
    if e.mem.u8(SEEDED) == 0 {
        let time = e.call(TIME64, &args![0u32]).u32();
        e.call(SRAND, &args![time]);
        e.mem.set_u8(SEEDED, 1);
    }
    let scale = R::narrow(e.global::<f64>(RAND_SCALE));
    let mut sum = R::ZERO;
    for _ in 0..4 {
        let scaled = sum * scale;
        let draw = e.call(RAND, &[]).i32();
        sum = R::narrow(f64::from(draw)) + scaled;
    }
    sum / (((scale * scale) * scale) * scale)
}

// Typed from 00ac6220
/// A uniform draw in [0, 1) (`cdecl`, no arguments): seeds the C generator once (`srand` of the low
/// word of `_time64(0)`), then builds a `double` from four `rand()` draws (`sum = rand() + sum *
/// 32768`) and answers `sum / 32768^4` in `ST0`. A draw (0 to 0x7fff) is a float exactly.
pub fn uniform_draw(e: &mut Engine) -> f64 {
    if float_precision() {
        uniform_in::<f32>(e).wide()
    } else {
        uniform_in::<f64>(e)
    }
}

/// The polar draw both normal draws make: two uniform values mapped to [-1, 1] (`* 2 + -1`) until
/// their squared length `s` is at most 1 (a NaN ends the loop, as the exe's compare does) and not 0;
/// `(s, the second value)`.
fn polar_pair<R: Real>(e: &mut Engine) -> (R, R) {
    let two = R::narrow(e.global::<f64>(TWO));
    let minus_one = R::narrow(e.global::<f64>(MINUS_ONE));
    loop {
        let a = R::narrow(typed_call!(FAMILY, 0x00ac_6220, uniform_draw(e))) * two + minus_one;
        let b = R::narrow(typed_call!(FAMILY, 0x00ac_6220, uniform_draw(e))) * two + minus_one;
        let s = a * a + b * b;
        if R::ONE < s || s == R::ZERO {
            continue;
        }
        return (s, b);
    }
}

/// `sqrt(log(s) * -2 / s)` (`00eca920`, `00ec6054`): the square root as it answers in `ST0`, a
/// double the x87 holds unrounded at either precision.
fn polar_factor<R: Real>(e: &mut Engine, s: R) -> f64 {
    let first = R::narrow(e.call(LOG, &double_words(s.wide())).f64());
    let minus_two = R::narrow(e.global::<f64>(MINUS_TWO));
    let ratio = first * minus_two / s;
    e.call(SQRT, &double_words(ratio.wide())).f64()
}

/// A polar draw at the running precision: `s` and `b`, then `before_factor(b)` (what a caller does
/// before the factor's `log` and `sqrt`), then the factor: `(factor(s), before_factor(b))`.
fn polar_draw<T>(e: &mut Engine, before_factor: impl FnOnce(&mut Engine, f64) -> T) -> (f64, T) {
    fn draw<R: Real, T>(
        e: &mut Engine,
        before_factor: impl FnOnce(&mut Engine, f64) -> T,
    ) -> (f64, T) {
        let (s, b) = polar_pair::<R>(e);
        let before = before_factor(e, b.wide());
        (polar_factor(e, s), before)
    }
    if float_precision() {
        draw::<f32, T>(e, before_factor)
    } else {
        draw::<f64, T>(e, before_factor)
    }
}

// Typed from 00ac6360
/// A normal draw (`cdecl`, no arguments): a polar draw (`s`, `b`), then `factor(s) * b`, in `ST0`.
pub fn normal_draw(e: &mut Engine) -> f64 {
    let (factor, b) = polar_draw(e, |_, b| b);
    x87_mul(factor, b)
}

// Typed from 00ac62b0
/// A normal draw with a mean (`thiscall` on a block of `double`s, no stack words): a polar draw
/// (`s`, `b`), then `factor(s) * ((1 / this[2]) * b) + this[0]` (the `double`s at +0 and +0x10), in
/// `ST0`. The mean and the deviation are read, and `(1 / this[2]) * b` made, before the factor's
/// `log` and `sqrt`. The steps on the doubles are the x87's at the running precision (see the
/// module's words); the rest is [`Real`].
pub fn normal_draw_about(e: &mut Engine, this: Ptr) -> f64 {
    let (factor, (offset, scaled)) = polar_draw(e, |e, b| {
        let offset = x87_load64(e.mem.u64(this.addr()));
        let inverse = x87_div(1.0, x87_load64(e.mem.u64(this.addr().wrapping_add(0x10))));
        (offset, x87_mul(inverse, b))
    });
    x87_add(x87_mul(factor, scaled), offset)
}

// Typed from 00ac63f0
/// Whether a last error code is set (`cdecl`, the word at `011f6c88`).
pub fn has_last_error(e: &mut Engine) -> bool {
    e.mem.u32(LAST_ERROR) != 0
}

// Typed from 00ac6410
/// The last error code without a message (`cdecl`, one word): when none is set yet, the code is
/// set and the message (`011f6c8c`) made empty.
pub fn set_last_error_code(e: &mut Engine, code: u32) {
    if e.mem.u32(LAST_ERROR) == 0 {
        e.mem.set_u32(LAST_ERROR, code);
        e.mem.set_u8(LAST_ERROR_MESSAGE, 0);
    }
}

// ---- The utilities ----

// Typed from 00ac68e0
/// With a FaceGen error set (`cdecl`, no arguments): prints it (`futPrintLastError`) and ends the
/// process (`_exit(-1)`, which does not return in the game).
pub fn exit_on_error(e: &mut Engine) {
    if e.mem.u32(LAST_ERROR) != 0 {
        typed_call!(FAMILY, 0x00ac_6850, fut_print_last_error(e));
        e.call(EXIT, &args![u32::MAX]);
    }
}

// Typed from 00ac6900
/// The index of the highest set bit of `value` (`cdecl`), asserting it is not 0
/// (`fr2Assert(algs source, 0x27)`; then the answer is 0).
pub fn highest_bit(e: &mut Engine, value: u32) -> u32 {
    if value == 0 {
        assert_at(e, ALGS_SOURCE, 0x27);
        return 0;
    }
    31 - value.leading_zeros()
}

// Typed from 00ac6950
/// The number of bits for `value` rounded up to a power of two (`cdecl`): `00ac6900`, plus one
/// unless `value` is that power (the shift by the index's low five bits, as `SHL` does). The exe
/// asks `00ac6900` again for the answer.
pub fn bits_for(e: &mut Engine, value: u32) -> u32 {
    let bit = typed_call!(FAMILY, 0x00ac_6900, highest_bit(e, value));
    let again = typed_call!(FAMILY, 0x00ac_6900, highest_bit(e, value));
    if value == 1u32.wrapping_shl(bit & 0x1f) {
        again
    } else {
        again.wrapping_add(1)
    }
}

// Typed from 00ac6990
/// The pair `(i, j)` with `i < j < n` that is `k`-th in row order (`cdecl`: `n`, `k`, two word
/// pointers), written through the pointers (asserting `n` is not 0, `algs source` line 0x53). Running
/// out of pairs asserts (line 0x60). The pointers are written and read back as the exe does, so the
/// same pointer twice behaves as there.
pub fn pair_at(e: &mut Engine, n: u32, k: u32, first: u32, second: u32) {
    if n == 0 {
        assert_at(e, ALGS_SOURCE, 0x53);
    }
    let mut index = 0u32;
    e.mem.set_u32(first, 0);
    while e.mem.u32(first) < n {
        let next = e.mem.u32(first).wrapping_add(1);
        e.mem.set_u32(second, next);
        while e.mem.u32(second) < n {
            if k == index {
                return;
            }
            index = index.wrapping_add(1);
            let next = e.mem.u32(second).wrapping_add(1);
            e.mem.set_u32(second, next);
        }
        let next = e.mem.u32(first).wrapping_add(1);
        e.mem.set_u32(first, next);
    }
    assert_at(e, ALGS_SOURCE, 0x60);
}

/// `rfind(text)` of the string at `string` from `npos`, with the text's `strlen`.
fn rfind(e: &mut Engine, string: u32, text: u32) -> u32 {
    let npos = npos(e);
    let count = e.call(STRLEN, &args![text]).u32();
    e.call(STRING_RFIND, &args![string, text, npos, count])
        .u32()
}

/// A found position plus one, or 0 for `npos`.
fn after(e: &Engine, position: u32) -> u32 {
    if position == npos(e) {
        0
    } else {
        position.wrapping_add(1)
    }
}

/// `substr(position, count)` of the string at `string` assigned to `to` through a local string
/// destroyed after.
fn assign_part(e: &mut Engine, string: u32, to: u32, position: u32, count: u32) {
    e.with_stack(0x1c, |e, temporary| {
        let part = e
            .call(STRING_SUBSTR, &args![string, temporary, position, count])
            .u32();
        assign_string(e, to, part);
        destroy_string(e, temporary.addr());
    });
}

// Typed from 00ac6a30
/// Splits a path (`cdecl`: the path string by value, then the directory, name and extension strings
/// to fill). The name starts after the last `\`, `/` or `:` (`rfind`); a `:` after a separator, a
/// path ending there or a last `.` right there refuse (false). The extension starts after the last
/// `.` (none: the path's end; a `.` before the name's start also counts as none), asserting it lies
/// past the name's start (`algs source`, 0xaa). The three parts are `substr`s assigned to the out
/// strings; true. The path is destroyed on every way out.
pub fn split_path(
    e: &mut Engine,
    path: StringArg,
    directory: u32,
    name: u32,
    extension: u32,
) -> bool {
    with_string_arg(e, path, |e, path| {
        let length = string_length(e, path);
        let backslash = rfind(e, path, TEXT_BACKSLASH);
        let slash = rfind(e, path, TEXT_SLASH);
        let colon = rfind(e, path, TEXT_COLON);
        let backslash = after(e, backslash);
        let slash = after(e, slash);
        let colon = after(e, colon);
        let start = backslash.max(slash);
        if start > 0 && colon > start {
            destroy_string(e, path);
            return false;
        }
        let start = start.max(colon);
        if start == length {
            destroy_string(e, path);
            return false;
        }
        let dot = rfind(e, path, TEXT_DOT);
        let (mut dot, extension_start) = if dot == npos(e) {
            (length, length)
        } else {
            (dot, dot.wrapping_add(1))
        };
        if dot == start {
            destroy_string(e, path);
            return false;
        }
        if dot < start {
            dot = length;
        }
        if start >= dot {
            assert_at(e, ALGS_SOURCE, 0xaa);
        }
        assign_part(e, path, directory, 0, start);
        assign_part(e, path, name, start, dot.wrapping_sub(start));
        assign_part(
            e,
            path,
            extension,
            extension_start,
            length.wrapping_sub(extension_start),
        );
        destroy_string(e, path);
        true
    })
}

// Typed from 00ac6e10
/// Whether the file a string names (`cdecl`, its address) can be opened for reading (`fopen`
/// `"r"`, closed again).
pub fn file_exists(e: &mut Engine, name: u32) -> bool {
    let path = string_chars(e, name);
    let file = e.call(FOPEN, &args![path, MODE_TEXT_READ]).u32();
    if file == 0 {
        return false;
    }
    e.call(FCLOSE, &args![file]);
    true
}

/// Whether the byte at `at` is `\` or `/`.
fn is_separator(e: &Engine, at: u32) -> bool {
    matches!(e.mem.u8(at), b'\\' | b'/')
}

// Typed from 00ac6e70
/// The part of a path after its root (`cdecl`, a C string): null for none or an empty path; after a
/// drive's `:` not followed by a separator, the rest; otherwise after the first separator
/// (`strpbrk "\\/"`), and for a path starting with two separators (a network path: a server and a share), after the
/// two following ones. An empty rest is null.
pub fn path_after_root(e: &mut Engine, path: u32) -> u32 {
    if path == 0 || e.mem.u8(path) == 0 {
        return 0;
    }
    let mut from = path;
    let colon = e.call(STRCHR, &args![path, u32::from(b':')]).u32();
    if colon != 0 {
        from = colon.wrapping_add(1);
        if !is_separator(e, from) {
            return from;
        }
    }
    let mut rest = 0u32;
    let separator = e.call(STRPBRK, &args![from, TEXT_SEPARATORS]).u32();
    if separator != 0 {
        rest = separator.wrapping_add(1);
        if rest == path.wrapping_add(1)
            && e.call(STRPBRK, &args![rest, TEXT_SEPARATORS]).u32() == rest
        {
            rest = e
                .call(STRPBRK, &args![rest.wrapping_add(1), TEXT_SEPARATORS])
                .u32();
            if rest != 0 {
                rest = e
                    .call(STRPBRK, &args![rest.wrapping_add(1), TEXT_SEPARATORS])
                    .u32();
            }
            if rest != 0 {
                rest = rest.wrapping_add(1);
            }
        }
    }
    if rest != 0 && e.mem.u8(rest) == 0 {
        rest = 0;
    }
    rest
}

// Typed from 00ac6fa0
/// A file name that does not exist yet (`cdecl`: the result string, then the directory, name and
/// extension strings): `name + "." + extension`, then while `directory + candidate` exists
/// (`00ac6e10`), `name + n + "." + extension` for n = 1, 2, ... (`sprintf "%d"`). The result is
/// made empty and assigned the candidate; returns it.
pub fn unused_file_name(
    e: &mut Engine,
    result: u32,
    directory: u32,
    name: u32,
    extension: u32,
) -> u32 {
    e.with_stack(0x100, |e, locals| {
        let base = locals.addr();
        let candidate = base;
        let number = base + 0x20;
        let temporary = base + 0x30;
        let with_dot = e
            .call(STRING_PLUS_TEXT, &args![temporary, name, TEXT_DOT])
            .u32();
        e.call(STRING_PLUS_STRING, &args![candidate, with_dot, extension]);
        destroy_string(e, temporary);
        let mut n = 0u32;
        loop {
            let full = base + 0x50;
            let path = e
                .call(STRING_PLUS_STRING, &args![full, directory, candidate])
                .u32();
            let exists = typed_call!(FAMILY, 0x00ac_6e10, file_exists(e, path));
            destroy_string(e, full);
            if !exists {
                break;
            }
            n = n.wrapping_add(1);
            e.call(SPRINTF, &args![number, TEXT_DECIMAL, n]);
            let (first, second, third) = (base + 0x70, base + 0x90, base + 0xb0);
            let numbered = e.call(STRING_PLUS_TEXT, &args![first, name, number]).u32();
            let dotted = e
                .call(STRING_PLUS_TEXT, &args![second, numbered, TEXT_DOT])
                .u32();
            let next = e
                .call(STRING_PLUS_STRING, &args![third, dotted, extension])
                .u32();
            assign_string(e, candidate, next);
            destroy_string(e, third);
            destroy_string(e, second);
            destroy_string(e, first);
        }
        e.call(STRING_TIDY, &args![result, 0u32, 0u32]);
        assign_string(e, result, candidate);
        destroy_string(e, candidate);
    });
    result
}

// Typed from 00ac71f0
/// A string without the characters `*?"<>|:\/` and spaces (`cdecl`: the result string, the source
/// string): each kept character is appended as a one-character text (`00a0c430` with its
/// `strlen`). The result is made empty and assigned it; returns it.
pub fn without_unsafe_characters(e: &mut Engine, result: u32, source: u32) -> u32 {
    e.with_stack(0x24, |e, locals| {
        let kept = locals.addr();
        let character = kept + 0x20;
        e.call(STRING_FROM_C, &args![kept, TEXT_EMPTY]);
        e.mem.set_u8(character, 0);
        e.mem.set_u8(character + 1, 0);
        let mut i = 0u32;
        while i < string_length(e, source) {
            check(e, i <= string_length(e, source));
            let c = e.mem.u8(string_chars(e, source).wrapping_add(i));
            e.mem.set_u8(character, c);
            if !matches!(
                c,
                b'*' | b'?' | b'"' | b'<' | b'>' | b'|' | b':' | b'\\' | b'/' | b' '
            ) {
                let count = e.call(STRLEN, &args![character]).u32();
                e.call(STRING_APPEND_CHARS, &args![kept, character, count]);
            }
            i += 1;
        }
        e.call(STRING_TIDY, &args![result, 0u32, 0u32]);
        assign_string(e, result, kept);
        destroy_string(e, kept);
    });
    result
}

/// The character container the hex functions fill: its clear (`00acae90`), the append of a
/// character (`00acad60`: the character's address) and the address of a byte vector's element
/// (`00acad30`: the index), `thiscall`.
const CHARS_CLEAR: u32 = 0x00ac_ae90;
const CHARS_APPEND: u32 = 0x00ac_ad60;
const BYTES_AT: u32 = 0x00ac_ad30;

/// The address of byte `index` of the byte vector at `vector`, checked.
fn byte_at(e: &mut Engine, vector: u32, index: u32) -> u32 {
    check(e, index < vector_bytes(e, vector));
    e.mem.u32(vector + VECTOR_FIRST).wrapping_add(index)
}

/// Appends the character `c` (through a local byte) to the container at `out`.
fn append_char(e: &mut Engine, out: u32, c: u8) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u8(slot.addr(), c);
        e.call(CHARS_APPEND, &args![out, slot]);
    });
}

/// A hex digit's character (`0`-`9`, `A`-`F`).
fn hex_char(digit: u8) -> u8 {
    if digit < 10 {
        digit + b'0'
    } else {
        digit + (b'A' - 10)
    }
}

// Typed from 00ac7380
/// Bytes as hex text (`cdecl`: a byte vector, the character container to fill): clears the
/// container (`00acae90`) and appends each byte as two upper-case hex digits (`00acad60`), with a
/// space before every second byte after the first.
pub fn bytes_to_hex(e: &mut Engine, bytes: u32, out: u32) {
    e.call(CHARS_CLEAR, &args![out]);
    let mut i = 0u32;
    while i < vector_bytes(e, bytes) {
        if (i as i32) > 0 && i % 2 == 0 {
            append_char(e, out, b' ');
        }
        let at = byte_at(e, bytes, i);
        let high = e.mem.u8(at) >> 4;
        let at = byte_at(e, bytes, i);
        let low = e.mem.u8(at) & 0xf;
        append_char(e, out, hex_char(high));
        append_char(e, out, hex_char(low));
        i += 1;
    }
}

/// A hex digit's value added to `base` as the exe does it: `A`-`F`, `a`-`f`, then `0`-`9` (signed
/// compares, the character read again for each, checked); anything else leaves `base`. With
/// `through_at` the decimal test and value read the character through `00acad30` (the second
/// digit), otherwise inline.
fn hex_value(e: &mut Engine, text: u32, index: u32, through_at: bool, base: u8) -> u8 {
    let c = |e: &mut Engine| {
        let at = byte_at(e, text, index);
        i32::from(e.mem.i8(at))
    };
    let add = |value: i32| (i32::from(base) + value).to_le_bytes()[0];
    if c(e) >= 0x41 && c(e) <= 0x46 {
        return add(c(e) - 0x37);
    }
    if c(e) >= 0x61 && c(e) <= 0x66 {
        return add(c(e) - 0x57);
    }
    if c(e) < 0x30 {
        return base;
    }
    let digit = |e: &mut Engine| {
        if through_at {
            let at = e.call(BYTES_AT, &args![text, index]).u32();
            i32::from(e.mem.i8(at))
        } else {
            c(e)
        }
    };
    if digit(e) > 0x39 {
        return base;
    }
    add(digit(e) - 0x30)
}

// Typed from 00ac74a0
/// Hex text as bytes (`cdecl`: a text byte vector, the character container to fill): clears the
/// container (`00acae90`) and appends a byte (`00acad60`) for each pair of hex digits, skipping
/// spaces; it stops at the end, a 0 in either digit, or a single digit left. A character that is
/// no hex digit counts as 0.
pub fn hex_to_bytes(e: &mut Engine, text: u32, out: u32) {
    e.call(CHARS_CLEAR, &args![out]);
    let count = vector_bytes(e, text) as i32;
    let mut i = 0u32;
    while (i as i32) < count {
        if (i.wrapping_add(1) as i32) >= count {
            return;
        }
        let at = byte_at(e, text, i);
        if e.mem.u8(at) == b' ' {
            i += 1;
            continue;
        }
        let at = byte_at(e, text, i);
        if e.mem.u8(at) == 0 {
            return;
        }
        let at = byte_at(e, text, i.wrapping_add(1));
        if e.mem.u8(at) == 0 {
            return;
        }
        let high = hex_value(e, text, i, false, 0) << 4;
        i += 1;
        let value = hex_value(e, text, i, true, high);
        append_char(e, out, value);
        i += 1;
    }
}

// Typed from 00ac7870
/// Two bytes' sum, at most 255 (`cdecl`, `AL`).
pub fn add_saturated_u8(_e: &mut Engine, a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

// Typed from 00ac78b0
/// Two signed bytes' sum, clamped to -128..127 (`cdecl`, `AL`).
pub fn add_saturated_i8(_e: &mut Engine, a: i8, b: i8) -> u8 {
    a.saturating_add(b).to_le_bytes()[0]
}

// Typed from 00ac7920
/// Two `short`s' sum, clamped to -32768..32767, but answered as its low byte sign-extended (`MOVSX
/// AX, byte`, `cdecl`).
pub fn add_saturated_i16(_e: &mut Engine, a: i16, b: i16) -> i16 {
    i16::from(i8::from_le_bytes([a.saturating_add(b).to_le_bytes()[0]]))
}

/// `-2147483648.0` and `2147483647.0` (`double`s).
const INT_MINIMUM: u32 = 0x0109_4ba8;
const INT_MAXIMUM: u32 = 0x010a_2f90;

// Typed from 00ac7990
/// Two `int`s' sum (`cdecl`): `FILD`, `FIADD` (the exact sum rounded to the running precision),
/// `0x80000000` below -2147483648, `0x7fffffff` above 2147483647, else converted by `_ftol2`.
pub fn add_saturated_i32(e: &mut Engine, a: i32, b: i32) -> u32 {
    let exact = f64::from(a) + f64::from(b);
    let sum = if float_precision() {
        round_to_24_bits(exact)
    } else {
        exact
    };
    if e.global::<f64>(INT_MINIMUM) > sum {
        return 0x8000_0000;
    }
    if e.global::<f64>(INT_MAXIMUM) < sum {
        return 0x7fff_ffff;
    }
    e.call(FTOL2, &double_words(sum)).u32()
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_fb90, fr2_assert(u32, u32)),
        entry!(0x00aa_fbb0, fr2_error(u32, u32, u32)),
        entry!(0x00ac_6430, fut_set_last_error(u32, StringArg)),
        entry!(0x00ac_6510, fn_00ac6510(u32) -> u32),
        entry!(0x00ac_6540, fut_get_last_error_message(u32) -> bool),
        entry!(0x00ac_6830, fn_00ac6830()),
        entry!(0x00ac_6850, fut_print_last_error()),
        entry!(0x00ac_3df0, fut_construct(Ptr, StringArg) -> Ptr),
        entry!(0x00ac_3f40, fut_set_id(Ptr, u32)),
        entry!(0x00ac_3fe0, fut_check_file(Ptr, u32) -> bool),
        entry!(0x00ac_5430, fut_binary_file_c_close(Ptr)),
        entry!(0x00ac_5220, fut_binary_file_c_write_header(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_52b0, fut_binary_file_c_read_header(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_5340, fut_binary_file_c_write(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_5370, fut_binary_file_c_read(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_53a0, fut_binary_file_c_seek(Ptr, u32) -> bool),
        entry!(0x00ac_43b0, fut_binary_file_c_open_for_read(Ptr, StringArg) -> bool),
        entry!(0x00ac_4910, fut_binary_file_c_open_for_overwrite(Ptr, StringArg) -> bool),
        entry!(0x00ac_4b00, fut_open_for_update(Ptr, u32) -> bool),
        entry!(0x00ac_4f00, fut_open_for_append(Ptr, u32) -> bool),
        entry!(0x00ac_5ed0, close_file_holder(Ptr)),
        entry!(0x00ac_5f00, fn_00ac5f00(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_61c0, fn_00ac61c0(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ac_5490, bs_face_gen_binary_file_constructor(Ptr, StringArg) -> Ptr),
        entry!(0x00ac_5540, bs_face_gen_binary_file_open_for_read(Ptr, StringArg, u8) -> bool),
        entry!(0x00ac_5c00, close_game_file_of(Ptr)),
        entry!(0x00ac_5c70, read_shorts(Ptr, u32, u32) -> bool),
        entry!(0x00ac_5cf0, bs_face_gen_binary_file_read(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_5e00, bs_face_gen_binary_file_read_header(Ptr, u32, u32, u32) -> bool),
        entry!(0x00ac_5e90, seek_game_file(Ptr, u32) -> bool),
        entry!(0x00aa_aa80, fut_destruct(Ptr)),
        entry!(0x00aa_ab30, bs_destruct(Ptr)),
        entry!(0x00aa_ab00, fut_binary_file_c_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_ab90, bs_face_gen_binary_file_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_a720, control_header_done(Ptr)),
        entry!(0x00aa_a7d0, fan_read_ctl_file(u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00aa_ac10, read_linear_controls(Ptr, Ptr, u32) -> bool),
        entry!(0x00aa_fbd0, egm_header_done(Ptr)),
        entry!(0x00aa_fc80, fff_read_egm_file(u32, u32, Ptr, Ptr) -> bool),
        entry!(0x00ab_2630, egt_header_done(Ptr)),
        entry!(0x00ab_2640, fff_read_egt_file(u32, u32, Ptr, Ptr) -> bool),
        entry!(0x00ab_a220, construct_weighted(Ptr) -> Ptr),
        entry!(0x00ab_a270, construct_named_34(Ptr) -> Ptr),
        entry!(0x00ab_a2f0, construct_named_38(Ptr) -> Ptr),
        entry!(0x00ab_46f0, assign_mesh(Ptr, Ptr)),
        entry!(0x00ac_10c0, point_add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ac_1120, point_scale(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00ab_5720, weighted_points(Ptr, u32)),
        entry!(0x00ab_5ce0, named_points(Ptr, u32)),
        entry!(0x00aa_fbe0, is_egm_file(u32) -> u8),
        entry!(0x00ab_5e20, is_tri_file(u32) -> u8),
        entry!(0x00ab_46e0, tri_header_done(Ptr)),
        entry!(0x00ab_5ec0, fff_read_tri_file(Ptr, u32) -> bool),
        entry!(0x00ab_7e30, fff_write_tri_file(Ptr, u32) -> bool),
        entry!(0x00ab_7f40, fff_write_tri_file_ov2(Ptr, u32) -> bool),
        entry!(0x00ac_6220, uniform_draw() -> f64),
        entry!(0x00ac_62b0, normal_draw_about(Ptr) -> f64),
        entry!(0x00ac_6360, normal_draw() -> f64),
        entry!(0x00ac_63f0, has_last_error() -> bool),
        entry!(0x00ac_6410, set_last_error_code(u32)),
        entry!(0x00ac_68e0, exit_on_error()),
        entry!(0x00ac_6900, highest_bit(u32) -> u32),
        entry!(0x00ac_6950, bits_for(u32) -> u32),
        entry!(0x00ac_6990, pair_at(u32, u32, u32, u32)),
        entry!(0x00ac_6a30, split_path(StringArg, u32, u32, u32) -> bool),
        entry!(0x00ac_6e10, file_exists(u32) -> bool),
        entry!(0x00ac_6e70, path_after_root(u32) -> u32),
        entry!(0x00ac_6fa0, unused_file_name(u32, u32, u32, u32) -> u32),
        entry!(0x00ac_71f0, without_unsafe_characters(u32, u32) -> u32),
        entry!(0x00ac_7380, bytes_to_hex(u32, u32)),
        entry!(0x00ac_74a0, hex_to_bytes(u32, u32)),
        entry!(0x00ac_7870, add_saturated_u8(u8, u8) -> u8),
        entry!(0x00ac_78b0, add_saturated_i8(i8, i8) -> u8),
        entry!(0x00ac_7920, add_saturated_i16(i16, i16) -> i16),
        entry!(0x00ac_7990, add_saturated_i32(i32, i32) -> u32),
    ]
}
