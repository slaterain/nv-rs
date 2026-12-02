//! SpeedTreeRT's tree-file chunks, collision shapes and texture names.
//!
//! The public entry points' catch handlers use ADR-0013. The executable's destructor-only
//! frames and catch-and-rethrow frames are outside that model.

use super::branch::{checked_iterator, copy_float, vector_at, vector_len, INVALID_PARAMETER};
use super::FAMILY;
use crate::{crt, forms};
use engine_core::cxx_exception::{caught_as, try_catch, STD_EXCEPTION_NAME};
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

pub(super) const ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const DEALLOCATE: u32 = 0x00aa_4060;
pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;
const FORMAT_STRING: u32 = 0x00b1_8860;
const STRERROR: u32 = 0x00ec_db42;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;
const NAME_GET_TEXTURES: u32 = 0x010a_5478;

crate::image! {
    /// The fields of `CSpeedTreeRT` (Xbox PDB) used by the chunk parsers and geometry queries.
    pub struct CSpeedTreeRT / CSpeedTreeRtImage: 0xa0 {
        0x00 m_pEngine: Ptr = u32,
        0x04 m_pBranchGeometry: Ptr = u32,
        0x08 m_pLeafGeometry: Ptr = u32,
        0x0c unused_0c: [u8; 0x8],
        0x14 m_pSimpleBillboard: Ptr = u32,
        0x18 m_eLeafLodMethod: u32,
        0x1c unused_1c: [u8; 0x10],
        0x2c m_pLeafLodSizeFactors: Ptr = u32,
        0x30 m_pInstanceRefCount: Ptr = u32,
        0x34 m_pInstanceData: Ptr = u32,
        0x38 unused_38: [u8; 0x8],
        0x40 m_pTreeSizes: Ptr = u32,
        0x44 m_ucTargetAlphaValue: u8,
        0x45 m_bTreeComputed: u8,
        0x46 unused_46: [u8; 0x6],
        0x4c m_pEmbeddedTexCoords: Ptr = u32,
        0x50 m_pProjectedShadow: Ptr = u32,
        0x54 m_usNum360Billboards: u16,
        0x56 unused_56: [u8; 0x2],
        0x58 m_pCollisionObjects: Ptr = u32,
        0x5c m_pFrondEngine: Ptr = u32,
        0x60 m_pFrondGeometry: Ptr = u32,
        0x64 unused_64: [u8; 0x4],
        0x68 m_pUserData: Ptr = u32,
        0x6c m_b360Billboard: u8,
        0x6d m_bHorizontalBillboard: u8,
        0x6e unused_6e: [u8; 0x32],
    }
}

/// `FLD dword`: the x87 value after loading the float at `addr`.
pub(super) fn fld(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// `FSTP dword`: the x87 value rounded to the float at `addr`.
pub(super) fn fstp(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_u32(addr, x87_store32(value));
}

/// The bits an argument push of the float at `addr` (`FLD`, `FSTP [ESP]`) leaves.
pub(super) fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// What every catch block ends with: the words (a format and what it takes) formatted into a local
/// `std::string` (`IdvFormatString`), the text given to `SetError` (`00b09270`) and the string
/// destroyed (`0044a730(1, 0)`).
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1C, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = string_text(e, text.addr());
        e.call(0x00b0_9270, &args![characters]);
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, text.addr(), true, 0)
        );
    });
}

#[cold]
fn report_caught(e: &mut Engine, thrown: engine_core::cxx_exception::Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, &[CAUGHT_FAILED_FORMAT, name, what]);
        }
        None => set_error_formatted(e, &[CAUGHT_UNKNOWN_FORMAT, name]),
    }
}

/// The exe try states of a public `CSpeedTreeRT` function around `body`: a C++ exception under it
/// is reported through `SetError` ([`report_caught`]) and the function goes on to its
/// continuation (ADR-0013). What the function returns afterwards is the exe's frame local, kept
/// outside `body`.
#[inline]
pub(super) fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

fn last_error_text(e: &mut Engine) -> u32 {
    let code = typed_call!(crt::FAMILY, 0x00ec_85e3, crt::math::errno(e));
    let value = e.mem.u32(code.addr());
    e.call(STRERROR, &args![value]).u32()
}

const STRING_PLUS_TEXT: u32 = 0x00ad_4210;
const STRING_PLUS_STRING: u32 = 0x00ad_42e0;

const EXCEPTION_DEFAULT_CONSTRUCT: u32 = 0x00ec_78e0;
const EXCEPTION_DESTRUCT: u32 = 0x00ec_79a1;
const EXCEPTION_COPY_CONSTRUCT: u32 = 0x00ac_a270;
const PARSE_THROW_INFO: u32 = 0x0117_0384;
/// The `std::string` npos word the assigns take as their count (`010173f0`).
const STRING_NPOS: u32 = 0x0101_73f0;
/// `CTreeFileAccess::ParseInt` (`00b3ed80`), `ParseFloat` (`00b3ed20`, the float in `ST0`) and
/// `ParseString` (`00b3ee40`: the file access, the string to fill).
const PARSE_INT: u32 = 0x00b3_ed80;
const PARSE_FLOAT: u32 = 0x00b3_ed20;
const PARSE_STRING: u32 = 0x00b3_ee40;

/// The next integer of the tree file.
fn parse_int(e: &mut Engine, access: Ptr) -> i32 {
    e.call(PARSE_INT, &args![access]).i32()
}

/// Whether the tree file's index has reached the end of its byte vector (the vector's end
/// minus start, compared unsigned).
fn file_ended(e: &Engine, access: Ptr) -> bool {
    let vector = access.addr() + 4;
    let length = e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C));
    e.mem.u32(access.addr()) >= length
}

/// Throws the parse error `message` (a C string address): the text in a `std::string`, the
/// error object (`00b09480`, errno not used) built from it, and `_CxxThrowException` with the
/// parse-error throw info.
fn throw_parse_error(e: &mut Engine, message: u32) -> ! {
    e.with_stack(0x1C, |e, text| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, text.addr(), message)
        );
        e.with_stack(0x28, |e, error| {
            typed_call!(
                FAMILY,
                0x00b0_9480,
                construct_parse_error(e, error, text, 0)
            );
            e.call(CXX_THROW_EXCEPTION, &args![error, PARSE_THROW_INFO]);
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

// Typed from 00b092a0
/// `CSpeedTreeRT::ParseLodInfo` (Xbox PDB): reads tagged entries of the leaf-lod chunk until
/// the tag 9001: 9002 the leaf lod method (`+0x18`, an int), 9003, 9004 and 9009 the floats
/// at `+0x1C`, `+0x20` and `+0x24`, 9005 the tree engine's own parser (`00b2ceb0`); any other tag
/// throws "malformed lod info", and running out of data throws "premature end of file".
pub fn parse_lod_info(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x232A) as u32 {
            0 => {
                let method = e.call(PARSE_INT, &args![access]).u32();
                e.set(this, CSpeedTreeRT::m_eLeafLodMethod, method);
            }
            1 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr() + 0x1C, value);
            }
            2 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr() + 0x20, value);
            }
            7 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr() + 0x24, value);
            }
            3 => {
                let engine = e.get(this, CSpeedTreeRT::m_pEngine);
                e.call(0x00b2_ceb0, &args![engine, access]);
            }
            _ => throw_parse_error(e, 0x010a_51c8),
        }
        if file_ended(e, access) {
            throw_parse_error(e, 0x010a_5194);
        }
        tag = parse_int(e, access);
        if tag == 0x2329 {
            break;
        }
    }
}

// Typed from 00b09480
/// The parse-error exception constructor (`this` is 0x28 bytes: the
/// `std::exception` base and a `std::string` at `+0xC`): the message is `message + " [" + reason +
/// "]"`, the reason `strerror(errno)` when `use_errno` is set, else the empty string (`01011584`);
/// it is handed to the base constructor `00b096a0`, the temporaries are destroyed and the
/// vtable `010a51e0` is stored. Returns `this`.
pub fn construct_parse_error(e: &mut Engine, this: Ptr, message: Ptr, use_errno: u32) -> Ptr {
    // Five `std::string` temporaries (0x1C bytes each): the errno text, the empty text and
    // three concatenation results.
    e.with_stack(0x8C, |e, frame| {
        let base = frame.addr();
        let (errno_text, empty_text) = (base, base + 0x1C);
        let (first, second, third) = (base + 0x38, base + 0x54, base + 0x70);
        let used_errno = (use_errno & 0xFF) != 0;
        let reason = if used_errno {
            let text = last_error_text(e);
            typed_call!(
                forms::FAMILY,
                0x0044_a4c0,
                forms::debug_string::construct_from_text(e, errno_text, text)
            );
            errno_text
        } else {
            typed_call!(
                forms::FAMILY,
                0x0044_a4c0,
                forms::debug_string::construct_from_text(e, empty_text, 0x0101_1584u32)
            );
            empty_text
        };
        let left = e
            .call(STRING_PLUS_TEXT, &args![first, message, 0x010a_51e8u32])
            .u32();
        let middle = e
            .call(STRING_PLUS_STRING, &args![second, left, reason])
            .u32();
        let whole = e
            .call(STRING_PLUS_TEXT, &args![third, middle, 0x0106_3e18u32])
            .u32();
        typed_call!(
            FAMILY,
            0x00b0_96a0,
            construct_parse_error_base(e, this, Ptr::new(whole))
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, third, true, 0)
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, second, true, 0)
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, first, true, 0)
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, reason, true, 0)
        );
    });
    e.mem.set_u32(this.addr(), 0x010a_51e0);
    this
}

// Typed from 00b096a0
/// The base constructor of the parse-error exception: the
/// `std::exception` constructor (`00ec78e0`), the vtable `010a307c`, the message string at
/// `+0xC` built empty and assigned from `message`. Returns `this`.
pub fn construct_parse_error_base(e: &mut Engine, this: Ptr, message: Ptr) -> Ptr {
    e.call(EXCEPTION_DEFAULT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), 0x010a_307c);
    let text = this.addr() + 0xC;
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, text, false, 0)
    );
    let npos = e.global::<u32>(STRING_NPOS);
    typed_call!(
        forms::FAMILY,
        0x0044_a580,
        forms::debug_string::assign_range(e, text, message.addr(), 0, npos)
    );
    this
}

// Typed from 00b09730
/// The scalar deleting destructor of the parse-error base: the
/// vtable `010a307c`, the message string destroyed, `std::exception`'s destructor (`00ec79a1`),
/// and the block freed when bit 0 of `flags` is set. Returns `this`.
pub fn delete_parse_error_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010a_307c);
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr() + 0xC, true, 0)
    );
    e.call(EXCEPTION_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b09780
/// The destructor of the parse-error base without the delete: as
/// [`delete_parse_error_base`] with the flag clear.
pub fn destroy_parse_error_base(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x010a_307c);
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr() + 0xC, true, 0)
    );
    e.call(EXCEPTION_DESTRUCT, &args![this]);
}

// Typed from 00b097b0
/// The copy constructor of the parse-error exception: the
/// base's copy constructor (`00aca270`) and the vtable `010a51e0`. Returns `this`.
pub fn copy_parse_error(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(EXCEPTION_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(this.addr(), 0x010a_51e0);
    this
}

// Typed from 00b097e0
/// `CSpeedTreeRT::ParseWindInfo` (Xbox PDB): reads tagged entries of the wind chunk until the
/// tag 11001: 11002 the engine's wind level (`+0x108`, an int); any other tag throws "malformed
/// wind info", and running out of data throws "premature end of file".
pub fn parse_wind_info(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let mut tag = parse_int(e, access);
    loop {
        if tag == 0x2AFA {
            let level = e.call(PARSE_INT, &args![access]).u32();
            let engine = e.get(this, CSpeedTreeRT::m_pEngine);
            e.mem.set_u32(engine.addr() + 0x108, level);
        } else {
            throw_parse_error(e, 0x010a_5220);
        }
        if file_ended(e, access) {
            throw_parse_error(e, 0x010a_51ec);
        }
        tag = parse_int(e, access);
        if tag == 0x2AF9 {
            break;
        }
    }
}

/// `new float[count * 8]` of an embedded-coordinates array, then `count * 8` floats read from
/// the file into it, `negate_odd` negating the odd ones when the byte at `011f8b79` is set.
/// `count_offset` is the offset of the record's count; its array pointer follows it.
fn parse_embedded_floats(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    access: Ptr,
    count_offset: u32,
    negate_odd: bool,
) {
    let record = |e: &Engine| e.mem.u32(this.addr() + 0x4C);
    let count = e.call(PARSE_INT, &args![access]).i32();
    let coords = record(e);
    e.mem.set_i32(coords + count_offset, count);
    if e.mem.i32(record(e) + count_offset) > 0 {
        let entries = e.mem.i32(record(e) + count_offset);
        let size = ((entries as u32) << 3).saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        let coords = record(e);
        e.mem.set_u32(coords + count_offset + 4, block);
        let mut row = 0i32;
        while row < e.mem.i32(record(e) + count_offset) {
            let mut column = 0i32;
            while column < 8 {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                let array = e.mem.u32(record(e) + count_offset + 4);
                let slot =
                    array.wrapping_add((column.wrapping_add(row.wrapping_mul(8)) as u32) << 2);
                fstp(e, slot, value);
                if negate_odd && (column & 1) != 0 && e.global::<u8>(FROND_TEXTURE_FLAG) != 0 {
                    let array = e.mem.u32(record(e) + count_offset + 4);
                    let slot =
                        array.wrapping_add((column.wrapping_add(row.wrapping_mul(8)) as u32) << 2);
                    let flipped = -fld(e, slot);
                    fstp(e, slot, flipped);
                }
                column += 1;
            }
            row += 1;
        }
    }
}

// Typed from 00b09960
/// Reads the embedded texture coordinates chunk: makes the
/// `SEmbeddedTexCoords` (0x54 bytes, `00b05130`) at `+0x4C`, then reads tagged entries until
/// the tag 10001: 10002 the leaf maps (a count and eight floats each), 10003 the billboards
/// (the same, the odd floats negated when the byte at `011f8b79` is set), 10004 the frond
/// maps, 10005 the composite file name (a string reduced to its file name by `NoPath`),
/// 10006 and 10007 the bytes at `+0x6D` and `+0x6C`; any other tag throws "malformed ..."
/// and running out of data throws "premature end of file".
///
/// Not done: the stack cookie check.
pub fn parse_embedded_tex_coords(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x54u32]).u32();
    let record = if block != 0 {
        e.call(0x00b0_5130, &args![block]).u32()
    } else {
        0
    };
    e.set(this, CSpeedTreeRT::m_pEmbeddedTexCoords, Ptr::new(record));

    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x2712) as u32 {
            0 => parse_embedded_floats(e, this, access, 0x00, false),
            1 => parse_embedded_floats(e, this, access, 0x08, true),
            2 => parse_embedded_floats(e, this, access, 0x10, false),
            3 => {
                // The by-value string argument, the file name and its reduced form.
                e.with_stack(0x54, |e, frame| {
                    let (argument, name, reduced) =
                        (frame.addr(), frame.addr() + 0x1C, frame.addr() + 0x38);
                    e.call(PARSE_STRING, &args![access, argument]);
                    let words: [u32; 7] =
                        std::array::from_fn(|i| e.mem.u32(argument + 4 * crt::small(i)));
                    typed_call!(
                        FAMILY,
                        0x00b0_9ef0,
                        construct_filename(
                            e,
                            Ptr::new(name),
                            words[0],
                            words[1],
                            words[2],
                            words[3],
                            words[4],
                            words[5],
                            words[6]
                        )
                    );
                    let reduced = typed_call!(
                        FAMILY,
                        0x00b0_9f90,
                        filename_no_path(e, Ptr::new(name), Ptr::new(reduced))
                    );
                    let target = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords).addr() + 0x18;
                    let npos = e.global::<u32>(STRING_NPOS);
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a580,
                        forms::debug_string::assign_range(e, target, reduced.addr(), 0, npos)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, reduced.addr(), true, 0)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, name, true, 0)
                    );
                });
            }
            4 => {
                let flag = e.call(0x00b0_6180, &args![access]).bool();
                e.mem.set_u8(this.addr() + 0x6D, u8::from(flag));
            }
            5 => {
                let flag = e.call(0x00b0_6180, &args![access]).bool();
                e.mem.set_u8(this.addr() + 0x6C, u8::from(flag));
            }
            _ => throw_parse_error(e, 0x010a_5278),
        }
        if file_ended(e, access) {
            throw_parse_error(e, 0x010a_5238);
        }
        tag = parse_int(e, access);
        if tag == 0x2711 {
            break;
        }
    }
}

// Typed from 00b09ef0
/// The `std::string` constructor from a string passed by value:
/// `this` is built empty (`0044a730`), assigned the whole of the by-value argument (seven
/// words) and the argument destroyed. Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn construct_filename(
    e: &mut Engine,
    this: Ptr,
    word0: u32,
    word1: u32,
    word2: u32,
    word3: u32,
    word4: u32,
    word5: u32,
    word6: u32,
) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr(), false, 0)
    );
    e.with_stack(0x1C, |e, argument| {
        for (i, word) in [word0, word1, word2, word3, word4, word5, word6]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(argument.addr() + 4 * crt::small(i), word);
        }
        let npos = e.global::<u32>(STRING_NPOS);
        typed_call!(
            forms::FAMILY,
            0x0044_a580,
            forms::debug_string::assign_range(e, this.addr(), argument.addr(), 0, npos)
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, argument.addr(), true, 0)
        );
    });
    this
}

// Typed from 00b09f70
/// A `std::string` destructor: `00b09f70` tidies `this` away
/// (`0044a730`, free the buffer, size 0).
pub fn destroy_filename(e: &mut Engine, this: Ptr) {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr(), true, 0)
    );
}

/// The text of a `std::string`: its inline buffer (`+4`) or, from a reserve of 0x10 on, the
/// heap pointer there.
fn string_text(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) >= 0x10 {
        e.mem.u32(string + 4)
    } else {
        string + 4
    }
}

/// `string[index]`'s range test: an index above the size takes the invalid-parameter path.
fn check_string_index(e: &mut Engine, string: u32, index: u32) {
    if index > e.mem.u32(string + 0x14) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

// Typed from 00b09f90
/// `CIdvFilename::NoPath` (Xbox PDB): copies the file name `this` (a `std::string`; the size is
/// at `+0x14`) to a 0x400-byte buffer (`strcpy`, `00ec6370`), scans back from its last
/// character for a `/` or `\` and, when one is found, moves the text after it to the start of
/// the buffer; the buffer's text is built into `result` (a fresh string, `0044a4c0`,
/// `0044a730`, `0044a580`). Returns `result`.
///
/// Not done: the stack cookie check.
pub fn filename_no_path(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let name = this.addr();
    e.with_stack(0x400, |e, buffer| {
        let buffer = buffer.addr();
        let text = string_text(e, name);
        typed_call!(
            crt::FAMILY,
            0x00ec_6370,
            crt::string::strcpy(e, buffer, text)
        );
        let size = e.mem.u32(name + 0x14) as i32;
        let mut index = size.wrapping_sub(1);
        while index >= 0 {
            check_string_index(e, name, index as u32);
            let character = e.mem.i8(string_text(e, name).wrapping_add(index as u32));
            let mut found = character == 0x2F;
            if !found {
                check_string_index(e, name, index as u32);
                let character = e.mem.i8(string_text(e, name).wrapping_add(index as u32));
                found = character == 0x5C;
            }
            if found {
                let mut from = index + 1;
                let mut to = 0u32;
                while from < size {
                    check_string_index(e, name, from as u32);
                    let byte = e.mem.u8(string_text(e, name).wrapping_add(from as u32));
                    e.mem.set_u8(buffer + to, byte);
                    from += 1;
                    to += 1;
                }
                e.mem.set_u8(buffer + to, 0);
                break;
            }
            index -= 1;
        }
        e.with_stack(0x1C, |e, text| {
            typed_call!(
                forms::FAMILY,
                0x0044_a4c0,
                forms::debug_string::construct_from_text(e, text.addr(), buffer)
            );
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, result.addr(), false, 0)
            );
            let npos = e.global::<u32>(STRING_NPOS);
            typed_call!(
                forms::FAMILY,
                0x0044_a580,
                forms::debug_string::assign_range(e, result.addr(), text.addr(), 0, npos)
            );
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, text.addr(), true, 0)
            );
        });
    });
    result
}

// Typed from 00b0a260
/// The number of collision objects of the tree: the element count
/// (0x1C bytes each) of the vector of `+0x58`, or 0 without collision objects.
pub fn collision_object_count(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> i32 {
    let objects = e.get(this, CSpeedTreeRT::m_pCollisionObjects);
    if objects.is_null() {
        0
    } else {
        let bytes = e
            .mem
            .u32(objects.addr() + 0x10)
            .wrapping_sub(e.mem.u32(objects.addr() + 0x0C)) as i32;
        bytes / 0x1C
    }
}

// Typed from 00b0a2a0
/// `CSpeedTreeRT::GetCollisionObject` (Xbox PDB): with collision objects, an index below their
/// count copies the shape's type word to `type_out`, its three position floats (`+4`) to
/// `position_out` and its three dimension floats (`+0x10`) to `dimensions_out` (each access
/// through the checked index); an index at or beyond the count is reported through `SetError`
/// with the message formatted from the index and the count; without collision objects the
/// error is a fixed message.
pub fn get_collision_object(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    index: u32,
    type_out: u32,
    position_out: u32,
    dimensions_out: u32,
) {
    let objects = e.get(this, CSpeedTreeRT::m_pCollisionObjects);
    if objects.is_null() {
        e.call(0x00b0_9270, &args![0x010a_5298]);
        return;
    }
    let shapes = |e: &Engine| e.get(this, CSpeedTreeRT::m_pCollisionObjects).addr();
    if index >= vector_len(e, shapes(e), 0x1C) {
        let count = vector_len(e, shapes(e), 0x1C);
        e.with_stack(0x1C, |e, text| {
            e.call(FORMAT_STRING, &args![text, 0x010a_52c8u32, index, count]);
            let characters = string_text(e, text.addr());
            e.call(0x00b0_9270, &args![characters]);
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, text.addr(), true, 0)
            );
        });
        return;
    }
    let shape = vector_at(e, shapes(e), index, 0x1C);
    let word = e.mem.u32(shape);
    e.mem.set_u32(type_out, word);
    let shape = vector_at(e, shapes(e), index, 0x1C);
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, position_out, shape + 4, 0xCu32)
    );
    let shape = vector_at(e, shapes(e), index, 0x1C);
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, dimensions_out, shape + 0x10, 0xCu32)
    );
}

// Typed from 00b0a490
/// `CSpeedTreeRT::ParseCollisionObjects` (Xbox PDB): makes the `SCollisionObjects` (0x18 bytes,
/// built by `00b0dfb0`) at `+0x58`, then reads shapes until the tag 12001: each starts with a
/// tag (12002, 12003, 12004: the shape type 0, 1, 2; anything else throws "malformed texture
/// coord info"), three position floats and, by type, one, two or three dimension floats, and
/// is appended to the objects (`00b0e090`); running out of data throws "premature end of
/// file".
pub fn parse_collision_objects(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x18u32]).u32();
    let objects = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b0_dfb0,
            construct_collision_shapes(e, Ptr::new(block))
        );
        block
    } else {
        0
    };
    e.set(this, CSpeedTreeRT::m_pCollisionObjects, Ptr::new(objects));
    let mut tag = parse_int(e, access);
    loop {
        // The `SShape` (0x1C bytes) with the three floats read for its position behind it.
        e.with_stack(0x28, |e, frame| {
            let shape = frame.addr();
            let temporaries = shape + 0x1C;
            let kind = match tag {
                0x2EE2 => 0,
                0x2EE3 => 1,
                0x2EE4 => 2,
                _ => throw_parse_error(e, 0x010a_535c),
            };
            for axis in 0..3 {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, temporaries + 4 * axis, value);
            }
            for axis in 0..3 {
                copy_float(e, shape + 4 + 4 * axis, temporaries + 4 * axis);
            }
            let dimensions = match kind {
                0 => 1,
                1 => 2,
                2 => 3,
                _ => throw_parse_error(e, 0x010a_533c),
            };
            e.mem.set_u32(shape, kind);
            for axis in 0..dimensions {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, shape + 0x10 + 4 * axis, value);
            }
            let objects = e.get(this, CSpeedTreeRT::m_pCollisionObjects);
            typed_call!(FAMILY, 0x00b0_e090, push_collision_shape(e, objects, frame));
        });
        if file_ended(e, access) {
            throw_parse_error(e, 0x010a_5300);
        }
        tag = parse_int(e, access);
        if tag == 0x2EE1 {
            break;
        }
    }
}

// Typed from 00b0dfb0
/// The constructor of the `std::vector<SShape>` of `SCollisionObjects` (unnamed in the engine
/// map): a proxy block from `0044d670` (1, 0) whose first word is `this`, stored at `+0`,
/// then the vector's initialising `00b0e9c0(this, 0)`. Returns `this`.
pub fn construct_collision_shapes(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = e.call(0x0044_d670, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    e.call(0x00b0_e9c0, &args![this, 0u32]);
    this
}

// Typed from 00b0dc10
/// Clears a byte vector through `erase(begin, end)`: both iterators are made
/// through the checked constructor (`this` null or an end/begin outside the vector takes the
/// invalid-parameter path) and handed to `00b0e510` with a result slot.
pub fn clear_byte_vector(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let last = e.mem.u32(vector + 0x10);
    let end_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector + 0x0C);
    let begin_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, slot| {
        e.call(
            0x00b0_e510,
            &args![this, slot, begin_proxy, first, end_proxy, last],
        );
    });
}

// Typed from 00b0e090
/// `std::vector<SShape>::push_back`: with room (the size is
/// below the capacity, a vector that holds nothing has capacity 0) the element is constructed
/// at the end by `00b10990` (the position, a count of 1, `value`, the allocator at `+8` and two
/// byte flags; the first is an uninitialised stack byte passed as 0 here, and the second is 0) and
/// the end moves on by 0x1C; otherwise a checked end iterator and `value` go to the insert
/// `00b0e880`.
pub fn push_collision_shape(e: &mut Engine, this: Ptr, value: Ptr) {
    let vector = this.addr();
    let size = vector_len(e, vector, 0x1C);
    let capacity = if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32;
        (bytes / 0x1C) as u32
    };
    if size < capacity {
        let position = e.mem.u32(vector + 0x10);
        e.call(
            0x00b1_0990,
            &args![position, 1u32, value, vector + 8, 0u32, 0u32],
        );
        e.mem.set_u32(vector + 0x10, position.wrapping_add(0x1C));
    } else {
        let last = e.mem.u32(vector + 0x10);
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, slot| {
            e.call(0x00b0_e880, &args![this, slot, proxy, last, value]);
        });
    }
}

/// `std::vector<SShape>` iterator helpers of this unit: `operator++` (`00b0eb30`, 0x1C bytes
/// per step) and `operator*` (`00b0ebb0`) share the checked-iterator test; see
/// [`check_iterator_in_range`].
///
/// An iterator is two words: the vector's proxy (`+0`, whose first word is the vector) and
/// the element pointer (`+4`). The test calls the invalid-parameter path when the proxy is
/// null or the pointer is not below the vector's end pointer (`+0x10`).
fn check_iterator_in_range(e: &mut Engine, iterator: u32) {
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(iterator);
    let vector = if proxy != 0 { e.mem.u32(proxy) } else { 0 };
    if e.mem.u32(iterator + 4) >= e.mem.u32(vector + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

// Typed from 00b0eb30
/// Checked `operator++` of the `std::vector<SShape>` iterator at `this`: the range check, then
/// the element pointer moves on by 0x1C bytes. Returns `this`.
pub fn advance_shape_iterator(e: &mut Engine, this: Ptr) -> Ptr {
    check_iterator_in_range(e, this.addr());
    let position = e.mem.u32(this.addr() + 4).wrapping_add(0x1C);
    e.mem.set_u32(this.addr() + 4, position);
    this
}

// Typed from 00b0ebb0
/// Checked `operator*` of the `std::vector` iterator at `this`: the range check, then the
/// element pointer.
pub fn dereference_iterator(e: &mut Engine, this: Ptr) -> u32 {
    check_iterator_in_range(e, this.addr());
    e.mem.u32(this.addr() + 4)
}

// Typed from 00b0ec20
/// Checked `operator++` of the iterator of a vector of 4-byte elements at `this`: the range
/// check, then the element pointer moves on by 4. Returns `this`.
pub fn advance_word_iterator(e: &mut Engine, this: Ptr) -> Ptr {
    check_iterator_in_range(e, this.addr());
    let position = e.mem.u32(this.addr() + 4).wrapping_add(4);
    e.mem.set_u32(this.addr() + 4, position);
    this
}

// Typed from 00b0cd40
/// Reads the projected shadow chunk: makes the `CProjectedShadow`
/// (0x40 bytes, constructor `00b3e6c0`) at `+0x50` and lets it parse `access` (`00b3e750`).
pub fn parse_projected_shadow(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x40u32]).u32();
    let shadow = if block != 0 {
        e.call(0x00b3_e6c0, &args![block]).u32()
    } else {
        0
    };
    e.set(this, CSpeedTreeRT::m_pProjectedShadow, Ptr::new(shadow));
    let shadow = e.get(this, CSpeedTreeRT::m_pProjectedShadow);
    e.call(0x00b3_e750, &args![shadow, access]);
}

// Typed from 00b0d040
/// Fills the texture names record `out`: `+0` the engine's name
/// string's text (`CTreeEngine` `+0x24`), `+4` the number of leaf textures (the 0x54-byte
/// entries of the leaf info's vector at `CTreeEngine` `+0xA4`) and `+8` an array of their file
/// name texts (`entry +0x14`; null with none), `+0xC` the number of frond textures (the
/// 0x2C-byte entries of the frond engine's vector at `+0x50`) and `+0x10` an array of their
/// names (`00b0d490`), `+0x18` the projected shadow's map name (`+0x24` of it) and `+0x14` the
/// composite file name (`+0x18` of the embedded coordinates), the last two only when the
/// tree has those.
pub fn get_textures(e: &mut Engine, this: Ptr<CSpeedTreeRT>, out: u32) {
    speedtree_try(e, NAME_GET_TEXTURES, |e| {
        let engine = e.mem.u32(this.addr());
        let name = string_text(e, engine + 0x24);
        e.mem.set_u32(out, name);
        let leaf_vector = engine + 0xA4;
        let leaf_count = vector_len(e, leaf_vector, 0x54);
        e.mem.set_u32(out + 4, leaf_count);
        if e.mem.u32(out + 4) > 0 {
            let size = e.mem.u32(out + 4).saturating_mul(4);
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.mem.set_u32(out + 8, block);
            let mut index = 0u32;
            while index < vector_len(e, leaf_vector, 0x54) {
                let entry = vector_at(e, leaf_vector, index, 0x54);
                let text = string_text(e, entry + 0x14);
                let names = e.mem.u32(out + 8);
                e.mem.set_u32(names.wrapping_add(index << 2), text);
                index += 1;
            }
        } else {
            e.mem.set_u32(out + 8, 0);
        }
        let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine).addr();
        let frond_count = vector_len(e, frond_engine + 0x50, 0x2C);
        e.mem.set_u32(out + 0xC, frond_count);
        if e.mem.u32(out + 0xC) > 0 {
            let size = e.mem.u32(out + 0xC).saturating_mul(4);
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.mem.set_u32(out + 0x10, block);
            let mut index = 0u32;
            while index < e.mem.u32(out + 0xC) {
                let text = typed_call!(
                    FAMILY,
                    0x00b0_d490,
                    frond_texture_name(e, e.get(this, CSpeedTreeRT::m_pFrondEngine), index)
                );
                let names = e.mem.u32(out + 0x10);
                e.mem.set_u32(names.wrapping_add(index << 2), text);
                index += 1;
            }
        } else {
            e.mem.set_u32(out + 0x10, 0);
        }
        let shadow = e.get(this, CSpeedTreeRT::m_pProjectedShadow);
        if !shadow.is_null() {
            let text = string_text(e, shadow.addr() + 0x24);
            e.mem.set_u32(out + 0x18, text);
        }
        let embedded = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords);
        if !embedded.is_null() {
            let text = string_text(e, embedded.addr() + 0x18);
            e.mem.set_u32(out + 0x14, text);
        }
    });
}

// Typed from 00b0d490
/// The file name text of frond texture `index` (`this` the frond
/// engine): the string at the start of the entry (0x2C bytes) of the vector at `+0x50`, through
/// the checked index.
pub fn frond_texture_name(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let entry = vector_at(e, this.addr() + 0x50, index, 0x2C);
    string_text(e, entry)
}

// Typed from 00b0d500
/// `CSpeedTreeRT::ParseUserData` (Xbox PDB): reads entries until the tag 19001; the tag 19002
/// is a string whose text is copied to a new block (`00b0d7c0`) kept at `+0x68`; any other tag
/// is skipped.
pub fn parse_user_data(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    let mut tag = parse_int(e, access);
    loop {
        if tag == 0x4A3A {
            e.with_stack(0x1C, |e, text| {
                e.call(PARSE_STRING, &args![access, text]);
                let characters = string_text(e, text.addr());
                let copy = typed_call!(FAMILY, 0x00b0_d7c0, copy_user_data(e, characters));
                e.set(this, CSpeedTreeRT::m_pUserData, Ptr::new(copy));
                typed_call!(
                    forms::FAMILY,
                    0x0044_a730,
                    forms::debug_string::tidy(e, text.addr(), true, 0)
                );
            });
        }
        tag = parse_int(e, access);
        if tag == 0x4A39 {
            break;
        }
    }
}

// Typed from 00b0d5f0
/// The horizontal billboard's corners: for a tree with a horizontal
/// billboard (`+0x6D`) the four corners of the tree sizes' x/y rectangle, at the height
/// `(z0 + z1) * [01011588]`, go to the 12 floats at `+0x70` in the order `(x1, y1)`, `(x0, y1)`,
/// `(x0, y0)`, `(x1, y0)` (each float copied through the x87 stack).
pub fn set_horizontal_billboard_corners(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    if e.get(this, CSpeedTreeRT::m_bHorizontalBillboard) == 0 {
        return;
    }
    let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
    let quiet = |e: &Engine, offset: u32| pushed_float(e, sizes + offset);
    let (x0, y0, z0) = (quiet(e, 0), quiet(e, 4), quiet(e, 8));
    let (x1, y1, z1) = (quiet(e, 0xC), quiet(e, 0x10), quiet(e, 0x14));
    let half: f64 = e.global(0x0101_1588);
    let height = x87_store32(x87_mul(x87_add(x87_load32(z0), x87_m32(z1)), half));
    let corners = [(x1, y1), (x0, y1), (x0, y0), (x1, y0)];
    for (corner, (x, y)) in corners.into_iter().enumerate() {
        let base = this.addr() + 0x70 + 12 * crt::small(corner);
        e.mem.set_u32(base, x87_quiet_bits(x));
        e.mem.set_u32(base + 4, x87_quiet_bits(y));
        e.mem.set_u32(base + 8, x87_quiet_bits(height));
    }
}

// Typed from 00b0d7c0
/// A copy of the C string `text` in a new block (`cdecl`; unnamed in the engine map): the length
/// from `strlen`, a block of length + 1 bytes from the memory manager, `memcpy` of the
/// terminator too. Returns the block.
pub fn copy_user_data(e: &mut Engine, text: u32) -> u32 {
    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text));
    let block = e
        .call(ALLOCATE, &args![MEMORY_MANAGER, length.wrapping_add(1)])
        .u32();
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, block, text, length.wrapping_add(1))
    );
    block
}

// Typed from 00b0d810
/// Reads the composite-map chunk into the embedded texture
/// coordinates (`+0x4C`; nothing is read when the tree has none) until the tag 20001: 20002
/// the composite file name (a string copied, reduced to its file name by `NoPath` and assigned
/// to the string at `+0x18` of the embedded coordinates), 20003 and 20004 the bytes at `+0x6D`
/// and `+0x6C`, 20005 the eight shadow coordinates (`+0x34`); any other tag throws "malformed
/// texture coord info" and running out of data throws "premature end of file".
///
/// Not done: the stack cookie check.
pub fn parse_composite_map(e: &mut Engine, this: Ptr<CSpeedTreeRT>, access: Ptr) {
    if e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords).is_null() {
        return;
    }
    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x4E22) as u32 {
            0 => {
                // The by-value string argument, its copy and the reduced name.
                e.with_stack(0x54, |e, frame| {
                    let (argument, copy, reduced) =
                        (frame.addr(), frame.addr() + 0x1C, frame.addr() + 0x38);
                    e.call(PARSE_STRING, &args![access, argument]);
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a500,
                        forms::debug_string::copy_construct(e, copy, argument)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, argument, true, 0)
                    );
                    let reduced = typed_call!(
                        FAMILY,
                        0x00b0_9f90,
                        filename_no_path(e, Ptr::new(copy), Ptr::new(reduced))
                    );
                    let target = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords).addr() + 0x18;
                    let npos = e.global::<u32>(STRING_NPOS);
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a580,
                        forms::debug_string::assign_range(e, target, reduced.addr(), 0, npos)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, reduced.addr(), true, 0)
                    );
                    typed_call!(
                        forms::FAMILY,
                        0x0044_a730,
                        forms::debug_string::tidy(e, copy, true, 0)
                    );
                });
            }
            1 => {
                let flag = e.call(0x00b0_6180, &args![access]).bool();
                e.mem.set_u8(this.addr() + 0x6D, u8::from(flag));
            }
            2 => {
                let flag = e.call(0x00b0_6180, &args![access]).bool();
                e.mem.set_u8(this.addr() + 0x6C, u8::from(flag));
            }
            3 => {
                for index in 0..8u32 {
                    let value = e.call(PARSE_FLOAT, &args![access]).f64();
                    let embedded = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords).addr();
                    fstp(e, embedded + 0x34 + 4 * index, value);
                }
            }
            _ => throw_parse_error(e, 0x010a_5278),
        }
        if file_ended(e, access) {
            throw_parse_error(e, 0x010a_5238);
        }
        tag = parse_int(e, access);
        if tag == 0x4E21 {
            break;
        }
    }
}
