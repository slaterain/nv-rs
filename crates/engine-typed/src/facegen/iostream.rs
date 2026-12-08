//! The FaceGen SDK's C++ iostreams (fgB): the statically linked MSVC runtime's `ios_base` and
//! `basic_ios<char>`, the `basic_istream` and `basic_ostream` parts, the string and file streams
//! the SDK's text readers and its CSV writer make (`istringstream`, `ifstream`, `ofstream`: their
//! constructors and destructors), the sentries, `get`, `peek`, `put`, `flush`, `operator>>` and
//! `getline` into a string, `operator<<` of a C string and of a string, and the `runtime_error`
//! and `ios_base::failure` that `ios_base::clear` throws (the RTTI of the vtables they store names
//! each class; `algs.rs` holds the translations).
//!
//! A stream with a virtual base finds its `basic_ios` at `this + [[this] + 4]`; a `basic_ios`
//! holds the state at `+8`, the exception mask at `+0xc`, the format flags at `+0x10`, the width
//! at `+0x18`, the locale holder at `+0x24`, the stream buffer at `+0x28`, the tied stream at
//! `+0x2c` and the fill character at `+0x30`. An input stream counts what it read at `+4`.
//!
//! What stays by address: the stream buffers and the locale (`sputc`, `sgetc`, `sbumpc`, `snextc`,
//! `getloc`, `use_facet<ctype>`, the file and string buffers' constructors, opens and closes),
//! every virtual call, the strings, the C runtime (`_Ios_base_dtor`, the buffer's mutex,
//! `uncaught_exception`, `operator new` and `operator delete`, `strlen`), the exception's own
//! constructors and destructor, and `_CxxThrowException`.
//!
//! Exceptions (ADR-0013): the nine functions whose `catch(...)` goes on run their exe try states
//! in `try_catch`, as their translations do. No caller writes a stream's exception mask but
//! `ios_base::_Init`, which writes 0, so the catch blocks' `setstate(badbit, true)` swallows every
//! exception in the game; with a mask set it would rethrow.
//!
//! No float maths.

use engine_core::cxx_exception::try_catch;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;

/// The `basic_ios` fields (see the module's words) and the input stream's count.
const STATE: u32 = 8;
const MASK: u32 = 0xc;
const FLAGS: u32 = 0x10;
const WIDTH: u32 = 0x18;
const LOCALE: u32 = 0x24;
const BUFFER: u32 = 0x28;
const TIE: u32 = 0x2c;
const FILL: u32 = 0x30;
const COUNT: u32 = 4;
/// The state bits and the end of file.
const EOFBIT: u32 = 1;
const FAILBIT: u32 = 2;
const BADBIT: u32 = 4;
const EOF: u32 = 0xffff_ffff;
/// The class bits of white space in the `ctype<char>` table (`space | blank`), the table's
/// place in the facet, and the facet's `widen` slot.
const SPACE_CLASS: u16 = 0x48;
const CTYPE_TABLE: u32 = 0x10;
const WIDEN_SLOT: u32 = 0x18;
/// The `adjustfield` bits of the format flags and their `left` value; `skipws` and `unitbuf`.
const ADJUSTFIELD: u32 = 0x1c0;
const LEFT: u32 = 0x40;
const SKIPWS: u32 = 1;
const UNITBUF: u32 = 2;
/// The stream buffer's slots: `xsputn` and `sync`.
const XSPUTN_SLOT: u32 = 0x20;
const SYNC_SLOT: u32 = 0x30;
/// The longest string (`max_size() - 1` of the string's allocator, the exe's "maximum or 1"
/// tests folded).
const LONGEST: u32 = 0xffff_fffe;

/// `operator new` and `operator delete` (cdecl, one word).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `_CxxThrowException` (two words: the object and the throw information).
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `ios_base::_Ios_base_dtor` (cdecl, one word), the stream registration of `basic_ios::init`
/// (`00ec31b3`, cdecl, one word), `locale::_Init` (`00ec36a6`) and the global locale
/// (`00ec34d4`).
const IOS_BASE_DTOR: u32 = 0x00ec_3205;
const ADD_STANDARD_STREAM: u32 = 0x00ec_31b3;
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
/// The stream buffer's mutex (thiscall, at the buffer's `+4`) and `uncaught_exception()`.
const MUTEX_LOCK: u32 = 0x00ec_3277;
const MUTEX_UNLOCK: u32 = 0x00ec_3280;
const UNCAUGHT_EXCEPTION: u32 = 0x00ec_3241;
/// `strlen` (cdecl) and `_invalid_parameter_noinfo`.
const STRLEN: u32 = 0x00ec_6130;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `std::exception`'s constructor, copy constructor and destructor (thiscall).
const EXCEPTION_CTOR: u32 = 0x00ec_78e0;
const EXCEPTION_COPY: u32 = 0x00ec_7944;
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;
/// The string's constructor from a C string, copy constructor, `_Tidy(built, 0)`,
/// `assign(string, offset, count)`, `erase(offset, count)` and `append(count, character)`
/// (thiscall), its `npos`, and the compare of a range of `this` with characters
/// (`00ac6100`, thiscall: offset, count, characters, length).
const STRING_FROM_C: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_ERASE: u32 = 0x0044_a690;
const STRING_APPEND_FILL: u32 = 0x00aa_deb0;
const STRING_NPOS: u32 = 0x0101_73f0;
const STRING_COMPARE_RANGE: u32 = 0x00ac_6100;
/// The stream buffers and the locale (thiscall unless said): `sputc`, `sgetc`, `sbumpc`,
/// `snextc`, `ios_base::getloc` (one word: the locale it fills), `use_facet<ctype<char>>`
/// (cdecl: the locale), the locale's release, `facet::_Incref`, the string buffer's
/// constructor (the string, the mode) and `_Tidy`, the stream buffer's destructor, the file
/// buffer's base constructor, `_Init(file, mode)`, `open(name, mode, protection)` and `close`.
const SPUTC: u32 = 0x00ac_e8c0;
const SGETC: u32 = 0x00ac_a9f0;
const SBUMPC: u32 = 0x00ac_e860;
const SNEXTC: u32 = 0x00ac_e7d0;
const GETLOC: u32 = 0x00ac_e750;
const USE_CTYPE: u32 = 0x00ad_38d0;
const LOCALE_RELEASE: u32 = 0x00ac_b720;
const FACET_INCREF: u32 = 0x00ac_e790;
const STRINGBUF_CONSTRUCT: u32 = 0x00ac_f900;
const STRINGBUF_TIDY: u32 = 0x00ac_f9e0;
const STREAMBUF_DESTROY: u32 = 0x00ac_b6b0;
const FILEBUF_BASE: u32 = 0x00ad_0630;
const FILEBUF_INIT: u32 = 0x00ac_fc10;
const FILEBUF_OPEN: u32 = 0x00ac_fab0;
const FILEBUF_CLOSE: u32 = 0x00ac_fb90;
/// The file buffer's "a file is open" byte.
const FILEBUF_OPEN_FLAG: u32 = 0x48;

/// The vtables (`.rdata`, RTTI names): `ios_base`, `basic_ios<char>`, `runtime_error`,
/// `ios_base::failure`, `basic_istream<char>`, `basic_ostream<char>`, `basic_istringstream`,
/// `basic_ifstream`, `basic_ofstream`, `basic_stringbuf`, `basic_filebuf`; and the virtual-base
/// tables of the three streams.
const VTABLE_IOS_BASE: u32 = 0x010a_2f9c;
const VTABLE_BASIC_IOS: u32 = 0x010a_2fa4;
const VTABLE_RUNTIME_ERROR: u32 = 0x010a_307c;
const VTABLE_FAILURE: u32 = 0x010a_3070;
const VTABLE_ISTREAM: u32 = 0x010a_30a8;
const VTABLE_OSTREAM: u32 = 0x010a_318c;
const VTABLE_ISTRINGSTREAM: u32 = 0x010a_30a0;
const VTABLE_IFSTREAM: u32 = 0x010a_3174;
const VTABLE_OFSTREAM: u32 = 0x010a_3184;
const VTABLE_STRINGBUF: u32 = 0x010a_30c0;
const VTABLE_FILEBUF: u32 = 0x010a_3138;
const VBTABLE_ISTRINGSTREAM: u32 = 0x010a_30b4;
const VBTABLE_IFSTREAM: u32 = 0x010a_3178;
const VBTABLE_OFSTREAM: u32 = 0x010a_3198;
/// `ios_base::failure`'s throw information and the three messages (`"ios_base::badbit set"`,
/// `"ios_base::failbit set"`, `"ios_base::eofbit set"`).
const FAILURE_THROW_INFO: u32 = 0x0116_c3a4;
const MESSAGE_BADBIT: u32 = 0x010a_3084;
const MESSAGE_FAILBIT: u32 = 0x010a_3054;
const MESSAGE_EOFBIT: u32 = 0x010a_303c;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ac_9c30, ios_base_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_9c70, istringstream_complete_destructor(Ptr)),
        entry!(0x00ac_9cb0, ifstream_complete_destructor(Ptr)),
        entry!(0x00ac_9d60, ofstream_complete_destructor(Ptr)),
        entry!(0x00ac_9da0, compare_string(Ptr, Ptr) -> u32),
        entry!(0x00ac_9df0, put(Ptr, u32) -> Ptr),
        entry!(0x00ac_9ff0, clear(Ptr, u32, u32)),
        entry!(0x00ac_a1e0, runtime_error_what(Ptr) -> u32),
        entry!(0x00ac_a220, runtime_error_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_a270, runtime_error_copy(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_a300, failure_destructor(Ptr)),
        entry!(0x00ac_a340, failure_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_a390, failure_copy(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_a3c0, flush(Ptr) -> Ptr),
        entry!(0x00ac_a4b0, basic_ios_destructor(Ptr)),
        entry!(0x00ac_a4e0, setstate(Ptr, u32, u32)),
        entry!(0x00ac_a560, get_char(Ptr) -> u32),
        entry!(0x00ac_a780, sentry_destructor(Ptr)),
        entry!(0x00ac_a7a0, peek(Ptr) -> u32),
        entry!(0x00ac_a9a0, sentry_base_destructor(Ptr)),
        entry!(0x00ac_b4d0, istringstream_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_b5f0, istream_destructor(Ptr)),
        entry!(0x00ac_b610, istringstream_destructor(Ptr)),
        entry!(0x00ac_c6c0, ifstream_construct(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_c8c0, ifstream_destructor(Ptr)),
        entry!(0x00ac_dc90, ofstream_construct(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_de90, ostream_destructor(Ptr)),
        entry!(0x00ac_deb0, ofstream_destructor(Ptr)),
        entry!(0x00ac_df60, ostream_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_dfa0, basic_ios_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_dff0, istream_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_e060, istringstream_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_e150, ifstream_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_e260, ofstream_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_e2d0, ostream_complete_destructor(Ptr)),
        entry!(0x00ac_e330, istream_complete_destructor(Ptr)),
        entry!(0x00ac_e390, ipfx(Ptr, u32) -> u8),
        entry!(0x00ad_0210, ostream_sentry(Ptr, Ptr) -> Ptr),
        entry!(0x00ad_02f0, ostream_sentry_destructor(Ptr)),
        entry!(0x00ad_03e0, osfx(Ptr)),
        entry!(0x00ad_0470, basic_ios_init(Ptr, u32, u32)),
        entry!(0x00ad_0550, ios_base_init(Ptr)),
        entry!(0x00ad_2fa0, sentry_base(Ptr, Ptr) -> Ptr),
        entry!(0x00ad_30c0, widen(Ptr, u32) -> u32),
        entry!(0x00ad_43a0, extract_word(u32, u32) -> u32),
        entry!(0x00ad_47f0, write_text(u32, u32) -> u32),
        entry!(0x00ad_4ba0, write_string(u32, u32) -> u32),
        entry!(0x00ad_5770, getline(u32, u32, u32) -> u32),
    ]
}

/// The `basic_ios` of a stream with a virtual base: `this + [[this] + 4]`.
fn ios_of(e: &Engine, stream: u32) -> u32 {
    let vbtable = e.mem.u32(stream);
    stream.wrapping_add(e.mem.u32(vbtable.wrapping_add(4)))
}

/// A string's characters: inline at `+4` while its capacity (`+0x18`) is below 0x10, else the
/// pointer at `+4`.
fn string_chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(0x18)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// The `basic_ios` destructor the exe inlines: the `ios_base` vtable (over the `basic_ios` one)
/// and `_Ios_base_dtor`.
fn destroy_ios(e: &mut Engine, ios: u32) {
    e.mem.set_u32(ios, VTABLE_IOS_BASE);
    e.call(IOS_BASE_DTOR, &args![ios]);
}

/// The deleting destructors' free: with flag bit 0, `operator delete(object)`.
fn free_with_flag(e: &mut Engine, flags: u32, object: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![object]);
    }
}

/// `clear(state | bit)`, plus `badbit` without a buffer, on `ios` (the exe's inlined
/// `setstate(bit)` of a constant bit).
fn set_bit(e: &mut Engine, ios: u32, bit: u32) {
    let mut state = e.mem.u32(ios + STATE) | bit;
    if e.mem.u32(ios + BUFFER) == 0 {
        state |= BADBIT;
    }
    typed_call!(FAMILY, 0x00ac_9ff0, clear(e, Ptr::new(ios), state, 0));
}

/// `state` to the `basic_ios` of `stream` ([`setstate`]).
fn stream_setstate(e: &mut Engine, stream: u32, state: u32) {
    let ios = ios_of(e, stream);
    typed_call!(FAMILY, 0x00ac_a4e0, setstate(e, Ptr::new(ios), state, 0));
}

/// The stream functions' `catch(...)` block: `setstate(badbit, true)` on the stream's
/// `basic_ios`, which rethrows when the exception mask has a bit of the new state.
fn catch_block(e: &mut Engine, stream: u32) {
    let ios = ios_of(e, stream);
    typed_call!(FAMILY, 0x00ac_a4e0, setstate(e, Ptr::new(ios), BADBIT, 1));
}

/// The stream's `ctype<char>` facet, through a locale local of the 4 bytes at `local`.
fn ctype_facet(e: &mut Engine, ios: u32, local: u32) -> u32 {
    let locale = e.call(GETLOC, &args![ios, local]).u32();
    let facet = e.call(USE_CTYPE, &args![locale]).u32();
    e.call(LOCALE_RELEASE, &args![local]);
    facet
}

/// Whether `character` is white space by the facet's table.
fn is_space(e: &Engine, facet: u32, character: u32) -> bool {
    let table = e.mem.u32(facet.wrapping_add(CTYPE_TABLE));
    e.mem.u16(table.wrapping_add((character & 0xff) * 2)) & SPACE_CLASS != 0
}

/// The stream's buffer.
fn buffer_of(e: &Engine, stream: u32) -> u32 {
    e.mem.u32(ios_of(e, stream) + BUFFER)
}

// Typed from 00ac9c30
/// `ios_base`'s scalar deleting destructor (thiscall, one word): the `ios_base` vtable,
/// `_Ios_base_dtor`, and with flag bit 0 `this` freed. Returns `this`.
pub fn ios_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_IOS_BASE);
    e.call(IOS_BASE_DTOR, &args![this]);
    free_with_flag(e, flags, this.addr());
    this
}

// Typed from 00ac9c70
/// The `istringstream`'s destructor at its virtual base `0x50` above `this`: the stream's
/// destructor ([`istringstream_destructor`]) there, then the `basic_ios` there.
pub fn istringstream_complete_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr() + 0x50;
    typed_call!(
        FAMILY,
        0x00ac_b610,
        istringstream_destructor(e, Ptr::new(at))
    );
    destroy_ios(e, at);
}

// Typed from 00ac9cb0
/// The `ifstream`'s destructor at its virtual base `0x58` above `this` (see
/// [`istringstream_complete_destructor`], with [`ifstream_destructor`]).
pub fn ifstream_complete_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr() + 0x58;
    typed_call!(FAMILY, 0x00ac_c8c0, ifstream_destructor(e, Ptr::new(at)));
    destroy_ios(e, at);
}

// Typed from 00ac9d60
/// The `ofstream`'s destructor at its virtual base `0x54` above `this` (see
/// [`istringstream_complete_destructor`], with [`ofstream_destructor`]).
pub fn ofstream_complete_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr() + 0x54;
    typed_call!(FAMILY, 0x00ac_deb0, ofstream_destructor(e, Ptr::new(at)));
    destroy_ios(e, at);
}

// Typed from 00ac9da0
/// The string compare the map names `std::getline` (thiscall, one word: the other string):
/// `00ac6100` on `this` with `(0, this's length, the other's characters, the other's length)`,
/// its answer.
pub fn compare_string(e: &mut Engine, this: Ptr, string: Ptr) -> u32 {
    let other = string.addr();
    let length = e.mem.u32(other + 0x14);
    let characters = string_chars(e, other);
    let own = e.mem.u32(this.addr() + 0x14);
    e.call(
        STRING_COMPARE_RANGE,
        &args![this, 0u32, own, characters, length],
    )
    .u32()
}

// Typed from 00ac9df0
/// `basic_ostream<char>::put(ch)` (thiscall, one word): under an output sentry, the character
/// byte through `sputc`, an end of file being `badbit`; a bad sentry is `badbit`. A C++
/// exception while writing goes to the catch block. The state goes to the stream, the stream
/// flushes as asked unless an exception is in flight, and the sentry goes. Returns `this`.
pub fn put(e: &mut Engine, this: Ptr, character: u32) -> Ptr {
    let stream = this.addr();
    e.with_stack(8, |e, sentry| {
        let mut state = 0u32;
        typed_call!(FAMILY, 0x00ad_0210, ostream_sentry(e, sentry, this));
        if e.mem.u8(sentry.addr() + 4) == 0 {
            state |= BADBIT;
        } else {
            try_catch(
                e,
                |e| {
                    let buffer = buffer_of(e, stream);
                    if e.call(SPUTC, &args![buffer, character & 0xff]).u32() == EOF {
                        state |= BADBIT;
                    }
                },
                |e, _| catch_block(e, stream),
            );
        }
        finish_output(e, stream, sentry.addr(), state);
    });
    this
}

/// The output functions' tail: the state to the stream, `_Osfx` unless an exception is in
/// flight, and the sentry's shared destructor.
fn finish_output(e: &mut Engine, stream: u32, sentry: u32, state: u32) {
    stream_setstate(e, stream, state);
    if !e.call(UNCAUGHT_EXCEPTION, &args![]).bool() {
        let owner = e.mem.u32(sentry);
        typed_call!(FAMILY, 0x00ad_03e0, osfx(e, Ptr::new(owner)));
    }
    typed_call!(
        FAMILY,
        0x00ac_a9a0,
        sentry_base_destructor(e, Ptr::new(sentry))
    );
}

/// The throw of [`clear`]: the message string (0x1c bytes) and the `ios_base::failure` (0x28
/// bytes, its string at `+0xc`) built on the stack, the failure thrown; after the throw (which
/// does not return in the game) the message string is destroyed.
fn throw_failure(e: &mut Engine, message: u32) {
    e.with_stack(0x44, |e, frame| {
        let string = frame.addr();
        let object = string + 0x1c;
        e.call(STRING_FROM_C, &args![string, message]);
        e.call(EXCEPTION_CTOR, &args![object]);
        e.mem.set_u32(object, VTABLE_RUNTIME_ERROR);
        e.call(STRING_COPY, &args![object + 0xc, string]);
        e.mem.set_u32(object, VTABLE_FAILURE);
        e.call(CXX_THROW_EXCEPTION, &args![object, FAILURE_THROW_INFO]);
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
    });
}

// Typed from 00ac9ff0
/// `ios_base::clear(state, reraise)` (thiscall, two words): stores `state & 0x17`; with a bit in
/// common with the exception mask it rethrows when the `reraise` byte is set
/// (`_CxxThrowException(0, 0)`), else throws an `ios_base::failure` naming `badbit`, `failbit` or
/// `eofbit`, the first of them in common. The throws do not return in the game.
pub fn clear(e: &mut Engine, this: Ptr, state: u32, reraise: u32) {
    let ios = this.addr();
    let state = state & 0x17;
    e.mem.set_u32(ios + STATE, state);
    let raised = state & e.mem.u32(ios + MASK);
    if raised == 0 {
        return;
    }
    if reraise.to_le_bytes()[0] != 0 {
        e.call(CXX_THROW_EXCEPTION, &args![0u32, 0u32]);
    } else if raised & BADBIT != 0 {
        throw_failure(e, MESSAGE_BADBIT);
    } else if raised & FAILBIT != 0 {
        throw_failure(e, MESSAGE_FAILBIT);
    } else {
        throw_failure(e, MESSAGE_EOFBIT);
    }
}

// Typed from 00aca1e0
/// `runtime_error::what()` (thiscall): the characters of the message string at `+0xc`.
pub fn runtime_error_what(e: &mut Engine, this: Ptr) -> u32 {
    string_chars(e, this.addr() + 0xc)
}

// Typed from 00aca220
/// `runtime_error`'s scalar deleting destructor (thiscall, one word): its vtable, the message
/// string destroyed (`_Tidy(1, 0)`), `exception::~exception`, and with flag bit 0 `this`
/// freed. Returns `this`.
pub fn runtime_error_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE_RUNTIME_ERROR);
    e.call(STRING_TIDY, &args![object + 0xc, 1u32, 0u32]);
    e.call(EXCEPTION_DTOR, &args![object]);
    free_with_flag(e, flags, object);
    this
}

// Typed from 00aca270
/// `runtime_error`'s copy constructor (thiscall, one word: the source): the `exception` part
/// copied, its vtable, the message string made empty (`_Tidy(0, 0)`) and given the source's
/// (`assign(source's, 0, npos)`). Returns `this`.
pub fn runtime_error_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let object = this.addr();
    e.call(EXCEPTION_COPY, &args![object, source]);
    e.mem.set_u32(object, VTABLE_RUNTIME_ERROR);
    e.call(STRING_TIDY, &args![object + 0xc, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![object + 0xc, source.addr() + 0xc, 0u32, npos],
    );
    this
}

/// `ios_base::failure`'s destructor body: down to `runtime_error`'s vtable, the message string
/// destroyed and `exception::~exception`.
fn destroy_failure(e: &mut Engine, object: u32) {
    e.mem.set_u32(object, VTABLE_RUNTIME_ERROR);
    e.call(STRING_TIDY, &args![object + 0xc, 1u32, 0u32]);
    e.call(EXCEPTION_DTOR, &args![object]);
}

// Typed from 00aca300
/// `ios_base::failure`'s destructor (thiscall).
pub fn failure_destructor(e: &mut Engine, this: Ptr) {
    destroy_failure(e, this.addr());
}

// Typed from 00aca340
/// `ios_base::failure`'s scalar deleting destructor (thiscall, one word): the destructor, then
/// with flag bit 0 `this` freed. Returns `this`.
pub fn failure_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_failure(e, this.addr());
    free_with_flag(e, flags, this.addr());
    this
}

// Typed from 00aca390
/// `ios_base::failure`'s copy constructor (thiscall, one word): the `runtime_error` copy
/// ([`runtime_error_copy`]), then its own vtable. Returns `this`.
pub fn failure_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ac_a270, runtime_error_copy(e, this, source));
    e.mem.set_u32(this.addr(), VTABLE_FAILURE);
    this
}

// Typed from 00aca3c0
/// `basic_ostream<char>::flush()` (thiscall): with neither `failbit` nor `badbit`, the stream
/// buffer's `sync` (the buffer not checked for null), -1 being `badbit`; the state (0 or
/// `badbit`) goes to [`setstate`]. Returns `this`.
pub fn flush(e: &mut Engine, this: Ptr) -> Ptr {
    let stream = this.addr();
    let mut state = 0u32;
    let ios = ios_of(e, stream);
    if e.mem.u32(ios + STATE) & (FAILBIT | BADBIT) == 0 {
        let buffer = e.mem.u32(ios + BUFFER);
        if e.vcall(buffer, SYNC_SLOT, &args![]).u32() == EOF {
            state = BADBIT;
        }
    }
    stream_setstate(e, stream, state);
    this
}

// Typed from 00aca4b0
/// `basic_ios<char>`'s destructor (thiscall): the vtables and `_Ios_base_dtor`.
pub fn basic_ios_destructor(e: &mut Engine, this: Ptr) {
    destroy_ios(e, this.addr());
}

// Typed from 00aca4e0
/// `basic_ios::setstate(state, reraise)` (thiscall, two words): a nonzero `state` goes to
/// [`clear`] with the state there, plus `badbit` without a buffer, and the `reraise` byte.
pub fn setstate(e: &mut Engine, this: Ptr, state: u32, reraise: u32) {
    if state == 0 {
        return;
    }
    let ios = this.addr();
    let mut state = e.mem.u32(ios + STATE) | state;
    if e.mem.u32(ios + BUFFER) == 0 {
        state |= BADBIT;
    }
    typed_call!(FAMILY, 0x00ac_9ff0, clear(e, this, state, reraise & 0xff));
}

/// The single-character input `get` and `peek` share: the count cleared, an input sentry with
/// `_Ipfx(noskip)`; a bad sentry answers -1, a good one `read_char`'s character and state bits from
/// the buffer (a C++ exception there goes to the catch block, the answer staying 0). The state
/// goes to the stream and the sentry goes.
fn get_character(
    e: &mut Engine,
    this: Ptr,
    read_char: fn(&mut Engine, u32, u32) -> (u32, u32),
) -> u32 {
    let stream = this.addr();
    e.with_stack(8, |e, sentry| {
        let mut state = 0u32;
        let mut result = 0u32;
        e.mem.set_u32(stream + COUNT, 0);
        if input_sentry(e, sentry.addr(), stream, 1) {
            try_catch(
                e,
                |e| {
                    let buffer = buffer_of(e, stream);
                    let (character, bits) = read_char(e, stream, buffer);
                    state |= bits;
                    result = character;
                },
                |e, _| catch_block(e, stream),
            );
        } else {
            result = EOF;
        }
        stream_setstate(e, stream, state);
        typed_call!(FAMILY, 0x00ac_a9a0, sentry_base_destructor(e, sentry));
        result
    })
}

/// The input sentry the exe inlines: the shared part ([`sentry_base`]) and its "good" byte from
/// [`ipfx`] with `noskip`.
fn input_sentry(e: &mut Engine, sentry: u32, stream: u32, noskip: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00ad_2fa0,
        sentry_base(e, Ptr::new(sentry), Ptr::new(stream))
    );
    let owner = e.mem.u32(sentry);
    let good = typed_call!(FAMILY, 0x00ac_e390, ipfx(e, Ptr::new(owner), noskip));
    e.mem.set_u8(sentry + 4, good);
    good != 0
}

// Typed from 00aca560
/// `basic_istream<char>::get()` (thiscall): a character taken (`sbumpc`) and counted; an end of
/// file sets `eofbit | failbit`. Returns the character, or -1.
pub fn get_char(e: &mut Engine, this: Ptr) -> u32 {
    get_character(e, this, |e, stream, buffer| {
        let character = e.call(SBUMPC, &args![buffer]).u32();
        if character == EOF {
            (character, EOFBIT | FAILBIT)
        } else {
            let count = e.mem.u32(stream + COUNT).wrapping_add(1);
            e.mem.set_u32(stream + COUNT, count);
            (character, 0)
        }
    })
}

// Typed from 00aca780
/// A sentry's destructor that is only the shared one ([`sentry_base_destructor`]).
pub fn sentry_destructor(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00ac_a9a0, sentry_base_destructor(e, this));
}

// Typed from 00aca7a0
/// `basic_istream<char>::peek()` (thiscall): the next character (`sgetc`); an end of file sets
/// `eofbit`. Returns the character, or -1.
pub fn peek(e: &mut Engine, this: Ptr) -> u32 {
    get_character(e, this, |e, _, buffer| {
        let character = e.call(SGETC, &args![buffer]).u32();
        (character, u32::from(character == EOF))
    })
}

// Typed from 00aca9a0
/// The stream sentry's shared destructor (thiscall; the sentry's word is its stream): the
/// buffer's mutex unlocked when there is a buffer.
pub fn sentry_base_destructor(e: &mut Engine, this: Ptr) {
    let stream = e.mem.u32(this.addr());
    let buffer = buffer_of(e, stream);
    if buffer != 0 {
        e.call(MUTEX_UNLOCK, &args![buffer.wrapping_add(4)]);
    }
}

// Typed from 00acb4d0
/// `basic_istringstream<char>(string, mode)` (thiscall, three words: the string, the open mode
/// and the "construct the virtual base" flag). With the flag, the virtual-base table and the
/// `basic_ios` vtable at `+0x50`. The `istream` vtable at the virtual base, the count cleared,
/// the `basic_ios` initialised with the buffer at `+8` ([`basic_ios_init`]), the stream's own
/// vtable, and the string buffer made from the string with the mode plus `in`. Returns `this`.
pub fn istringstream_construct(
    e: &mut Engine,
    this: Ptr,
    string: u32,
    mode: u32,
    construct_base: u32,
) -> Ptr {
    let stream = this.addr();
    if construct_base != 0 {
        e.mem.set_u32(stream, VBTABLE_ISTRINGSTREAM);
        e.mem.set_u32(stream + 0x50, VTABLE_BASIC_IOS);
    }
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_ISTREAM);
    e.mem.set_u32(stream + COUNT, 0);
    let ios = ios_of(e, stream);
    typed_call!(
        FAMILY,
        0x00ad_0470,
        basic_ios_init(e, Ptr::new(ios), stream + 8, 0)
    );
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_ISTRINGSTREAM);
    e.call(STRINGBUF_CONSTRUCT, &args![stream + 8, string, mode | 1]);
    this
}

// Typed from 00acb5f0
/// `basic_istream<char>`'s destructor at its virtual base (the stream 8 bytes below `this`):
/// the `istream` vtable at the virtual base.
pub fn istream_destructor(e: &mut Engine, this: Ptr) {
    let ios = ios_of(e, this.addr().wrapping_sub(8));
    e.mem.set_u32(ios, VTABLE_ISTREAM);
}

// Typed from 00acb610
/// `basic_istringstream<char>`'s destructor at its virtual base (the stream 0x50 bytes below
/// `this`): its vtable, the string buffer's (at `this - 0x48`), the buffer's storage freed and
/// the stream buffer destroyed, then the `istream` vtable.
pub fn istringstream_destructor(e: &mut Engine, this: Ptr) {
    let buffer = this.addr().wrapping_sub(0x48);
    let stream = buffer.wrapping_sub(8);
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_ISTRINGSTREAM);
    e.mem.set_u32(buffer, VTABLE_STRINGBUF);
    e.call(STRINGBUF_TIDY, &args![buffer]);
    e.call(STREAMBUF_DESTROY, &args![buffer]);
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_ISTREAM);
}

/// The file streams' constructor: with the flag the virtual-base table `vbtable` and the
/// `basic_ios` vtable at `ios_at`; the `base_vtable` at the virtual base; for an input stream
/// (`count`) the count cleared; the `basic_ios` initialised with the file buffer at `buffer_at`,
/// the stream's own vtable, the file buffer made (base, vtable, `_Init(0, 0)`) and the name
/// opened with the mode plus `mode_bit`; a failed open sets `failbit`.
struct FileStream {
    vbtable: u32,
    ios_at: u32,
    base_vtable: u32,
    vtable: u32,
    buffer_at: u32,
    mode_bit: u32,
    count: bool,
}

fn construct_file_stream(
    e: &mut Engine,
    stream: u32,
    shape: &FileStream,
    name: u32,
    mode: u32,
    protection: u32,
    construct_base: u32,
) {
    if construct_base != 0 {
        e.mem.set_u32(stream, shape.vbtable);
        e.mem.set_u32(stream + shape.ios_at, VTABLE_BASIC_IOS);
    }
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, shape.base_vtable);
    if shape.count {
        e.mem.set_u32(stream + COUNT, 0);
    }
    let buffer = stream + shape.buffer_at;
    let ios = ios_of(e, stream);
    typed_call!(
        FAMILY,
        0x00ad_0470,
        basic_ios_init(e, Ptr::new(ios), buffer, 0)
    );
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, shape.vtable);
    e.call(FILEBUF_BASE, &args![buffer]);
    e.mem.set_u32(buffer, VTABLE_FILEBUF);
    e.call(FILEBUF_INIT, &args![buffer, 0u32, 0u32]);
    let opened = e
        .call(
            FILEBUF_OPEN,
            &args![buffer, name, mode | shape.mode_bit, protection],
        )
        .u32();
    if opened == 0 {
        let ios = ios_of(e, stream);
        set_bit(e, ios, FAILBIT);
    }
}

/// The file streams' destructor at the virtual base: the stream's vtable, the file buffer's,
/// an open file closed, the stream buffer destroyed, then the base stream's vtable.
fn destroy_file_stream(e: &mut Engine, stream: u32, buffer: u32, vtable: u32, base_vtable: u32) {
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, vtable);
    e.mem.set_u32(buffer, VTABLE_FILEBUF);
    if e.mem.u8(buffer + FILEBUF_OPEN_FLAG) != 0 {
        e.call(FILEBUF_CLOSE, &args![buffer]);
    }
    e.call(STREAMBUF_DESTROY, &args![buffer]);
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, base_vtable);
}

// Typed from 00acc6c0
/// `basic_ifstream<char>(name, mode, protection)` (thiscall, four words, the last the
/// "construct the virtual base" flag): the virtual base at `+0x58`, the file buffer at `+8`, the
/// mode plus `in`. Returns `this`.
pub fn ifstream_construct(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    mode: u32,
    protection: u32,
    construct_base: u32,
) -> Ptr {
    let shape = FileStream {
        vbtable: VBTABLE_IFSTREAM,
        ios_at: 0x58,
        base_vtable: VTABLE_ISTREAM,
        vtable: VTABLE_IFSTREAM,
        buffer_at: 8,
        mode_bit: 1,
        count: true,
    };
    construct_file_stream(
        e,
        this.addr(),
        &shape,
        name,
        mode,
        protection,
        construct_base,
    );
    this
}

// Typed from 00acc8c0
/// `basic_ifstream<char>`'s destructor at its virtual base (the stream 0x58 bytes below
/// `this`, its file buffer at `this - 0x50`).
pub fn ifstream_destructor(e: &mut Engine, this: Ptr) {
    let buffer = this.addr().wrapping_sub(0x50);
    destroy_file_stream(
        e,
        buffer.wrapping_sub(8),
        buffer,
        VTABLE_IFSTREAM,
        VTABLE_ISTREAM,
    );
}

// Typed from 00acdc90
/// `basic_ofstream<char>(name, mode, protection)` (thiscall, four words, the last the
/// "construct the virtual base" flag): the virtual base at `+0x54`, the file buffer at `+4`, the
/// mode plus `out`. Returns `this`.
pub fn ofstream_construct(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    mode: u32,
    protection: u32,
    construct_base: u32,
) -> Ptr {
    let shape = FileStream {
        vbtable: VBTABLE_OFSTREAM,
        ios_at: 0x54,
        base_vtable: VTABLE_OSTREAM,
        vtable: VTABLE_OFSTREAM,
        buffer_at: 4,
        mode_bit: 2,
        count: false,
    };
    construct_file_stream(
        e,
        this.addr(),
        &shape,
        name,
        mode,
        protection,
        construct_base,
    );
    this
}

// Typed from 00acde90
/// `basic_ostream<char>`'s destructor at its virtual base (the stream 4 bytes below `this`):
/// the `ostream` vtable at the virtual base.
pub fn ostream_destructor(e: &mut Engine, this: Ptr) {
    let ios = ios_of(e, this.addr().wrapping_sub(4));
    e.mem.set_u32(ios, VTABLE_OSTREAM);
}

// Typed from 00acdeb0
/// `basic_ofstream<char>`'s destructor at its virtual base (the stream 0x54 bytes below
/// `this`, its file buffer at `this - 0x50`).
pub fn ofstream_destructor(e: &mut Engine, this: Ptr) {
    let buffer = this.addr().wrapping_sub(0x50);
    destroy_file_stream(
        e,
        buffer.wrapping_sub(4),
        buffer,
        VTABLE_OFSTREAM,
        VTABLE_OSTREAM,
    );
}

// Typed from 00acdf60
/// The `ostream`'s deleting destructor through its base 4 bytes in (thiscall, one word): the
/// object at `this - 4` destroyed ([`ostream_complete_destructor`]) and freed with flag bit 0.
/// Returns the object.
pub fn ostream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr().wrapping_sub(4);
    typed_call!(
        FAMILY,
        0x00ac_e2d0,
        ostream_complete_destructor(e, Ptr::new(object))
    );
    free_with_flag(e, flags, object);
    Ptr::new(object)
}

// Typed from 00acdfa0
/// `basic_ios<char>`'s scalar deleting destructor (thiscall, one word): the destructor, then
/// with flag bit 0 `this` freed. Returns `this`.
pub fn basic_ios_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_ios(e, this.addr());
    free_with_flag(e, flags, this.addr());
    this
}

// Typed from 00acdff0
/// The `istream`'s deleting destructor through its base 8 bytes in (thiscall, one word): the
/// object at `this - 8` destroyed ([`istream_complete_destructor`]) and freed with flag bit 0.
/// Returns the object.
pub fn istream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr().wrapping_sub(8);
    typed_call!(
        FAMILY,
        0x00ac_e330,
        istream_complete_destructor(e, Ptr::new(object))
    );
    free_with_flag(e, flags, object);
    Ptr::new(object)
}

/// A stream's deleting destructor at its virtual base `offset` into the object: the `basic_ios`
/// destroyed after the stream's own destructor (run by the caller), the object freed with flag
/// bit 0. Returns the object.
fn delete_at_base(e: &mut Engine, this: Ptr, flags: u32, offset: u32) -> Ptr {
    destroy_ios(e, this.addr());
    let object = this.addr().wrapping_sub(offset);
    free_with_flag(e, flags, object);
    Ptr::new(object)
}

// Typed from 00ace060
/// `basic_istringstream<char>`'s deleting destructor at its virtual base (thiscall, one word;
/// the object starts 0x50 below `this`): [`istringstream_destructor`], the `basic_ios`
/// destructor, the object freed with flag bit 0. Returns the object.
pub fn istringstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ac_b610, istringstream_destructor(e, this));
    delete_at_base(e, this, flags, 0x50)
}

// Typed from 00ace150
/// `basic_ifstream<char>`'s deleting destructor at its virtual base (the object starts 0x58
/// below `this`; see [`istringstream_deleting_destructor`], with [`ifstream_destructor`]).
pub fn ifstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ac_c8c0, ifstream_destructor(e, this));
    delete_at_base(e, this, flags, 0x58)
}

// Typed from 00ace260
/// `basic_ofstream<char>`'s deleting destructor at its virtual base (the object starts 0x54
/// below `this`; see [`istringstream_deleting_destructor`], with [`ofstream_destructor`]).
pub fn ofstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ac_deb0, ofstream_destructor(e, this));
    delete_at_base(e, this, flags, 0x54)
}

// Typed from 00ace2d0
/// A `basic_ostream<char>`'s destructor with its `basic_ios` at `+4` (thiscall): the `ostream`
/// vtable at the virtual base (offset `[[this] + 4]`), then the `basic_ios` at `+4` destroyed.
pub fn ostream_complete_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr();
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_OSTREAM);
    destroy_ios(e, stream + 4);
}

// Typed from 00ace330
/// A `basic_istream<char>`'s destructor with its `basic_ios` at `+8` (thiscall): the `istream`
/// vtable at the virtual base, then the `basic_ios` at `+8` destroyed.
pub fn istream_complete_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr();
    let ios = ios_of(e, stream);
    e.mem.set_u32(ios, VTABLE_ISTREAM);
    destroy_ios(e, stream + 8);
}

// Typed from 00ace390
/// `basic_istream<char>::_Ipfx(noskip)` (thiscall, one word; answers `AL`). With a good state it
/// flushes the tied stream ([`flush`]); unless the `noskip` byte is set, with `skipws` it skips
/// white space by the locale's `ctype` facet (`sgetc`, then `snextc`), an end of file setting
/// `eofbit`. A state still good answers 1; otherwise `failbit` is set and it answers 0. A C++
/// exception while skipping goes to the catch block; one from the flush or the facet leaves.
pub fn ipfx(e: &mut Engine, this: Ptr, noskip: u32) -> u8 {
    let stream = this.addr();
    if e.mem.u32(ios_of(e, stream) + STATE) == 0 {
        let tie = e.mem.u32(ios_of(e, stream) + TIE);
        if tie != 0 {
            typed_call!(FAMILY, 0x00ac_a3c0, flush(e, Ptr::new(tie)));
        }
        if noskip.to_le_bytes()[0] == 0 && e.mem.u32(ios_of(e, stream) + FLAGS) & SKIPWS != 0 {
            let facet = e.with_stack(4, |e, local| {
                let ios = ios_of(e, stream);
                ctype_facet(e, ios, local.addr())
            });
            try_catch(
                e,
                |e| {
                    let mut character = e.call(SGETC, &args![buffer_of(e, stream)]).u32();
                    loop {
                        if character == EOF {
                            let ios = ios_of(e, stream);
                            set_bit(e, ios, EOFBIT);
                            break;
                        }
                        if !is_space(e, facet, character) {
                            break;
                        }
                        character = e.call(SNEXTC, &args![buffer_of(e, stream)]).u32();
                    }
                },
                |e, _| catch_block(e, stream),
            );
        }
        if e.mem.u32(ios_of(e, stream) + STATE) == 0 {
            return 1;
        }
    }
    let ios = ios_of(e, stream);
    set_bit(e, ios, FAILBIT);
    0
}

// Typed from 00ad0210
/// `basic_ostream<char>::sentry` (thiscall, one word: the stream): the shared part
/// ([`sentry_base`]); with a good state the tied stream flushed ([`flush`]); the byte at `+4`
/// says whether the state is good. Returns `this`.
pub fn ostream_sentry(e: &mut Engine, this: Ptr, stream: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ad_2fa0, sentry_base(e, this, stream));
    let stream = stream.addr();
    if e.mem.u32(ios_of(e, stream) + STATE) == 0 {
        let tie = e.mem.u32(ios_of(e, stream) + TIE);
        if tie != 0 {
            typed_call!(FAMILY, 0x00ac_a3c0, flush(e, Ptr::new(tie)));
        }
    }
    let good = e.mem.u32(ios_of(e, stream) + STATE) == 0;
    e.mem.set_u8(this.addr() + 4, u8::from(good));
    this
}

// Typed from 00ad02f0
/// `basic_ostream<char>::sentry`'s destructor (thiscall): unless `uncaught_exception()`, the
/// stream's [`osfx`]; then the shared destructor.
pub fn ostream_sentry_destructor(e: &mut Engine, this: Ptr) {
    if !e.call(UNCAUGHT_EXCEPTION, &args![]).bool() {
        let stream = e.mem.u32(this.addr());
        typed_call!(FAMILY, 0x00ad_03e0, osfx(e, Ptr::new(stream)));
    }
    typed_call!(FAMILY, 0x00ac_a9a0, sentry_base_destructor(e, this));
}

// Typed from 00ad03e0
/// `basic_ostream<char>::_Osfx()` (thiscall): with `unitbuf` the stream flushed ([`flush`]); a
/// C++ exception there is swallowed (`catch(...) {}`).
pub fn osfx(e: &mut Engine, this: Ptr) {
    try_catch(
        e,
        |e| {
            if e.mem.u32(ios_of(e, this.addr()) + FLAGS) & UNITBUF != 0 {
                typed_call!(FAMILY, 0x00ac_a3c0, flush(e, this));
            }
        },
        |_, _| {},
    );
}

// Typed from 00ad0470
/// `basic_ios::init(buffer, add_standard)` (thiscall, two words): the `ios_base` part
/// ([`ios_base_init`]), the buffer, no tied stream, the fill `widen(' ')` ([`widen`]); without a
/// buffer `badbit`. With the `add_standard` byte the stream is registered; otherwise `+4` is
/// cleared.
pub fn basic_ios_init(e: &mut Engine, this: Ptr, buffer: u32, add_standard: u32) {
    let ios = this.addr();
    typed_call!(FAMILY, 0x00ad_0550, ios_base_init(e, this));
    e.mem.set_u32(ios + BUFFER, buffer);
    e.mem.set_u32(ios + TIE, 0);
    let fill = typed_call!(FAMILY, 0x00ad_30c0, widen(e, this, 0x20));
    e.mem.set_u8(ios + FILL, fill.to_le_bytes()[0]);
    if e.mem.u32(ios + BUFFER) == 0 {
        set_bit(e, ios, BADBIT);
    }
    if add_standard.to_le_bytes()[0] != 0 {
        e.call(ADD_STANDARD_STREAM, &args![ios]);
    } else {
        e.mem.set_u32(ios + 4, 0);
    }
}

// Typed from 00ad0550
/// `ios_base::_Init` (thiscall): the locale holder, `+4` and the exception mask cleared, the
/// flags `skipws | dec` (0x201), the precision 6, the width and `+0x1c`, `+0x20` cleared,
/// `clear(0, 0)` ([`clear`]), and a new locale holder at `+0x24`: `operator new(4)` holding
/// `locale::_Init()`, the global locale given a reference; 0 when the allocation fails.
pub fn ios_base_init(e: &mut Engine, this: Ptr) {
    let ios = this.addr();
    e.mem.set_u32(ios + LOCALE, 0);
    e.mem.set_u32(ios + 4, 0);
    e.mem.set_u32(ios + MASK, 0);
    e.mem.set_u32(ios + FLAGS, 0x201);
    e.mem.set_u32(ios + 0x14, 6);
    e.mem.set_u32(ios + WIDTH, 0);
    e.mem.set_u32(ios + 0x1c, 0);
    e.mem.set_u32(ios + 0x20, 0);
    typed_call!(FAMILY, 0x00ac_9ff0, clear(e, this, 0, 0));
    let holder = e.call(OPERATOR_NEW, &args![4u32]).u32();
    if holder != 0 {
        let implementation = e.call(LOCALE_INIT, &args![]).u32();
        e.mem.set_u32(holder, implementation);
        let global = e.call(GLOBAL_LOCALE, &args![]).u32();
        e.call(FACET_INCREF, &args![global]);
    }
    e.mem.set_u32(ios + LOCALE, holder);
}

// Typed from 00ad2fa0
/// The stream sentry's shared constructor (thiscall, one word: the stream): the stream at `+0`
/// and, with a buffer, the buffer's mutex locked. Returns `this`.
pub fn sentry_base(e: &mut Engine, this: Ptr, stream: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), stream.addr());
    let buffer = buffer_of(e, stream.addr());
    if buffer != 0 {
        e.call(MUTEX_LOCK, &args![buffer.wrapping_add(4)]);
    }
    this
}

// Typed from 00ad30c0
/// `basic_ios::widen(ch)` (thiscall, one word; the map's `std::ios_base::eof`): the locale's
/// `ctype<char>` facet's `widen` (slot 0x18) of the character byte.
pub fn widen(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.with_stack(4, |e, local| {
        let facet = ctype_facet(e, this.addr(), local.addr());
        e.vcall(facet, WIDEN_SLOT, &args![character & 0xff]).u32()
    })
}

// Typed from 00ad43a0
/// `operator>>(istream &, string &)` (cdecl: the stream and the string). With a good input
/// sentry (skipping white space) it takes the `ctype` facet, empties the string and appends
/// characters up to the width (when positive and below the longest string, else the longest)
/// until an end of file (`eofbit`) or white space. The width is cleared, nothing read is
/// `failbit`, the state goes to the stream and the sentry goes. A C++ exception while reading
/// goes to the catch block. Returns the stream.
pub fn extract_word(e: &mut Engine, stream: u32, string: u32) -> u32 {
    e.with_stack(0xc, |e, frame| {
        // The sentry at +0 (8 bytes), the locale local at +8.
        let sentry = frame.addr();
        let mut state = 0u32;
        let mut changed = false;
        if input_sentry(e, sentry, stream, 0) {
            let ios = ios_of(e, stream);
            let facet = ctype_facet(e, ios, sentry + 8);
            e.call(STRING_ERASE, &args![string, 0u32, 0xffff_ffffu32]);
            try_catch(
                e,
                |e| {
                    let width = e.mem.u32(ios_of(e, stream) + WIDTH);
                    let mut left = if (width as i32) > 0 && width < LONGEST {
                        width
                    } else {
                        LONGEST
                    };
                    let mut character = e.call(SGETC, &args![buffer_of(e, stream)]).u32();
                    while left > 0 {
                        if character == EOF {
                            state |= EOFBIT;
                            break;
                        }
                        if is_space(e, facet, character) {
                            break;
                        }
                        e.call(STRING_APPEND_FILL, &args![string, 1u32, character & 0xff]);
                        changed = true;
                        left -= 1;
                        character = e.call(SNEXTC, &args![buffer_of(e, stream)]).u32();
                    }
                },
                |e, _| catch_block(e, stream),
            );
        }
        let ios = ios_of(e, stream);
        e.mem.set_u32(ios + WIDTH, 0);
        if !changed {
            state |= FAILBIT;
        }
        stream_setstate(e, stream, state);
        typed_call!(
            FAMILY,
            0x00ac_a9a0,
            sentry_base_destructor(e, Ptr::new(sentry))
        );
    });
    stream
}

/// `count` copies of the fill character through `sputc` while `count` lasts (`signed`: above 0
/// as a signed word, else nonzero); `badbit` when one fails.
fn write_fill(e: &mut Engine, stream: u32, count: &mut u32, signed: bool) -> u32 {
    while if signed {
        (*count as i32) > 0
    } else {
        *count != 0
    } {
        let fill = u32::from(e.mem.u8(ios_of(e, stream) + FILL));
        if e.call(SPUTC, &args![buffer_of(e, stream), fill]).u32() == EOF {
            return BADBIT;
        }
        *count = count.wrapping_sub(1);
    }
    0
}

/// The output operators' body under a good sentry: the pad before unless left-adjusted, `write_out`
/// (its state), the pad after, the width cleared. A C++ exception goes to the catch block (the
/// width then stays).
fn write_padded(
    e: &mut Engine,
    stream: u32,
    pad: &mut u32,
    signed: bool,
    write_out: impl FnOnce(&mut Engine) -> u32,
) -> u32 {
    let mut state = 0u32;
    try_catch(
        e,
        |e| {
            if e.mem.u32(ios_of(e, stream) + FLAGS) & ADJUSTFIELD != LEFT {
                state |= write_fill(e, stream, pad, signed);
            }
            if state == 0 {
                state |= write_out(e);
            }
            if state == 0 {
                state |= write_fill(e, stream, pad, signed);
            }
            let ios = ios_of(e, stream);
            e.mem.set_u32(ios + WIDTH, 0);
        },
        |e, _| catch_block(e, stream),
    );
    state
}

// Typed from 00ad47f0
/// `operator<<(ostream &, const char *)` (cdecl: the stream and the text): padded to the width
/// (signed) with the fill character, the text through the buffer's `sputn` (a short count is
/// `badbit`); a bad sentry is `badbit`. Returns the stream.
pub fn write_text(e: &mut Engine, stream: u32, text: u32) -> u32 {
    let length = e.call(STRLEN, &args![text]).u32();
    let width = e.mem.u32(ios_of(e, stream) + WIDTH);
    let mut pad = if (width as i32) > 0 && (width as i32) > (length as i32) {
        width.wrapping_sub(length)
    } else {
        0
    };
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        typed_call!(
            FAMILY,
            0x00ad_0210,
            ostream_sentry(e, Ptr::new(sentry), Ptr::new(stream))
        );
        let state = if e.mem.u8(sentry + 4) == 0 {
            BADBIT
        } else {
            write_padded(e, stream, &mut pad, true, |e| {
                let buffer = buffer_of(e, stream);
                if e.vcall(buffer, XSPUTN_SLOT, &args![text, length]).u32() == length {
                    0
                } else {
                    BADBIT
                }
            })
        };
        finish_output(e, stream, sentry, state);
    });
    stream
}

// Typed from 00ad4ba0
/// `operator<<(ostream &, const string &)` (cdecl: the stream and the string): padded to the
/// width (positive, compared unsigned) with the fill character, the string's characters one by
/// one through `sputc` (an index past the length calls `_invalid_parameter_noinfo`), a failure
/// being `badbit`; a bad sentry is `badbit`. Returns the stream.
pub fn write_string(e: &mut Engine, stream: u32, string: u32) -> u32 {
    let length = e.mem.u32(string + 0x14);
    let width = e.mem.u32(ios_of(e, stream) + WIDTH);
    let mut pad = if (width as i32) > 0 && width > length {
        width - length
    } else {
        0
    };
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        typed_call!(
            FAMILY,
            0x00ad_0210,
            ostream_sentry(e, Ptr::new(sentry), Ptr::new(stream))
        );
        let state = if e.mem.u8(sentry + 4) == 0 {
            BADBIT
        } else {
            write_padded(e, stream, &mut pad, false, |e| {
                for index in 0..length {
                    if e.mem.u32(string + 0x14) < index {
                        e.call(INVALID_PARAMETER, &args![]);
                    }
                    let at = string_chars(e, string).wrapping_add(index);
                    let character = u32::from(e.mem.u8(at));
                    if e.call(SPUTC, &args![buffer_of(e, stream), character]).u32() == EOF {
                        return BADBIT;
                    }
                }
                0
            })
        };
        finish_output(e, stream, sentry, state);
    });
    stream
}

// Typed from 00ad5770
/// `std::getline(istream &, string &, char delimiter)` (cdecl, three words). With a good input
/// sentry (not skipping) it empties the string and reads: an end of file sets `eofbit`; the
/// delimiter is taken (`sbumpc`) and ends the line; a string at the longest sets `failbit`;
/// anything else is appended. Nothing taken is `failbit`. A C++ exception while reading goes to
/// the catch block. The state goes to the stream and the sentry goes. Returns the stream.
pub fn getline(e: &mut Engine, stream: u32, string: u32, delimiter: u32) -> u32 {
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        let mut state = 0u32;
        let mut changed = false;
        if input_sentry(e, sentry, stream, 1) {
            try_catch(
                e,
                |e| {
                    e.call(STRING_ERASE, &args![string, 0u32, 0xffff_ffffu32]);
                    let delimiter = delimiter & 0xff;
                    let mut character = e.call(SGETC, &args![buffer_of(e, stream)]).u32();
                    loop {
                        if character == EOF {
                            state |= EOFBIT;
                            break;
                        }
                        if character == delimiter {
                            changed = true;
                            e.call(SBUMPC, &args![buffer_of(e, stream)]);
                            break;
                        }
                        if LONGEST <= e.mem.u32(string + 0x14) {
                            state |= FAILBIT;
                            break;
                        }
                        e.call(STRING_APPEND_FILL, &args![string, 1u32, character & 0xff]);
                        changed = true;
                        character = e.call(SNEXTC, &args![buffer_of(e, stream)]).u32();
                    }
                },
                |e, _| catch_block(e, stream),
            );
        }
        if !changed {
            state |= FAILBIT;
        }
        stream_setstate(e, stream, state);
        typed_call!(
            FAMILY,
            0x00ac_a9a0,
            sentry_base_destructor(e, Ptr::new(sentry))
        );
    });
    stream
}
