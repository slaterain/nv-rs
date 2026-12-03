//! SpeedTreeRT's file parsing (the Xbox PDB unit `SpeedTree/speedtreert`), native: the lod,
//! wind, embedded texture-coordinate, composite-map and collision-object chunks, the parse-error
//! exception constructor, the by-value string constructor and `CIdvFilename::NoPath`.
//!
//! These run on the loading threads and on main with the rest of the tree's file code
//! ([`engine_core::typed::Threads::Both`], see [`super`]). **Floats.** Each x87 step goes through
//! engine-core's helpers in the exe's order, rounded at the running thread's precision; a float
//! the exe stores from the x87 is stored with `x87_store32`.

use super::speedtreert_a;
use super::speedtreert_c;
use super::speedtreert_d;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The memory manager and its allocate, the string operations and the C runtime's `strcpy`.
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_FROM_C_STRING: u32 = 0x0044_a4c0;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_PLUS_TEXT: u32 = 0x00ad_4210;
const STRING_PLUS_STRING: u32 = 0x00ad_42e0;
const STRCPY: u32 = 0x00ec_6370;
/// `std::string::string(const string &)`.
const STRING_COPY: u32 = 0x0044_a500;
/// `_errno` and `strerror`.
const ERRNO: u32 = 0x00ec_85e3;
const STRERROR: u32 = 0x00ec_db42;
/// `_CxxThrowException` and the parse-error `ThrowInfo`.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const PARSE_THROW_INFO: u32 = 0x0117_0384;
/// The `std::string` npos word.
const STRING_NPOS: u32 = 0x0101_73f0;
/// `CTreeFileAccess::ParseInt` (`00b3ed80`), `ParseFloat` (`00b3ed20`) and `ParseString`
/// (`00b3ee40`).
const PARSE_INT: u32 = 0x00b3_ed80;
const PARSE_FLOAT: u32 = 0x00b3_ed20;
const PARSE_STRING: u32 = 0x00b3_ee40;
/// `CTreeEngine::ParseWindInfo` and `ParseLodInfo`.
const ENGINE_PARSE_WIND: u32 = 0x00b2_ceb0;
/// `_invalid_parameter_noinfo`.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree): the engine, the leaf lod
/// method, the embedded texture coordinates and the collision objects.
const ENGINE: u32 = 0x00;
const LEAF_LOD_METHOD: u32 = 0x18;
const EMBEDDED_TEX_COORDS: u32 = 0x4c;
const COLLISION_OBJECTS: u32 = 0x58;
/// The engine's wind level.
const ENGINE_WIND_LEVEL: u32 = 0x108;
/// The byte that negates the odd billboard coordinates (`011f8b79`).
const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;

/// The parse-error messages: malformed lod info, its premature end of file, malformed wind info
/// and its end, malformed texture-coordinate info and its end, the collision object's malformed
/// and truncated chunks, the bracketed text the exception message is built from and the empty
/// text, and the exception's vtable.
const MALFORMED_LOD: u32 = 0x010a_51c8;
const LOD_ENDED: u32 = 0x010a_5194;
const MALFORMED_WIND: u32 = 0x010a_5220;
const WIND_ENDED: u32 = 0x010a_51ec;
const MALFORMED_TEX_COORDS: u32 = 0x010a_5278;
const TEX_COORDS_ENDED: u32 = 0x010a_5238;
const MALFORMED_COLLISION: u32 = 0x010a_535c;
const COLLISION_DIMENSIONS: u32 = 0x010a_533c;
const COLLISION_ENDED: u32 = 0x010a_5300;
const OPEN_BRACKET: u32 = 0x010a_51e8;
const CLOSE_BRACKET: u32 = 0x0106_3e18;
const EMPTY_TEXT: u32 = 0x0101_1584;
const PARSE_ERROR_VTABLE: u32 = 0x010a_51e0;

/// `FLD dword`: the float at `at` as the x87 value.
#[inline]
fn fld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// `FSTP dword`: the x87 value rounded to the float at `at`.
#[inline]
fn fstp(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u32(at, x87_store32(value));
}

/// `FLD dword; FSTP dword`: a float copied through the x87 (a signalling NaN quieted).
#[inline]
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The text of a `std::string`: its inline buffer (`+4`) or, from a reserve of 0x10 on, the heap
/// pointer there.
fn string_text(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(0x18)) >= 0x10 {
        e.mem.u32(string.wrapping_add(4))
    } else {
        string.wrapping_add(4)
    }
}

/// `string[index]`'s range test: an index above the size takes the invalid-parameter path.
fn check_string_index(e: &mut Engine, string: u32, index: u32) {
    if index > e.mem.u32(string.wrapping_add(0x14)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// The next integer of the tree file.
fn parse_int(e: &mut Engine, access: Ptr) -> i32 {
    e.call(PARSE_INT, &args![access]).i32()
}

/// Whether the tree file's index has reached the end of its byte vector.
fn file_ended(e: &Engine, access: Ptr) -> bool {
    let vector = access.addr().wrapping_add(4);
    let length = e
        .mem
        .u32(vector.wrapping_add(0x10))
        .wrapping_sub(e.mem.u32(vector.wrapping_add(0x0c)));
    e.mem.u32(access.addr()) >= length
}

/// `strerror(errno)`: the message text of the last error.
fn last_error_text(e: &mut Engine) -> u32 {
    let code = e.call(ERRNO, &args![]).u32();
    let value = e.mem.u32(code);
    e.call(STRERROR, &args![value]).u32()
}

/// Throws the parse error `message` (a C string address): the text in a `std::string`, the error
/// object built from it and `_CxxThrowException` with the parse-error throw info.
fn throw_parse_error(e: &mut Engine, message: u32) -> ! {
    e.with_stack(0x1c, |e, text| {
        e.call(STRING_FROM_C_STRING, &args![text, message]);
        e.with_stack(0x28, |e, error| {
            let _: Ptr = typed_call!(
                FAMILY,
                0x00b0_9480,
                parse_error_construct(e, error, text, 0)
            );
            e.call(CXX_THROW_EXCEPTION, &args![error, PARSE_THROW_INFO]);
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

// Typed from 00b092a0
/// `CSpeedTreeRT::ParseLodInfo` (Xbox PDB): reads tagged entries of the leaf-lod chunk until the
/// tag 9001: 9002 the leaf lod method (`+0x18`), 9003, 9004 and 9009 the floats at `+0x1C`,
/// `+0x20` and `+0x24`, 9005 the tree engine's own parser (`00b2ceb0`); any other tag throws
/// "malformed lod info", and running out of data throws "premature end of file". As in the
/// translation, the exception frame is not modeled.
pub fn parse_lod_info(e: &mut Engine, this: Ptr, access: Ptr) {
    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x232a) as u32 {
            0 => {
                let method = e.call(PARSE_INT, &args![access]).u32();
                e.mem
                    .set_u32(this.addr().wrapping_add(LEAF_LOD_METHOD), method);
            }
            1 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr().wrapping_add(0x1c), value);
            }
            2 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr().wrapping_add(0x20), value);
            }
            7 => {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, this.addr().wrapping_add(0x24), value);
            }
            3 => {
                let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
                e.call(ENGINE_PARSE_WIND, &args![engine, access]);
            }
            _ => throw_parse_error(e, MALFORMED_LOD),
        }
        if file_ended(e, access) {
            throw_parse_error(e, LOD_ENDED);
        }
        tag = parse_int(e, access);
        if tag == 0x2329 {
            break;
        }
    }
}

// Typed from 00b09480
/// The parse-error exception constructor (unnamed in the engine map; `this` is 0x28 bytes: the
/// `std::exception` base and a `std::string` at `+0xC`): the message is `message + " [" + reason +
/// "]"`, the reason `strerror(errno)` when `use_errno` is set, else the empty string; the base
/// constructor `00b096a0` takes it, the temporaries are destroyed and the vtable is stored.
/// Returns `this`. As in the translation, the exception frame is not modeled.
pub fn parse_error_construct(e: &mut Engine, this: Ptr, message: Ptr, use_errno: u32) -> Ptr {
    e.with_stack(0x8c, |e, frame| {
        let base = frame.addr();
        let (errno_text, empty_text) = (base, base.wrapping_add(0x1c));
        let (first, second, third) = (
            base.wrapping_add(0x38),
            base.wrapping_add(0x54),
            base.wrapping_add(0x70),
        );
        let used_errno = (use_errno & 0xff) != 0;
        let reason = if used_errno {
            let text = last_error_text(e);
            e.call(STRING_FROM_C_STRING, &args![errno_text, text]);
            errno_text
        } else {
            e.call(STRING_FROM_C_STRING, &args![empty_text, EMPTY_TEXT]);
            empty_text
        };
        let left = e
            .call(STRING_PLUS_TEXT, &args![first, message, OPEN_BRACKET])
            .u32();
        let middle = e
            .call(STRING_PLUS_STRING, &args![second, left, reason])
            .u32();
        let whole = e
            .call(STRING_PLUS_TEXT, &args![third, middle, CLOSE_BRACKET])
            .u32();
        let _: Ptr = typed_call!(
            FAMILY,
            0x00b0_96a0,
            speedtreert_c::construct_parse_error(e, this, Ptr::new(whole))
        );
        e.call(STRING_TIDY, &args![third, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![second, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![first, 1u32, 0u32]);
        if !used_errno {
            e.call(STRING_TIDY, &args![empty_text, 1u32, 0u32]);
        }
        if used_errno {
            e.call(STRING_TIDY, &args![errno_text, 1u32, 0u32]);
        }
    });
    e.mem.set_u32(this.addr(), PARSE_ERROR_VTABLE);
    this
}

// Typed from 00b097e0
/// `CSpeedTreeRT::ParseWindInfo` (Xbox PDB): reads tagged entries of the wind chunk until the tag
/// 11001: 11002 the engine's wind level (`+0x108`); any other tag throws "malformed wind info",
/// and running out of data throws "premature end of file". As in the translation, the exception
/// frame is not modeled.
pub fn parse_wind_info(e: &mut Engine, this: Ptr, access: Ptr) {
    let mut tag = parse_int(e, access);
    loop {
        if tag == 0x2afa {
            let level = e.call(PARSE_INT, &args![access]).u32();
            let engine = e.mem.u32(this.addr().wrapping_add(ENGINE));
            e.mem.set_u32(engine.wrapping_add(ENGINE_WIND_LEVEL), level);
        } else {
            throw_parse_error(e, MALFORMED_WIND);
        }
        if file_ended(e, access) {
            throw_parse_error(e, WIND_ENDED);
        }
        tag = parse_int(e, access);
        if tag == 0x2af9 {
            break;
        }
    }
}

/// An embedded-coordinates array: `new float[count * 8]`, then `count * 8` floats read from the
/// file into it, `negate_odd` negating the odd ones when the byte at `011f8b79` is set.
/// `count_offset` is the offset of the record's count; its array pointer follows it.
fn parse_embedded_floats(
    e: &mut Engine,
    this: Ptr,
    access: Ptr,
    count_offset: u32,
    negate_odd: bool,
) {
    let record = |e: &Engine| e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS));
    let count = e.call(PARSE_INT, &args![access]).i32();
    let coords = record(e);
    e.mem.set_i32(coords.wrapping_add(count_offset), count);
    if e.mem.i32(record(e).wrapping_add(count_offset)) > 0 {
        let entries = e.mem.i32(record(e).wrapping_add(count_offset));
        let size = ((entries as u32) << 3).saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        let coords = record(e);
        e.mem
            .set_u32(coords.wrapping_add(count_offset).wrapping_add(4), block);
        let mut row = 0i32;
        while row < e.mem.i32(record(e).wrapping_add(count_offset)) {
            let mut column = 0i32;
            while column < 8 {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                let array = e
                    .mem
                    .u32(record(e).wrapping_add(count_offset).wrapping_add(4));
                let slot = array.wrapping_add(((column + row * 8) as u32) << 2);
                fstp(e, slot, value);
                if negate_odd && (column & 1) != 0 && e.global::<u8>(FROND_TEXTURE_FLAG) != 0 {
                    let array = e
                        .mem
                        .u32(record(e).wrapping_add(count_offset).wrapping_add(4));
                    let slot = array.wrapping_add(((column + row * 8) as u32) << 2);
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
/// Reads the embedded texture coordinates chunk (unnamed in the engine map): makes the
/// `SEmbeddedTexCoords` (0x54 bytes, `00b05130`) at `+0x4C`, then reads tagged entries until the
/// tag 10001: 10002 the leaf maps, 10003 the billboards (the odd floats negated when the byte at
/// `011f8b79` is set), 10004 the frond maps, 10005 the composite file name (reduced to its file
/// name by `NoPath`), 10006 and 10007 the bytes at `+0x6D` and `+0x6C`; any other tag throws
/// "malformed ..." and running out of data throws "premature end of file". As in the translation,
/// the exception frame and the /GS cookie check are not modeled.
pub fn parse_embedded_tex_coords(e: &mut Engine, this: Ptr, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x54u32]).u32();
    let record = if block != 0 {
        let made: Ptr = typed_call!(
            FAMILY,
            0x00b0_5130,
            speedtreert_a::construct_embedded_tex_coords(e, Ptr::new(block))
        );
        made.addr()
    } else {
        0
    };
    e.mem
        .set_u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS), record);
    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x2712) as u32 {
            0 => parse_embedded_floats(e, this, access, 0x00, false),
            1 => parse_embedded_floats(e, this, access, 0x08, true),
            2 => parse_embedded_floats(e, this, access, 0x10, false),
            3 => {
                e.with_stack(0x54, |e, frame| {
                    let (argument, name, reduced) = (
                        frame.addr(),
                        frame.addr().wrapping_add(0x1c),
                        frame.addr().wrapping_add(0x38),
                    );
                    e.call(PARSE_STRING, &args![access, argument]);
                    let words: [u32; 7] = std::array::from_fn(|i| {
                        e.mem
                            .u32(argument.wrapping_add(4 * u32::try_from(i).unwrap()))
                    });
                    let _: Ptr = typed_call!(
                        FAMILY,
                        0x00b0_9ef0,
                        string_construct_by_value(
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
                    let reduced: Ptr = typed_call!(
                        FAMILY,
                        0x00b0_9f90,
                        filename_no_path(e, Ptr::new(name), Ptr::new(reduced))
                    );
                    let target = e
                        .mem
                        .u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS))
                        .wrapping_add(0x18);
                    let npos = e.mem.u32(STRING_NPOS);
                    e.call(STRING_ASSIGN, &args![target, reduced, 0u32, npos]);
                    e.call(STRING_TIDY, &args![reduced, 1u32, 0u32]);
                    e.call(STRING_TIDY, &args![name, 1u32, 0u32]);
                });
            }
            4 => {
                let flag: bool =
                    typed_call!(FAMILY, 0x00b0_6180, speedtreert_a::parse_bool(e, access));
                e.mem.set_u8(this.addr().wrapping_add(0x6d), u8::from(flag));
            }
            5 => {
                let flag: bool =
                    typed_call!(FAMILY, 0x00b0_6180, speedtreert_a::parse_bool(e, access));
                e.mem.set_u8(this.addr().wrapping_add(0x6c), u8::from(flag));
            }
            _ => throw_parse_error(e, MALFORMED_TEX_COORDS),
        }
        if file_ended(e, access) {
            throw_parse_error(e, TEX_COORDS_ENDED);
        }
        tag = parse_int(e, access);
        if tag == 0x2711 {
            break;
        }
    }
}

// Typed from 00b09ef0
/// The `std::string` constructor from a string passed by value (unnamed in the engine map):
/// `this` is built empty, assigned the whole of the by-value argument (seven words) and the
/// argument destroyed. Returns `this`. As in the translation, the exception frame is not modeled.
#[allow(clippy::too_many_arguments)]
pub fn string_construct_by_value(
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
    e.call(STRING_TIDY, &args![this, 0u32, 0u32]);
    e.with_stack(0x1c, |e, argument| {
        for (i, word) in (0u32..).zip([word0, word1, word2, word3, word4, word5, word6]) {
            e.mem.set_u32(argument.addr().wrapping_add(4 * i), word);
        }
        let npos = e.mem.u32(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![this, argument, 0u32, npos]);
        e.call(STRING_TIDY, &args![argument, 1u32, 0u32]);
    });
    this
}

// Typed from 00b09f90
/// `CIdvFilename::NoPath` (Xbox PDB): copies the file name `this` (a `std::string`; the size is at
/// `+0x14`) to a 0x400-byte buffer, scans back from its last character for a `/` or `\` and, when
/// one is found, moves the text after it to the start of the buffer; the buffer's text is built
/// into `result`. Returns `result`. As in the translation, the exception frame and the /GS cookie
/// check are not modeled.
pub fn filename_no_path(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let name = this.addr();
    e.with_stack(0x400, |e, buffer| {
        let buffer = buffer.addr();
        let text = string_text(e, name);
        e.call(STRCPY, &args![buffer, text]);
        let size = e.mem.u32(name.wrapping_add(0x14)) as i32;
        let mut index = size.wrapping_sub(1);
        while index >= 0 {
            check_string_index(e, name, index as u32);
            let character = e.mem.i8(string_text(e, name).wrapping_add(index as u32));
            let mut found = character == 0x2f;
            if !found {
                check_string_index(e, name, index as u32);
                let character = e.mem.i8(string_text(e, name).wrapping_add(index as u32));
                found = character == 0x5c;
            }
            if found {
                let mut from = index + 1;
                let mut to = 0u32;
                while from < size {
                    check_string_index(e, name, from as u32);
                    let byte = e.mem.u8(string_text(e, name).wrapping_add(from as u32));
                    e.mem.set_u8(buffer.wrapping_add(to), byte);
                    from += 1;
                    to += 1;
                }
                e.mem.set_u8(buffer.wrapping_add(to), 0);
                break;
            }
            index -= 1;
        }
        e.with_stack(0x1c, |e, text| {
            e.call(STRING_FROM_C_STRING, &args![text, buffer]);
            e.call(STRING_TIDY, &args![result, 0u32, 0u32]);
            let npos = e.mem.u32(STRING_NPOS);
            e.call(STRING_ASSIGN, &args![result, text, 0u32, npos]);
            e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
        });
    });
    result
}

// Typed from 00b0a490
/// `CSpeedTreeRT::ParseCollisionObjects` (Xbox PDB): makes the `SCollisionObjects` (0x18 bytes,
/// built by `00b0dfb0`) at `+0x58`, then reads shapes until the tag 12001: each starts with a tag
/// (12002, 12003, 12004: the shape type 0, 1, 2; anything else throws), three position floats and,
/// by type, one, two or three dimension floats, and is appended to the objects (`00b0e090`);
/// running out of data throws "premature end of file". As in the translation, the exception frame
/// is not modeled.
pub fn parse_collision_objects(e: &mut Engine, this: Ptr, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x18u32]).u32();
    let objects = if block != 0 {
        let _: Ptr = typed_call!(
            FAMILY,
            0x00b0_dfb0,
            speedtreert_d::construct_shape_vector(e, Ptr::new(block))
        );
        block
    } else {
        0
    };
    e.mem
        .set_u32(this.addr().wrapping_add(COLLISION_OBJECTS), objects);
    let mut tag = parse_int(e, access);
    loop {
        e.with_stack(0x24, |e, frame| {
            let shape = frame.addr();
            let temporaries = shape.wrapping_add(0x1c);
            let kind = match tag {
                0x2ee2 => 0,
                0x2ee3 => 1,
                0x2ee4 => 2,
                _ => throw_parse_error(e, MALFORMED_COLLISION),
            };
            for axis in 0..3u32 {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, temporaries.wrapping_add(4 * axis), value);
            }
            for axis in 0..3u32 {
                copy_float(
                    e,
                    shape.wrapping_add(4).wrapping_add(4 * axis),
                    temporaries.wrapping_add(4 * axis),
                );
            }
            let dimensions = match kind {
                0 => 1,
                1 => 2,
                2 => 3,
                _ => throw_parse_error(e, COLLISION_DIMENSIONS),
            };
            e.mem.set_u32(shape, kind);
            for axis in 0..dimensions {
                let value = e.call(PARSE_FLOAT, &args![access]).f64();
                fstp(e, shape.wrapping_add(0x10).wrapping_add(4 * axis), value);
            }
            let objects = e.mem.u32(this.addr().wrapping_add(COLLISION_OBJECTS));
            typed_call!(
                FAMILY,
                0x00b0_e090,
                speedtreert_d::push_shape(e, Ptr::new(objects), Ptr::new(frame.addr()))
            );
        });
        if file_ended(e, access) {
            throw_parse_error(e, COLLISION_ENDED);
        }
        tag = parse_int(e, access);
        if tag == 0x2ee1 {
            break;
        }
    }
}

// Typed from 00b0d810
/// Reads the composite-map chunk (unnamed in the engine map) into the embedded texture
/// coordinates (`+0x4C`; nothing is read when the tree has none) until the tag 20001: 20002 the
/// composite file name (a string copied, reduced to its file name by `NoPath` and assigned to the
/// string at `+0x18` of the embedded coordinates), 20003 and 20004 the bytes at `+0x6D` and
/// `+0x6C`, 20005 the eight shadow coordinates (`+0x34`); any other tag throws "malformed texture
/// coord info" and running out of data throws "premature end of file". As in the translation, the
/// exception frame and the /GS cookie check are not modeled.
pub fn parse_composite_map(e: &mut Engine, this: Ptr, access: Ptr) {
    if e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS)) == 0 {
        return;
    }
    let mut tag = parse_int(e, access);
    loop {
        match tag.wrapping_sub(0x4e22) as u32 {
            0 => {
                e.with_stack(0x54, |e, frame| {
                    let (argument, copy, reduced) = (
                        frame.addr(),
                        frame.addr().wrapping_add(0x1c),
                        frame.addr().wrapping_add(0x38),
                    );
                    e.call(PARSE_STRING, &args![access, argument]);
                    e.call(STRING_COPY, &args![copy, argument]);
                    e.call(STRING_TIDY, &args![argument, 1u32, 0u32]);
                    let reduced: Ptr = typed_call!(
                        FAMILY,
                        0x00b0_9f90,
                        filename_no_path(e, Ptr::new(copy), Ptr::new(reduced))
                    );
                    let target = e
                        .mem
                        .u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS))
                        .wrapping_add(0x18);
                    let npos = e.mem.u32(STRING_NPOS);
                    e.call(STRING_ASSIGN, &args![target, reduced, 0u32, npos]);
                    e.call(STRING_TIDY, &args![reduced, 1u32, 0u32]);
                    e.call(STRING_TIDY, &args![copy, 1u32, 0u32]);
                });
            }
            1 => {
                let flag: bool =
                    typed_call!(FAMILY, 0x00b0_6180, speedtreert_a::parse_bool(e, access));
                e.mem.set_u8(this.addr().wrapping_add(0x6d), u8::from(flag));
            }
            2 => {
                let flag: bool =
                    typed_call!(FAMILY, 0x00b0_6180, speedtreert_a::parse_bool(e, access));
                e.mem.set_u8(this.addr().wrapping_add(0x6c), u8::from(flag));
            }
            3 => {
                for index in 0..8u32 {
                    let value = e.call(PARSE_FLOAT, &args![access]).f64();
                    let embedded = e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS));
                    fstp(
                        e,
                        embedded.wrapping_add(0x34).wrapping_add(4 * index),
                        value,
                    );
                }
            }
            _ => throw_parse_error(e, MALFORMED_TEX_COORDS),
        }
        if file_ended(e, access) {
            throw_parse_error(e, TEX_COORDS_ENDED);
        }
        tag = parse_int(e, access);
        if tag == 0x4e21 {
            break;
        }
    }
}
