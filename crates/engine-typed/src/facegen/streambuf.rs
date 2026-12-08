//! The FaceGen SDK's C++ stream buffers and locale facets (fgA): the MSVC library's
//! `basic_streambuf<char>`, `basic_stringbuf<char>` and `basic_filebuf<char>` (their constructors,
//! destructors and virtuals), the checked string iterator the file buffer converts through, and the
//! locale code they reach: `locale::facet`'s reference count, `use_facet` and `_Getcat` of
//! `ctype<char>` and `codecvt<char, char, int>`, `_Locinfo`, and those facets' virtuals. The map
//! places all of it in `algs.obj` (`00aca9f0`..`00ad5730`); the face-gen SDK reads its text and
//! binary files through these streams, on whichever thread loads a head.
//!
//! The buffers keep their areas as pointers to words: `+0x10`/`+0x20`/`+0x30` point at the get
//! area's start, next and count, `+0x14`/`+0x24`/`+0x34` at the put area's; `+0x38` is the locale
//! holder. A string buffer keeps its high-water mark at `+0x3c` and its mode at `+0x40`; a file
//! buffer its converter at `+0x3c`, its "written" byte at `+0x41`, the converter state at `+0x44`,
//! its "close on destroy" byte at `+0x48` and the `FILE` at `+0x4c`.
//!
//! What stays by address: the CRT (`operator new` and `delete`, `memcpy_s`,
//! `_invalid_parameter_noinfo`, the stdio calls, `_Lockit`, the locale's `_Init`, `_Locinfo_ctor`
//! and `dtor`, `__Getctype`, `_Tolower`/`_Toupper`, `_Fiopen`), the string helpers of other units
//! (`0044a730`, `0044a580`, `0044a690`, `00aadeb0`, `00ad0360`), the character allocations
//! (`0065f7a0`, `0065fa30`), `bad_cast` and `_CxxThrowException`, and every virtual call. The
//! exe's exception frames are not built (as in the translations); a throw does not return in the
//! game, and the code after it is the translation's.
//!
//! No float maths.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` and `operator delete` (cdecl, one word).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `std::_Lockit::_Lockit` (thiscall, the lock kind) and its destructor (thiscall).
const LOCKIT_CTOR: u32 = 0x00ec_32e3;
const LOCKIT_DTOR: u32 = 0x00ec_330b;
/// The stream buffer's mutex constructor and destructor (thiscall).
const MUTEX_CTOR: u32 = 0x00ec_3246;
const MUTEX_DTOR: u32 = 0x00ec_3260;
/// `locale::_Init` and the global locale implementation (cdecl, no words).
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
/// `_Locinfo_ctor(this, name)` and `_Locinfo_dtor(this)` (cdecl).
const LOCINFO_CTOR: u32 = 0x00ec_3740;
const LOCINFO_DTOR: u32 = 0x00ec_35d7;
/// `__Getctype` (cdecl: the `_Ctypevec` it fills).
const GETCTYPE: u32 = 0x00ec_38a9;
/// A new facet's registration for destruction at exit (cdecl: the facet).
const FACET_REGISTER: u32 = 0x00ec_3599;
/// `bad_cast(message)` (thiscall), its message, its throw information and `_CxxThrowException`.
const BAD_CAST_CTOR: u32 = 0x00ec_79c4;
const MESSAGE_BAD_CAST: u32 = 0x010a_31b4;
const BAD_CAST_THROW_INFO: u32 = 0x0116_cdb8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `_invalid_parameter_noinfo` (no words) and `memcpy_s` (cdecl: destination, size, source,
/// count).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const MEMCPY_S: u32 = 0x00ec_7c66;
/// The CRT's `_Tolower` and `_Toupper` (cdecl: the character and the `_Ctypevec`), `_free`.
const CRT_TOLOWER: u32 = 0x00ec_379c;
const CRT_TOUPPER: u32 = 0x00ec_3909;
const CRT_FREE: u32 = 0x00ec_d291;
/// The stdio calls the file buffer makes (cdecl).
const CRT_FPUTC: u32 = 0x00ec_d3c2;
const CRT_FWRITE: u32 = 0x00ec_b086;
const CRT_UNGETC: u32 = 0x00ec_d5bf;
const CRT_GETC: u32 = 0x00ec_d631;
const CRT_FSEEK: u32 = 0x00ec_b65a;
const CRT_FGETPOS: u32 = 0x00ec_d735;
const CRT_FSETPOS: u32 = 0x00ec_d7a3;
const CRT_SETVBUF: u32 = 0x00ec_d7e8;
const CRT_FFLUSH: u32 = 0x00ec_da70;
const CRT_FCLOSE: u32 = 0x00ec_9907;
/// `_Fiopen(name, mode, protection)` (cdecl).
const FIOPEN: u32 = 0x00ec_33da;
/// The string helpers (thiscall): the tidy (`(0, 0)` on a new string, `(1, 0)` to destroy one),
/// the part assignment (source, offset, count), the erase (offset, count), the fill append
/// (count, character) and the reserve (`00ad0360`: count, character).
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_ERASE: u32 = 0x0044_a690;
const STRING_APPEND_FILL: u32 = 0x00aa_deb0;
const STRING_RESERVE: u32 = 0x00ad_0360;
/// `npos` of the string class (`.rdata`).
const STRING_NPOS: u32 = 0x0101_73f0;
/// `allocator<char>::allocate` (thiscall: the count) and the character block allocation (cdecl:
/// the count and a hint).
const ALLOCATE_CHARACTERS: u32 = 0x0065_f7a0;
const ALLOCATE_CHARACTER_BLOCK: u32 = 0x0065_fa30;
/// The bad stream offset and the zero file-position state (`.rdata` words), and the initial
/// converter state (`.data`).
const BAD_OFFSET: u32 = 0x010f_1e40;
const ZERO_STATE: u32 = 0x0101_1d78;
const INITIAL_STATE: u32 = 0x011f_6d8c;
/// The cached facets, their ids and the facet id counter (`.data`).
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CTYPE_ID: u32 = 0x0126_fba4;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const CODECVT_ID: u32 = 0x011c_33e0;
const FACET_ID_COUNTER: u32 = 0x0126_fba0;
/// The vtables these classes store.
const VTABLE_STREAMBUF: u32 = 0x010a_30fc;
const VTABLE_STRINGBUF: u32 = 0x010a_30c0;
const VTABLE_FILEBUF: u32 = 0x010a_3138;
const VTABLE_FACET: u32 = 0x010a_31fc;
const VTABLE_CTYPE_BASE: u32 = 0x010a_31f4;
const VTABLE_CTYPE: u32 = 0x010a_31c4;
const VTABLE_CODECVT_BASE: u32 = 0x010a_3228;
const VTABLE_CODECVT: u32 = 0x010a_3204;

/// The end of file.
const EOF: u32 = 0xffff_ffff;

/// The area slots: the get area's start, next and count, the put area's.
const GET_START: u32 = 0x10;
const PUT_START: u32 = 0x14;
const GET_NEXT: u32 = 0x20;
const PUT_NEXT: u32 = 0x24;
const GET_COUNT: u32 = 0x30;
const PUT_COUNT: u32 = 0x34;
/// A string buffer's high-water mark and mode; a file buffer's converter, pending byte, state,
/// own byte and file.
const MARK: u32 = 0x3c;
const MODE: u32 = 0x40;
const CONVERTER: u32 = 0x3c;
const OWN_BYTE: u32 = 0x40;
const WRITTEN: u32 = 0x41;
const STATE: u32 = 0x44;
const CLOSES: u32 = 0x48;
const FILE: u32 = 0x4c;

/// The low byte of a word.
fn low_byte(word: u32) -> u8 {
    word.to_le_bytes()[0]
}

/// The word an area slot points at (`[[this + slot]]`).
fn area(e: &Engine, base: u32, slot: u32) -> u32 {
    e.mem.u32(e.mem.u32(base.wrapping_add(slot)))
}

/// Stores the word an area slot points at.
fn set_area(e: &mut Engine, base: u32, slot: u32, value: u32) {
    let target = e.mem.u32(base.wrapping_add(slot));
    e.mem.set_u32(target, value);
}

/// Adds to the word an area slot points at.
fn add_area(e: &mut Engine, base: u32, slot: u32, delta: u32) {
    let value = area(e, base, slot).wrapping_add(delta);
    set_area(e, base, slot, value);
}

/// The count an area holds when its next pointer is set (signed), else 0.
fn available(e: &Engine, base: u32, next: u32, count: u32) -> i32 {
    if area(e, base, next) == 0 {
        0
    } else {
        area(e, base, count) as i32
    }
}

/// Whether the area's next pointer is set and below its end (next plus count).
fn has_room(e: &Engine, base: u32, next: u32, count: u32) -> bool {
    let at = area(e, base, next);
    at != 0 && at < at.wrapping_add(area(e, base, count))
}

/// The word at `this + offset`.
fn field(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

/// `not_eof`: -1 gives 0, anything else itself.
fn not_eof(character: u32) -> u32 {
    if character == EOF {
        0
    } else {
        character
    }
}

/// The characters of a string (inline at `+4` while its capacity at `+0x18` is below 0x10, else the
/// pointer at `+4`).
fn string_chars(e: &Engine, string: u32) -> u32 {
    if field(e, string, 0x18) < 0x10 {
        string.wrapping_add(4)
    } else {
        field(e, string, 4)
    }
}

/// A checked iterator made at `iterator` over the string's first character, and its pointer.
fn string_start(e: &mut Engine, iterator: u32, string: u32) -> u32 {
    let data = string_chars(e, string);
    typed_call!(
        super::FAMILY,
        0x00ad_3550,
        iterator_construct(e, Ptr::new(iterator), data, string)
    );
    typed_call!(
        super::FAMILY,
        0x00ad_2f30,
        iterator_deref(e, Ptr::new(iterator))
    )
}

/// A file position: `offset` at `+0`, zeros at `+8` and `+0xc`, the zero state at `+0x10`.
fn write_position(e: &mut Engine, out: Ptr, offset: u32) -> Ptr {
    let at = out.addr();
    e.mem.set_u32(at, offset);
    e.mem.set_u32(at.wrapping_add(8), 0);
    e.mem.set_u32(at.wrapping_add(0xc), 0);
    let state = e.global::<u32>(ZERO_STATE);
    e.mem.set_u32(at.wrapping_add(0x10), state);
    out
}

/// The file position of a failed or default seek: the bad offset, zeros and the zero state.
fn bad_position(e: &mut Engine, out: Ptr) -> Ptr {
    let offset = e.global::<u32>(BAD_OFFSET);
    write_position(e, out, offset)
}

// Typed from 00ad0720
/// The stream buffer's `_Init()`: the six area slots pointed at the buffer's own words (`+8`, `+0xc`,
/// `+0x18`, `+0x1c`, `+0x28`, `+0x2c`), then those words cleared, in the exe's order.
pub fn streambuf_init(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (slot, own) in [
        (GET_START, 8u32),
        (PUT_START, 0xc),
        (GET_NEXT, 0x18),
        (PUT_NEXT, 0x1c),
        (GET_COUNT, 0x28),
        (PUT_COUNT, 0x2c),
    ] {
        e.mem
            .set_u32(base.wrapping_add(slot), base.wrapping_add(own));
    }
    for slot in [
        PUT_START, PUT_NEXT, PUT_COUNT, GET_START, GET_NEXT, GET_COUNT,
    ] {
        set_area(e, base, slot, 0);
    }
}

// Typed from 00ad0630
/// The `basic_streambuf<char>` constructor: its vtable, the mutex at `+4`, a new locale at `+0x38`
/// (`operator new(4)`; when that succeeds its word is `locale::_Init()` and the global locale gets a
/// reference), the areas reset. Returns `this`.
pub fn streambuf_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_STREAMBUF);
    e.call(MUTEX_CTOR, &args![base.wrapping_add(4)]);
    let block = e.call(OPERATOR_NEW, &args![4u32]).u32();
    if block != 0 {
        let implementation = e.call(LOCALE_INIT, &args![]).u32();
        e.mem.set_u32(block, implementation);
        let global = e.call(GLOBAL_LOCALE, &args![]).u32();
        typed_call!(
            super::FAMILY,
            0x00ac_e790,
            facet_incref(e, Ptr::new(global))
        );
    }
    e.mem.set_u32(base.wrapping_add(0x38), block);
    typed_call!(super::FAMILY, 0x00ad_0720, streambuf_init(e, this));
    this
}

// Typed from 00acb6b0
/// The `basic_streambuf<char>` destructor body: its vtable; a locale holder at `+0x38` is released
/// and freed; the mutex at `+4` destroyed.
pub fn streambuf_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_STREAMBUF);
    let holder = field(e, base, 0x38);
    if holder != 0 {
        typed_call!(
            super::FAMILY,
            0x00ac_b720,
            locale_release(e, Ptr::new(holder))
        );
        e.call(OPERATOR_DELETE, &args![holder]);
    }
    e.call(MUTEX_DTOR, &args![base.wrapping_add(4)]);
}

// Typed from 00ace030
/// The `basic_streambuf<char>` scalar deleting destructor: the body, then with flag bit 0 `this`
/// freed. Returns `this`.
pub fn streambuf_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ac_b6b0, streambuf_destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00aca9f0
/// `sgetc()`: the byte at the read pointer while characters are left (signed), else the buffer's
/// slot `0x10` (`underflow`).
pub fn sgetc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if available(e, base, GET_NEXT, GET_COUNT) <= 0 {
        e.vcall(base, 0x10, &args![]).u32()
    } else {
        u32::from(e.mem.u8(area(e, base, GET_NEXT)))
    }
}

// Typed from 00acb7d0
/// The default `overflow(ch)` and `pbackfail(ch)` (the word is not read): -1.
pub fn eof_of_one(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    EOF
}

// Typed from 00acb7e0
/// The default `underflow()`: -1.
pub fn eof_of_none(_e: &mut Engine, _this: Ptr) -> u32 {
    EOF
}

// Typed from 00acb7f0
/// The default `uflow()`: the buffer's slot `0x10` (`underflow`); -1 gives -1, else the byte at the
/// read pointer, which moves on.
pub fn uflow(e: &mut Engine, this: Ptr) -> u32 {
    if e.vcall(this.addr(), 0x10, &args![]).u32() == EOF {
        return EOF;
    }
    let next = typed_call!(super::FAMILY, 0x00ac_e970, gninc(e, this));
    u32::from(e.mem.u8(next))
}

// Typed from 00acb850
/// `xsgetn`: the buffer's slot `0x1c` (`_Xsgetn_s`) with `(first, -1, second)`.
pub fn xsgetn(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    e.vcall(this.addr(), 0x1c, &args![first, EOF, second]).u32()
}

// Typed from 00acb880
/// `_Xsgetn_s(destination, size, count)`: while the count (signed) is positive, the characters in
/// the get area that fit it are copied (`memcpy_s`, always given `size`) and the area moves on;
/// with none, one comes through slot `0x14` (`uflow`), -1 ending it. Returns the total.
pub fn xsgetn_s(e: &mut Engine, this: Ptr, destination: u32, size: u32, count: u32) -> u32 {
    let base = this.addr();
    let mut destination = destination;
    let mut count = count as i32;
    let mut total = 0u32;
    while count > 0 {
        let left = available(e, base, GET_NEXT, GET_COUNT);
        if left > 0 {
            let take = count.min(left) as u32;
            let source = area(e, base, GET_NEXT);
            e.call(MEMCPY_S, &args![destination, size, source, take]);
            destination = destination.wrapping_add(take);
            total = total.wrapping_add(take);
            count = count.wrapping_sub(take as i32);
            add_area(e, base, GET_COUNT, take.wrapping_neg());
            add_area(e, base, GET_NEXT, take);
        } else {
            let character = e.vcall(base, 0x14, &args![]).u32();
            if character == EOF {
                break;
            }
            e.mem.set_u8(destination, low_byte(character));
            destination = destination.wrapping_add(1);
            total = total.wrapping_add(1);
            count = count.wrapping_sub(1);
        }
    }
    total
}

// Typed from 00acb9b0
/// `xsputn(source, count)`: while the count (signed) is positive, as many characters as fit the
/// put area are copied (`memcpy_s` sized by the room) and the area moves on; with no room one goes
/// through slot 4 (`overflow`, the byte zero-extended), -1 ending it. Returns the total.
pub fn xsputn(e: &mut Engine, this: Ptr, source: u32, count: u32) -> u32 {
    let base = this.addr();
    let mut source = source;
    let mut count = count as i32;
    let mut total = 0u32;
    while count > 0 {
        let room = available(e, base, PUT_NEXT, PUT_COUNT);
        if room > 0 {
            let take = count.min(room) as u32;
            let destination = area(e, base, PUT_NEXT);
            e.call(MEMCPY_S, &args![destination, room as u32, source, take]);
            source = source.wrapping_add(take);
            total = total.wrapping_add(take);
            count = count.wrapping_sub(take as i32);
            add_area(e, base, PUT_COUNT, take.wrapping_neg());
            add_area(e, base, PUT_NEXT, take);
        } else {
            let character = u32::from(e.mem.u8(source));
            if e.vcall(base, 4, &args![character]).u32() == EOF {
                break;
            }
            source = source.wrapping_add(1);
            total = total.wrapping_add(1);
            count = count.wrapping_sub(1);
        }
    }
    total
}

// Typed from 00acbae0
/// The default `seekoff`: the bad position.
pub fn default_seekoff(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    bad_position(e, out)
}

// Typed from 00acbb20
/// The default `seekpos`: the bad position.
#[allow(clippy::too_many_arguments)]
pub fn default_seekpos(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> Ptr {
    bad_position(e, out)
}

// Typed from 00acbb60
/// The default `setbuf`: `this`.
pub fn default_setbuf(_e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> Ptr {
    this
}

// Typed from 00ace7d0
/// `snextc()`: with more than one character left (signed) the read pointer moves on and the byte
/// there is the result; otherwise one is taken (`sbumpc`) and -1 is the end, else the next one
/// (`sgetc`).
pub fn snextc(e: &mut Engine, this: Ptr) -> u32 {
    if available(e, this.addr(), GET_NEXT, GET_COUNT) > 1 {
        let next = typed_call!(super::FAMILY, 0x00ac_e9c0, gnpreinc(e, this));
        return u32::from(e.mem.u8(next));
    }
    if typed_call!(super::FAMILY, 0x00ac_e860, sbumpc(e, this)) == EOF {
        EOF
    } else {
        typed_call!(super::FAMILY, 0x00ac_a9f0, sgetc(e, this))
    }
}

// Typed from 00ace860
/// `sbumpc()`: with characters left (signed) the byte at the read pointer, which moves on;
/// otherwise slot `0x14` (`uflow`).
pub fn sbumpc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if available(e, base, GET_NEXT, GET_COUNT) > 0 {
        let next = typed_call!(super::FAMILY, 0x00ac_e970, gninc(e, this));
        u32::from(e.mem.u8(next))
    } else {
        e.vcall(base, 0x14, &args![]).u32()
    }
}

// Typed from 00ace8c0
/// `sputc(ch)`: with room (signed) the byte goes in at the write pointer, which moves on, and is the
/// result; otherwise slot 4 (`overflow`) with the byte zero-extended.
pub fn sputc(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    if available(e, base, PUT_NEXT, PUT_COUNT) > 0 {
        let slot = typed_call!(super::FAMILY, 0x00ac_ea00, pninc(e, this));
        e.mem.set_u8(slot, low_byte(character));
        u32::from(e.mem.u8(slot))
    } else {
        e.vcall(base, 4, &args![character & 0xff]).u32()
    }
}

// Typed from 00ace930
/// `_Gndec()`: one more character in the get area, the read pointer one back; returns it.
pub fn gndec(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    add_area(e, base, GET_COUNT, 1);
    add_area(e, base, GET_NEXT, EOF);
    area(e, base, GET_NEXT)
}

// Typed from 00ace970
/// `_Gninc()`: one character less in the get area, the read pointer one on; returns its old value.
pub fn gninc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    add_area(e, base, GET_COUNT, EOF);
    let old = area(e, base, GET_NEXT);
    set_area(e, base, GET_NEXT, old.wrapping_add(1));
    old
}

// Typed from 00ace9c0
/// `_Gnpreinc()`: one character less in the get area, the read pointer one on; returns its new
/// value.
pub fn gnpreinc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    add_area(e, base, GET_COUNT, EOF);
    add_area(e, base, GET_NEXT, 1);
    area(e, base, GET_NEXT)
}

// Typed from 00acea00
/// `_Pninc()`: one place less in the put area, the write pointer one on; returns its old value.
pub fn pninc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    add_area(e, base, PUT_COUNT, EOF);
    let old = area(e, base, PUT_NEXT);
    set_area(e, base, PUT_NEXT, old.wrapping_add(1));
    old
}

/// A `getloc()`: the holder's word copied into `out`, a reference added to it; returns `out`.
fn copy_locale(e: &mut Engine, holder: u32, out: Ptr) -> Ptr {
    let facet = e.mem.u32(holder);
    e.mem.set_u32(out.addr(), facet);
    typed_call!(super::FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(facet)));
    out
}

// Typed from 00ad06e0
/// The stream buffer's `getloc()` (the locale holder at `+0x38`).
pub fn streambuf_getloc(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let holder = field(e, this.addr(), 0x38);
    copy_locale(e, holder, out)
}

// Typed from 00ace750
/// `ios_base::getloc()` (the locale holder at `+0x24`).
pub fn ios_getloc(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let holder = field(e, this.addr(), 0x24);
    copy_locale(e, holder, out)
}

// Typed from 00acf900
/// The `basic_stringbuf<char>(string, mode)` constructor: the stream buffer constructed, its vtable,
/// the open mode turned into the buffer's (4 without `in`, 2 without `out`, 8 with bit 3, 0x10 with
/// bit 2), and the buffer made from the string's characters. Returns `this`.
pub fn stringbuf_construct(e: &mut Engine, this: Ptr, string: u32, mode: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ad_0630, streambuf_construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE_STRINGBUF);
    let mut state = 0u32;
    if mode & 1 == 0 {
        state |= 4;
    }
    if mode & 2 == 0 {
        state |= 2;
    }
    if mode & 8 != 0 {
        state |= 8;
    }
    if mode & 4 != 0 {
        state |= 0x10;
    }
    let length = field(e, string, 0x14);
    let characters = string_chars(e, string);
    typed_call!(
        super::FAMILY,
        0x00ad_2500,
        stringbuf_init(e, this, characters, length, state)
    );
    this
}

// Typed from 00ad2500
/// The string buffer's `_Init(characters, count, state)`: the mark cleared, the state stored; with
/// characters and not both "constant" and "no reading" a copy is made (`0065fa30`, `memcpy_s`), the
/// mark put at its end, the read area set over it unless reading is off, and unless constant the
/// write area (at its end with "at end"), a missing read area then an empty one at the copy; the
/// copy is owned.
pub fn stringbuf_init(e: &mut Engine, this: Ptr, characters: u32, count: u32, state: u32) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(MARK), 0);
    e.mem.set_u32(base.wrapping_add(MODE), state);
    let mode = |e: &Engine| field(e, base, MODE);
    if count == 0 || mode(e) & 6 == 6 {
        return;
    }
    let copy = e.call(ALLOCATE_CHARACTER_BLOCK, &args![count, 0u32]).u32();
    e.call(MEMCPY_S, &args![copy, count, characters, count]);
    let end = copy.wrapping_add(count);
    e.mem.set_u32(base.wrapping_add(MARK), end);
    if mode(e) & 4 == 0 {
        set_area(e, base, GET_START, copy);
        set_area(e, base, GET_NEXT, copy);
        set_area(e, base, GET_COUNT, end.wrapping_sub(copy));
    }
    if mode(e) & 2 == 0 {
        let next = if mode(e) & 0x10 != 0 { end } else { copy };
        set_area(e, base, PUT_START, copy);
        set_area(e, base, PUT_NEXT, next);
        set_area(e, base, PUT_COUNT, end.wrapping_sub(next));
        if area(e, base, GET_NEXT) == 0 {
            set_area(e, base, GET_START, copy);
            set_area(e, base, GET_NEXT, 0);
            set_area(e, base, GET_COUNT, copy);
        }
    }
    let owned = mode(e) | 1;
    e.mem.set_u32(base.wrapping_add(MODE), owned);
}

// Typed from 00acf9e0
/// The string buffer's `_Tidy()`: an owned buffer (mode bit 0) is freed; the six areas, the mark
/// and the ownership bit cleared.
pub fn stringbuf_tidy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if field(e, base, MODE) & 1 != 0 {
        let buffer = area(e, base, GET_START);
        e.call(OPERATOR_DELETE, &args![buffer]);
    }
    for slot in [
        GET_START, GET_NEXT, GET_COUNT, PUT_START, PUT_NEXT, PUT_COUNT,
    ] {
        set_area(e, base, slot, 0);
    }
    e.mem.set_u32(base.wrapping_add(MARK), 0);
    let mode = field(e, base, MODE) & !1;
    e.mem.set_u32(base.wrapping_add(MODE), mode);
}

// Typed from 00ace0d0
/// The `basic_stringbuf<char>` scalar deleting destructor: its vtable, `_Tidy()`, the stream buffer
/// destroyed, with flag bit 0 `this` freed. Returns `this`.
pub fn stringbuf_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_STRINGBUF);
    typed_call!(super::FAMILY, 0x00ac_f9e0, stringbuf_tidy(e, this));
    typed_call!(super::FAMILY, 0x00ac_b6b0, streambuf_destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00acbb80
/// The string buffer's `overflow(ch)`: in append mode (bit 3) the write pointer first goes up to the
/// mark. -1 gives 0. With room the character goes in at the write pointer; a constant buffer
/// (mode bit 1) fails. Otherwise the buffer grows by half its size, at least 0x20, halved while
/// the sum would pass `0x7fffffff`: allocated (`0065f7a0`), the old contents copied, every pointer
/// moved (the read area too, or a null one with no reading), an owned old buffer freed; the new
/// one owned and the character stored. Returns the character.
pub fn stringbuf_overflow(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let mode = |e: &Engine| field(e, base, MODE);
    if mode(e) & 8 != 0
        && area(e, base, PUT_NEXT) != 0
        && area(e, base, PUT_NEXT) < field(e, base, MARK)
    {
        let end = area(e, base, PUT_NEXT).wrapping_add(area(e, base, PUT_COUNT));
        let start = area(e, base, PUT_START);
        let mark = field(e, base, MARK);
        set_area(e, base, PUT_START, start);
        set_area(e, base, PUT_NEXT, mark);
        set_area(e, base, PUT_COUNT, end.wrapping_sub(mark));
    }
    if character == EOF {
        return 0;
    }
    if has_room(e, base, PUT_NEXT, PUT_COUNT) {
        let slot = typed_call!(super::FAMILY, 0x00ac_ea00, pninc(e, this));
        e.mem.set_u8(slot, low_byte(character));
        return character;
    }
    if mode(e) & 2 != 0 {
        return EOF;
    }
    let old_size = if area(e, base, PUT_NEXT) == 0 {
        0
    } else {
        area(e, base, PUT_NEXT)
            .wrapping_add(area(e, base, PUT_COUNT))
            .wrapping_sub(area(e, base, GET_START))
    };
    let mut total = old_size;
    let mut growth = (total >> 1).max(0x20);
    let mut fresh = 0u32;
    let old = area(e, base, GET_START);
    while growth > 0 && 0x7fff_ffffu32.wrapping_sub(growth) < total {
        growth >>= 1;
    }
    if growth > 0 {
        total = total.wrapping_add(growth);
        fresh = e
            .call(ALLOCATE_CHARACTERS, &args![base.wrapping_add(0x44), total])
            .u32();
    }
    if old_size > 0 {
        e.call(MEMCPY_S, &args![fresh, total, old, old_size]);
    }
    let end = fresh.wrapping_add(total);
    if old_size == 0 {
        e.mem.set_u32(base.wrapping_add(MARK), fresh);
        set_area(e, base, PUT_START, fresh);
        set_area(e, base, PUT_NEXT, fresh);
        set_area(e, base, PUT_COUNT, end.wrapping_sub(fresh));
        let (next, count) = if mode(e) & 4 != 0 {
            (0, fresh)
        } else {
            (fresh, 1)
        };
        set_area(e, base, GET_START, fresh);
        set_area(e, base, GET_NEXT, next);
        set_area(e, base, GET_COUNT, count);
    } else {
        let mark = field(e, base, MARK).wrapping_sub(old).wrapping_add(fresh);
        e.mem.set_u32(base.wrapping_add(MARK), mark);
        let next = area(e, base, PUT_NEXT);
        let start = area(e, base, PUT_START);
        let moved = next.wrapping_sub(old).wrapping_add(fresh);
        set_area(
            e,
            base,
            PUT_START,
            start.wrapping_sub(old).wrapping_add(fresh),
        );
        set_area(e, base, PUT_NEXT, moved);
        set_area(e, base, PUT_COUNT, end.wrapping_sub(moved));
        if mode(e) & 4 != 0 {
            set_area(e, base, GET_START, fresh);
            set_area(e, base, GET_NEXT, 0);
            set_area(e, base, GET_COUNT, fresh);
        } else {
            let write_next = area(e, base, PUT_NEXT);
            let read_next = area(e, base, GET_NEXT)
                .wrapping_sub(old)
                .wrapping_add(fresh);
            set_area(e, base, GET_START, fresh);
            set_area(e, base, GET_NEXT, read_next);
            set_area(
                e,
                base,
                GET_COUNT,
                write_next.wrapping_add(1).wrapping_sub(read_next),
            );
        }
    }
    if mode(e) & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![old]);
    }
    let owned = mode(e) | 1;
    e.mem.set_u32(base.wrapping_add(MODE), owned);
    let slot = typed_call!(super::FAMILY, 0x00ac_ea00, pninc(e, this));
    e.mem.set_u8(slot, low_byte(character));
    character
}

// Typed from 00acbf60
/// The string buffer's `pbackfail(ch)`: -1 without a read pointer or at the area's start, or for a
/// character other than the one before the read pointer in a constant buffer. Otherwise one
/// character is given back, the character stored there unless it is -1; returns it (-1 gives 0).
pub fn stringbuf_pbackfail(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let next = area(e, base, GET_NEXT);
    if next == 0 || next <= area(e, base, GET_START) {
        return EOF;
    }
    if character != EOF
        && low_byte(character) != e.mem.u8(next.wrapping_sub(1))
        && field(e, base, MODE) & 2 != 0
    {
        return EOF;
    }
    add_area(e, base, GET_COUNT, 1);
    add_area(e, base, GET_NEXT, EOF);
    if character != EOF {
        let slot = area(e, base, GET_NEXT);
        e.mem.set_u8(slot, low_byte(character));
    }
    not_eof(character)
}

// Typed from 00acc070
/// The string buffer's `underflow()`: -1 without a read pointer; the byte there while characters
/// are left. Otherwise, unless reading is off or there is no write pointer, when the write pointer
/// or the mark lies past the read pointer the mark rises to the write pointer, the read area
/// reaches the mark and the byte at the read pointer is the result; else -1.
pub fn stringbuf_underflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let next = area(e, base, GET_NEXT);
    if next == 0 {
        return EOF;
    }
    if next < next.wrapping_add(area(e, base, GET_COUNT)) {
        return u32::from(e.mem.u8(next));
    }
    let write_next = area(e, base, PUT_NEXT);
    if field(e, base, MODE) & 4 != 0
        || write_next == 0
        || (write_next <= next && field(e, base, MARK) <= next)
    {
        return EOF;
    }
    if field(e, base, MARK) < write_next {
        e.mem.set_u32(base.wrapping_add(MARK), write_next);
    }
    let next = area(e, base, GET_NEXT);
    let start = area(e, base, GET_START);
    let mark = field(e, base, MARK);
    set_area(e, base, GET_START, start);
    set_area(e, base, GET_NEXT, next);
    set_area(e, base, GET_COUNT, mark.wrapping_sub(next));
    u32::from(e.mem.u8(area(e, base, GET_NEXT)))
}

/// The mark raised to the write pointer when that is set and above it.
fn raise_mark(e: &mut Engine, base: u32) {
    let write_next = area(e, base, PUT_NEXT);
    if write_next != 0 && field(e, base, MARK) < write_next {
        e.mem.set_u32(base.wrapping_add(MARK), write_next);
    }
}

/// An area's next pointer moved to `offset` from the get area's start, when the offset is not
/// negative and not past the mark (signed); else the bad offset.
fn seek_area(e: &mut Engine, base: u32, offset: u32, next: u32, count: u32) -> Result<(), u32> {
    let start = area(e, base, GET_START);
    let limit = field(e, base, MARK).wrapping_sub(start);
    if (offset as i32) < 0 || (offset as i32) > limit as i32 {
        return Err(e.global::<u32>(BAD_OFFSET));
    }
    let delta = start.wrapping_sub(area(e, base, next)).wrapping_add(offset);
    add_area(e, base, count, delta.wrapping_neg());
    add_area(e, base, next, delta);
    Ok(())
}

/// After a read-area seek of a buffer that also writes: the write pointer goes to the read pointer,
/// the put count to the put area's end from there.
fn sync_put(e: &mut Engine, base: u32) {
    let end = area(e, base, PUT_NEXT).wrapping_add(area(e, base, PUT_COUNT));
    let next = area(e, base, GET_NEXT);
    let start = area(e, base, PUT_START);
    set_area(e, base, PUT_START, start);
    set_area(e, base, PUT_NEXT, next);
    set_area(e, base, PUT_COUNT, end.wrapping_sub(next));
}

/// Both string-buffer seeks once the offset is absolute: with `in` and a read area the read pointer
/// moves (and with `out` and a write area the write pointer along); otherwise with `out` and a write
/// area the write pointer; else the bad offset. Returns the offset reached.
fn stringbuf_seek_to(e: &mut Engine, base: u32, offset: u32, mode: u32, reading: bool) -> u32 {
    if reading {
        match seek_area(e, base, offset, GET_NEXT, GET_COUNT) {
            Ok(()) => {
                if mode & 2 != 0 && area(e, base, PUT_NEXT) != 0 {
                    sync_put(e, base);
                }
                offset
            }
            Err(bad) => bad,
        }
    } else if mode & 2 != 0 && area(e, base, PUT_NEXT) != 0 {
        match seek_area(e, base, offset, PUT_NEXT, PUT_COUNT) {
            Ok(()) => offset,
            Err(bad) => bad,
        }
    } else {
        e.global::<u32>(BAD_OFFSET)
    }
}

// Typed from 00acc1b0
/// The string buffer's `seekoff(offset, way, mode)`: the mark raised; with `in` and a read area the
/// offset made absolute (end: from the mark; current: from the read pointer unless `out` is also
/// asked; beginning as is; anything else the bad offset) and the read pointer moved; otherwise with
/// `out` and a write area the same from the write pointer; else the bad offset. Returns the
/// position.
pub fn stringbuf_seekoff(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    offset: u32,
    way: u32,
    mode: u32,
) -> Ptr {
    let base = this.addr();
    raise_mark(e, base);
    let reading = mode & 1 != 0 && area(e, base, GET_NEXT) != 0;
    let writing = mode & 2 != 0 && area(e, base, PUT_NEXT) != 0;
    let from = |e: &Engine, next: u32| {
        area(e, base, next)
            .wrapping_sub(area(e, base, GET_START))
            .wrapping_add(offset)
    };
    let offset = if reading || writing {
        let absolute = if way == 2 {
            field(e, base, MARK)
                .wrapping_sub(area(e, base, GET_START))
                .wrapping_add(offset)
        } else if way == 1 && reading && mode & 2 == 0 {
            from(e, GET_NEXT)
        } else if way == 1 && !reading {
            from(e, PUT_NEXT)
        } else if way != 0 {
            e.global::<u32>(BAD_OFFSET)
        } else {
            offset
        };
        stringbuf_seek_to(e, base, absolute, mode, reading)
    } else {
        e.global::<u32>(BAD_OFFSET)
    };
    write_position(e, out, offset)
}

// Typed from 00acc490
/// The string buffer's `seekpos(position, mode)`: the offset is the position's `+0` plus its file
/// position's low word; the mark raised; unless the offset is the bad one, the read pointer (with
/// `in` and a read area) or the write pointer moves there as in `seekoff`. Returns the position.
#[allow(clippy::too_many_arguments)]
pub fn stringbuf_seekpos(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    position_offset: u32,
    _unused_2: u32,
    position_low: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    mode: u32,
) -> Ptr {
    let base = this.addr();
    let mut offset = position_low.wrapping_add(position_offset);
    raise_mark(e, base);
    if offset != e.global::<u32>(BAD_OFFSET) {
        let reading = mode & 1 != 0 && area(e, base, GET_NEXT) != 0;
        offset = stringbuf_seek_to(e, base, offset, mode, reading);
    }
    write_position(e, out, offset)
}

// Typed from 00ad2f30
/// A checked string iterator's dereference address (string `+0`, pointer `+4`): unless the string
/// word is -4, `_invalid_parameter_noinfo` for a null string and for a pointer at or past the
/// string's end. Returns the pointer.
pub fn iterator_deref(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base) != 0xffff_fffc {
        if e.mem.u32(base) == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let string = e.mem.u32(base);
        let end = string_chars(e, string).wrapping_add(field(e, string, 0x14));
        if field(e, base, 4) >= end {
            e.call(INVALID_PARAMETER, &args![]);
        }
    }
    field(e, base, 4)
}

// Typed from 00ad3550
/// A checked string iterator's constructor (pointer, string): `+0` cleared;
/// `_invalid_parameter_noinfo` for a null string or pointer or one outside the string's characters
/// (the end included); the string and pointer stored. Returns `this`.
pub fn iterator_construct(e: &mut Engine, this: Ptr, pointer: u32, string: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    if string == 0
        || pointer == 0
        || string_chars(e, string) > pointer
        || pointer > string_chars(e, string).wrapping_add(field(e, string, 0x14))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.set_u32(base, string);
    e.mem.set_u32(base.wrapping_add(4), pointer);
    this
}

// Typed from 00acfc10
/// The file buffer's `_Init(file, mode)`: "closes" is `mode == 1`, "written" cleared, the areas
/// reset; with a file the areas point at the file's own words (get and put start at `file + 8`, next
/// at `file`, count at `file + 4`). The file, the initial state and a null converter stored.
pub fn filebuf_init(e: &mut Engine, this: Ptr, file: u32, mode: u32) {
    let base = this.addr();
    e.mem.set_u8(base.wrapping_add(CLOSES), u8::from(mode == 1));
    e.mem.set_u8(base.wrapping_add(WRITTEN), 0);
    typed_call!(super::FAMILY, 0x00ad_0720, streambuf_init(e, this));
    if file != 0 {
        let pointers = file.wrapping_add(8);
        let count = file.wrapping_add(4);
        for (slot, value) in [
            (GET_START, pointers),
            (PUT_START, pointers),
            (GET_NEXT, file),
            (PUT_NEXT, file),
            (GET_COUNT, count),
            (PUT_COUNT, count),
        ] {
            e.mem.set_u32(base.wrapping_add(slot), value);
        }
    }
    e.mem.set_u32(base.wrapping_add(FILE), file);
    let state = e.global::<u32>(INITIAL_STATE);
    e.mem.set_u32(base.wrapping_add(STATE), state);
    e.mem.set_u32(base.wrapping_add(CONVERTER), 0);
}

// Typed from 00acc970
/// The `basic_filebuf<char>` destructor body: its vtable, the file closed when the buffer closes
/// it, the stream buffer destroyed.
pub fn filebuf_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_FILEBUF);
    if e.mem.u8(base.wrapping_add(CLOSES)) != 0 {
        typed_call!(super::FAMILY, 0x00ac_fb90, filebuf_close(e, this));
    }
    typed_call!(super::FAMILY, 0x00ac_b6b0, streambuf_destroy(e, this));
}

// Typed from 00ace1c0
/// The `basic_filebuf<char>` scalar deleting destructor: the destructor body, then with flag bit 0
/// `this` freed. Returns `this`.
pub fn filebuf_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_FILEBUF);
    if e.mem.u8(base.wrapping_add(CLOSES)) != 0 {
        typed_call!(super::FAMILY, 0x00ac_fb90, filebuf_close(e, this));
    }
    typed_call!(super::FAMILY, 0x00ac_b6b0, streambuf_destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

/// The converter a locale gives a file buffer: none when its slot 4 (`always_noconv`) says so,
/// else the facet, the areas reset.
fn take_converter(e: &mut Engine, this: Ptr, locale: Ptr) {
    let converter = typed_call!(super::FAMILY, 0x00ad_4fd0, use_codecvt(e, locale)).addr();
    if e.vcall(converter, 4, &args![]).bool() {
        e.mem.set_u32(this.addr().wrapping_add(CONVERTER), 0);
    } else {
        e.mem
            .set_u32(this.addr().wrapping_add(CONVERTER), converter);
        typed_call!(super::FAMILY, 0x00ad_0720, streambuf_init(e, this));
    }
}

// Typed from 00acfab0
/// The file buffer's `open(name, mode, protection)`: 0 when a file is open or `_Fiopen` fails;
/// otherwise the buffer set on the file, the converter taken from the buffer's locale (a local copy,
/// released after). Returns `this`.
pub fn filebuf_open(e: &mut Engine, this: Ptr, name: u32, mode: u32, protection: u32) -> Ptr {
    if field(e, this.addr(), FILE) != 0 {
        return Ptr::new(0);
    }
    let file = e.call(FIOPEN, &args![name, mode, protection]).u32();
    if file == 0 {
        return Ptr::new(0);
    }
    typed_call!(super::FAMILY, 0x00ac_fc10, filebuf_init(e, this, file, 1));
    e.with_stack(4, |e, local| {
        let locale = typed_call!(super::FAMILY, 0x00ad_06e0, streambuf_getloc(e, this, local));
        take_converter(e, this, locale);
        typed_call!(super::FAMILY, 0x00ac_b720, locale_release(e, local));
    });
    this
}

// Typed from 00acda10
/// The file buffer's `imbue(locale)`: the converter taken from it.
pub fn filebuf_imbue(e: &mut Engine, this: Ptr, locale: u32) {
    take_converter(e, this, Ptr::new(locale));
}

// Typed from 00acfb90
/// The file buffer's `close()`: 0 without a file; otherwise the writing finished and the file
/// closed, `this` unless either failed. The buffer reset without a file. Returns the result.
pub fn filebuf_close(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let mut result = base;
    if field(e, base, FILE) == 0 {
        result = 0;
    } else {
        if typed_call!(super::FAMILY, 0x00ac_fcd0, filebuf_end_write(e, this)) == 0 {
            result = 0;
        }
        let file = field(e, base, FILE);
        if e.call(CRT_FCLOSE, &args![file]).u32() != 0 {
            result = 0;
        }
    }
    typed_call!(super::FAMILY, 0x00ac_fc10, filebuf_init(e, this, 0, 2));
    Ptr::new(result)
}

// Typed from 00acfcd0
/// The file buffer's `_Endwrite()`: 1 without a converter or nothing written. The put area flushed
/// (slot 4, `overflow(-1)`; -1 gives 0), then the converter's slot `0x18` (`unshift`) writes its
/// closing sequence into an 8-character string: 0 clears "written" and goes on as 1; 1 writes what
/// was produced (`fwrite`, 0 when short), gives 1 once nothing is pending and grows the string by 8
/// when nothing was produced; 3 gives 1; anything else 0. The string is destroyed on every way out.
pub fn filebuf_end_write(e: &mut Engine, this: Ptr) -> u8 {
    let base = this.addr();
    if field(e, base, CONVERTER) == 0 || e.mem.u8(base.wrapping_add(WRITTEN)) == 0 {
        return 1;
    }
    if e.vcall(base, 4, &args![EOF]).u32() == EOF {
        return 0;
    }
    e.with_stack(0x50, |e, frame| {
        // The exe's frame: checked iterators at +0, +8, +0x10 and +0x18, the string at +0x2c, the
        // converter's "to next" at +0x4c.
        let frame = frame.addr();
        let string = frame + 0x2c;
        let to_next = frame + 0x4c;
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        e.call(STRING_RESERVE, &args![string, 8u32, 0u32]);
        let result = loop {
            let first = string_start(e, frame + 0x18, string);
            let size = field(e, string, 0x14);
            let to = string_start(e, frame + 0x10, string);
            let converter = field(e, base, CONVERTER);
            let converted = e
                .vcall(
                    converter,
                    0x18,
                    &args![base + STATE, to, first.wrapping_add(size), to_next],
                )
                .u32();
            match converted {
                0 | 1 => {
                    if converted == 0 {
                        e.mem.set_u8(base.wrapping_add(WRITTEN), 0);
                    }
                    let start = string_start(e, frame + 8, string);
                    let produced = e.mem.u32(to_next).wrapping_sub(start);
                    if produced != 0 {
                        let start = string_start(e, frame, string);
                        let file = field(e, base, FILE);
                        let written = e
                            .call(CRT_FWRITE, &args![start, 1u32, produced, file])
                            .u32();
                        if produced != written {
                            break 0;
                        }
                    }
                    if e.mem.u8(base.wrapping_add(WRITTEN)) == 0 {
                        break 1;
                    }
                    if produced == 0 {
                        e.call(STRING_APPEND_FILL, &args![string, 8u32, 0u32]);
                    }
                }
                3 => break 1,
                _ => break 0,
            }
        };
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        result
    })
}

// Typed from 00acc9f0
/// The file buffer's `overflow(ch)`: -1 gives 0. With room the character goes in at the write
/// pointer. Without a file -1; without a converter `fputc` (sign-extended), the character or -1.
/// Otherwise the character goes through the converter's slot `0x14` (`out`) into an 8-character
/// string: below 0, or above 1 other than 3, fails; 3 writes it with `fputc`; with 0 or 1 what was
/// produced is written (`fwrite`, failing when short), "written" set, and once the character was
/// consumed it is the result; when nothing was produced the string grows by 8 while below 0x20
/// characters and it tries again, else fails. The string is destroyed on every way out.
pub fn filebuf_overflow(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    if character == EOF {
        return 0;
    }
    if has_room(e, base, PUT_NEXT, PUT_COUNT) {
        add_area(e, base, PUT_COUNT, EOF);
        let slot = area(e, base, PUT_NEXT);
        set_area(e, base, PUT_NEXT, slot.wrapping_add(1));
        e.mem.set_u8(slot, low_byte(character));
        return character;
    }
    if field(e, base, FILE) == 0 {
        return EOF;
    }
    let put = |e: &mut Engine, byte: u8| {
        let file = field(e, base, FILE);
        let written = e.call(CRT_FPUTC, &args![i32::from(byte as i8), file]).u32();
        if written != EOF {
            character
        } else {
            EOF
        }
    };
    if field(e, base, CONVERTER) == 0 {
        return put(e, low_byte(character));
    }
    e.with_stack(0x58, |e, frame| {
        // The exe's frame: checked iterators at +0, +8, +0x10 and +0x18, the string at +0x28, the
        // converter's "to next" at +0x48, the character byte at +0x4f directly before the "from
        // next" word at +0x50 (whose address is the one-character source's end), 8 at +0x54.
        let frame = frame.addr();
        let string = frame + 0x28;
        let to_next = frame + 0x48;
        let source = frame + 0x4f;
        let from_next = frame + 0x50;
        e.mem.set_u32(frame + 0x54, 8);
        e.mem.set_u8(source, low_byte(character));
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        e.call(STRING_RESERVE, &args![string, 8u32, 0u32]);
        let result = loop {
            let first = string_start(e, frame + 0x18, string);
            let size = field(e, string, 0x14);
            let to = string_start(e, frame + 0x10, string);
            let converter = field(e, base, CONVERTER);
            let converted = e
                .vcall(
                    converter,
                    0x14,
                    &args![
                        base + STATE,
                        source,
                        from_next,
                        from_next,
                        to,
                        first.wrapping_add(size),
                        to_next
                    ],
                )
                .i32();
            if converted < 0 {
                break EOF;
            }
            if converted > 1 {
                if converted != 3 {
                    break EOF;
                }
                let byte = e.mem.u8(source);
                break put(e, byte);
            }
            let start = string_start(e, frame + 8, string);
            let produced = e.mem.u32(to_next).wrapping_sub(start);
            if produced != 0 {
                let start = string_start(e, frame, string);
                let file = field(e, base, FILE);
                let written = e
                    .call(CRT_FWRITE, &args![start, 1u32, produced, file])
                    .u32();
                if produced != written {
                    break EOF;
                }
            }
            e.mem.set_u8(base.wrapping_add(WRITTEN), 1);
            if e.mem.u32(from_next) != source {
                break character;
            }
            if produced == 0 {
                if field(e, string, 0x14) < 0x20 {
                    e.call(STRING_APPEND_FILL, &args![string, 8u32, 0u32]);
                } else {
                    break EOF;
                }
            }
        };
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        result
    })
}

// Typed from 00accef0
/// The file buffer's `pbackfail(ch)`: with a read pointer past the area's start and the character
/// -1 or the byte before it, the read pointer steps back and the character is the result (-1 gives
/// 0). Otherwise -1 without a file or for -1; without a converter `ungetc` (the byte zero-extended)
/// and the character when that worked. Else -1 (the exe's branch that keeps the character in the
/// buffer's own byte is compiled out).
pub fn filebuf_pbackfail(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let next = area(e, base, GET_NEXT);
    if next != 0
        && area(e, base, GET_START) < next
        && (character == EOF || u32::from(e.mem.u8(next.wrapping_sub(1))) == character)
    {
        typed_call!(super::FAMILY, 0x00ac_e930, gndec(e, this));
        return not_eof(character);
    }
    if field(e, base, FILE) == 0 || character == EOF {
        return EOF;
    }
    if field(e, base, CONVERTER) == 0 {
        let file = field(e, base, FILE);
        if e.call(CRT_UNGETC, &args![character & 0xff, file]).u32() != EOF {
            return character;
        }
    }
    EOF
}

// Typed from 00acd060
/// The file buffer's `underflow()`: the byte at the read pointer while characters are left;
/// otherwise one taken through slot `0x14` (`uflow`) and, unless -1, given back through slot 8
/// (`pbackfail`). Returns the character.
pub fn filebuf_underflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if has_room(e, base, GET_NEXT, GET_COUNT) {
        return u32::from(e.mem.u8(area(e, base, GET_NEXT)));
    }
    let character = e.vcall(base, 0x14, &args![]).u32();
    if character != EOF {
        e.vcall(base, 8, &args![character]);
    }
    character
}

// Typed from 00acd100
/// The file buffer's `uflow()`: the byte at the read pointer while characters are left. Without a
/// file -1; without a converter one `getc` (its byte, or -1). Otherwise bytes are read with `getc`
/// into a string and converted through the converter's slot `0x10` (`in`) into one character:
/// below 0, or above 1 other than 3, fails; with 0 or 1 and a character produced the unconsumed
/// bytes go back (`ungetc`, last first) and the character is the result, else the consumed bytes
/// are dropped and it reads on; with 3 and a byte read the first byte is copied and is the result.
/// An end of file gives -1. The string is destroyed on every way out.
pub fn filebuf_uflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if has_room(e, base, GET_NEXT, GET_COUNT) {
        add_area(e, base, GET_COUNT, EOF);
        let slot = area(e, base, GET_NEXT);
        set_area(e, base, GET_NEXT, slot.wrapping_add(1));
        return u32::from(e.mem.u8(slot));
    }
    if field(e, base, FILE) == 0 {
        return EOF;
    }
    if field(e, base, CONVERTER) == 0 {
        let file = field(e, base, FILE);
        let read = e.call(CRT_GETC, &args![file]).u32();
        return if read == EOF { EOF } else { read & 0xff };
    }
    e.with_stack(0x60, |e, frame| {
        // The exe's frame: checked iterators at +0, +8, +0x14, +0x1c and +0x24, the converter's
        // "to next" at +0x34, the character byte at +0x3b directly before the "from next" word at
        // +0x3c (whose address is the one-character destination's end), the string at +0x44.
        let frame = frame.addr();
        let to_next = frame + 0x34;
        let target = frame + 0x3b;
        let from_next = frame + 0x3c;
        let string = frame + 0x44;
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        let result = loop {
            let file = field(e, base, FILE);
            let read = e.call(CRT_GETC, &args![file]).u32();
            if read == EOF {
                break EOF;
            }
            e.call(STRING_APPEND_FILL, &args![string, 1u32, read & 0xff]);
            let first = string_start(e, frame + 0x24, string);
            let size = field(e, string, 0x14);
            let from = string_start(e, frame + 0x1c, string);
            let converter = field(e, base, CONVERTER);
            let converted = e
                .vcall(
                    converter,
                    0x10,
                    &args![
                        base + STATE,
                        from,
                        first.wrapping_add(size),
                        from_next,
                        target,
                        from_next,
                        to_next
                    ],
                )
                .i32();
            if converted < 0 {
                break EOF;
            }
            if converted > 1 {
                if converted != 3 {
                    break EOF;
                }
                if field(e, string, 0x14) >= 1 {
                    let first = string_start(e, frame, string);
                    e.call(MEMCPY_S, &args![target, 1u32, first, 1u32]);
                    break u32::from(e.mem.u8(target));
                }
                continue;
            }
            if e.mem.u32(to_next) != target {
                let first = string_start(e, frame + 0x14, string);
                let size = field(e, string, 0x14);
                let mut left = first.wrapping_add(size).wrapping_sub(e.mem.u32(from_next)) as i32;
                while left > 0 {
                    left -= 1;
                    let file = field(e, base, FILE);
                    let byte = e.mem.u8(e.mem.u32(from_next).wrapping_add(left as u32));
                    e.call(CRT_UNGETC, &args![i32::from(byte as i8), file]);
                }
                break u32::from(e.mem.u8(target));
            }
            let first = string_start(e, frame + 8, string);
            let consumed = e.mem.u32(from_next).wrapping_sub(first);
            e.call(STRING_ERASE, &args![string, 0u32, consumed]);
        };
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        result
    })
}

/// After a successful file seek: a read pointer on the buffer's own byte is reset to an empty area
/// there; the position is 0, the file position and the converter state.
fn file_seek_done(e: &mut Engine, base: u32, out: Ptr, position: u32) -> Ptr {
    let (low, high) = (e.mem.u32(position), e.mem.u32(position.wrapping_add(4)));
    let own = base.wrapping_add(OWN_BYTE);
    if area(e, base, GET_NEXT) == own {
        set_area(e, base, GET_START, own);
        set_area(e, base, GET_NEXT, own.wrapping_add(1));
        set_area(e, base, GET_COUNT, 0);
    }
    let state = field(e, base, STATE);
    let at = out.addr();
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at.wrapping_add(8), low);
    e.mem.set_u32(at.wrapping_add(0xc), high);
    e.mem.set_u32(at.wrapping_add(0x10), state);
    out
}

/// Whether the file is open and its writing finished.
fn file_ready(e: &mut Engine, this: Ptr) -> bool {
    field(e, this.addr(), FILE) != 0
        && typed_call!(super::FAMILY, 0x00ac_fcd0, filebuf_end_write(e, this)) != 0
}

// Typed from 00acd5b0
/// The file buffer's `seekoff(offset, way, mode)`: a relative seek while a put-back character sits
/// in the buffer's own byte (and no converter) counts it. With a file whose writing finished it
/// seeks (`fseek`, a relative seek by 0 skipped) and reads the position (`fgetpos`); otherwise the
/// bad position.
pub fn filebuf_seekoff(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    offset: u32,
    way: u32,
    _unused_4: u32,
) -> Ptr {
    let base = this.addr();
    let mut offset = offset;
    if area(e, base, GET_NEXT) == base.wrapping_add(OWN_BYTE)
        && way == 1
        && field(e, base, CONVERTER) == 0
    {
        offset = offset.wrapping_sub(1);
    }
    e.with_stack(8, |e, position| {
        let position = position.addr();
        let ok = file_ready(e, this)
            && ((offset == 0 && way == 1) || {
                let file = field(e, base, FILE);
                e.call(CRT_FSEEK, &args![file, offset, way]).u32() == 0
            })
            && {
                let file = field(e, base, FILE);
                e.call(CRT_FGETPOS, &args![file, position]).u32() == 0
            };
        if ok {
            file_seek_done(e, base, out, position)
        } else {
            bad_position(e, out)
        }
    })
}

// Typed from 00acd760
/// The file buffer's `seekpos(position, mode)`: with a file whose writing finished it sets the file
/// position (`fsetpos`), seeks on by the offset (`fseek` relative, skipped for 0) and reads the
/// position back (`fgetpos`); on success the state is stored at `+0x44`. Otherwise the bad
/// position.
#[allow(clippy::too_many_arguments)]
pub fn filebuf_seekpos(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    offset: u32,
    _unused_2: u32,
    position_low: u32,
    position_high: u32,
    state: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> Ptr {
    let base = this.addr();
    e.with_stack(8, |e, position| {
        let position = position.addr();
        e.mem.set_u32(position, position_low);
        e.mem.set_u32(position + 4, position_high);
        let ok = file_ready(e, this)
            && {
                let file = field(e, base, FILE);
                e.call(CRT_FSETPOS, &args![file, position]).u32() == 0
            }
            && (offset == 0 || {
                let file = field(e, base, FILE);
                e.call(CRT_FSEEK, &args![file, offset, 1u32]).u32() == 0
            })
            && {
                let file = field(e, base, FILE);
                e.call(CRT_FGETPOS, &args![file, position]).u32() == 0
            };
        if !ok {
            return bad_position(e, out);
        }
        e.mem.set_u32(base.wrapping_add(STATE), state);
        file_seek_done(e, base, out, position)
    })
}

// Typed from 00acd930
/// The file buffer's `setbuf(buffer, size)`: 0 without a file or when `setvbuf` fails (mode 4,
/// unbuffered, for a null buffer of size 0, else 0); otherwise the buffer set on the file again.
/// Returns `this`.
pub fn filebuf_setbuf(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> Ptr {
    let base = this.addr();
    if field(e, base, FILE) == 0 {
        return Ptr::new(0);
    }
    let mode = if buffer == 0 && size == 0 { 4u32 } else { 0 };
    let file = field(e, base, FILE);
    if e.call(CRT_SETVBUF, &args![file, buffer, mode, size]).u32() != 0 {
        return Ptr::new(0);
    }
    let file = field(e, base, FILE);
    typed_call!(super::FAMILY, 0x00ac_fc10, filebuf_init(e, this, file, 1));
    this
}

// Typed from 00acd9a0
/// The file buffer's `sync()`: with a file the put area is flushed (slot 4, `overflow(-1)`) and,
/// unless that gave -1, the file (`fflush`), -1 when that is negative. Else 0.
pub fn filebuf_sync(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if field(e, base, FILE) != 0 && e.vcall(base, 4, &args![EOF]).u32() != EOF {
        let file = field(e, base, FILE);
        if (e.call(CRT_FFLUSH, &args![file]).u32() as i32) < 0 {
            return EOF;
        }
    }
    0
}

// Typed from 00acb720
/// A locale's release: a facet at `+0` loses a reference, and when none are left its slot 0 (the
/// deleting destructor) runs with 1.
pub fn locale_release(e: &mut Engine, this: Ptr) {
    let facet = e.mem.u32(this.addr());
    if facet != 0 {
        let released = typed_call!(super::FAMILY, 0x00ac_b770, facet_decref(e, Ptr::new(facet)));
        if released.addr() != 0 {
            e.vcall(released.addr(), 0, &args![1u32]);
        }
    }
}

// Typed from 00acb770
/// `locale::facet::_Decref()`: under a `_Lockit(0)` the count at `+4` goes down unless it is 0 or
/// -1; `this` when it is then 0, else 0.
pub fn facet_decref(e: &mut Engine, this: Ptr) -> Ptr {
    let count_at = this.addr().wrapping_add(4);
    e.with_stack(4, |e, lock| {
        e.call(LOCKIT_CTOR, &args![lock, 0u32]);
        let count = e.mem.u32(count_at);
        let count = if count > 0 && count < EOF {
            e.mem.set_u32(count_at, count - 1);
            count - 1
        } else {
            count
        };
        let result = if count == 0 { this.addr() } else { 0 };
        e.call(LOCKIT_DTOR, &args![lock]);
        Ptr::new(result)
    })
}

// Typed from 00ace790
/// `locale::facet::_Incref()`: under a `_Lockit(0)` the count at `+4` goes up unless it is -1.
pub fn facet_incref(e: &mut Engine, this: Ptr) {
    let count_at = this.addr().wrapping_add(4);
    e.with_stack(4, |e, lock| {
        e.call(LOCKIT_CTOR, &args![lock, 0u32]);
        let count = e.mem.u32(count_at);
        if count < EOF {
            e.mem.set_u32(count_at, count + 1);
        }
        e.call(LOCKIT_DTOR, &args![lock]);
    });
}

// Typed from 00ad3a10
/// `locale::_Getfacet(id)`: the entry `id` of the implementation's facet table (`+8`, count `+0xc`)
/// when below the count, else 0; when that is 0 and the implementation's byte at `+0x14` is set, the
/// same in the global locale.
pub fn locale_getfacet(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let lookup = |e: &Engine, implementation: u32| {
        if id < field(e, implementation, 0xc) {
            let table = field(e, implementation, 8);
            e.mem.u32(table.wrapping_add(id.wrapping_mul(4)))
        } else {
            0
        }
    };
    let implementation = e.mem.u32(this.addr());
    let found = lookup(e, implementation);
    if found != 0 || e.mem.u8(implementation.wrapping_add(0x14)) == 0 {
        return found;
    }
    let global = e.call(GLOBAL_LOCALE, &args![]).u32();
    lookup(e, global)
}

/// `use_facet` of `ctype<char>` and `codecvt<char, char, int>`: under a `_Lockit(0)`, the facet's id
/// given out from the counter when it has none (checked again under a second lock), looked up in the
/// locale; when that finds none the cached facet, or when there is none a new one from `getcat`: -1
/// throws `bad_cast`, otherwise the new facet is cached, gets a reference and is registered. The
/// frame is the exe's: the inner lock at +0, the `bad_cast` at +8, the cache local at +0x18, the
/// outer lock at +0x1c. `after_throw` is what the code after the throw does: return no facet (true)
/// or go on as if made.
fn use_facet(
    e: &mut Engine,
    locale: Ptr,
    cached: u32,
    id_at: u32,
    getcat: fn(&mut Engine, u32, u32) -> u32,
    after_throw_returns: bool,
) -> Ptr {
    e.with_stack(0x20, |e, frame| {
        let inner_lock = frame.addr();
        let bad_cast = inner_lock + 8;
        let cached_at = inner_lock + 0x18;
        let outer_lock = inner_lock + 0x1c;
        e.call(LOCKIT_CTOR, &args![outer_lock, 0u32]);
        let cache = e.global::<u32>(cached);
        e.mem.set_u32(cached_at, cache);
        if e.global::<u32>(id_at) == 0 {
            e.call(LOCKIT_CTOR, &args![inner_lock, 0u32]);
            if e.global::<u32>(id_at) == 0 {
                let next = e.global::<u32>(FACET_ID_COUNTER).wrapping_add(1);
                e.set_global(FACET_ID_COUNTER, next);
                e.set_global(id_at, next);
            }
            e.call(LOCKIT_DTOR, &args![inner_lock]);
        }
        let id = e.global::<u32>(id_at);
        let mut facet = typed_call!(super::FAMILY, 0x00ad_3a10, locale_getfacet(e, locale, id));
        if facet == 0 {
            let cache = e.mem.u32(cached_at);
            if cache != 0 {
                facet = cache;
            } else {
                let failed = getcat(e, cached_at, locale.addr()) == EOF;
                if failed {
                    e.call(BAD_CAST_CTOR, &args![bad_cast, MESSAGE_BAD_CAST]);
                    e.call(CXX_THROW_EXCEPTION, &args![bad_cast, BAD_CAST_THROW_INFO]);
                }
                if !(failed && after_throw_returns) {
                    let made = e.mem.u32(cached_at);
                    facet = made;
                    e.set_global(cached, made);
                    typed_call!(super::FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(made)));
                    e.call(FACET_REGISTER, &args![made]);
                }
            }
        }
        e.call(LOCKIT_DTOR, &args![outer_lock]);
        Ptr::new(facet)
    })
}

// Typed from 00ad38d0
/// `use_facet<ctype<char>>(locale)` (the cached facet `011f6d90`, the id `0126fba4`); a failed make
/// throws `bad_cast`, after which the code returns 0.
pub fn use_ctype(e: &mut Engine, locale: Ptr) -> Ptr {
    let getcat = |e: &mut Engine, slot: u32, locale: u32| {
        typed_call!(
            super::FAMILY,
            0x00ad_3aa0,
            ctype_getcat(e, Ptr::new(slot), Ptr::new(locale))
        )
    };
    use_facet(e, locale, CACHED_CTYPE, CTYPE_ID, getcat, true)
}

// Typed from 00ad4fd0
/// `use_facet<codecvt<char, char, int>>(locale)` (the cached facet `011f6d94`, the id `011c33e0`); a
/// failed make throws `bad_cast`, after which the code goes on as if the facet were made.
pub fn use_codecvt(e: &mut Engine, locale: Ptr) -> Ptr {
    let getcat = |e: &mut Engine, slot: u32, locale: u32| {
        typed_call!(super::FAMILY, 0x00ad_5500, codecvt_getcat(e, slot, locale))
    };
    use_facet(e, locale, CACHED_CODECVT, CODECVT_ID, getcat, false)
}

/// Both `_Getcat`s: when the slot is set and holds 0, a block of `size` bytes; when that succeeds the
/// locale's name is taken into a string at `string`, a `_Locinfo` built at `locinfo` from it and
/// `fill` makes the facet in the block. The block (or 0) goes into the slot; the `_Locinfo` and the
/// string are destroyed when they were built. Returns 2.
fn getcat(
    e: &mut Engine,
    slot: u32,
    locale: u32,
    size: u32,
    frame_size: u32,
    at: (u32, u32),
    fill: fn(&mut Engine, u32, u32),
) -> u32 {
    if slot == 0 || e.mem.u32(slot) != 0 {
        return 2;
    }
    e.with_stack(frame_size, |e, frame| {
        let string = frame.addr() + at.0;
        let locinfo = frame.addr() + at.1;
        let block = e.call(OPERATOR_NEW, &args![size]).u32();
        let built = block != 0;
        if built {
            let name = typed_call!(
                super::FAMILY,
                0x00ad_3e60,
                locale_name(e, Ptr::new(locale), Ptr::new(string))
            );
            typed_call!(
                super::FAMILY,
                0x00ad_3ca0,
                locinfo_construct(e, Ptr::new(locinfo), name.addr())
            );
            fill(e, block, frame.addr());
        }
        e.mem.set_u32(slot, block);
        if built {
            typed_call!(
                super::FAMILY,
                0x00ad_3db0,
                locinfo_destroy(e, Ptr::new(locinfo))
            );
            e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        }
    });
    2
}

// Typed from 00ad3aa0
/// `ctype<char>::_Getcat(slot, locale)`: a 0x18-byte facet, its vtables stored in the order of its
/// bases (0 at `+4` after the first) and the four words of `__Getctype` (on the frame's
/// `_Ctypevec` at +0) at `+8`. The frame: the string at +0x64, the `_Locinfo` at +0x80.
pub fn ctype_getcat(e: &mut Engine, slot: Ptr, locale: Ptr) -> u32 {
    let fill = |e: &mut Engine, block: u32, frame: u32| {
        e.mem.set_u32(block, VTABLE_FACET);
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block, VTABLE_CTYPE_BASE);
        e.mem.set_u32(block, VTABLE_CTYPE);
        let vector = e.call(GETCTYPE, &args![frame]).u32();
        let words = [0u32, 4, 8, 0xc].map(|k| e.mem.u32(vector.wrapping_add(k)));
        for (k, word) in (0u32..).zip(words) {
            e.mem.set_u32(block + 8 + 4 * k, word);
        }
    };
    getcat(
        e,
        slot.addr(),
        locale.addr(),
        0x18,
        0xf4,
        (0x64, 0x80),
        fill,
    )
}

// Typed from 00ad5500
/// `codecvt<char, char, int>::_Getcat(slot, locale)`: an 8-byte facet, its vtables stored in the
/// order of its bases (0 at `+4` after the first). The frame: the string at +0, the `_Locinfo` at
/// +0x1c.
pub fn codecvt_getcat(e: &mut Engine, slot: u32, locale: u32) -> u32 {
    let fill = |e: &mut Engine, block: u32, _frame: u32| {
        e.mem.set_u32(block, VTABLE_FACET);
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block, VTABLE_CODECVT_BASE);
        e.mem.set_u32(block, VTABLE_CODECVT);
    };
    getcat(e, slot, locale, 8, 0x90, (0, 0x1c), fill)
}

// Typed from 00ad3ca0
/// The `_Locinfo(name)` constructor: its `_Lockit(0)` at `+0`, the strings at `+4`, `+0x20`, `+0x3c`
/// and `+0x58` made empty, then `_Locinfo_ctor(this, name)`. Returns `this`.
pub fn locinfo_construct(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    let base = this.addr();
    e.call(LOCKIT_CTOR, &args![base, 0u32]);
    for offset in [4u32, 0x20, 0x3c, 0x58] {
        e.call(STRING_TIDY, &args![base + offset, 0u32, 0u32]);
    }
    e.call(LOCINFO_CTOR, &args![base, name]);
    this
}

// Typed from 00ad3db0
/// The `_Locinfo` destructor: `_Locinfo_dtor(this)`, the strings at `+0x58`, `+0x3c`, `+0x20` and
/// `+4` destroyed, then the `_Lockit`.
pub fn locinfo_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(LOCINFO_DTOR, &args![base]);
    for offset in [0x58u32, 0x3c, 0x20, 4] {
        e.call(STRING_TIDY, &args![base + offset, 1u32, 0u32]);
    }
    e.call(LOCKIT_DTOR, &args![base]);
}

// Typed from 00ad3e60
/// `locale::name()`: the string `out` made empty and assigned the implementation's name string at
/// `+0x18` (`0044a580(source, 0, npos)`). Returns `out`.
pub fn locale_name(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let source = e.mem.u32(this.addr()).wrapping_add(0x18);
    e.call(STRING_TIDY, &args![out, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![out, source, 0u32, npos]);
    out
}

/// The vtables stored in turn, then with flag bit 0 `this` freed. Returns `this`.
fn destroy_with(e: &mut Engine, this: Ptr, flags: u32, vtables: &[u32]) -> Ptr {
    for vtable in vtables {
        e.mem.set_u32(this.addr(), *vtable);
    }
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ad3eb0
/// The `locale::facet` scalar deleting destructor.
pub fn facet_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_with(e, this, flags, &[VTABLE_FACET])
}

// Typed from 00ad3ee0
/// The `ctype_base` scalar deleting destructor.
pub fn ctype_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_with(e, this, flags, &[VTABLE_CTYPE_BASE, VTABLE_FACET])
}

// Typed from 00ad41a0
/// The `ctype_base` destructor: its vtable, then the facet's.
pub fn ctype_base_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CTYPE_BASE);
    e.mem.set_u32(this.addr(), VTABLE_FACET);
}

// Typed from 00ad4110
/// The `ctype<char>` scalar deleting destructor: its vtable, its table freed (`_Tidy`), the bases'
/// vtables, then with flag bit 0 `this` freed. Returns `this`.
pub fn ctype_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CTYPE);
    typed_call!(super::FAMILY, 0x00ad_41c0, ctype_tidy(e, this));
    destroy_with(e, this, flags, &[VTABLE_CTYPE_BASE, VTABLE_FACET])
}

// Typed from 00ad41c0
/// `ctype<char>::_Tidy()`: with a positive delete flag at `+0x14` the table at `+0x10` goes to
/// `_free`, with a negative one to `operator delete`.
pub fn ctype_tidy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let flag = field(e, base, 0x14) as i32;
    if flag != 0 {
        let table = field(e, base, 0x10);
        let free = if flag > 0 { CRT_FREE } else { OPERATOR_DELETE };
        e.call(free, &args![table]);
    }
}

// Typed from 00ad3f20
/// `ctype<char>::do_tolower(ch)`: `_Tolower(ch, this + 8)`.
pub fn ctype_tolower(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.call(CRT_TOLOWER, &args![character & 0xff, this.addr() + 8])
        .u32()
}

// Typed from 00ad3f90
/// `ctype<char>::do_toupper(ch)`: `_Toupper(ch, this + 8)`.
pub fn ctype_toupper(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.call(CRT_TOUPPER, &args![character & 0xff, this.addr() + 8])
        .u32()
}

/// Each byte of `[first, last)` converted in place through `convert`; returns `last`.
fn convert_range(e: &mut Engine, this: Ptr, first: u32, last: u32, convert: u32) -> u32 {
    let mut at = first;
    while at != last {
        let character = u32::from(e.mem.u8(at));
        let converted = e.call(convert, &args![character, this.addr() + 8]).u8();
        e.mem.set_u8(at, converted);
        at = at.wrapping_add(1);
    }
    at
}

// Typed from 00ad3f50
/// `ctype<char>::do_tolower(first, last)`: each character lowered in place; returns the end.
pub fn ctype_tolower_range(e: &mut Engine, this: Ptr, first: u32, last: u32) -> u32 {
    convert_range(e, this, first, last, CRT_TOLOWER)
}

// Typed from 00ad3fc0
/// `ctype<char>::do_toupper(first, last)`: each character raised in place; returns the end.
pub fn ctype_toupper_range(e: &mut Engine, this: Ptr, first: u32, last: u32) -> u32 {
    convert_range(e, this, first, last, CRT_TOUPPER)
}

// Typed from 00ad4000
/// `ctype<char>::do_widen(ch)`: the low byte.
pub fn ctype_widen(_e: &mut Engine, _this: Ptr, character: u32) -> u8 {
    low_byte(character)
}

// Typed from 00ad4010
/// `ctype<char>::do_widen(first, last, destination)`: the facet's slot `0x1c` (`_Do_widen_s`) with the
/// size `last - first`.
pub fn ctype_widen_range(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    last: u32,
    destination: u32,
) -> u32 {
    let size = last.wrapping_sub(first);
    e.vcall(this.addr(), 0x1c, &args![first, last, destination, size])
        .u32()
}

/// `_Do_widen_s` and `_Do_narrow_s`: `_invalid_parameter_noinfo` when the size is below the length;
/// the characters copied (`memcpy_s`); returns `last`.
fn copy_checked(e: &mut Engine, first: u32, last: u32, destination: u32, size: u32) -> u32 {
    let length = last.wrapping_sub(first);
    if size < length {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.call(MEMCPY_S, &args![destination, size, first, length]);
    last
}

// Typed from 00ad4040
/// `ctype<char>::_Do_widen_s(first, last, destination, size)`.
pub fn ctype_widen_s(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    last: u32,
    destination: u32,
    size: u32,
) -> u32 {
    copy_checked(e, first, last, destination, size)
}

// Typed from 00ad4080
/// `ctype<char>::do_narrow(ch, default)`: the low byte.
pub fn ctype_narrow(_e: &mut Engine, _this: Ptr, character: u32, _unused_2: u32) -> u8 {
    low_byte(character)
}

// Typed from 00ad4090
/// `ctype<char>::do_narrow(first, last, default, destination)`: the facet's slot `0x28`
/// (`_Do_narrow_s`) with the default byte zero-extended and the size `last - first`.
pub fn ctype_narrow_range(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    last: u32,
    default: u32,
    destination: u32,
) -> u32 {
    let size = last.wrapping_sub(first);
    e.vcall(
        this.addr(),
        0x28,
        &args![first, last, default & 0xff, destination, size],
    )
    .u32()
}

// Typed from 00ad40d0
/// `ctype<char>::_Do_narrow_s(first, last, default, destination, size)` (the default not read).
#[allow(clippy::too_many_arguments)]
pub fn ctype_narrow_s(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    last: u32,
    _unused_3: u32,
    destination: u32,
    size: u32,
) -> u32 {
    copy_checked(e, first, last, destination, size)
}

// Typed from 00ad5670
/// The `codecvt_base` scalar deleting destructor.
pub fn codecvt_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_with(e, this, flags, &[VTABLE_CODECVT_BASE, VTABLE_FACET])
}

// Typed from 00ad5730
/// The `codecvt<char, char, int>` scalar deleting destructor.
pub fn codecvt_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_with(
        e,
        this,
        flags,
        &[VTABLE_CODECVT, VTABLE_CODECVT_BASE, VTABLE_FACET],
    )
}

// Typed from 00ad56b0
/// `codecvt<char, char, int>::do_in`: no conversion: `from` into "from next", `to` into "to next";
/// returns 3.
#[allow(clippy::too_many_arguments)]
pub fn codecvt_in(
    e: &mut Engine,
    _this: Ptr,
    _state: u32,
    from: u32,
    _from_end: u32,
    from_next: u32,
    to: u32,
    _to_end: u32,
    to_next: u32,
) -> u32 {
    e.mem.set_u32(from_next, from);
    e.mem.set_u32(to_next, to);
    3
}

// Typed from 00ad56e0
/// `codecvt<char, char, int>::do_unshift`: `to` into "to next"; returns 3.
pub fn codecvt_unshift(
    e: &mut Engine,
    _this: Ptr,
    _state: u32,
    to: u32,
    _to_end: u32,
    to_next: u32,
) -> u32 {
    e.mem.set_u32(to_next, to);
    3
}

// Typed from 00ad5700
/// `codecvt<char, char, int>::do_length`: the smaller of the maximum and `last - first` (unsigned).
pub fn codecvt_length(
    _e: &mut Engine,
    _this: Ptr,
    _state: u32,
    first: u32,
    last: u32,
    maximum: u32,
) -> u32 {
    maximum.min(last.wrapping_sub(first))
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ad_0720, streambuf_init(Ptr)),
        entry!(0x00ad_0630, streambuf_construct(Ptr) -> Ptr),
        entry!(0x00ac_b6b0, streambuf_destroy(Ptr)),
        entry!(0x00ac_e030, streambuf_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_a9f0, sgetc(Ptr) -> u32),
        entry!(0x00ac_b7d0, eof_of_one(Ptr, u32) -> u32),
        entry!(0x00ac_b7e0, eof_of_none(Ptr) -> u32),
        entry!(0x00ac_b7f0, uflow(Ptr) -> u32),
        entry!(0x00ac_b850, xsgetn(Ptr, u32, u32) -> u32),
        entry!(0x00ac_b880, xsgetn_s(Ptr, u32, u32, u32) -> u32),
        entry!(0x00ac_b9b0, xsputn(Ptr, u32, u32) -> u32),
        entry!(0x00ac_bae0, default_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_bb20, default_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_bb60, default_setbuf(Ptr, u32, u32) -> Ptr),
        entry!(0x00ac_e7d0, snextc(Ptr) -> u32),
        entry!(0x00ac_e860, sbumpc(Ptr) -> u32),
        entry!(0x00ac_e8c0, sputc(Ptr, u32) -> u32),
        entry!(0x00ac_e930, gndec(Ptr) -> u32),
        entry!(0x00ac_e970, gninc(Ptr) -> u32),
        entry!(0x00ac_e9c0, gnpreinc(Ptr) -> u32),
        entry!(0x00ac_ea00, pninc(Ptr) -> u32),
        entry!(0x00ad_06e0, streambuf_getloc(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_e750, ios_getloc(Ptr, Ptr) -> Ptr),
        entry!(0x00ac_f900, stringbuf_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00ad_2500, stringbuf_init(Ptr, u32, u32, u32)),
        entry!(0x00ac_f9e0, stringbuf_tidy(Ptr)),
        entry!(0x00ac_e0d0, stringbuf_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_bb80, stringbuf_overflow(Ptr, u32) -> u32),
        entry!(0x00ac_bf60, stringbuf_pbackfail(Ptr, u32) -> u32),
        entry!(0x00ac_c070, stringbuf_underflow(Ptr) -> u32),
        entry!(0x00ac_c1b0, stringbuf_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_c490, stringbuf_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ad_2f30, iterator_deref(Ptr) -> u32),
        entry!(0x00ad_3550, iterator_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00ac_fc10, filebuf_init(Ptr, u32, u32)),
        entry!(0x00ac_c970, filebuf_destroy(Ptr)),
        entry!(0x00ac_e1c0, filebuf_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ac_fab0, filebuf_open(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_da10, filebuf_imbue(Ptr, u32)),
        entry!(0x00ac_fb90, filebuf_close(Ptr) -> Ptr),
        entry!(0x00ac_fcd0, filebuf_end_write(Ptr) -> u8),
        entry!(0x00ac_c9f0, filebuf_overflow(Ptr, u32) -> u32),
        entry!(0x00ac_cef0, filebuf_pbackfail(Ptr, u32) -> u32),
        entry!(0x00ac_d060, filebuf_underflow(Ptr) -> u32),
        entry!(0x00ac_d100, filebuf_uflow(Ptr) -> u32),
        entry!(0x00ac_d5b0, filebuf_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_d760, filebuf_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_d930, filebuf_setbuf(Ptr, u32, u32) -> Ptr),
        entry!(0x00ac_d9a0, filebuf_sync(Ptr) -> u32),
        entry!(0x00ac_b720, locale_release(Ptr)),
        entry!(0x00ac_b770, facet_decref(Ptr) -> Ptr),
        entry!(0x00ac_e790, facet_incref(Ptr)),
        entry!(0x00ad_3a10, locale_getfacet(Ptr, u32) -> u32),
        entry!(0x00ad_38d0, use_ctype(Ptr) -> Ptr),
        entry!(0x00ad_4fd0, use_codecvt(Ptr) -> Ptr),
        entry!(0x00ad_3aa0, ctype_getcat(Ptr, Ptr) -> u32),
        entry!(0x00ad_5500, codecvt_getcat(u32, u32) -> u32),
        entry!(0x00ad_3ca0, locinfo_construct(Ptr, u32) -> Ptr),
        entry!(0x00ad_3db0, locinfo_destroy(Ptr)),
        entry!(0x00ad_3e60, locale_name(Ptr, Ptr) -> Ptr),
        entry!(0x00ad_3eb0, facet_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ad_3ee0, ctype_base_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ad_41a0, ctype_base_destroy(Ptr)),
        entry!(0x00ad_4110, ctype_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ad_41c0, ctype_tidy(Ptr)),
        entry!(0x00ad_3f20, ctype_tolower(Ptr, u32) -> u32),
        entry!(0x00ad_3f90, ctype_toupper(Ptr, u32) -> u32),
        entry!(0x00ad_3f50, ctype_tolower_range(Ptr, u32, u32) -> u32),
        entry!(0x00ad_3fc0, ctype_toupper_range(Ptr, u32, u32) -> u32),
        entry!(0x00ad_4000, ctype_widen(Ptr, u32) -> u8),
        entry!(0x00ad_4010, ctype_widen_range(Ptr, u32, u32, u32) -> u32),
        entry!(0x00ad_4040, ctype_widen_s(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_4080, ctype_narrow(Ptr, u32, u32) -> u8),
        entry!(0x00ad_4090, ctype_narrow_range(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_40d0, ctype_narrow_s(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_5670, codecvt_base_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ad_5730, codecvt_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ad_56b0, codecvt_in(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_56e0, codecvt_unshift(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_5700, codecvt_length(Ptr, u32, u32, u32, u32) -> u32),
    ]
}
