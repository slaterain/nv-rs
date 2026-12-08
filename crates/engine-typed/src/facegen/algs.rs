//! `FaceGen/algs.obj`'s translated functions, typed: the FaceGen SDK's algebra helpers (the
//! saturated float add, the pair parsers and the CSV reader and writer) and the MSVC 2008 C++
//! library's stream, string-container, locale and file-buffer code that the map places in the
//! same unit.
//!
//! Most of these reached the game through calls by address in the translation (a stream's
//! virtual calls, the string class's helpers); here each function's own body is plain Rust and
//! the callees outside this batch stay calls by address, exactly as the translation makes them.
//! Functions of this batch that the translation calls as plain Rust functions are called here
//! through `typed_call!`, so the switch, doubles and diagnostics see them; their call sites in
//! the translation were moved to `e.call` in this batch, so no `translation_calls_plainly`
//! entry names them.
//!
//! **Threads and floats.** The family's row is [`Threads::Both`], because other functions of it
//! run while a head is made on a loading thread; these functions are reached on the main thread
//! (face generation and the race menu), so the float maths is plain `f32` where the translation
//! uses x87 operations that round to a float on main, and each float test pins the main thread's
//! control word. The one double-precision chain (the saturated add's compare of the sum with
//! its magnitude) is exact at either precision.

use super::FAMILY;
use engine_core::abi::{Arg, Ret};
use engine_core::cxx_exception::try_catch;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `basic_ios` part of a stream with a virtual base: `this + [[this] + 4]`.
fn stream_base(e: &Engine, this: u32) -> u32 {
    let vbtable = e.mem.u32(this);
    this.wrapping_add(e.mem.u32(vbtable.wrapping_add(4)))
}

// Typed from 00acb7d0
/// Unnamed (thiscall, one word it does not read, `RET 4`): returns -1 (`OR EAX,-1`).
pub fn answer_minus_one(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0xffff_ffff
}

// Typed from 00acb7e0
/// Unnamed: thiscall that ignores `this` and returns `0xffffffff` (`OR EAX,-1`).
pub fn answer_minus_one_ignoring_this(_e: &mut Engine, _this: Ptr) -> u32 {
    0xffff_ffff
}

// Typed from 00acbb60
/// Unnamed: the default `basic_streambuf::setbuf` shape (thiscall, two words it does not
/// read, `RET 8`): returns `this`.
pub fn streambuf_setbuf_default(_e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> Ptr {
    this
}

// Typed from 00acad30
/// Unnamed: `vector<char>::operator[](index)` (thiscall, one word, `RET 4`): calls
/// `_invalid_parameter_noinfo` when the index is not below the size (`+0x10 - +0xc`,
/// unsigned) and returns `[+0xc] + index`.
pub fn vector_char_index(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    if index >= e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(base + 0xc).wrapping_add(index)
}

// Typed from 00acb5f0
/// Unnamed: the `basic_istream<char>` destructor at its virtual base (thiscall; the stream
/// starts 8 bytes below `this`): stores the vtable `010a30a8` at the stream's virtual base.
pub fn istream_vbase_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr().wrapping_sub(8);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
}

// Typed from 00aca4b0
/// The `basic_ios<char>` destructor (the map calls it `std::ios_base::operator_`; thiscall):
/// stores the vtables `010a2fa4` then `010a2f9c` and runs `_Ios_base_dtor` (`00ec3205`).
pub fn basic_ios_destructor(e: &mut Engine, this: Ptr) {
    destroy_ios(e, this.addr());
}

// Typed from 00aca300
/// Unnamed: the `ios_base::failure` destructor (thiscall): stores the vtables `010a3070` then
/// `010a307c`, destroys the message string at `+0xc` and runs `exception::~exception`.
pub fn ios_failure_destructor(e: &mut Engine, this: Ptr) {
    destroy_failure(e, this.addr());
}

// Typed from 00aca1e0
/// Unnamed: `runtime_error::what()` shape (thiscall): the characters of the message string
/// at `+0xc`, inline at `+0x10` when its capacity (`+0x24`) is below 0x10, else the pointer
/// at `+0x10`.
pub fn runtime_error_what(e: &mut Engine, this: Ptr) -> u32 {
    string_chars(e, this.addr() + 0xc)
}

/// `_invalid_parameter_noinfo` (`00ec7c56`, no arguments): the checked containers call it
/// when an iterator or index is out of range.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;

/// `ios_base::_Ios_base_dtor` (`00ec3205`, cdecl, one word).
const IOS_BASE_DTOR: u32 = 0x00ec_3205;

/// The `ios_base` and `basic_ios<char>` vtables (`.rdata`).
const IOS_BASE_VTABLE: u32 = 0x010a_2f9c;
const BASIC_IOS_VTABLE: u32 = 0x010a_2fa4;
/// The `basic_istream<char>` vtable (`.rdata`).
const ISTREAM_VTABLE: u32 = 0x010a_30a8;

/// The `ios_base::failure` and `runtime_error` vtables (`.rdata`).
const IOS_FAILURE_VTABLE: u32 = 0x010a_3070;
const RUNTIME_ERROR_VTABLE: u32 = 0x010a_307c;

/// `std::exception::~exception` (`00ec79a1`, thiscall).
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;

/// The string tidy (`0044a730`, `thiscall`, two words): `(0, 0)` makes a string empty, `(1,
/// 0)` destroys one.
const STRING_TIDY: u32 = 0x0044_a730;

/// The tail the stream destructors share: stores the `basic_ios` then the `ios_base` vtable
/// at `ios` and runs `_Ios_base_dtor` on it.
fn destroy_ios(e: &mut Engine, ios: u32) {
    e.mem.set_u32(ios, BASIC_IOS_VTABLE);
    e.mem.set_u32(ios, IOS_BASE_VTABLE);
    e.call(IOS_BASE_DTOR, &args![ios]);
}

/// The `ios_base::failure` destructor body [`ios_failure_destructor`] and the deleting
/// destructor share.
fn destroy_failure(e: &mut Engine, base: u32) {
    e.mem.set_u32(base, IOS_FAILURE_VTABLE);
    e.mem.set_u32(base, RUNTIME_ERROR_VTABLE);
    e.call(STRING_TIDY, &args![base + 0xc, 1u32, 0u32]);
    e.call(EXCEPTION_DTOR, &args![base]);
}

/// The characters of a string (`basic_string<char>`: inline at `+4` while its capacity at
/// `+0x18` is below 0x10, else the pointer at `+4`; length `+0x14`).
fn string_chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(0x18)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// The low byte of a word (`MOV AL, ..`).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// `memcpy_s` (`00ec7c66`, cdecl: destination, size, source, count).
const MEMCPY_S: u32 = 0x00ec_7c66;
/// `ungetc` (`00ecd5bf`, cdecl: the character, the file).
const CRT_UNGETC: u32 = 0x00ec_d5bf;

/// The bad stream offset (-1 in the exe) and the zero file-position state the seek functions
/// return (`.rdata`, words).
const BAD_OFFSET: u32 = 0x010f_1e40;
const ZERO_STATE: u32 = 0x0101_1d78;

/// The file position the default seeks return: the bad offset (`010f1e40`) at `+0`, zeros at
/// `+8` and `+0xc` and the zero state (`01011d78`) at `+0x10`; `+4` is left as it is.
fn bad_position(e: &mut Engine, out: Ptr) -> Ptr {
    let offset = e.global::<u32>(BAD_OFFSET);
    e.mem.set_u32(out.addr(), offset);
    e.mem.set_u32(out.addr() + 8, 0);
    e.mem.set_u32(out.addr() + 0xc, 0);
    let state = e.global::<u32>(ZERO_STATE);
    e.mem.set_u32(out.addr() + 0x10, state);
    out
}

// Typed from 00acb850
/// Unnamed (Ghidra's library match lists `basic_streambuf::xsgetn`; thiscall, two words,
/// `RET 8`): calls the buffer's slot `0x1c` with `(first, -1, second)` and returns its `EAX`.
pub fn streambuf_xsgetn_forward(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    e.vcall(this.addr(), 0x1c, &args![first, 0xffff_ffffu32, second])
        .u32()
}

// Typed from 00acb880
/// Unnamed: the `basic_streambuf::_Xsgetn_s(destination, size, count)` shape (thiscall,
/// three words, `RET 0xc`). While the count (signed) is positive: with characters in the get
/// area (`[[+0x30]]` when `[[+0x20]]` is set) it copies as many as fit the count
/// (`memcpy_s`, always given the original `size`) and moves the destination, the total, the
/// count, the available count and the read pointer; otherwise it takes one character
/// through the buffer's slot `0x14` (`uflow`), stopping at -1. Returns the total.
pub fn streambuf_xsgetn(e: &mut Engine, this: Ptr, destination: u32, size: u32, count: u32) -> u32 {
    let base = this.addr();
    let mut destination = destination;
    let mut count = count as i32;
    let mut total = 0u32;
    while count > 0 {
        let available = if e.mem.u32(e.mem.u32(base + 0x20)) == 0 {
            0
        } else {
            e.mem.u32(e.mem.u32(base + 0x30)) as i32
        };
        if available > 0 {
            let mut take = available;
            if count < take {
                take = count;
            }
            let source = e.mem.u32(e.mem.u32(base + 0x20));
            e.call(MEMCPY_S, &args![destination, size, source, take as u32]);
            destination = destination.wrapping_add(take as u32);
            total = total.wrapping_add(take as u32);
            count = count.wrapping_sub(take);
            let left_at = e.mem.u32(base + 0x30);
            let left = e.mem.u32(left_at).wrapping_sub(take as u32);
            e.mem.set_u32(left_at, left);
            let next_at = e.mem.u32(base + 0x20);
            let next = e.mem.u32(next_at).wrapping_add(take as u32);
            e.mem.set_u32(next_at, next);
        } else {
            let character = e.vcall(base, 0x14, &args![]).u32();
            if character == 0xffff_ffff {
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
/// Unnamed: the `basic_streambuf::xsputn(source, count)` shape (thiscall, two words,
/// `RET 8`). While the count (signed) is positive: with room in the put area (`[[+0x34]]`
/// when `[[+0x24]]` is set) it copies as many as fit (`memcpy_s` into the write pointer,
/// sized by the room) and moves the source, the total, the count, the room and the write
/// pointer; otherwise it writes one character through the buffer's slot 4 (`overflow`,
/// the byte zero-extended), stopping at -1. Returns the total.
pub fn streambuf_xsputn(e: &mut Engine, this: Ptr, source: u32, count: u32) -> u32 {
    let base = this.addr();
    let mut source = source;
    let mut count = count as i32;
    let mut total = 0u32;
    while count > 0 {
        let room = if e.mem.u32(e.mem.u32(base + 0x24)) == 0 {
            0
        } else {
            e.mem.u32(e.mem.u32(base + 0x34)) as i32
        };
        if room > 0 {
            let mut take = room;
            if count < take {
                take = count;
            }
            let destination = e.mem.u32(e.mem.u32(base + 0x24));
            e.call(
                MEMCPY_S,
                &args![destination, room as u32, source, take as u32],
            );
            source = source.wrapping_add(take as u32);
            total = total.wrapping_add(take as u32);
            count = count.wrapping_sub(take);
            let room_at = e.mem.u32(base + 0x34);
            let left = e.mem.u32(room_at).wrapping_sub(take as u32);
            e.mem.set_u32(room_at, left);
            let next_at = e.mem.u32(base + 0x24);
            let next = e.mem.u32(next_at).wrapping_add(take as u32);
            e.mem.set_u32(next_at, next);
        } else {
            let character = u32::from(e.mem.u8(source));
            if e.vcall(base, 4, &args![character]).u32() == 0xffff_ffff {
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
/// Unnamed: the default `basic_streambuf::seekoff` shape (thiscall, four words: the file
/// position it fills and three it does not read, `RET 0x10`): fills the bad position and
/// returns it.
pub fn streambuf_seekoff_default(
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
/// Unnamed: the default `basic_streambuf::seekpos` shape (thiscall, eight words: the file
/// position it fills and seven it does not read, `RET 0x20`): fills the bad position and
/// returns it.
#[allow(clippy::too_many_arguments)]
pub fn streambuf_seekpos_default(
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

// Typed from 00acbf60
/// Unnamed: the `basic_stringbuf<char>::pbackfail(ch)` shape (thiscall, one word, `RET 4`).
/// Fails (-1) without a read pointer, at the start of the area, or when the character
/// differs from the one before the read pointer in a constant buffer (mode bit 1). Otherwise
/// it gives back one character (count `[[+0x30]]` up, read pointer `[[+0x20]]` down), stores
/// the character there unless it is -1, and returns it (-1 gives 0, `not_eof`).
pub fn stringbuf_pbackfail(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(e.mem.u32(base + 0x20));
    if next == 0 || next <= e.mem.u32(e.mem.u32(base + 0x10)) {
        return 0xffff_ffff;
    }
    if character != 0xffff_ffff {
        let previous = e.mem.u8(e.mem.u32(e.mem.u32(base + 0x20)).wrapping_sub(1)) as i8;
        if low_byte(character) as i8 != previous && e.mem.u32(base + 0x40) & 2 != 0 {
            return 0xffff_ffff;
        }
    }
    let count_at = e.mem.u32(base + 0x30);
    let count = e.mem.u32(count_at).wrapping_add(1);
    e.mem.set_u32(count_at, count);
    let next_at = e.mem.u32(base + 0x20);
    let next = e.mem.u32(next_at).wrapping_sub(1);
    e.mem.set_u32(next_at, next);
    if character != 0xffff_ffff {
        let slot = e.mem.u32(e.mem.u32(base + 0x20));
        e.mem.set_u8(slot, low_byte(character));
    }
    if character != 0xffff_ffff {
        character
    } else {
        0
    }
}

// Typed from 00acc070
/// Unnamed: the `basic_stringbuf<char>::underflow()` shape (thiscall). -1 without a read
/// pointer; the byte at the read pointer while characters are left (`[[+0x30]]`). Otherwise,
/// unless reading is off (mode bit 2) or there is no write pointer, when the write pointer
/// or the high-water mark lies past the read pointer it raises the mark to the write pointer,
/// extends the read area to the mark and returns the byte at the read pointer; else -1.
pub fn stringbuf_underflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let at = |e: &Engine, slot: u32| e.mem.u32(e.mem.u32(base + slot));
    if at(e, 0x20) == 0 {
        return 0xffff_ffff;
    }
    if at(e, 0x20) < at(e, 0x20).wrapping_add(at(e, 0x30)) {
        return u32::from(e.mem.u8(at(e, 0x20)));
    }
    if e.mem.u32(base + 0x40) & 4 != 0
        || at(e, 0x24) == 0
        || (at(e, 0x24) <= at(e, 0x20) && e.mem.u32(base + 0x3c) <= at(e, 0x20))
    {
        return 0xffff_ffff;
    }
    if e.mem.u32(base + 0x3c) < at(e, 0x24) {
        let write_next = at(e, 0x24);
        e.mem.set_u32(base + 0x3c, write_next);
    }
    let next = at(e, 0x20);
    let start = at(e, 0x10);
    let mark = e.mem.u32(base + 0x3c);
    let target = e.mem.u32(base + 0x10);
    e.mem.set_u32(target, start);
    let target = e.mem.u32(base + 0x20);
    e.mem.set_u32(target, next);
    let target = e.mem.u32(base + 0x30);
    e.mem.set_u32(target, mark.wrapping_sub(next));
    u32::from(e.mem.u8(at(e, 0x20)))
}

// Typed from 00acd060
/// Unnamed: the `basic_filebuf<char>::underflow()` shape (thiscall): the byte at the read
/// pointer while characters are left; otherwise takes one through the buffer's slot `0x14`
/// (`uflow`) and, unless it is -1, gives it back through slot 8 (`pbackfail`). Returns the
/// character.
pub fn filebuf_underflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(e.mem.u32(base + 0x20));
    if next != 0
        && e.mem.u32(e.mem.u32(base + 0x20))
            < e.mem
                .u32(e.mem.u32(base + 0x20))
                .wrapping_add(e.mem.u32(e.mem.u32(base + 0x30)))
    {
        return u32::from(e.mem.u8(e.mem.u32(e.mem.u32(base + 0x20))));
    }
    let character = e.vcall(base, 0x14, &args![]).u32();
    if character == 0xffff_ffff {
        return character;
    }
    e.vcall(base, 8, &args![character]);
    character
}

// Typed from 00accef0
/// Unnamed: the `basic_filebuf<char>::pbackfail(ch)` shape (thiscall, one word, `RET 4`).
/// With a read pointer past the area start and the character -1 or equal to the byte before
/// it, steps the read pointer back and returns the character (-1 gives 0). Otherwise -1
/// without a file or for -1; without a converter it pushes the character back with `ungetc`
/// (the byte zero-extended) and returns it when that worked. Everything else returns -1: the
/// exe's branch that would keep the character in the buffer's own byte at `+0x40` is compiled
/// out (`XOR EAX,EAX; JZ`) and kept as such.
pub fn filebuf_pbackfail(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(e.mem.u32(base + 0x20));
    if next != 0 && e.mem.u32(e.mem.u32(base + 0x10)) < e.mem.u32(e.mem.u32(base + 0x20)) {
        let matches = character == 0xffff_ffff || {
            let previous = e.mem.u32(e.mem.u32(base + 0x20)).wrapping_sub(1);
            u32::from(e.mem.u8(previous)) == character
        };
        if matches {
            e.call(0x00ac_e930, &args![this]);
            return if character != 0xffff_ffff {
                character
            } else {
                0
            };
        }
    }
    if e.mem.u32(base + 0x4c) == 0 || character == 0xffff_ffff {
        return 0xffff_ffff;
    }
    if e.mem.u32(base + 0x3c) == 0 {
        let file = e.mem.u32(base + 0x4c);
        if e.call(CRT_UNGETC, &args![character & 0xff, file]).u32() != 0xffff_ffff {
            return character;
        }
    }
    // `XOR EAX,EAX; JZ`: the branch below is compiled out (the constant 0).
    if std::hint::black_box(0u32) != 0 {
        e.mem.set_u8(base + 0x40, low_byte(character));
        let target = e.mem.u32(base + 0x10);
        e.mem.set_u32(target, base + 0x40);
        let target = e.mem.u32(base + 0x20);
        e.mem.set_u32(target, base + 0x40);
        let target = e.mem.u32(base + 0x30);
        e.mem
            .set_u32(target, (base + 0x41).wrapping_sub(base + 0x40));
        return character;
    }
    0xffff_ffff
}

/// A checked vector iterator: calls `_invalid_parameter_noinfo` when the vector is null or
/// `at` lies outside `[first, last]` (`+0xc`, `+0x10`), then returns `(proxy, at)`, the proxy
/// being the vector's word at `+0`.
fn vector_iterator(e: &mut Engine, this: u32, at: u32) -> (u32, u32) {
    if this == 0 || e.mem.u32(this + 0xc) > at || at > e.mem.u32(this + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    (e.mem.u32(this), at)
}

/// Whether a tree node is the head (its "is nil" byte at `+0x45` set). Tree nodes: left
/// `+0`, parent `+4`, right `+8`, the value from `+0xc` (its key string first), colour
/// `+0x44`, "is nil" `+0x45`; the tree's head node is at `+0x18`, its size at `+0x1c`.
fn tree_is_nil(e: &Engine, node: u32) -> bool {
    e.mem.u8(node + 0x45) != 0
}

// Typed from 00ac9da0
/// The map names this body `std::getline<...>` (`cg`), but it is a forwarder (thiscall, one
/// word: a string; `RET 4`): the string's characters are inline at `+4` when its capacity
/// (`+0x18`) is below 0x10, else at the pointer at `+4`; it calls `00ac6100` (thiscall, four
/// words) on `this` with `(0, this[+0x14], characters, length)`, the length being the
/// string's `+0x14`, and returns that call's `EAX`.
pub fn string_forward(e: &mut Engine, this: Ptr, string: Ptr) -> u32 {
    let string = string.addr();
    let length = e.mem.u32(string + 0x14);
    let characters = string_chars(e, string);
    let own = e.mem.u32(this.addr() + 0x14);
    e.call(0x00ac_6100, &args![this, 0u32, own, characters, length])
        .u32()
}

// Typed from 00acaf50
/// Unnamed: the string-keyed tree's `insert(value)` (thiscall, two words: the `pair<iterator,
/// bool>` it fills and the value, `RET 8`). Walks down from the root comparing the value's
/// key with each node's ([`string_forward`], "less" when negative) to find the parent. The
/// multi-key branch is compiled out (`XOR EDX,EDX; JZ`) and kept as such. With an iterator
/// at the parent (`00ad1a50`): when the walk ended on a left turn and the parent is the
/// leftmost node (iterators checked against each other, `_invalid_parameter_noinfo`), it
/// inserts there (`00acf120`, "add left"); otherwise it steps the iterator back
/// (`00ad3450`) and inserts only when that node's key is less than the value's. The
/// result's byte `+8` says whether it inserted; otherwise the iterator is the existing
/// node's. Returns `out`.
pub fn tree_insert(e: &mut Engine, this: Ptr, out: Ptr, value: u32) -> Ptr {
    let base = this.addr();
    let head = e.mem.u32(base + 0x18);
    let mut node = e.mem.u32(head + 4);
    let mut parent = e.mem.u32(base + 0x18);
    let mut less = true;
    while !tree_is_nil(e, node) {
        parent = node;
        less = (typed_call!(
            FAMILY,
            0x00ac_9da0,
            string_forward(e, Ptr::new(value), Ptr::new(node + 0xc))
        ) as i32)
            < 0;
        node = if less {
            e.mem.u32(node)
        } else {
            e.mem.u32(node + 8)
        };
    }
    let write = |e: &mut Engine, iterator: u32, inserted: bool| {
        let first = e.mem.u32(iterator);
        let second = e.mem.u32(iterator + 4);
        e.mem.set_u32(out.addr(), first);
        e.mem.set_u32(out.addr() + 4, second);
        e.mem.set_u8(out.addr() + 8, u8::from(inserted));
        out
    };
    e.with_stack(0x28, |e, frame| {
        // Frame: the iterator at +0, the leftmost iterator at +8, the insert results at +0x10,
        // +0x18 and +0x20.
        let iterator = frame.addr();
        let leftmost = frame.addr() + 8;
        // `XOR EDX,EDX; JZ`: the multi-key branch is compiled out (the constant 0).
        if std::hint::black_box(0u32) != 0 {
            let made = e.call(
                0x00ac_f120,
                &args![this, frame.addr() + 0x10, less as u32, parent, value],
            );
            return write(e, made.u32(), true);
        }
        e.call(0x00ad_1a50, &args![iterator, parent, this]);
        if less {
            let head = e.mem.u32(base + 0x18);
            let first = e.mem.u32(head);
            e.call(0x00ad_1a50, &args![leftmost, first, this]);
            let proxy = e.mem.u32(iterator);
            if proxy == 0 || proxy != e.mem.u32(leftmost) {
                e.call(INVALID_PARAMETER, &args![]);
            }
            if e.mem.u32(iterator + 4) == e.mem.u32(leftmost + 4) {
                let made = e.call(
                    0x00ac_f120,
                    &args![this, frame.addr() + 0x18, 1u32, parent, value],
                );
                return write(e, made.u32(), true);
            }
            e.call(0x00ad_3450, &args![iterator]);
        }
        let found = e.mem.u32(iterator + 4);
        if (typed_call!(
            FAMILY,
            0x00ac_9da0,
            string_forward(e, Ptr::new(found + 0xc), Ptr::new(value))
        ) as i32)
            < 0
        {
            let made = e.call(
                0x00ac_f120,
                &args![this, frame.addr() + 0x20, less as u32, parent, value],
            );
            return write(e, made.u32(), true);
        }
        write(e, iterator, false)
    })
}

// Typed from 00acb1a0
/// Unnamed: the string-keyed tree's `clear()` (thiscall): erases every node under the root
/// (`00acf0b0`), then points the head's parent, left and right back at the head and zeroes
/// the size (`+0x1c`).
pub fn tree_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let root = e.mem.u32(e.mem.u32(base + 0x18) + 4);
    e.call(0x00ac_f0b0, &args![this, root]);
    let head = e.mem.u32(base + 0x18);
    e.mem.set_u32(head + 4, head);
    e.mem.set_u32(base + 0x1c, 0);
    let head = e.mem.u32(base + 0x18);
    e.mem.set_u32(head, head);
    let head = e.mem.u32(base + 0x18);
    e.mem.set_u32(head + 8, head);
}

// Typed from 00acb200
/// Unnamed: the string-keyed tree's `find(key)` (thiscall, two words: the iterator it fills
/// and the key, `RET 8`). Takes the lower bound (`00ad1790`) as a checked iterator
/// (`00ad1a50`) and the end iterator (the head; `_invalid_parameter_noinfo` for a null
/// tree or iterators of different trees); returns the lower bound unless it is the end or the
/// key is less than its key ([`string_forward`]), else a fresh end iterator. Returns `out`.
pub fn tree_find(e: &mut Engine, this: Ptr, out: Ptr, key: u32) -> Ptr {
    let base = this.addr();
    let bound = e.call(0x00ad_1790, &args![this, key]).u32();
    e.with_stack(0x18, |e, frame| {
        // Frame: the bound iterator at +0, the end iterator at +8, the second end at +0x10.
        let iterator = frame.addr();
        let end = frame.addr() + 8;
        let second_end = frame.addr() + 0x10;
        e.call(0x00ad_1a50, &args![iterator, bound, this]);
        let head = e.mem.u32(base + 0x18);
        e.mem.set_u32(end + 4, head);
        if base == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let proxy = e.mem.u32(base);
        e.mem.set_u32(end, proxy);
        let own = e.mem.u32(iterator);
        if own == 0 || own != e.mem.u32(end) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let mut result = second_end;
        let node = e.mem.u32(iterator + 4);
        if node != e.mem.u32(end + 4)
            && (typed_call!(
                FAMILY,
                0x00ac_9da0,
                string_forward(e, Ptr::new(key), Ptr::new(node + 0xc))
            ) as i32)
                >= 0
        {
            result = iterator;
        } else {
            let head = e.mem.u32(base + 0x18);
            e.mem.set_u32(second_end + 4, head);
            if base == 0 {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let proxy = e.mem.u32(base);
            e.mem.set_u32(second_end, proxy);
        }
        let first = e.mem.u32(result);
        let second = e.mem.u32(result + 4);
        e.mem.set_u32(out.addr(), first);
        e.mem.set_u32(out.addr() + 4, second);
        out
    })
}

// Typed from 00acab30
/// Unnamed: `vector<string>::push_back(value)` (thiscall, one word: the string, `RET 4`;
/// elements of 0x1c bytes from `+0xc`, last `+0x10`, end of storage `+0x14`, allocator at
/// `+8`). With room (size below capacity, sizes by signed division) it copy-constructs the
/// string at the end (`00ad5b00` with count 1; its two tag words are the zero byte and a
/// byte the exe leaves uninitialised, which the callee does not read) and moves the end on;
/// otherwise it inserts at a checked end iterator (`00acea50`).
pub fn vector_string_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    let first = e.mem.u32(base + 0xc);
    let size = ((e.mem.u32(base + 0x10).wrapping_sub(first)) as i32 / 0x1c) as u32;
    let capacity = if first == 0 {
        0
    } else {
        ((e.mem.u32(base + 0x14).wrapping_sub(first)) as i32 / 0x1c) as u32
    };
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_5b00, &args![last, 1u32, value, base + 8, 0u32, 0u32]);
        e.mem.set_u32(base + 0x10, last.wrapping_add(0x1c));
    } else {
        let last = e.mem.u32(base + 0x10);
        let (proxy, at) = vector_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            e.call(0x00ac_ea50, &args![this, out, proxy, at, value]);
        });
    }
}

// Typed from 00acac40
/// Unnamed: `vector<string>::clear()` (thiscall): builds checked iterators at the end
/// (`+0x10`) and then at the start (`+0xc`) and erases the range (`00aceb80`, the result
/// iterator in a stack local).
pub fn vector_string_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    let end = vector_iterator(e, base, last);
    let first = e.mem.u32(base + 0xc);
    let begin = vector_iterator(e, base, first);
    e.with_stack(8, |e, out| {
        e.call(
            0x00ac_eb80,
            &args![this, out, begin.0, begin.1, end.0, end.1],
        );
    });
}

// Typed from 00acad60
/// Unnamed: `vector<char>::push_back(value)` (thiscall, one word: a pointer to the
/// character, `RET 4`). With room (size below capacity, unsigned) it fills one element at the
/// end (`00ac3300`, cdecl: destination, count 1, value) and moves the end on by one;
/// otherwise it inserts at a checked end iterator (`00aceeb0`).
pub fn vector_char_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    let size = e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc));
    let capacity = if e.mem.u32(base + 0xc) == 0 {
        0
    } else {
        e.mem.u32(base + 0x14).wrapping_sub(e.mem.u32(base + 0xc))
    };
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ac_3300, &args![last, 1u32, value]);
        e.mem.set_u32(base + 0x10, last.wrapping_add(1));
    } else {
        let last = e.mem.u32(base + 0x10);
        let (proxy, at) = vector_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            e.call(0x00ac_eeb0, &args![this, out, proxy, at, value]);
        });
    }
}

// Typed from 00acae90
/// Unnamed: `vector<char>::clear()` (thiscall): builds checked iterators at the end and then
/// at the start and erases the range (`00acefd0`).
pub fn vector_char_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    let end = vector_iterator(e, base, last);
    let first = e.mem.u32(base + 0xc);
    let begin = vector_iterator(e, base, first);
    e.with_stack(8, |e, out| {
        e.call(
            0x00ac_efd0,
            &args![this, out, begin.0, begin.1, end.0, end.1],
        );
    });
}

/// `operator new` (`00401000`) and `operator delete` (`00401030`), cdecl, one word.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `std::_Lockit::_Lockit` (`00ec32e3`, thiscall, one word: the lock kind) and its destructor
/// (`00ec330b`, thiscall).
const LOCKIT_CTOR: u32 = 0x00ec_32e3;
const LOCKIT_DTOR: u32 = 0x00ec_330b;
/// `_CxxThrowException` (`00ec7894`, two words: the object and the throw information).
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `0044a4c0` (thiscall, one word: a C string): constructs a string from it; `0044a500`
/// (thiscall, one word: the string to copy): copy-constructs a string.
const STRING_FROM_C: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
/// `0044a580` (thiscall, three words: source string, offset, count): assigns part of a string.
const STRING_ASSIGN: u32 = 0x0044_a580;
/// `npos` of the string class (`.rdata`).
const STRING_NPOS: u32 = 0x0101_73f0;
/// `00ec78e0` (thiscall, no stack words): the `std::exception` base constructor.
const EXCEPTION_CTOR: u32 = 0x00ec_78e0;
/// The failure's throw information and the messages `"ios_base::badbit set"`,
/// `"ios_base::failbit set"`, `"ios_base::eofbit set"`.
const IOS_FAILURE_THROW_INFO: u32 = 0x0116_c3a4;
const MESSAGE_BADBIT: u32 = 0x010a_3084;
const MESSAGE_FAILBIT: u32 = 0x010a_3054;
const MESSAGE_EOFBIT: u32 = 0x010a_303c;
/// The stream buffer and file buffer vtables, the `basic_istream` and `basic_istringstream`
/// vtables and virtual-base tables, the `basic_stringbuf` vtable.
const STREAMBUF_VTABLE: u32 = 0x010a_30fc;
const FILEBUF_VTABLE: u32 = 0x010a_3138;
const ISTRINGSTREAM_VBTABLE: u32 = 0x010a_30b4;
const ISTREAM_VBTABLE: u32 = 0x010a_30ac;
const ISTRINGSTREAM_VTABLE: u32 = 0x010a_30a0;
const STRINGBUF_VTABLE: u32 = 0x010a_30c0;
/// `std::exception`'s copy constructor (`00ec7944`, thiscall, one word: the source).
const EXCEPTION_COPY: u32 = 0x00ec_7944;
/// The stream buffer's mutex unlock (`00ec3280`, thiscall).
const MUTEX_UNLOCK: u32 = 0x00ec_3280;
/// `std::uncaught_exception` (`00ec3241`, no arguments; the result is `AL`).
const UNCAUGHT_EXCEPTION: u32 = 0x00ec_3241;
/// `0044d670` (cdecl; the containers call it with the two words 1 and 0): allocates the
/// one-word container proxy.
const ALLOCATE_PROXY: u32 = 0x0044_d670;

/// The throw at the end of [`ios_base_clear`]: builds the message string (0x1c bytes) and the
/// `ios_base::failure` object (0x28 bytes, its string at `+0xc`) on the stack and throws the
/// object. The game does not return from the throw; the code after it destroys the message
/// string (`0044a730(1, 0)`) and leaves.
fn throw_ios_failure(e: &mut Engine, message: u32) {
    e.with_stack(0x44, |e, frame| {
        let string = frame.addr();
        let object = frame.addr() + 0x1c;
        e.call(STRING_FROM_C, &args![string, message]);
        e.call(EXCEPTION_CTOR, &args![object]);
        e.mem.set_u32(object, RUNTIME_ERROR_VTABLE);
        e.call(STRING_COPY, &args![object + 0xc, string]);
        e.mem.set_u32(object, IOS_FAILURE_VTABLE);
        e.call(CXX_THROW_EXCEPTION, &args![object, IOS_FAILURE_THROW_INFO]);
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
    });
}

// Typed from 00ac9bd0
/// Unnamed: the destructor of a pair of strings (thiscall): destroys the string at `+0x1c`,
/// then the one at `+0` (`0044a730(1, 0)`).
pub fn pair_of_strings_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(STRING_TIDY, &args![base + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![base, 1u32, 0u32]);
}

// Typed from 00ac9c30
/// `std::ios_base` scalar deleting destructor (the map's vtable name; thiscall, one word,
/// `RET 4`): stores the vtable `010a2f9c`, runs `_Ios_base_dtor` (`00ec3205`) and with flag
/// bit 0 frees `this`. Returns `this`.
pub fn ios_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, IOS_BASE_VTABLE);
    e.call(IOS_BASE_DTOR, &args![base]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

// Typed from 00ac9c70
/// Unnamed: a stream's virtual-base destructor (thiscall; `this` is the stream with its
/// virtual base `0x50` above): runs the stream's destructor [`istringstream_vbase_destructor`]
/// on `this + 0x50`, then destroys the `basic_ios` at the same address (vtables `010a2fa4`,
/// `010a2f9c`, `_Ios_base_dtor`).
pub fn stream_vbase_destructor_50(e: &mut Engine, this: Ptr) {
    let stream = this.addr() + 0x50;
    typed_call!(
        FAMILY,
        0x00ac_b610,
        istringstream_vbase_destructor(e, Ptr::new(stream))
    );
    destroy_ios(e, stream);
}

// Typed from 00ac9cb0
/// Unnamed: as [`stream_vbase_destructor_50`] with the offset `0x58` and the destructor
/// [`ifstream_vbase_destructor`].
pub fn stream_vbase_destructor_58(e: &mut Engine, this: Ptr) {
    let stream = this.addr() + 0x58;
    typed_call!(
        FAMILY,
        0x00ac_c8c0,
        ifstream_vbase_destructor(e, Ptr::new(stream))
    );
    destroy_ios(e, stream);
}

// Typed from 00ac9cf0
/// Unnamed: a container destructor (thiscall): empties it (`00ac_ede0`) and frees its
/// proxy, the word at `+0` (`operator delete`).
pub fn container_destructor(e: &mut Engine, this: Ptr) {
    e.call(0x00ac_ede0, &args![this]);
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00ac9d60
/// Unnamed: as [`stream_vbase_destructor_50`] with the offset `0x54` and the destructor
/// `00acdeb0`.
pub fn stream_vbase_destructor_54(e: &mut Engine, this: Ptr) {
    let stream = this.addr() + 0x54;
    e.call(0x00ac_deb0, &args![stream]);
    destroy_ios(e, stream);
}

/// The `catch(...)` block of the stream functions (`00ac9eba` and its seven like it):
/// `setstate(badbit, true)` on the stream's `basic_ios`, inlined in the exe. `clear` rethrows
/// when the stream's exception mask has a bit of the new state; otherwise the function goes on.
fn stream_catch_block(e: &mut Engine, stream: u32) {
    let base = stream_base(e, stream);
    typed_call!(
        FAMILY,
        0x00ac_a4e0,
        basic_ios_setstate(e, Ptr::new(base), 4, 1)
    );
}

// Typed from 00ac9df0
/// Unnamed: the `basic_ostream<char>::put(ch)` shape (thiscall, one word, `RET 4`). Builds an
/// output sentry on the stack (`00ad0210`); when it is good it writes the character byte
/// to the stream buffer (`[base + 0x28]`, `00ace8c0`) and an end of file (-1) means
/// `badbit`; a bad sentry means `badbit`. A nonzero state goes to [`basic_ios_setstate`] on
/// the `basic_ios` part. Then, unless `uncaught_exception()` (`00ec3241`), the sentry's stream
/// is flushed when it asks for it (`00ad03e0`), and the sentry is destroyed
/// ([`sentry_destructor`]). A C++ exception while writing goes to [`stream_catch_block`]
/// (`00ac9eba`). Returns `this`.
pub fn ostream_put(e: &mut Engine, this: Ptr, character: u32) -> Ptr {
    let stream = this.addr();
    e.with_stack(8, |e, sentry| {
        let mut state = 0u32;
        e.call(0x00ad_0210, &args![sentry, this]);
        if e.mem.u8(sentry.addr() + 4) == 0 {
            state |= 4;
        } else {
            try_catch(
                e,
                |e| {
                    let base = stream_base(e, stream);
                    let buffer = e.mem.u32(base + 0x28);
                    if e.call(0x00ac_e8c0, &args![buffer, character & 0xff]).u32() == 0xffff_ffff {
                        state |= 4;
                    }
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        let base = stream_base(e, stream);
        typed_call!(
            FAMILY,
            0x00ac_a4e0,
            basic_ios_setstate(e, Ptr::new(base), state, 0)
        );
        if !e.call(UNCAUGHT_EXCEPTION, &args![]).bool() {
            let owner = e.mem.u32(sentry.addr());
            e.call(0x00ad_03e0, &args![owner]);
        }
        typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, sentry));
    });
    this
}

// Typed from 00ac9ff0
/// `std::ios_base::clear(state, reraise)` (the map's name; thiscall, two words, `RET 8`):
/// stores `state & 0x17` at `+8`; returns when it has no bit in common with the exception mask
/// at `+0xc`. Otherwise, with the `reraise` byte set it rethrows (`_CxxThrowException(0, 0)`);
/// else it throws an `ios_base::failure` saying `badbit` (state bit 4), `failbit` (bit 2) or
/// `eofbit`. The throws do not return in the game; the code after each returns.
pub fn ios_base_clear(e: &mut Engine, this: Ptr, state: u32, reraise: u32) {
    let base = this.addr();
    e.mem.set_u32(base + 8, state & 0x17);
    if e.mem.u32(base + 8) & e.mem.u32(base + 0xc) == 0 {
        return;
    }
    if low_byte(reraise) != 0 {
        e.call(CXX_THROW_EXCEPTION, &args![0u32, 0u32]);
        return;
    }
    if e.mem.u32(base + 8) & e.mem.u32(base + 0xc) & 4 != 0 {
        throw_ios_failure(e, MESSAGE_BADBIT);
        return;
    }
    if e.mem.u32(base + 8) & e.mem.u32(base + 0xc) & 2 != 0 {
        throw_ios_failure(e, MESSAGE_FAILBIT);
        return;
    }
    throw_ios_failure(e, MESSAGE_EOFBIT);
}

// Typed from 00aca220
/// Unnamed: the `runtime_error` scalar deleting destructor (thiscall, one word, `RET 4`):
/// stores the vtable `010a307c`, destroys the message string at `+0xc` (`0044a730(1, 0)`),
/// runs `exception::~exception` (`00ec79a1`) and with flag bit 0 frees `this`. Returns
/// `this`.
pub fn runtime_error_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, RUNTIME_ERROR_VTABLE);
    e.call(STRING_TIDY, &args![base + 0xc, 1u32, 0u32]);
    e.call(EXCEPTION_DTOR, &args![base]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

// Typed from 00aca270
/// Unnamed: the `runtime_error` copy constructor (thiscall, one word: the source, `RET 4`):
/// copies the `exception` part (`00ec7944`), stores the vtable `010a307c`, initialises the
/// message string at `+0xc` (`0044a730(0, 0)`) and assigns it the source's
/// (`0044a580(source + 0xc, 0, npos)`). Returns `this`.
pub fn runtime_error_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let base = this.addr();
    e.call(EXCEPTION_COPY, &args![base, source]);
    e.mem.set_u32(base, RUNTIME_ERROR_VTABLE);
    e.call(STRING_TIDY, &args![base + 0xc, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![base + 0xc, source.addr() + 0xc, 0u32, npos],
    );
    this
}

// Typed from 00aca340
/// Unnamed: the `ios_base::failure` scalar deleting destructor (thiscall, one word,
/// `RET 4`): the destructor of [`ios_failure_destructor`], then with flag bit 0 frees `this`.
/// Returns `this`.
pub fn ios_failure_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_failure(e, this.addr());
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00aca390
/// Unnamed: the `ios_base::failure` copy constructor (thiscall, one word, `RET 4`): the
/// `runtime_error` copy ([`runtime_error_copy`]), then the vtable `010a3070`. Returns `this`.
pub fn ios_failure_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00ac_a270, runtime_error_copy(e, this, source));
    e.mem.set_u32(this.addr(), IOS_FAILURE_VTABLE);
    this
}

// Typed from 00aca3c0
/// Unnamed: the `basic_ostream<char>::flush()` shape (thiscall). When the state at
/// `base + 8` has neither `failbit` nor `badbit` (`& 6`), calls the stream buffer's
/// (`base + 0x28`, not checked for null) slot `0x30` (`sync`); -1 means `badbit`, given to
/// the state as [`basic_ios_setstate`] does. Returns `this`.
pub fn ostream_flush(e: &mut Engine, this: Ptr) -> Ptr {
    let stream = this.addr();
    let mut state = 0u32;
    let base = stream_base(e, stream);
    if e.mem.u32(base + 8) & 6 == 0 {
        let buffer = e.mem.u32(base + 0x28);
        if e.vcall(buffer, 0x30, &args![]).u32() == 0xffff_ffff {
            state |= 4;
        }
    }
    let base = stream_base(e, stream);
    typed_call!(
        FAMILY,
        0x00ac_a4e0,
        basic_ios_setstate(e, Ptr::new(base), state, 0)
    );
    this
}

// Typed from 00aca4e0
/// Unnamed: `basic_ios::setstate(state, reraise)` (thiscall, two words, `RET 8`). With a
/// nonzero `state` calls `clear` ([`ios_base_clear`]) with the state at `+8` or `state`,
/// plus `badbit` (4) when the stream buffer at `+0x28` is null, and the `reraise` byte
/// (zero-extended).
pub fn basic_ios_setstate(e: &mut Engine, this: Ptr, state: u32, reraise: u32) {
    let base = this.addr();
    if state == 0 {
        return;
    }
    let mut new_state = e.mem.u32(base + 8) | state;
    if e.mem.u32(base + 0x28) == 0 {
        new_state |= 4;
    }
    typed_call!(
        FAMILY,
        0x00ac_9ff0,
        ios_base_clear(e, this, new_state, reraise & 0xff)
    );
}

/// The single-character input both `get` shapes share: zeroes the count at `+4`, builds an
/// input sentry on the stack (`00ad2fa0`, its "good" byte from `00ace390` with `noskip` 1); a
/// bad sentry gives -1. Otherwise `read` takes the character from the stream buffer
/// (`[base + 0x28]`) and returns it with the state bits for an end of file; a C++ exception
/// there goes to [`stream_catch_block`] and the result stays 0 (`[EBP-0x20]`). The state
/// goes to [`basic_ios_setstate`]; the sentry is destroyed ([`sentry_destructor`]).
fn get_character(e: &mut Engine, this: Ptr, read: fn(&mut Engine, u32, u32) -> (u32, u32)) -> u32 {
    let stream = this.addr();
    e.with_stack(8, |e, sentry| {
        let mut state = 0u32;
        let mut result = 0u32;
        e.mem.set_u32(stream + 4, 0);
        e.call(0x00ad_2fa0, &args![sentry, this]);
        let owner = e.mem.u32(sentry.addr());
        let good = low_byte(e.call(0x00ac_e390, &args![owner, 1u32]).u32());
        e.mem.set_u8(sentry.addr() + 4, good);
        if good == 0 {
            result = 0xffff_ffff;
        } else {
            try_catch(
                e,
                |e| {
                    let base = stream_base(e, stream);
                    let buffer = e.mem.u32(base + 0x28);
                    let (character, bits) = read(e, stream, buffer);
                    state |= bits;
                    result = character;
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        let base = stream_base(e, stream);
        typed_call!(
            FAMILY,
            0x00ac_a4e0,
            basic_ios_setstate(e, Ptr::new(base), state, 0)
        );
        typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, sentry));
        result
    })
}

// Typed from 00aca560
/// Unnamed: the `basic_istream<char>::get()` shape (thiscall). Zeroes the count at `+4`; with
/// a good sentry (see the helper) takes a character from the stream buffer
/// (`00ace860`, `sbumpc`): -1 sets `eofbit | failbit` (3), anything else counts one
/// (`+4`). Returns the character, or -1.
pub fn istream_get(e: &mut Engine, this: Ptr) -> u32 {
    get_character(e, this, |e, stream, buffer| {
        let character = e.call(0x00ac_e860, &args![buffer]).u32();
        if character == 0xffff_ffff {
            (character, 3)
        } else {
            let count = e.mem.u32(stream + 4).wrapping_add(1);
            e.mem.set_u32(stream + 4, count);
            (character, 0)
        }
    })
}

// Typed from 00aca780
/// Unnamed (thiscall): forwards to the sentry destructor [`sentry_destructor`].
pub fn sentry_destructor_forward(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, this));
}

// Typed from 00aca7a0
/// Unnamed: the `basic_istream<char>::peek()` shape (thiscall). Zeroes the count at `+4`;
/// with a good sentry looks at the stream buffer's next character ([`streambuf_sgetc`],
/// `sgetc`): -1 sets `eofbit` (1). Returns the character, or -1.
pub fn istream_peek(e: &mut Engine, this: Ptr) -> u32 {
    get_character(e, this, |e, _, buffer| {
        let character = typed_call!(FAMILY, 0x00ac_a9f0, streambuf_sgetc(e, Ptr::new(buffer)));
        (character, u32::from(character == 0xffff_ffff))
    })
}

// Typed from 00aca9a0
/// Unnamed: the stream sentry destructor (thiscall; the sentry's word `+0` is its stream):
/// when the stream's buffer (`base + 0x28`) is set, unlocks its mutex at `+4` (`00ec3280`).
pub fn sentry_destructor(e: &mut Engine, this: Ptr) {
    let stream = e.mem.u32(this.addr());
    let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
    if buffer != 0 {
        let stream = e.mem.u32(this.addr());
        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
        e.call(MUTEX_UNLOCK, &args![buffer + 4]);
    }
}

// Typed from 00aca9f0
/// Unnamed: the `basic_streambuf::sgetc()` shape (thiscall). The characters available are
/// `[[+0x30]]` when the read pointer `[[+0x20]]` is set, else 0; with more than 0 (signed) it
/// returns the byte at the read pointer, otherwise the buffer's slot `0x10` (`underflow`).
pub fn streambuf_sgetc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let available = if e.mem.u32(e.mem.u32(base + 0x20)) == 0 {
        0
    } else {
        e.mem.u32(e.mem.u32(base + 0x30)) as i32
    };
    if available <= 0 {
        e.vcall(base, 0x10, &args![]).u32()
    } else {
        let next = e.mem.u32(e.mem.u32(base + 0x20));
        u32::from(e.mem.u8(next))
    }
}

// Typed from 00acaa50
/// Unnamed: a container constructor (thiscall). Allocates its proxy (`0044d670(1, 0)`),
/// stores `this` in it when that succeeded and the proxy (or 0) at `+0`, then initialises
/// the rest (`00aced20` with 0). Returns `this`.
pub fn container_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    let stored = if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
        proxy
    } else {
        0
    };
    e.mem.set_u32(this.addr(), stored);
    e.call(0x00ac_ed20, &args![this, 0u32]);
    this
}

// Typed from 00acb310
/// Unnamed: a pair of strings' constructor (thiscall, two words: the two source strings,
/// `RET 8`): initialises the string at `+0` (`0044a730(0, 0)`) and assigns it the first
/// (`0044a580(first, 0, npos)`), then the same for the string at `+0x1c` and the second.
/// Returns `this`.
pub fn string_pair_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    e.call(STRING_TIDY, &args![base, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![base, first, 0u32, npos]);
    e.call(STRING_TIDY, &args![base + 0x1c, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![base + 0x1c, second, 0u32, npos]);
    this
}

// Typed from 00acb4d0
/// Unnamed: the `basic_istringstream<char>(string, mode)` constructor (RTTI of the vtables it
/// stores; thiscall, three words: the string, the open mode and the "construct the virtual base" flag, `RET 0xc`). With the flag it
/// stores the virtual-base table `010a30b4` and the `ios_base` and `basic_ios` vtables at
/// `+0x50`; a compiled-out branch (`XOR EDX,EDX; JZ`, kept as such) would store `010a30ac` and
/// the same vtables at `+8`. Stores `010a30a8` at the virtual base, zeroes the count at `+4`,
/// initialises the `basic_ios` with the buffer at `+8` (`00ad0470`, no standard stream),
/// stores `010a30a0` at the virtual base and constructs the string buffer at `+8` from the
/// string with the mode plus `in` (1) (`00acf900`). Returns `this`.
pub fn istringstream_construct(
    e: &mut Engine,
    this: Ptr,
    string: u32,
    mode: u32,
    construct_base: u32,
) -> Ptr {
    let base = this.addr();
    if construct_base != 0 {
        e.mem.set_u32(base, ISTRINGSTREAM_VBTABLE);
        e.mem.set_u32(base + 0x50, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 0x50, BASIC_IOS_VTABLE);
    }
    // `XOR EDX,EDX; JZ`: this branch is compiled out (the constant 0).
    if std::hint::black_box(0u32) != 0 {
        e.mem.set_u32(base, ISTREAM_VBTABLE);
        e.mem.set_u32(base + 8, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 8, BASIC_IOS_VTABLE);
    }
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
    e.mem.set_u32(base + 4, 0);
    let ios = stream_base(e, base);
    e.call(0x00ad_0470, &args![ios, base + 8, 0u32]);
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, ISTRINGSTREAM_VTABLE);
    e.call(0x00ac_f900, &args![base + 8, string, mode | 1]);
    this
}

// Typed from 00acb610
/// Unnamed: the `basic_istringstream<char>` destructor at its virtual base (thiscall; the
/// stream starts 0x50 bytes below `this`): stores `010a30a0` at the virtual base, the
/// `basic_stringbuf` vtable `010a30c0` at the buffer (`this - 0x48`), frees its buffers
/// (`00acf9e0`) and runs the stream-buffer destructor ([`streambuf_destructor`]), then stores
/// `010a30a8` at the virtual base.
pub fn istringstream_vbase_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr().wrapping_sub(0x50);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, ISTRINGSTREAM_VTABLE);
    let buffer = this.addr().wrapping_sub(0x48);
    e.mem.set_u32(buffer, STRINGBUF_VTABLE);
    e.call(0x00ac_f9e0, &args![buffer]);
    typed_call!(
        FAMILY,
        0x00ac_b6b0,
        streambuf_destructor(e, Ptr::new(buffer))
    );
    let stream = buffer.wrapping_sub(8);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
}

// Typed from 00acb6b0
/// Unnamed: the `basic_streambuf<char>` destructor body (thiscall). Stores the vtable
/// `010a30fc`; when the locale holder at `+0x38` is set it releases its facet
/// ([`locale_holder_destructor`]) and frees the holder (`operator delete`; the compiler's
/// always-true delete flag is kept as such); then destroys the mutex at `+4` (`00ec3260`).
pub fn streambuf_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, STREAMBUF_VTABLE);
    let holder = e.mem.u32(base + 0x38);
    if holder != 0 {
        typed_call!(
            FAMILY,
            0x00ac_b720,
            locale_holder_destructor(e, Ptr::new(holder))
        );
        // `MOV ECX,1; AND ECX,1; JZ`: the delete flag is the constant 1.
        let delete_flag = std::hint::black_box(1u32);
        if delete_flag & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![holder]);
        }
    }
    e.call(0x00ec_3260, &args![base + 4]);
}

// Typed from 00acb720
/// Unnamed: the locale destructor shape (thiscall on a one-word holder). When the facet
/// pointer at `+0` is set it drops a reference ([`facet_decref`]); when that returns the
/// facet (no references left) it calls the facet's slot 0 (its deleting destructor) with 1.
pub fn locale_holder_destructor(e: &mut Engine, this: Ptr) {
    let facet = e.mem.u32(this.addr());
    if facet != 0 {
        let released = typed_call!(FAMILY, 0x00ac_b770, facet_decref(e, Ptr::new(facet)));
        if released.addr() != 0 {
            e.vcall(released.addr(), 0, &args![1u32]);
        }
    }
}

// Typed from 00acb770
/// `std::locale::facet::_Decref` (Ghidra library match; thiscall). Under a `_Lockit(0)` (4
/// bytes on the stack) it decrements the reference count at `+4` unless it is 0 or
/// `0xffffffff`; returns `this` when the count is then 0, else 0.
pub fn facet_decref(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.with_stack(4, |e, lock| {
        e.call(LOCKIT_CTOR, &args![lock, 0u32]);
        let count = e.mem.u32(base + 4);
        if count > 0 && count < 0xffff_ffff {
            e.mem.set_u32(base + 4, count - 1);
        }
        let result = if e.mem.u32(base + 4) == 0 { base } else { 0 };
        e.call(LOCKIT_DTOR, &args![lock]);
        Ptr::new(result)
    })
}

// Typed from 00acb7f0
/// Unnamed: the `basic_streambuf::uflow()` shape (thiscall): calls the buffer's slot `0x10`
/// (`underflow`); -1 gives -1, otherwise the byte at the read pointer, which
/// `00ace970` returns and moves on.
pub fn streambuf_uflow(e: &mut Engine, this: Ptr) -> u32 {
    if e.vcall(this.addr(), 0x10, &args![]).u32() == 0xffff_ffff {
        return 0xffff_ffff;
    }
    let next = e.call(0x00ac_e970, &args![this]).u32();
    u32::from(e.mem.u8(next))
}

/// The `basic_ifstream<char>` virtual-base table and vtable (`.rdata`, RTTI checked).
const IFSTREAM_VBTABLE: u32 = 0x010a_3178;
const IFSTREAM_VTABLE: u32 = 0x010a_3174;

// Typed from 00acc6c0
/// Unnamed: the `basic_ifstream<char>(name, mode, protection)` constructor (RTTI of its
/// vtables) (thiscall, four words: the file name, the open mode, the protection and the
/// "construct the virtual base" flag, `RET 0x10`). With the flag it stores the virtual-base
/// table `010a3178` and the `ios_base`/`basic_ios` vtables at `+0x58`; a compiled-out branch
/// (`XOR EDX,EDX; JZ`, kept) would store `010a30ac` and the same at `+8`. Stores `010a30a8`
/// at the virtual base, zeroes the count at `+4`, initialises the `basic_ios` with the
/// buffer at `+8` (`00ad0470`), stores `010a3174` at the virtual base, constructs the file
/// buffer at `+8` (`00ad0630`, vtable `010a3138`, `00acfc10` with no file) and opens the name
/// with the mode plus `in` (`00acfab0`); a failed open sets `failbit` (the compiler's
/// always-true test is kept), plus `badbit` without a buffer. Returns `this`.
pub fn ifstream_construct(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    mode: u32,
    protection: u32,
    construct_base: u32,
) -> Ptr {
    let base = this.addr();
    if construct_base != 0 {
        e.mem.set_u32(base, IFSTREAM_VBTABLE);
        e.mem.set_u32(base + 0x58, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 0x58, BASIC_IOS_VTABLE);
    }
    // `XOR EDX,EDX; JZ`: this branch is compiled out (the constant 0).
    if std::hint::black_box(0u32) != 0 {
        e.mem.set_u32(base, ISTREAM_VBTABLE);
        e.mem.set_u32(base + 8, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 8, BASIC_IOS_VTABLE);
    }
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
    e.mem.set_u32(base + 4, 0);
    let ios = stream_base(e, base);
    e.call(0x00ad_0470, &args![ios, base + 8, 0u32]);
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, IFSTREAM_VTABLE);
    let buffer = Ptr::<()>::new(base + 8);
    e.call(0x00ad_0630, &args![buffer]);
    e.mem.set_u32(buffer.addr(), FILEBUF_VTABLE);
    e.call(0x00ac_fc10, &args![buffer, 0u32, 0u32]);
    if e.call(0x00ac_fab0, &args![buffer, name, mode | 1, protection])
        .u32()
        == 0
    {
        let ios = stream_base(e, base);
        // `MOV ECX,2; TEST ECX,ECX; JZ`: the state is the constant 2.
        let state = std::hint::black_box(2u32);
        if state != 0 {
            let mut new_state = e.mem.u32(ios + 8) | state;
            if e.mem.u32(ios + 0x28) == 0 {
                new_state |= 4;
            }
            typed_call!(
                FAMILY,
                0x00ac_9ff0,
                ios_base_clear(e, Ptr::new(ios), new_state, 0)
            );
        }
    }
    this
}

// Typed from 00acc8c0
/// Unnamed: the destructor at the virtual base of the stream [`ifstream_construct`] builds
/// (thiscall; the stream starts 0x58 bytes below `this`): stores `010a3174` at the virtual
/// base, the file buffer vtable `010a3138` at the buffer (`this - 0x50`), closes an open file
/// (byte `+0x48` of the buffer, `00acfb90`), runs the stream-buffer destructor
/// ([`streambuf_destructor`]) and stores `010a30a8` at the virtual base.
pub fn ifstream_vbase_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr().wrapping_sub(0x58);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, IFSTREAM_VTABLE);
    let buffer = this.addr().wrapping_sub(0x50);
    e.mem.set_u32(buffer, FILEBUF_VTABLE);
    if e.mem.u8(buffer + 0x48) != 0 {
        e.call(0x00ac_fb90, &args![buffer]);
    }
    typed_call!(
        FAMILY,
        0x00ac_b6b0,
        streambuf_destructor(e, Ptr::new(buffer))
    );
    let stream = buffer.wrapping_sub(8);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
}

/// The character allocator (`0065f7a0`, thiscall, one word: the count).
const ALLOCATE_CHARACTERS: u32 = 0x0065_f7a0;

// Typed from 00acbb80
/// Unnamed: the `basic_stringbuf<char>::overflow(ch)` shape (thiscall, one word, `RET 4`; the
/// mode at `+0x40`: bit 0 owns the buffer, bit 1 constant, bit 2 no reading, bit 3 append;
/// `+0x3c` the high-water mark; `+0x44` the allocator). In append mode it first moves the
/// write pointer up to the mark. An end of file (-1) returns 0 (`not_eof`; the exe's other
/// arm, the character itself, cannot be taken there and is kept). With room left it stores
/// the character at the write pointer (`basic_streambuf_pninc`); a constant buffer returns -1.
/// Otherwise it grows the buffer: by half its size, at least 0x20, halved while the sum
/// would pass `0x7fffffff`; allocates (`0065f7a0`), copies the old contents (`memcpy_s`) and
/// moves every pointer (the read pointers too, or with no reading a null read area), frees
/// an owned old buffer, takes ownership and stores the character. Returns the character.
pub fn stringbuf_overflow(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let at = |e: &Engine, slot: u32| e.mem.u32(e.mem.u32(base + slot));
    let set = |e: &mut Engine, slot: u32, value: u32| {
        let target = e.mem.u32(base + slot);
        e.mem.set_u32(target, value);
    };
    if e.mem.u32(base + 0x40) & 8 != 0 && at(e, 0x24) != 0 && at(e, 0x24) < e.mem.u32(base + 0x3c) {
        let end = at(e, 0x24).wrapping_add(at(e, 0x34));
        let start = at(e, 0x14);
        let mark = e.mem.u32(base + 0x3c);
        set(e, 0x14, start);
        set(e, 0x24, mark);
        set(e, 0x34, end.wrapping_sub(mark));
    }
    if character == 0xffff_ffff {
        // `not_eof`: the exe's `NEG`/`SBB`/`ADD 1` of -1 gives 0.
        return if character != 0xffff_ffff {
            character
        } else {
            0
        };
    }
    let next = at(e, 0x24);
    if next != 0 && at(e, 0x24) < at(e, 0x24).wrapping_add(at(e, 0x34)) {
        let slot = e.call(0x00ac_ea00, &args![this]).u32();
        e.mem.set_u8(slot, low_byte(character));
        return character;
    }
    if e.mem.u32(base + 0x40) & 2 != 0 {
        return 0xffff_ffff;
    }
    let old_size = if at(e, 0x24) == 0 {
        0
    } else {
        at(e, 0x24)
            .wrapping_add(at(e, 0x34))
            .wrapping_sub(at(e, 0x10))
    };
    let mut total = old_size;
    let mut growth = if total >> 1 < 0x20 { 0x20 } else { total >> 1 };
    let mut fresh = 0u32;
    let old = at(e, 0x10);
    while growth > 0 && 0x7fff_ffffu32.wrapping_sub(growth) < total {
        growth >>= 1;
    }
    if growth > 0 {
        total = total.wrapping_add(growth);
        fresh = e
            .call(ALLOCATE_CHARACTERS, &args![base + 0x44, total])
            .u32();
    }
    if old_size > 0 {
        e.call(MEMCPY_S, &args![fresh, total, old, old_size]);
    }
    if old_size == 0 {
        e.mem.set_u32(base + 0x3c, fresh);
        set(e, 0x14, fresh);
        set(e, 0x24, fresh);
        set(e, 0x34, fresh.wrapping_add(total).wrapping_sub(fresh));
        if e.mem.u32(base + 0x40) & 4 != 0 {
            set(e, 0x10, fresh);
            set(e, 0x20, 0);
            set(e, 0x30, fresh);
        } else {
            set(e, 0x10, fresh);
            set(e, 0x20, fresh);
            set(e, 0x30, fresh.wrapping_add(1).wrapping_sub(fresh));
        }
    } else {
        let mark = e.mem.u32(base + 0x3c).wrapping_sub(old).wrapping_add(fresh);
        e.mem.set_u32(base + 0x3c, mark);
        let next = at(e, 0x24);
        let start = at(e, 0x14);
        let moved = next.wrapping_sub(old).wrapping_add(fresh);
        set(e, 0x14, start.wrapping_sub(old).wrapping_add(fresh));
        set(e, 0x24, moved);
        set(e, 0x34, fresh.wrapping_add(total).wrapping_sub(moved));
        if e.mem.u32(base + 0x40) & 4 != 0 {
            set(e, 0x10, fresh);
            set(e, 0x20, 0);
            set(e, 0x30, fresh);
        } else {
            let write_next = at(e, 0x24);
            let read_next = at(e, 0x20);
            let moved_read = read_next.wrapping_sub(old).wrapping_add(fresh);
            set(e, 0x10, fresh);
            set(e, 0x20, moved_read);
            set(e, 0x30, write_next.wrapping_add(1).wrapping_sub(moved_read));
        }
    }
    if e.mem.u32(base + 0x40) & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![old]);
    }
    let mode = e.mem.u32(base + 0x40) | 1;
    e.mem.set_u32(base + 0x40, mode);
    let slot = e.call(0x00ac_ea00, &args![this]).u32();
    e.mem.set_u8(slot, low_byte(character));
    character
}

/// The checked move of one area to a new offset that both seek shapes share: with the offset
/// negative or past the high-water mark (`+0x3c`) from the area start (`[[+0x10]]`, signed)
/// the result is the bad offset (`010f1e40`); otherwise the area's next pointer (`next_slot`)
/// moves to the start plus the offset and its count (`count_slot`) shrinks by the same
/// amount.
fn string_buffer_seek_area(
    e: &mut Engine,
    base: u32,
    offset: u32,
    next_slot: u32,
    count_slot: u32,
) -> Result<(), u32> {
    let start = e.mem.u32(e.mem.u32(base + 0x10));
    let limit = e.mem.u32(base + 0x3c).wrapping_sub(start);
    if (offset as i32) < 0 || (offset as i32) > limit as i32 {
        return Err(e.global::<u32>(BAD_OFFSET));
    }
    let start = e.mem.u32(e.mem.u32(base + 0x10));
    let next = e.mem.u32(e.mem.u32(base + next_slot));
    let delta = start.wrapping_sub(next).wrapping_add(offset);
    let count_at = e.mem.u32(base + count_slot);
    let count = e.mem.u32(count_at).wrapping_sub(delta);
    e.mem.set_u32(count_at, count);
    let next_at = e.mem.u32(base + next_slot);
    let next = e.mem.u32(next_at).wrapping_add(delta);
    e.mem.set_u32(next_at, next);
    Ok(())
}

/// After a read-area seek in a buffer that also writes: the write pointer goes to the read
/// pointer and the write count to the end of the put area from there.
fn string_buffer_sync_put(e: &mut Engine, base: u32) {
    let at = |e: &Engine, slot: u32| e.mem.u32(e.mem.u32(base + slot));
    let end = at(e, 0x24).wrapping_add(at(e, 0x34));
    let next = at(e, 0x20);
    let start = at(e, 0x14);
    let target = e.mem.u32(base + 0x14);
    e.mem.set_u32(target, start);
    let target = e.mem.u32(base + 0x24);
    e.mem.set_u32(target, next);
    let target = e.mem.u32(base + 0x34);
    e.mem.set_u32(target, end.wrapping_sub(next));
}

/// Raises the high-water mark (`+0x3c`) to the write pointer when that is set and above it.
fn string_buffer_raise_mark(e: &mut Engine, base: u32) {
    let write_next = e.mem.u32(e.mem.u32(base + 0x24));
    if write_next != 0 && e.mem.u32(base + 0x3c) < e.mem.u32(e.mem.u32(base + 0x24)) {
        let write_next = e.mem.u32(e.mem.u32(base + 0x24));
        e.mem.set_u32(base + 0x3c, write_next);
    }
}

/// Fills a file position with `offset` at `+0`, zeros at `+8` and `+0xc` and the zero state
/// (`01011d78`) at `+0x10`.
fn write_position(e: &mut Engine, out: Ptr, offset: u32) -> Ptr {
    e.mem.set_u32(out.addr(), offset);
    e.mem.set_u32(out.addr() + 8, 0);
    e.mem.set_u32(out.addr() + 0xc, 0);
    let state = e.global::<u32>(ZERO_STATE);
    e.mem.set_u32(out.addr() + 0x10, state);
    out
}

// Typed from 00acc1b0
/// Unnamed: the `basic_stringbuf<char>::seekoff(offset, way, mode)` shape (thiscall, four
/// words: the file position it fills, the offset, the direction and the mode, `RET 0x10`).
/// Raises the high-water mark to the write pointer first. With `in` (mode bit 0) and a read
/// area it makes the offset absolute (end: from the mark; current: from the read pointer,
/// unless `out` is also asked; beginning as is; anything else the bad offset), moves the read
/// pointer there when it is in range (else the bad offset) and with `out` and a write area
/// moves the write pointer along. Otherwise with `out` and a write area the same on the
/// write pointer; else the bad offset. Returns the position (the offset, zeros and the zero
/// state).
pub fn stringbuf_seekoff(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    offset: u32,
    way: u32,
    mode: u32,
) -> Ptr {
    let base = this.addr();
    let at = |e: &Engine, slot: u32| e.mem.u32(e.mem.u32(base + slot));
    let mut offset = offset;
    string_buffer_raise_mark(e, base);
    if mode & 1 != 0 && at(e, 0x20) != 0 {
        if way == 2 {
            offset = e
                .mem
                .u32(base + 0x3c)
                .wrapping_sub(at(e, 0x10))
                .wrapping_add(offset);
        } else if way == 1 && mode & 2 == 0 {
            offset = at(e, 0x20).wrapping_sub(at(e, 0x10)).wrapping_add(offset);
        } else if way != 0 {
            offset = e.global::<u32>(BAD_OFFSET);
        }
        match string_buffer_seek_area(e, base, offset, 0x20, 0x30) {
            Ok(()) => {
                if mode & 2 != 0 && at(e, 0x24) != 0 {
                    string_buffer_sync_put(e, base);
                }
            }
            Err(bad) => offset = bad,
        }
    } else if mode & 2 != 0 && at(e, 0x24) != 0 {
        if way == 2 {
            offset = e
                .mem
                .u32(base + 0x3c)
                .wrapping_sub(at(e, 0x10))
                .wrapping_add(offset);
        } else if way == 1 {
            offset = at(e, 0x24).wrapping_sub(at(e, 0x10)).wrapping_add(offset);
        } else if way != 0 {
            offset = e.global::<u32>(BAD_OFFSET);
        }
        if let Err(bad) = string_buffer_seek_area(e, base, offset, 0x24, 0x34) {
            offset = bad;
        }
    } else {
        offset = e.global::<u32>(BAD_OFFSET);
    }
    write_position(e, out, offset)
}

// Typed from 00acc490
/// Unnamed: the `basic_stringbuf<char>::seekpos(position, mode)` shape (thiscall, eight words:
/// the file position it fills, the six words of the position passed by value and the mode,
/// `RET 0x20`). The offset is the position's `+0` plus its file position's low word (`+8`).
/// Raises the high-water mark first. Unless the offset is the bad offset: with `in` and a
/// read area it moves the read pointer there (in range, else the bad offset) and with `out`
/// and a write area the write pointer along; otherwise with `out` and a write area it moves
/// the write pointer; else the bad offset. Returns the position.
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
    let at = |e: &Engine, slot: u32| e.mem.u32(e.mem.u32(base + slot));
    let mut offset = position_low.wrapping_add(position_offset);
    string_buffer_raise_mark(e, base);
    if offset != e.global::<u32>(BAD_OFFSET) {
        if mode & 1 != 0 && at(e, 0x20) != 0 {
            match string_buffer_seek_area(e, base, offset, 0x20, 0x30) {
                Ok(()) => {
                    if mode & 2 != 0 && at(e, 0x24) != 0 {
                        string_buffer_sync_put(e, base);
                    }
                }
                Err(bad) => offset = bad,
            }
        } else if mode & 2 != 0 && at(e, 0x24) != 0 {
            if let Err(bad) = string_buffer_seek_area(e, base, offset, 0x24, 0x34) {
                offset = bad;
            }
        } else {
            offset = e.global::<u32>(BAD_OFFSET);
        }
    }
    write_position(e, out, offset)
}

// Typed from 00acc970
/// Unnamed: the `basic_filebuf<char>` destructor body (thiscall). Stores the vtable
/// `010a3138`; when the byte at `+0x48` is set calls `00acfb90` (thiscall) on `this`; then runs
/// the stream-buffer destructor body [`streambuf_destructor`].
pub fn filebuf_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, FILEBUF_VTABLE);
    if e.mem.u8(base + 0x48) != 0 {
        e.call(0x00ac_fb90, &args![base]);
    }
    typed_call!(FAMILY, 0x00ac_b6b0, streambuf_destructor(e, Ptr::new(base)));
}

/// `fputc` (`00ecd3c2`, cdecl: the character, sign-extended, and the file), `fwrite`
/// (`00ecb086`, cdecl: buffer, size, count, file), `getc` (`00ecd631`, cdecl: the file),
/// `fseek` (`00ecb65a`, cdecl: file, offset, origin), `fgetpos` (`00ecd735`, cdecl: file,
/// position).
const CRT_FPUTC: u32 = 0x00ec_d3c2;
const CRT_FWRITE: u32 = 0x00ec_b086;
const CRT_GETC: u32 = 0x00ec_d631;
const CRT_FSEEK: u32 = 0x00ec_b65a;
const CRT_FGETPOS: u32 = 0x00ec_d735;
/// The string's `_Chassign` (`00aae180`), `append(count, character)` (`00aadeb0`) and
/// `erase(offset, count)` (`0044a690`).
const STRING_APPEND_FILL: u32 = 0x00aa_deb0;
const STRING_ERASE: u32 = 0x0044_a690;

// Typed from 00acc9f0
/// Unnamed: the `basic_filebuf<char>::overflow(ch)` shape (thiscall, one word, `RET 4`; the
/// file at `+0x4c`, the converter at `+0x3c`, its state at `+0x44`). -1 returns 0
/// (`not_eof`; the exe's other arm is kept). With room in the put area it stores the
/// character there. Without a file it fails (-1); without a converter it writes the
/// character with `fputc` (sign-extended) and returns it, or -1. Otherwise it converts the
/// one character through the converter's slot `0x14` (`out`) into an 8-character string
/// (`00ad0360`; its pointers through the checked iterators `00ad3550` and `00ad2f30`): a
/// negative result or one above 1 other than 3 fails; 3 (no conversion) writes the
/// character with `fputc`. With 0 or 1 it writes what was produced (`fwrite`, failing when
/// short), marks the buffer as written (`+0x41`), and returns the character once it was
/// consumed; when nothing was produced it grows the string by 8 (`00aadeb0`) while it is
/// below 0x20 characters and tries again, else fails. The string is destroyed
/// (`0044a730(1, 0)`) on every way out of the conversion.
pub fn filebuf_overflow(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    if character == 0xffff_ffff {
        // `not_eof`: the exe's `NEG`/`SBB`/`ADD 1` of -1 gives 0.
        return if character != 0xffff_ffff {
            character
        } else {
            0
        };
    }
    let next = e.mem.u32(e.mem.u32(base + 0x24));
    if next != 0
        && e.mem.u32(e.mem.u32(base + 0x24))
            < e.mem
                .u32(e.mem.u32(base + 0x24))
                .wrapping_add(e.mem.u32(e.mem.u32(base + 0x34)))
    {
        let count_at = e.mem.u32(base + 0x34);
        let count = e.mem.u32(count_at).wrapping_sub(1);
        e.mem.set_u32(count_at, count);
        let next_at = e.mem.u32(base + 0x24);
        let slot = e.mem.u32(next_at);
        e.mem.set_u32(next_at, slot.wrapping_add(1));
        e.mem.set_u8(slot, low_byte(character));
        return character;
    }
    if e.mem.u32(base + 0x4c) == 0 {
        return 0xffff_ffff;
    }
    if e.mem.u32(base + 0x3c) == 0 {
        let file = e.mem.u32(base + 0x4c);
        let written = e
            .call(
                CRT_FPUTC,
                &args![i32::from(low_byte(character) as i8), file],
            )
            .u32();
        return if written != 0xffff_ffff {
            character
        } else {
            0xffff_ffff
        };
    }
    e.with_stack(0x58, |e, frame| {
        // Frame (the exe's `EBP - 0x64` at +0): four checked iterators at +0, +8, +0x10 and
        // +0x18, the string at +0x28, the converter's "to next" at +0x48, the character byte
        // at +0x4f directly followed by the "from next" word at +0x50 (the exe passes that
        // word's address as the end of the one-character source), the constant 8 at +0x54.
        let frame = frame.addr();
        let string = frame + 0x28;
        let to_next = frame + 0x48;
        let source = frame + 0x4f;
        let from_next = frame + 0x50;
        e.mem.set_u32(frame + 0x54, 8);
        e.mem.set_u8(source, low_byte(character));
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        e.call(0x00ad_0360, &args![string, 8u32, 0u32]);
        let result = loop {
            let iterator = Ptr::<()>::new(frame + 0x18);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let first = e.call(0x00ad_2f30, &args![iterator]).u32();
            let size = e.mem.u32(string + 0x14);
            let iterator = Ptr::<()>::new(frame + 0x10);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let to = e.call(0x00ad_2f30, &args![iterator]).u32();
            let converter = e.mem.u32(base + 0x3c);
            let converted = e
                .vcall(
                    converter,
                    0x14,
                    &args![
                        base + 0x44,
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
                break 0xffff_ffff;
            }
            if converted > 1 {
                if converted != 3 {
                    break 0xffff_ffff;
                }
                let file = e.mem.u32(base + 0x4c);
                let byte = i32::from(e.mem.u8(source) as i8);
                let written = e.call(CRT_FPUTC, &args![byte, file]).u32();
                break if written != 0xffff_ffff {
                    character
                } else {
                    0xffff_ffff
                };
            }
            let iterator = Ptr::<()>::new(frame + 8);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let start = e.call(0x00ad_2f30, &args![iterator]).u32();
            let produced = e.mem.u32(to_next).wrapping_sub(start);
            if produced != 0 {
                let iterator = Ptr::<()>::new(frame);
                let data = string_chars(e, string);
                e.call(0x00ad_3550, &args![iterator, data, string]);
                let start = e.call(0x00ad_2f30, &args![iterator]).u32();
                let file = e.mem.u32(base + 0x4c);
                let written = e
                    .call(CRT_FWRITE, &args![start, 1u32, produced, file])
                    .u32();
                if produced != written {
                    break 0xffff_ffff;
                }
            }
            e.mem.set_u8(base + 0x41, 1);
            if e.mem.u32(from_next) != source {
                break character;
            }
            if produced == 0 {
                if e.mem.u32(string + 0x14) < 0x20 {
                    e.call(STRING_APPEND_FILL, &args![string, 8u32, 0u32]);
                } else {
                    break 0xffff_ffff;
                }
            }
        };
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        result
    })
}

// Typed from 00acd100
/// Unnamed: the `basic_filebuf<char>::uflow()` shape (thiscall). Takes the byte at the read
/// pointer while characters are left. Without a file -1; without a converter one `getc`
/// (its byte zero-extended, or -1). Otherwise it reads bytes with `getc` into a string
/// (`00aadeb0(1, byte)`) and converts them through the converter's slot `0x10` (`in`) into
/// one character: a negative result, or one above 1 other than 3, fails; with 0 or 1 and a
/// character produced it pushes the unconsumed bytes back (`ungetc`, last first) and returns
/// the character, else it drops the consumed bytes (`0044a690(0, n)`) and reads on; with 3
/// (no conversion) and a byte read it copies the first byte (`memcpy_s`) and returns it. An
/// end of file returns -1. The string is destroyed on every way out.
pub fn filebuf_uflow(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(e.mem.u32(base + 0x20));
    if next != 0
        && e.mem.u32(e.mem.u32(base + 0x20))
            < e.mem
                .u32(e.mem.u32(base + 0x20))
                .wrapping_add(e.mem.u32(e.mem.u32(base + 0x30)))
    {
        let count_at = e.mem.u32(base + 0x30);
        let count = e.mem.u32(count_at).wrapping_sub(1);
        e.mem.set_u32(count_at, count);
        let next_at = e.mem.u32(base + 0x20);
        let slot = e.mem.u32(next_at);
        e.mem.set_u32(next_at, slot.wrapping_add(1));
        return u32::from(e.mem.u8(slot));
    }
    if e.mem.u32(base + 0x4c) == 0 {
        return 0xffff_ffff;
    }
    if e.mem.u32(base + 0x3c) == 0 {
        let file = e.mem.u32(base + 0x4c);
        let read = e.call(CRT_GETC, &args![file]).u32();
        return if read == 0xffff_ffff {
            0xffff_ffff
        } else {
            read & 0xff
        };
    }
    e.with_stack(0x60, |e, frame| {
        // Frame (the exe's `EBP - 0x74` at +0): checked iterators at +0, +8, +0x14, +0x1c and
        // +0x24, the converter's "to next" at +0x34, the character byte at +0x3b directly
        // followed by the "from next" word at +0x3c (the exe passes that word's address as
        // the end of the one-character destination), the string at +0x44.
        let frame = frame.addr();
        let to_next = frame + 0x34;
        let target = frame + 0x3b;
        let from_next = frame + 0x3c;
        let string = frame + 0x44;
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        let result = loop {
            let file = e.mem.u32(base + 0x4c);
            let read = e.call(CRT_GETC, &args![file]).u32();
            if read == 0xffff_ffff {
                break 0xffff_ffff;
            }
            e.call(STRING_APPEND_FILL, &args![string, 1u32, read & 0xff]);
            let iterator = Ptr::<()>::new(frame + 0x24);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let first = e.call(0x00ad_2f30, &args![iterator]).u32();
            let size = e.mem.u32(string + 0x14);
            let iterator = Ptr::<()>::new(frame + 0x1c);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let from = e.call(0x00ad_2f30, &args![iterator]).u32();
            let converter = e.mem.u32(base + 0x3c);
            let converted = e
                .vcall(
                    converter,
                    0x10,
                    &args![
                        base + 0x44,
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
                break 0xffff_ffff;
            }
            if converted > 1 {
                if converted != 3 {
                    break 0xffff_ffff;
                }
                if e.mem.u32(string + 0x14) >= 1 {
                    let iterator = Ptr::<()>::new(frame);
                    let data = string_chars(e, string);
                    e.call(0x00ad_3550, &args![iterator, data, string]);
                    let first = e.call(0x00ad_2f30, &args![iterator]).u32();
                    e.call(MEMCPY_S, &args![target, 1u32, first, 1u32]);
                    break u32::from(e.mem.u8(target));
                }
                continue;
            }
            if e.mem.u32(to_next) != target {
                let iterator = Ptr::<()>::new(frame + 0x14);
                let data = string_chars(e, string);
                e.call(0x00ad_3550, &args![iterator, data, string]);
                let first = e.call(0x00ad_2f30, &args![iterator]).u32();
                let size = e.mem.u32(string + 0x14);
                let mut left = first.wrapping_add(size).wrapping_sub(e.mem.u32(from_next)) as i32;
                while left > 0 {
                    left -= 1;
                    let file = e.mem.u32(base + 0x4c);
                    let byte = e.mem.u8(e.mem.u32(from_next).wrapping_add(left as u32));
                    e.call(CRT_UNGETC, &args![i32::from(byte as i8), file]);
                }
                break u32::from(e.mem.u8(target));
            }
            let iterator = Ptr::<()>::new(frame + 8);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let first = e.call(0x00ad_2f30, &args![iterator]).u32();
            let consumed = e.mem.u32(from_next).wrapping_sub(first);
            e.call(STRING_ERASE, &args![string, 0u32, consumed]);
        };
        e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        result
    })
}

/// After a successful file seek: a read pointer on the buffer's own byte (`+0x40`) is reset
/// to an empty area there (start `+0x40`, read pointer `+0x41`, count 0). Then the position
/// is filled: 0 at `+0`, the file position (`fpos`, two words) at `+8`, the converter state
/// (`+0x44`) at `+0x10`.
fn file_buffer_seek_done(e: &mut Engine, base: u32, out: Ptr, position: (u32, u32)) -> Ptr {
    if e.mem.u32(e.mem.u32(base + 0x20)) == base + 0x40 {
        let end = base + 0x41;
        let target = e.mem.u32(base + 0x10);
        e.mem.set_u32(target, base + 0x40);
        let target = e.mem.u32(base + 0x20);
        e.mem.set_u32(target, end);
        let target = e.mem.u32(base + 0x30);
        e.mem.set_u32(target, (base + 0x41).wrapping_sub(end));
    }
    let state = e.mem.u32(base + 0x44);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 8, position.0);
    e.mem.set_u32(out.addr() + 0xc, position.1);
    e.mem.set_u32(out.addr() + 0x10, state);
    out
}

/// A failed seek's position: the bad offset (`010f1e40`), zeros and the zero state.
fn file_buffer_seek_failed(e: &mut Engine, out: Ptr) -> Ptr {
    let offset = e.global::<u32>(BAD_OFFSET);
    write_position(e, out, offset)
}

// Typed from 00acd5b0
/// Unnamed: the `basic_filebuf<char>::seekoff(offset, way, mode)` shape (thiscall, four
/// words: the file position it fills, the offset, the direction and the mode it does not
/// read, `RET 0x10`). A relative seek while a put-back character sits in the buffer's own
/// byte (and no converter) counts it (offset - 1). With a file, after `00acfcd0`
/// succeeded, it seeks (`fseek`; a relative seek by 0 is skipped) and reads the position
/// (`fgetpos`): on success the put-back area is reset and the position returned (see the
/// helper); otherwise the bad position.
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
    if e.mem.u32(e.mem.u32(base + 0x20)) == base + 0x40 && way == 1 && e.mem.u32(base + 0x3c) == 0 {
        offset = offset.wrapping_sub(1);
    }
    e.with_stack(8, |e, position| {
        let position = position.addr();
        let ok = e.mem.u32(base + 0x4c) != 0
            && e.call(0x00ac_fcd0, &args![this]).u32() != 0
            && ((offset == 0 && way == 1) || {
                let file = e.mem.u32(base + 0x4c);
                e.call(CRT_FSEEK, &args![file, offset, way]).u32() == 0
            })
            && {
                let file = e.mem.u32(base + 0x4c);
                e.call(CRT_FGETPOS, &args![file, position]).u32() == 0
            };
        if !ok {
            return file_buffer_seek_failed(e, out);
        }
        let low = e.mem.u32(position);
        let high = e.mem.u32(position + 4);
        file_buffer_seek_done(e, base, out, (low, high))
    })
}

/// `fr2Assert` (`00aafb90`, cdecl: file name, line) and the source file name it is given
/// here (`.rdata`).
const FR2_ASSERT: u32 = 0x00aa_fb90;
const ALGS_SOURCE_FILE: u32 = 0x010a_2f50;
/// The CRT's `_isnan` (`00ec75b1`), `_finite` (`00ec7595`) and `fabs` (`00ec6cde`): cdecl,
/// one `double` (two words); `fabs` returns in `ST0`.
const CRT_ISNAN: u32 = 0x00ec_75b1;
const CRT_FINITE: u32 = 0x00ec_7595;
const CRT_FABS: u32 = 0x00ec_6cde;
/// The two floats [`fr2_add_saturated_float`] returns for an infinite sum (`.rdata`).
const SATURATE_HIGH: u32 = 0x0101_6970;
const SATURATE_LOW: u32 = 0x0101_5f5c;

// Typed from 00ac79e0
/// `fr2AddSaturated<float>` (cdecl, two floats): asserts (`fr2Assert`, lines 0x1b2 and 0x1b3)
/// when either is a NaN (`_isnan`), adds them (rounded to a float) and returns the sum when
/// it is finite (`_finite`); otherwise the float at `01016970` when the sum equals its
/// `fabs` rounded to a float, else the float at `01015f5c` (`FUCOMPP`, unordered counts as
/// not equal). The result is `ST0`.
pub fn fr2_add_saturated_float(e: &mut Engine, a: f32, b: f32) -> f64 {
    if e.call(CRT_ISNAN, &args![f64::from(a)]).u32() != 0 {
        e.call(FR2_ASSERT, &args![ALGS_SOURCE_FILE, 0x1b2u32]);
    }
    if e.call(CRT_ISNAN, &args![f64::from(b)]).u32() != 0 {
        e.call(FR2_ASSERT, &args![ALGS_SOURCE_FILE, 0x1b3u32]);
    }
    let sum = a + b;
    if e.call(CRT_FINITE, &args![f64::from(sum)]).u32() != 0 {
        return f64::from(sum);
    }
    let magnitude = crate::native::to_float(e.call(CRT_FABS, &args![f64::from(sum)]).f64());
    if sum == magnitude {
        f64::from(f32::from_bits(e.global::<u32>(SATURATE_HIGH)))
    } else {
        f64::from(f32::from_bits(e.global::<u32>(SATURATE_LOW)))
    }
}

/// `futSetLastError` (`00ac6430`, cdecl: the error code and a string by value).
const FUT_SET_LAST_ERROR: u32 = 0x00ac_6430;
/// `00ac6100` (thiscall, four words: offset, count, text, text length): the string's
/// `compare`. `00ac6e10` (cdecl: the path string): whether the file opens for reading.
const STRING_COMPARE: u32 = 0x00ac_6100;
const FILE_EXISTS: u32 = 0x00ac_6e10;
/// The texts the parsers use (`.rdata`): `""`, `"//"`, `"\""`, `","` and the messages
/// `"Input buffer is empty."`, `"Unable to create string stream for buffer"`, `"Unable to
/// parse string stream."`, `"string stream buffer"` and `"CSV input is empty."`.
const EMPTY_CHARS: u32 = 0x0101_1584;
const COMMENT_CHARS: u32 = 0x010a_2fe0;
const QUOTE_CHARS: u32 = 0x0102_1184;
const COMMA_CHARS: u32 = 0x0106_3cd8;
const MESSAGE_BUFFER_EMPTY: u32 = 0x010a_3010;
const MESSAGE_NO_STRING_STREAM: u32 = 0x010a_2fe4;
const MESSAGE_PARSE_FAILED: u32 = 0x010a_2fc0;
const MESSAGE_STRING_STREAM_BUFFER: u32 = 0x010a_2fa8;
const MESSAGE_CSV_EMPTY: u32 = 0x010a_3028;
/// `strlen` (`00ec6130`, cdecl), the string's append of characters (`00a0c430`, thiscall:
/// characters, count) and the row vector's proxy free (`00702220`, cdecl: the vector).
const CRT_STRLEN: u32 = 0x00ec_6130;
const STRING_APPEND_CHARS: u32 = 0x00a0_c430;
const FREE_PROXY: u32 = 0x0070_2220;

/// A `std::string` passed by value: its seven words, in memory order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StringArg(pub [u32; 7]);

impl StringArg {
    /// The seven words of the string at `address`.
    pub fn load(e: &Engine, address: u32) -> Self {
        let mut words = [0u32; 7];
        let mut at = address;
        for word in &mut words {
            *word = e.mem.u32(at);
            at = at.wrapping_add(4);
        }
        StringArg(words)
    }

    /// Writes the seven words to `address`.
    pub fn store(self, e: &mut Engine, address: u32) {
        let mut at = address;
        for word in self.0 {
            e.mem.set_u32(at, word);
            at = at.wrapping_add(4);
        }
    }
}

impl Arg for StringArg {
    const WORDS: usize = 7;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut out = [0u32; 7];
        for word in out.iter_mut() {
            *word = u32::take(words, i);
        }
        StringArg(out)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// A by-value copy of the string at `source`, built as the callers build one in the callee's
/// argument area: made empty (`0044a730(0, 0)`), then assigned the whole source
/// (`0044a580(source, 0, npos)`). The callee destroys the copy.
fn string_copy_arg(e: &mut Engine, source: u32) -> StringArg {
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        e.call(STRING_TIDY, &args![block, 0u32, 0u32]);
        let npos: u32 = e.global(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![block, source, 0u32, npos]);
        StringArg::load(e, block)
    })
}

/// `futSetLastError(code, <the text as a string>)`: the string built from the text
/// (`0044a4c0`) in the argument area.
fn set_last_error_text(e: &mut Engine, code: u32, text: u32) {
    let message = e.with_stack(0x1c, |e, block| {
        e.call(STRING_FROM_C, &args![block, text]);
        StringArg::load(e, block.addr())
    });
    e.call(FUT_SET_LAST_ERROR, &args![code, message]);
}

/// `futSetLastError(code, <copy of the string at source>)`, the copy made empty and assigned
/// (`0044a730(0, 0)`, `0044a580`).
fn set_last_error_copy(e: &mut Engine, code: u32, source: u32) {
    let message = string_copy_arg(e, source);
    e.call(FUT_SET_LAST_ERROR, &args![code, message]);
}

/// `futSetLastError(code, <copy of the string at source>)`, the copy made with the copy
/// constructor (`0044a500`).
fn set_last_error_copy_constructed(e: &mut Engine, code: u32, source: u32) {
    let message = e.with_stack(0x1c, |e, block| {
        e.call(STRING_COPY, &args![block, source]);
        StringArg::load(e, block.addr())
    });
    e.call(FUT_SET_LAST_ERROR, &args![code, message]);
}

/// The stream state word (`base + 8`).
fn stream_state(e: &Engine, stream: u32) -> u32 {
    e.mem.u32(stream_base(e, stream) + 8)
}

/// The key/value parser both `FutPairParser` overloads share: reads keys (`00ad43a0`)
/// while the stream is good and fewer than `maximum` pairs were taken (no limit for 0),
/// skips blanks and tabs after the key ([`istream_peek`] peeks, [`istream_get`] takes; a
/// newline stops the skipping), reads the rest of the line as the value (`00ad5770` with the
/// stream's widened newline, `00ad30c0`). A key equal to the terminator ([`string_forward`])
/// is skipped unless the terminator is empty (`00ac6100`); every other pair goes to `insert`
/// and counts. Returns 0 when the stream ended with `failbit`/`badbit` but not `eofbit`,
/// else 1.
fn fut_pair_parse(
    e: &mut Engine,
    stream: u32,
    container: u32,
    terminator: u32,
    maximum: u32,
    store: fn(&mut Engine, u32, u32, u32),
) -> u8 {
    e.with_stack(0x38, |e, frame| {
        let key = frame.addr();
        let value = frame.addr() + 0x1c;
        e.call(STRING_TIDY, &args![key, 0u32, 0u32]);
        let mut count = 0i32;
        loop {
            if stream_state(e, stream) & 1 != 0
                || stream_state(e, stream) & 6 != 0
                || (maximum != 0 && count >= maximum as i32)
            {
                break;
            }
            e.call(0x00ad_43a0, &args![stream, key]);
            if stream_state(e, stream) & 1 != 0 || stream_state(e, stream) & 6 != 0 {
                break;
            }
            loop {
                if stream_state(e, stream) & 1 != 0 || stream_state(e, stream) & 6 != 0 {
                    break;
                }
                let next = low_byte(typed_call!(
                    FAMILY,
                    0x00ac_a7a0,
                    istream_peek(e, Ptr::new(stream))
                )) as i8;
                if next == 0xa
                    || stream_state(e, stream) & 1 != 0
                    || stream_state(e, stream) & 6 != 0
                {
                    break;
                }
                if next == 0x20 || next == 9 {
                    typed_call!(FAMILY, 0x00ac_a560, istream_get(e, Ptr::new(stream)));
                } else {
                    break;
                }
            }
            e.call(STRING_FROM_C, &args![value, EMPTY_CHARS]);
            if stream_state(e, stream) & 1 == 0 && stream_state(e, stream) & 6 == 0 {
                let ios = stream_base(e, stream);
                let newline = e.call(0x00ad_30c0, &args![ios, 0xau32]).u32() & 0xff;
                e.call(0x00ad_5770, &args![stream, value, newline]);
            }
            if typed_call!(
                FAMILY,
                0x00ac_9da0,
                string_forward(e, Ptr::new(key), Ptr::new(terminator))
            ) == 0
            {
                let length = e.call(CRT_STRLEN, &args![EMPTY_CHARS]).u32();
                let own = e.mem.u32(terminator + 0x14);
                let differs = e
                    .call(
                        STRING_COMPARE,
                        &args![terminator, 0u32, own, EMPTY_CHARS, length],
                    )
                    .u32();
                if differs != 0 {
                    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
                    continue;
                }
            }
            store(e, container, key, value);
            count = count.wrapping_add(1);
            e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
        }
        let state = stream_state(e, stream);
        let result = if state & 6 != 0 && state & 1 == 0 {
            0
        } else {
            1
        };
        e.call(STRING_TIDY, &args![key, 1u32, 0u32]);
        result
    })
}

/// Inserts a copy of `(key, value)` into the string-keyed map: both pairs are copied
/// (`0044a500`), the second into the first, and inserted ([`tree_insert`]); the four strings
/// destroyed.
fn insert_into_map(e: &mut Engine, map: u32, key: u32, value: u32) {
    e.with_stack(0x7c, |e, frame| {
        // Frame: the insert result at +0 (9 bytes), the first pair at +0xc, the second at
        // +0x44.
        let result = frame.addr();
        let first = frame.addr() + 0xc;
        let second = frame.addr() + 0x44;
        e.call(STRING_COPY, &args![first, key]);
        e.call(STRING_COPY, &args![first + 0x1c, value]);
        e.call(STRING_COPY, &args![second, first]);
        e.call(STRING_COPY, &args![second + 0x1c, first + 0x1c]);
        typed_call!(
            FAMILY,
            0x00ac_af50,
            tree_insert(e, Ptr::new(map), Ptr::new(result), second)
        );
        for string in [second + 0x1c, second, first + 0x1c, first] {
            e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        }
    });
}

/// Appends a copy of `(key, value)` to the vector of string pairs: the pair built
/// ([`string_pair_construct`]) and appended ([`vector_pair_push_back`]); its two strings
/// destroyed.
fn insert_into_vector(e: &mut Engine, vector: u32, key: u32, value: u32) {
    e.with_stack(0x38, |e, pair| {
        let pair = typed_call!(
            FAMILY,
            0x00ac_b310,
            string_pair_construct(e, pair, key, value)
        );
        typed_call!(
            FAMILY,
            0x00ac_b3c0,
            vector_pair_push_back(e, Ptr::new(vector), pair.addr())
        );
        e.call(STRING_TIDY, &args![pair.addr() + 0x1c, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![pair.addr(), 1u32, 0u32]);
    });
}

// Typed from 00ac7aa0
/// `FutPairParser` (Xbox PDB name, by the map's call-graph match; cdecl: the input stream,
/// the string-keyed map, the terminator string and the maximum count; returns `AL`): reads
/// key/value lines into the map (see [`fut_pair_parse`] and [`insert_into_map`]).
pub fn fut_pair_parser(e: &mut Engine, stream: u32, map: u32, terminator: u32, maximum: u32) -> u8 {
    fut_pair_parse(e, stream, map, terminator, maximum, insert_into_map)
}

// Typed from 00ac7f50
/// `FutPairParser_ov2` (Xbox PDB name, by the map's call-graph match; cdecl: the input
/// stream, the vector of string pairs, the terminator string and the maximum count; returns
/// `AL`): as [`fut_pair_parser`], appending each pair to the vector
/// ([`insert_into_vector`]).
pub fn fut_pair_parser_ov2(
    e: &mut Engine,
    stream: u32,
    vector: u32,
    terminator: u32,
    maximum: u32,
) -> u8 {
    fut_pair_parse(e, stream, vector, terminator, maximum, insert_into_vector)
}

// Typed from 00acb3c0
/// Unnamed: `push_back(value)` of a vector of string pairs (thiscall, one word, `RET 4`;
/// elements of 0x38 bytes): as [`vector_string_push_back`], constructing the element with
/// `00ad5bd0` and inserting with `00acf7d0`.
pub fn vector_pair_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    let first = e.mem.u32(base + 0xc);
    let size = ((e.mem.u32(base + 0x10).wrapping_sub(first)) as i32 / 0x38) as u32;
    let capacity = if first == 0 {
        0
    } else {
        ((e.mem.u32(base + 0x14).wrapping_sub(first)) as i32 / 0x38) as u32
    };
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_5bd0, &args![last, 1u32, value, base + 8, 0u32, 0u32]);
        e.mem.set_u32(base + 0x10, last.wrapping_add(0x38));
    } else {
        let last = e.mem.u32(base + 0x10);
        let (proxy, at) = vector_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            e.call(0x00ac_f7d0, &args![this, out, proxy, at, value]);
        });
    }
}

/// The vector's element count: `(end - begin) / element` as a signed division
/// (`CDQ; IDIV`), the end at `end_slot` and the begin at `+0xc`.
fn vector_count(e: &Engine, base: u32, end_slot: u32, element: i32) -> u32 {
    (e.mem
        .u32(base.wrapping_add(end_slot))
        .wrapping_sub(e.mem.u32(base.wrapping_add(0xc))) as i32
        / element) as u32
}

/// Runs `parse` (one of the pair parsers) on `stream` with a `"//"` terminator string built
/// for the call (`0044a4c0`, destroyed after it) and the maximum count; answers whether it
/// failed.
fn parse_with_comment_terminator(
    e: &mut Engine,
    stream: u32,
    container: u32,
    maximum: u32,
    parse: fn(&mut Engine, u32, u32, u32, u32) -> u8,
) -> bool {
    e.with_stack(0x1c, |e, terminator| {
        e.call(STRING_FROM_C, &args![terminator, COMMENT_CHARS]);
        let failed = parse(e, stream, container, terminator.addr(), maximum) == 0;
        e.call(STRING_TIDY, &args![terminator, 1u32, 0u32]);
        failed
    })
}

/// Whether the string-keyed map lacks `key`: a checked end iterator (`00ad1a50` on the
/// head) and [`tree_find`]; iterators of different trees call `_invalid_parameter_noinfo`.
fn map_lacks(e: &mut Engine, map: u32, key: u32) -> bool {
    e.with_stack(0x10, |e, frame| {
        let end = frame.addr();
        let found = frame.addr() + 8;
        let head = e.mem.u32(map + 0x18);
        e.call(0x00ad_1a50, &args![end, head, map]);
        let found = typed_call!(
            FAMILY,
            0x00ac_b200,
            tree_find(e, Ptr::new(map), Ptr::new(found), key)
        )
        .addr();
        let proxy = e.mem.u32(found);
        if proxy == 0 || proxy != e.mem.u32(end) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        e.mem.u32(found + 4) == e.mem.u32(end + 4)
    })
}

/// Destroys the input string stream whose `basic_ios` is at `ios` ([`istringstream_vbase_destructor`]
/// and the `basic_ios` destructor).
fn destroy_istringstream(e: &mut Engine, ios: u32) {
    typed_call!(
        FAMILY,
        0x00ac_b610,
        istringstream_vbase_destructor(e, Ptr::new(ios))
    );
    typed_call!(FAMILY, 0x00ac_a4b0, basic_ios_destructor(e, Ptr::new(ios)));
}

/// Destroys the input file stream whose `basic_ios` is at `ios` ([`ifstream_vbase_destructor`]
/// and the `basic_ios` destructor).
fn destroy_ifstream(e: &mut Engine, ios: u32) {
    typed_call!(
        FAMILY,
        0x00ac_c8c0,
        ifstream_vbase_destructor(e, Ptr::new(ios))
    );
    typed_call!(FAMILY, 0x00ac_a4b0, basic_ios_destructor(e, Ptr::new(ios)));
}

/// Opens `path` (a string) as an input file stream at `stream` ([`ifstream_construct`]: mode 1,
/// protection 0x40).
fn open_input_file(e: &mut Engine, stream: u32, path: u32) {
    let name = string_chars(e, path);
    typed_call!(
        FAMILY,
        0x00ac_c6c0,
        ifstream_construct(e, Ptr::new(stream), name, 1, 0x40, 1)
    );
}

// Typed from 00ac8390
/// `FutBufferPairParser` (Xbox PDB name, by the map's string match; cdecl: the text buffer,
/// the header key string and the string-keyed map; returns `AL`). A null buffer is error 0xb
/// ("Input buffer is empty."). Otherwise it reads the buffer through an input string stream
/// ([`istringstream_construct`] on a string made from it; the string destroyed after): a
/// stream that failed is error 0xb. It clears the map; with a non-empty header key
/// (`00ac6100`) it first parses one pair ([`fut_pair_parser`], terminator `"//"`, maximum 1;
/// failure: error 0xb, "Unable to parse string stream.") and requires the header key in the
/// map (error 2, "string stream buffer"). Then it clears the map again and parses everything
/// (no maximum; failure: error 4). The stream is destroyed on every way out. Returns 1 on
/// success.
pub fn fut_buffer_pair_parser(e: &mut Engine, buffer: u32, header: u32, map: u32) -> u8 {
    if buffer == 0 {
        set_last_error_text(e, 0xb, MESSAGE_BUFFER_EMPTY);
        return 0;
    }
    e.with_stack(0xa8, |e, frame| {
        // Frame: the buffer string at +0, the input string stream at +0x1c (its `basic_ios`
        // at +0x50 within it).
        let text = frame.addr();
        let stream = frame.addr() + 0x1c;
        let ios = stream + 0x50;
        e.call(STRING_FROM_C, &args![text, buffer]);
        typed_call!(
            FAMILY,
            0x00ac_b4d0,
            istringstream_construct(e, Ptr::new(stream), text, 1, 1)
        );
        e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
        if stream_state(e, stream) & 6 != 0 {
            set_last_error_text(e, 0xb, MESSAGE_NO_STRING_STREAM);
            destroy_istringstream(e, ios);
            return 0;
        }
        typed_call!(FAMILY, 0x00ac_b1a0, tree_clear(e, Ptr::new(map)));
        let length = e.call(CRT_STRLEN, &args![EMPTY_CHARS]).u32();
        let own = e.mem.u32(header + 0x14);
        let compared = e
            .call(
                STRING_COMPARE,
                &args![header, 0u32, own, EMPTY_CHARS, length],
            )
            .u32();
        if compared != 0 {
            if parse_with_comment_terminator(e, stream, map, 1, fut_pair_parser) {
                set_last_error_text(e, 0xb, MESSAGE_PARSE_FAILED);
                destroy_istringstream(e, ios);
                return 0;
            }
            if map_lacks(e, map, header) {
                set_last_error_text(e, 2, MESSAGE_STRING_STREAM_BUFFER);
                destroy_istringstream(e, ios);
                return 0;
            }
        }
        typed_call!(FAMILY, 0x00ac_b1a0, tree_clear(e, Ptr::new(map)));
        if parse_with_comment_terminator(e, stream, map, 0, fut_pair_parser) {
            set_last_error_text(e, 4, MESSAGE_STRING_STREAM_BUFFER);
            destroy_istringstream(e, ios);
            return 0;
        }
        destroy_istringstream(e, ios);
        1
    })
}

// Typed from 00ac87b0
/// Unnamed (cdecl: the file path string, the header key string and the string-keyed map;
/// returns `AL`): the file counterpart of [`fut_buffer_pair_parser`]. An unused string is
/// made and destroyed around it. A file that does not open is error 4; it clears the map,
/// parses one pair ([`fut_pair_parser`], `"//"`, maximum 1; failure: error 4), requires the
/// header key (error 2), clears the map and parses everything (failure: error 4, its message
/// copy-constructed). Every error message is a copy of the path. The stream is destroyed on
/// every way out. Returns 1 on success.
pub fn parse_pair_file_into_map(e: &mut Engine, path: u32, header: u32, map: u32) -> u8 {
    e.with_stack(0xb0, |e, frame| {
        // Frame: the unused string at +0, the input file stream at +0x1c (its `basic_ios` at
        // +0x58 within it).
        let unused = frame.addr();
        let stream = frame.addr() + 0x1c;
        let ios = stream + 0x58;
        e.call(STRING_TIDY, &args![unused, 0u32, 0u32]);
        open_input_file(e, stream, path);
        let result = 'parse: {
            if stream_state(e, stream) & 6 != 0 {
                set_last_error_copy(e, 4, path);
                break 'parse 0;
            }
            typed_call!(FAMILY, 0x00ac_b1a0, tree_clear(e, Ptr::new(map)));
            if parse_with_comment_terminator(e, stream, map, 1, fut_pair_parser) {
                set_last_error_copy(e, 4, path);
                break 'parse 0;
            }
            if map_lacks(e, map, header) {
                set_last_error_copy(e, 2, path);
                break 'parse 0;
            }
            typed_call!(FAMILY, 0x00ac_b1a0, tree_clear(e, Ptr::new(map)));
            if parse_with_comment_terminator(e, stream, map, 0, fut_pair_parser) {
                set_last_error_copy_constructed(e, 4, path);
                break 'parse 0;
            }
            1
        };
        destroy_ifstream(e, ios);
        e.call(STRING_TIDY, &args![unused, 1u32, 0u32]);
        result
    })
}

/// Empties the vector of string pairs: `resize(0, <a default pair>)` (`00acf500` builds
/// the pair in the argument area, `00acf580` destroys it).
fn clear_pair_vector(e: &mut Engine, vector: u32) {
    e.with_stack(0x38, |e, pair| {
        e.call(0x00ac_f500, &args![pair]);
        // `00acf580` is registered in its uniform form: the pair passed by value as its
        // fourteen words (the translation passes the pair's address to the plain function).
        let mut words = [0u32; 16];
        words[0] = vector;
        words[1] = 0;
        let mut at = pair.addr();
        for word in &mut words[2..] {
            *word = e.mem.u32(at);
            at = at.wrapping_add(4);
        }
        e.call(0x00ac_f580, &words);
    });
}

// Typed from 00ac8c50
/// Unnamed (cdecl: the file path string, the header key string and the vector of string
/// pairs; returns `AL`): as [`parse_pair_file_into_map`] with the vector parser
/// ([`fut_pair_parser_ov2`]); the vector is emptied with [`clear_pair_vector`], and the
/// header must be the first pair's key ([`string_forward`]; an empty vector calls
/// `_invalid_parameter_noinfo` first), else error 2. Every error message is a copy of the
/// path. Returns 1 on success.
pub fn parse_pair_file_into_vector(e: &mut Engine, path: u32, header: u32, vector: u32) -> u8 {
    e.with_stack(0xb0, |e, frame| {
        let unused = frame.addr();
        let stream = frame.addr() + 0x1c;
        let ios = stream + 0x58;
        e.call(STRING_TIDY, &args![unused, 0u32, 0u32]);
        open_input_file(e, stream, path);
        let result = 'parse: {
            if stream_state(e, stream) & 6 != 0 {
                set_last_error_copy(e, 4, path);
                break 'parse 0;
            }
            clear_pair_vector(e, vector);
            if parse_with_comment_terminator(e, stream, vector, 1, fut_pair_parser_ov2) {
                set_last_error_copy(e, 4, path);
                break 'parse 0;
            }
            if vector_count(e, vector, 0x10, 0x38) == 0 {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let first = e.mem.u32(vector + 0xc);
            if typed_call!(
                FAMILY,
                0x00ac_9da0,
                string_forward(e, Ptr::new(first), Ptr::new(header))
            ) != 0
            {
                set_last_error_copy(e, 2, path);
                break 'parse 0;
            }
            clear_pair_vector(e, vector);
            if parse_with_comment_terminator(e, stream, vector, 0, fut_pair_parser_ov2) {
                set_last_error_copy(e, 4, path);
                break 'parse 0;
            }
            1
        };
        destroy_ifstream(e, ios);
        e.call(STRING_TIDY, &args![unused, 1u32, 0u32]);
        result
    })
}

/// Splits one CSV line (characters at `cursor`) into the string vector `row` (emptied first,
/// [`vector_string_clear`]): fields end at a comma outside quotes, a NUL or a newline; quotes
/// toggle the quoting and are dropped (a leading one starts quoted); every other character is
/// appended (`00a0c430` with a one-character text at `character`, `strlen`). Each field is
/// appended to the row ([`vector_string_push_back`]). Answers whether every character was a
/// blank or a tab.
fn split_csv_line(e: &mut Engine, row: u32, line: u32, character: u32) -> bool {
    e.mem.set_u8(character, 0);
    e.mem.set_u8(character + 1, 0);
    let mut cursor = string_chars(e, line);
    let mut blank = true;
    typed_call!(FAMILY, 0x00ac_ac40, vector_string_clear(e, Ptr::new(row)));
    e.with_stack(0x1c, |e, field| {
        let field = field.addr();
        while e.mem.u8(cursor) as i8 != 0xa && e.mem.u8(cursor) != 0 {
            e.call(STRING_FROM_C, &args![field, EMPTY_CHARS]);
            let mut quoted = false;
            if e.mem.u8(cursor) == b'"' {
                quoted = true;
                cursor = cursor.wrapping_add(1);
            }
            loop {
                let next = e.mem.u8(cursor);
                if (next == b',' && !quoted) || next == 0 || next == 0xa {
                    break;
                }
                if next == b'"' {
                    quoted = !quoted;
                } else {
                    if next != b' ' && next != 9 {
                        blank = false;
                    }
                    e.mem.set_u8(character, next);
                    let length = e.call(CRT_STRLEN, &args![character]).u32();
                    e.call(STRING_APPEND_CHARS, &args![field, character, length]);
                }
                cursor = cursor.wrapping_add(1);
            }
            if e.mem.u8(cursor) != 0 {
                cursor = cursor.wrapping_add(1);
            }
            typed_call!(
                FAMILY,
                0x00ac_ab30,
                vector_string_push_back(e, Ptr::new(row), field)
            );
            e.call(STRING_TIDY, &args![field, 1u32, 0u32]);
        }
    });
    blank
}

// Typed from 00ac9120
/// Unnamed: the CSV reader (cdecl: the file path string and the table, a vector of string
/// vectors; returns `AL`). Empties the table (`00acdba0`) and makes a row vector
/// ([`container_constructor`]). A missing file (`00ac6e10`) is error 3, one that does not
/// open error 4. While the stream is good it reads lines (`00ad5770` with the widened
/// newline); each line read without failure is split ([`split_csv_line`]) and the row
/// appended to the table (`00acda90`) unless it was all blanks. A stream that ended with
/// `failbit`/`badbit` but not `eofbit` is error 1. The stream and the row (emptied with
/// `00acede0`, its proxy freed with `00702220`) are destroyed on every way out. Every error
/// message is a copy of the path. Returns 1 on success.
pub fn read_csv_file(e: &mut Engine, path: u32, table: u32) -> u8 {
    e.call(0x00ac_dba0, &args![table]);
    e.with_stack(0xd0, |e, frame| {
        // Frame: the row at +0 (0x18 bytes), the line at +0x18, the one-character text at
        // +0x34, the input file stream at +0x38 (its `basic_ios` at +0x58 within it).
        let row = frame.addr();
        let line = frame.addr() + 0x18;
        let character = frame.addr() + 0x34;
        let stream = frame.addr() + 0x38;
        let ios = stream + 0x58;
        typed_call!(FAMILY, 0x00ac_aa50, container_constructor(e, Ptr::new(row)));
        let destroy_row = |e: &mut Engine| {
            e.call(0x00ac_ede0, &args![row]);
            e.call(FREE_PROXY, &args![row]);
        };
        if !e.call(FILE_EXISTS, &args![path]).bool() {
            set_last_error_copy(e, 3, path);
            destroy_row(e);
            return 0;
        }
        open_input_file(e, stream, path);
        if stream_state(e, stream) & 6 != 0 {
            set_last_error_copy(e, 4, path);
            destroy_ifstream(e, ios);
            destroy_row(e);
            return 0;
        }
        while stream_state(e, stream) & 1 == 0 && stream_state(e, stream) & 6 == 0 {
            e.call(STRING_TIDY, &args![line, 0u32, 0u32]);
            let base = stream_base(e, stream);
            let newline = e.call(0x00ad_30c0, &args![base, 0xau32]).u32() & 0xff;
            e.call(0x00ad_5770, &args![stream, line, newline]);
            if stream_state(e, stream) & 6 == 0 && !split_csv_line(e, row, line, character) {
                e.call(0x00ac_da90, &args![table, row]);
            }
            e.call(STRING_TIDY, &args![line, 1u32, 0u32]);
        }
        if stream_state(e, stream) & 1 == 0 && stream_state(e, stream) & 6 != 0 {
            set_last_error_copy(e, 1, path);
            destroy_ifstream(e, ios);
            destroy_row(e);
            return 0;
        }
        typed_call!(
            FAMILY,
            0x00ac_c8c0,
            ifstream_vbase_destructor(e, Ptr::new(ios))
        );
        destroy_ios(e, ios);
        destroy_row(e);
        1
    })
}

/// Destroys the output file stream whose `basic_ios` is at `ios` (`00acdeb0` and the
/// `basic_ios` destructor).
fn destroy_ofstream(e: &mut Engine, ios: u32) {
    e.call(0x00ac_deb0, &args![ios]);
    typed_call!(FAMILY, 0x00ac_a4b0, basic_ios_destructor(e, Ptr::new(ios)));
}

/// Closes the output file stream's buffer (`+4`, `00acfb90`); a failed close sets
/// `failbit` ([`basic_ios_setstate`]).
fn close_output_file(e: &mut Engine, stream: u32) {
    if e.call(0x00ac_fb90, &args![stream + 4]).u32() == 0 {
        let base = stream_base(e, stream);
        typed_call!(
            FAMILY,
            0x00ac_a4e0,
            basic_ios_setstate(e, Ptr::new(base), 2, 0)
        );
    }
}

// Typed from 00ac9790
/// `futSaveCsvFile` (Xbox PDB name, by the map's string match; cdecl: the file path string
/// and the table, a vector of string vectors; returns `AL`). An empty table is error 0xb
/// ("CSV input is empty."); a file that does not open for writing (`00acdc90`, mode 2,
/// protection 0x40) error 5 with a copy of the path. Each cell is written quoted
/// (`00ad47f0` `"\""`, `00ad4ba0`, `"\""`), followed by `","` (`00ad47f0`) or, after the
/// row's last cell, a newline ([`ostream_put`]) and two flushes ([`ostream_flush`]); the
/// indices are checked against the sizes (`_invalid_parameter_noinfo`). A stream that failed
/// after a row is error 6 with a copy of the path, closed ([`close_output_file`]) and
/// destroyed; otherwise the file is closed and the stream destroyed and the result is 1.
pub fn fut_save_csv_file(e: &mut Engine, path: u32, table: u32) -> u8 {
    if vector_count(e, table, 0x10, 0x18) == 0 {
        set_last_error_text(e, 0xb, MESSAGE_CSV_EMPTY);
        return 0;
    }
    e.with_stack(0x90, |e, stream| {
        // The output file stream (its `basic_ios` at +0x54).
        let stream = stream.addr();
        let ios = stream + 0x54;
        let name = string_chars(e, path);
        e.call(0x00ac_dc90, &args![stream, name, 2u32, 0x40u32, 1u32]);
        if stream_state(e, stream) & 6 != 0 {
            set_last_error_copy(e, 5, path);
            destroy_ofstream(e, ios);
            return 0;
        }
        let mut row = 0u32;
        while row < vector_count(e, table, 0x10, 0x18) {
            if row >= vector_count(e, table, 0x10, 0x18) {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let cells = row.wrapping_mul(0x18).wrapping_add(e.mem.u32(table + 0xc));
            let count = vector_count(e, cells, 0x10, 0x1c);
            let mut column = 0u32;
            while column < count {
                if row >= vector_count(e, table, 0x10, 0x18) {
                    e.call(INVALID_PARAMETER, &args![]);
                }
                let cells = row.wrapping_mul(0x18).wrapping_add(e.mem.u32(table + 0xc));
                if column >= vector_count(e, cells, 0x10, 0x1c) {
                    e.call(INVALID_PARAMETER, &args![]);
                }
                let cell = column
                    .wrapping_mul(0x1c)
                    .wrapping_add(e.mem.u32(cells + 0xc));
                let out = e.call(0x00ad_47f0, &args![stream, QUOTE_CHARS]).u32();
                let out = e.call(0x00ad_4ba0, &args![out, cell]).u32();
                e.call(0x00ad_47f0, &args![out, QUOTE_CHARS]);
                if column == count.wrapping_sub(1) {
                    typed_call!(FAMILY, 0x00ac_9df0, ostream_put(e, Ptr::new(stream), 0xa));
                    typed_call!(FAMILY, 0x00ac_a3c0, ostream_flush(e, Ptr::new(stream)));
                    typed_call!(FAMILY, 0x00ac_a3c0, ostream_flush(e, Ptr::new(stream)));
                } else {
                    e.call(0x00ad_47f0, &args![stream, COMMA_CHARS]);
                }
                column += 1;
            }
            if stream_state(e, stream) & 6 != 0 {
                set_last_error_copy(e, 6, path);
                close_output_file(e, stream);
                destroy_ofstream(e, ios);
                return 0;
            }
            row += 1;
        }
        close_output_file(e, stream);
        destroy_ofstream(e, ios);
        1
    })
}

// ---- The rest of `algs.obj` (00acd760..00ad2640): the file buffer, the vector
// specialisations, the stream destructors and sentries, the stream-buffer primitives, the
// string-keyed tree and the string buffer. ----

/// Reads the word a stream-buffer slot points at (`[[this + slot]]`).
fn buffer_at(e: &Engine, base: u32, slot: u32) -> u32 {
    e.mem.u32(e.mem.u32(base + slot))
}

/// Adds `delta` to the word a stream-buffer slot points at.
fn buffer_add(e: &mut Engine, base: u32, slot: u32, delta: u32) {
    let target = e.mem.u32(base + slot);
    let value = e.mem.u32(target).wrapping_add(delta);
    e.mem.set_u32(target, value);
}

/// The deleting destructor shape of a stream at its virtual base: `this` points `offset`
/// bytes into the object; runs `destroy` there, destroys the `basic_ios` at the same
/// address, frees the object with flag bit 0 and returns it.
fn delete_stream_at_base(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    offset: u32,
    destroy_stream: fn(&mut Engine, Ptr),
) -> Ptr {
    let object = this.addr().wrapping_sub(offset);
    destroy_stream(e, Ptr::new(object.wrapping_add(offset)));
    destroy_ios(e, object.wrapping_add(offset));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this.addr().wrapping_sub(offset)]);
    }
    Ptr::new(this.addr().wrapping_sub(offset))
}

/// `operator new` (`00401000`, cdecl, one word).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `std::locale::_Init` (`00ec36a6`, cdecl) and the global locale's accessor (`00ec34d4`).
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
/// `fsetpos` (`00ecd7a3`), `setvbuf` (`00ecd7e8`), `fflush` (`00ecda70`) and `fclose`
/// (`00ec9907`), cdecl.
const CRT_FSETPOS: u32 = 0x00ec_d7a3;
const CRT_SETVBUF: u32 = 0x00ec_d7e8;
const CRT_FFLUSH: u32 = 0x00ec_da70;
const CRT_FCLOSE: u32 = 0x00ec_9907;
/// `std::_Fiopen` (`00ec33da`, cdecl: name, mode, protection).
const FIOPEN: u32 = 0x00ec_33da;
/// `std::_Allocate<char>` (`0065fa30`, cdecl: the count, a null pointer of the element type).
const ALLOCATE_CHARACTER_BLOCK: u32 = 0x0065_fa30;
/// `_Xlen` of the vector (`00ac0b00`, no arguments) and a checked iterator's
/// `operator!=` (`00ac0460`, thiscall, one word: the other iterator).
const VECTOR_TOO_LONG: u32 = 0x00ac_0b00;
const ITERATOR_NOT_EQUAL: u32 = 0x00ac_0460;
/// `00ad5a80` (cdecl, six words: source first, source last, destination and three tag words
/// it does not read): copies a range of strings down; returns the destination's end.
const COPY_STRINGS: u32 = 0x00ad_5a80;
/// The `length_error` the tree's insert throws: its message `"map/set<T> too long"`, the
/// `0044a310` constructor (thiscall, one word: the message string), its vtable and its throw
/// information.
const MAP_TOO_LONG: u32 = 0x010a_31a0;
const LENGTH_ERROR_CTOR: u32 = 0x0044_a310;
const VTABLE_LENGTH_ERROR: u32 = 0x0101_73dc;
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;
/// `0044a8d0` (`_Grow`, thiscall: count and a zero), `00aae180` (`_Chassign`) and
/// `00ec30b0` (`_Xlen`).
const STRING_GROW: u32 = 0x0044_a8d0;
const STRING_FILL: u32 = 0x00aa_e180;
const STRING_TOO_LONG: u32 = 0x00ec_30b0;
/// `00ad66e0` (cdecl, six words: source first, source last, destination, allocator and two
/// tag words it does not read): copy-constructs a range of strings; returns the
/// destination's end.
const COPY_CONSTRUCT_STRINGS: u32 = 0x00ad_66e0;
/// `00ac3300` (cdecl: destination, count, a pointer to the byte): fills bytes.
/// `00ad5e20` (cdecl: first, last, destination, allocator): copies a byte range into
/// uninitialised storage, returning the destination's end. `00ab4490` (cdecl: first, last,
/// destination end): copies a byte range backwards.
const FILL_BYTES: u32 = 0x00ac_3300;
const COPY_BYTES: u32 = 0x00ad_5e20;
const COPY_BYTES_BACKWARD: u32 = 0x00ab_4490;
/// The `basic_ofstream<char>` virtual-base tables (`010a3198`, and `010a3190` of the
/// compiled-out branch) and the `basic_ofstream`/`basic_ostream` vtables.
const VTABLE_OFSTREAM: u32 = 0x010a_3184;
const VTABLE_OSTREAM: u32 = 0x010a_318c;
const VBTABLE_OFSTREAM: u32 = 0x010a_3198;
const VBTABLE_OSTREAM: u32 = 0x010a_3190;

/// The 4-byte locale both stream constructors make: `operator new(4)`; when that succeeds
/// its word is `locale::_Init()` and the global locale (`00ec34d4`) gets a reference
/// ([`facet_incref`]). Returns the block, or 0.
fn new_locale(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![4u32]).u32();
    if block == 0 {
        return 0;
    }
    let implementation = e.call(LOCALE_INIT, &args![]).u32();
    e.mem.set_u32(block, implementation);
    let global = e.call(GLOBAL_LOCALE, &args![]).u32();
    typed_call!(FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(global)));
    block
}

// Typed from 00acd760
/// Unnamed: the `basic_filebuf<char>::seekpos(position, mode)` shape (thiscall, eight words:
/// the file position it fills, the six words of the position by value - offset, an unread
/// word, the file position's two words, the converter state, an unread word - and the mode it
/// does not read, `RET 0x20`). With a file, after [`filebuf_endwrite`] succeeded, it sets the
/// file position (`fsetpos`), seeks on by the offset (`fseek` relative, skipped for 0; the
/// exe computes it as `low + offset - low`) and reads the position back (`fgetpos`): on
/// success it stores the state at `+0x44`, resets the put-back area and returns the position;
/// otherwise the bad position.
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
        let delta = position_low
            .wrapping_add(offset)
            .wrapping_sub(e.mem.u32(position));
        let ok = e.mem.u32(base + 0x4c) != 0
            && typed_call!(FAMILY, 0x00ac_fcd0, filebuf_endwrite(e, this)) != 0
            && {
                let file = e.mem.u32(base + 0x4c);
                e.call(CRT_FSETPOS, &args![file, position]).u32() == 0
            }
            && (delta == 0 || {
                let file = e.mem.u32(base + 0x4c);
                e.call(CRT_FSEEK, &args![file, delta, 1u32]).u32() == 0
            })
            && {
                let file = e.mem.u32(base + 0x4c);
                e.call(CRT_FGETPOS, &args![file, position]).u32() == 0
            };
        if !ok {
            return file_buffer_seek_failed(e, out);
        }
        e.mem.set_u32(base + 0x44, state);
        let low = e.mem.u32(position);
        let high = e.mem.u32(position + 4);
        file_buffer_seek_done(e, base, out, (low, high))
    })
}

// Typed from 00acd930
/// `std::basic_filebuf<char>::setbuf(buffer, size)` (Ghidra library match; thiscall, two
/// words, `RET 8`): without a file returns 0; otherwise gives the file the buffer with
/// `setvbuf` (mode 4, unbuffered, for a null buffer of size 0, else 0) and returns 0 when
/// that fails; else re-initialises the buffer on the file ([`filebuf_init`] with mode 1) and
/// returns `this`.
pub fn basic_filebuf_setbuf(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> Ptr {
    let base = this.addr();
    if e.mem.u32(base + 0x4c) == 0 {
        return Ptr::new(0);
    }
    let mode = if buffer == 0 && size == 0 { 4u32 } else { 0 };
    let file = e.mem.u32(base + 0x4c);
    if e.call(CRT_SETVBUF, &args![file, buffer, mode, size]).u32() != 0 {
        return Ptr::new(0);
    }
    let file = e.mem.u32(base + 0x4c);
    typed_call!(FAMILY, 0x00ac_fc10, filebuf_init(e, this, file, 1));
    this
}

// Typed from 00acd9a0
/// Unnamed: the `basic_filebuf<char>::sync()` shape (thiscall): 0 without a file; otherwise
/// it flushes the put area through the buffer's slot 4 (`overflow(-1)`); unless that returned
/// -1 it flushes the file (`fflush`) and returns -1 when that is negative. Else 0.
pub fn filebuf_sync(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base + 0x4c) != 0 && e.vcall(base, 4, &args![0xffff_ffffu32]).u32() != 0xffff_ffff
    {
        let file = e.mem.u32(base + 0x4c);
        if (e.call(CRT_FFLUSH, &args![file]).u32() as i32) < 0 {
            return 0xffff_ffff;
        }
    }
    0
}

// Typed from 00acda10
/// Unnamed: the `basic_filebuf<char>::imbue(locale)` shape (thiscall, one word, `RET 4`):
/// takes the locale's converter facet (`00ad4fd0`); when its slot 4 (`always_noconv`, `AL`)
/// says so the buffer keeps no converter (`+0x3c` = 0), otherwise it keeps the facet and
/// re-initialises the buffer pointers ([`streambuf_init`]).
pub fn filebuf_imbue(e: &mut Engine, this: Ptr, locale: u32) {
    let base = this.addr();
    let converter = e.call(0x00ad_4fd0, &args![Ptr::<()>::new(locale)]).u32();
    if e.vcall(converter, 4, &args![]).bool() {
        e.mem.set_u32(base + 0x3c, 0);
    } else {
        e.mem.set_u32(base + 0x3c, converter);
        typed_call!(FAMILY, 0x00ad_0720, streambuf_init(e, this));
    }
}

// Typed from 00acda90
/// Unnamed: `push_back(value)` of a vector of 0x18-byte elements (thiscall, one word,
/// `RET 4`): as `vector<string>::push_back`, constructing the element with `00ad5cc0` and
/// inserting with [`vector_insert_18`].
pub fn vector_push_back_18(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    let first = e.mem.u32(base + 0xc);
    let size = ((e.mem.u32(base + 0x10).wrapping_sub(first)) as i32 / 0x18) as u32;
    let capacity = if first == 0 {
        0
    } else {
        ((e.mem.u32(base + 0x14).wrapping_sub(first)) as i32 / 0x18) as u32
    };
    if size < capacity {
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_5cc0, &args![last, 1u32, value, base + 8, 0u32, 0u32]);
        e.mem.set_u32(base + 0x10, last.wrapping_add(0x18));
    } else {
        let last = e.mem.u32(base + 0x10);
        let (proxy, at) = vector_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00ac_ffe0,
                vector_insert_18(e, this, out, proxy, at, value)
            );
        });
    }
}

// Typed from 00acdba0
/// Unnamed: `clear()` of the vector of 0x18-byte elements (thiscall): checked iterators at
/// the end and then the start, erased with [`vector_erase_18`].
pub fn vector_clear_18(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    let end = vector_iterator(e, base, last);
    let first = e.mem.u32(base + 0xc);
    let begin = vector_iterator(e, base, first);
    e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00ad_0110,
            vector_erase_18(e, this, out, begin.0, begin.1, end.0, end.1)
        );
    });
}

// Typed from 00acdc90
/// Unnamed: the `basic_ofstream<char>(name, mode, protection)` constructor (RTTI of its
/// vtable; thiscall, four words: the file name, the open mode, the protection and the
/// "construct the virtual base" flag, `RET 0x10`). With the flag it stores the virtual-base
/// table `010a3198` and the `ios_base`/`basic_ios` vtables at `+0x54`; a compiled-out branch
/// (`XOR EDX,EDX; JZ`, kept) would store `010a3190` and the same at `+4`. Stores `010a318c`
/// at the virtual base, initialises the `basic_ios` with the buffer at `+4`
/// ([`basic_ios_init`]), stores `010a3184` at the virtual base, constructs the file buffer at
/// `+4` ([`streambuf_construct`], vtable `010a3138`, [`filebuf_init`] with no file) and opens
/// the name with the mode plus `out` (2) ([`filebuf_open`]); a failed open sets `failbit`
/// (the compiler's always-true test is kept), plus `badbit` without a buffer. Returns `this`.
pub fn ofstream_construct(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    mode: u32,
    protection: u32,
    construct_base: u32,
) -> Ptr {
    let base = this.addr();
    if construct_base != 0 {
        e.mem.set_u32(base, VBTABLE_OFSTREAM);
        e.mem.set_u32(base + 0x54, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 0x54, BASIC_IOS_VTABLE);
    }
    // `XOR EDX,EDX; JZ`: this branch is compiled out (the constant 0).
    if std::hint::black_box(0u32) != 0 {
        e.mem.set_u32(base, VBTABLE_OSTREAM);
        e.mem.set_u32(base + 4, IOS_BASE_VTABLE);
        e.mem.set_u32(base + 4, BASIC_IOS_VTABLE);
    }
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, VTABLE_OSTREAM);
    let ios = stream_base(e, base);
    typed_call!(
        FAMILY,
        0x00ad_0470,
        basic_ios_init(e, Ptr::new(ios), base + 4, 0)
    );
    let ios = stream_base(e, base);
    e.mem.set_u32(ios, VTABLE_OFSTREAM);
    let buffer = Ptr::<()>::new(base + 4);
    typed_call!(FAMILY, 0x00ad_0630, streambuf_construct(e, buffer));
    e.mem.set_u32(buffer.addr(), FILEBUF_VTABLE);
    typed_call!(FAMILY, 0x00ac_fc10, filebuf_init(e, buffer, 0, 0));
    if typed_call!(
        FAMILY,
        0x00ac_fab0,
        filebuf_open(e, buffer, name, mode | 2, protection)
    )
    .addr()
        == 0
    {
        let ios = stream_base(e, base);
        // `MOV EAX,2; TEST EAX,EAX; JZ`: the state is the constant 2.
        let state = std::hint::black_box(2u32);
        if state != 0 {
            let mut new_state = e.mem.u32(ios + 8) | state;
            if e.mem.u32(ios + 0x28) == 0 {
                new_state |= 4;
            }
            e.call(0x00ac_9ff0, &args![Ptr::<()>::new(ios), new_state, 0]);
        }
    }
    this
}

// Typed from 00acde90
/// `std::basic_ostream<char>::~basic_ostream` (Ghidra library match; thiscall at the virtual
/// base, the stream 4 bytes below `this`): stores `010a318c` at the stream's virtual base.
pub fn basic_ostream_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr().wrapping_sub(4);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, VTABLE_OSTREAM);
}

// Typed from 00acdeb0
/// Unnamed: the `basic_ofstream<char>` destructor at its virtual base (thiscall; the stream
/// starts 0x54 bytes below `this`): stores `010a3184` at the virtual base, the file buffer
/// vtable `010a3138` at the buffer (`this - 0x50`), closes an open file (byte `+0x48`,
/// [`filebuf_close`]), runs the stream-buffer destructor (`00acb6b0`) and stores `010a318c`
/// at the virtual base.
pub fn ofstream_vbase_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr().wrapping_sub(0x54);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, VTABLE_OFSTREAM);
    let buffer = this.addr().wrapping_sub(0x50);
    e.mem.set_u32(buffer, FILEBUF_VTABLE);
    if e.mem.u8(buffer + 0x48) != 0 {
        typed_call!(FAMILY, 0x00ac_fb90, filebuf_close(e, Ptr::new(buffer)));
    }
    e.call(0x00ac_b6b0, &args![Ptr::<()>::new(buffer)]);
    let stream = buffer.wrapping_sub(4);
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, VTABLE_OSTREAM);
}

// Typed from 00acdf60
/// Unnamed: a deleting destructor through a base 4 bytes into the object (thiscall, one
/// word, `RET 4`): destroys the object at `this - 4` ([`ostream_vbase_destructor`]), frees
/// it with flag bit 0 and returns it.
pub fn deleting_destructor_at_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr().wrapping_sub(4);
    typed_call!(
        FAMILY,
        0x00ac_e2d0,
        ostream_vbase_destructor(e, Ptr::new(object))
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![object]);
    }
    Ptr::new(object)
}

// Typed from 00acdfa0
/// `std::basic_ios<char>` scalar deleting destructor (the map's vtable name; thiscall, one
/// word, `RET 4`): stores the vtables `010a2fa4` then `010a2f9c`, runs `_Ios_base_dtor` and
/// with flag bit 0 frees `this`. Returns `this`.
pub fn basic_ios_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_ios(e, this.addr());
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00acdff0
/// Unnamed: a deleting destructor through a base 8 bytes into the object (thiscall, one
/// word, `RET 4`): destroys the object at `this - 8` ([`istream_destructor`]), frees it with
/// flag bit 0 and returns it.
pub fn deleting_destructor_at_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr().wrapping_sub(8);
    typed_call!(FAMILY, 0x00ac_e330, istream_destructor(e, Ptr::new(object)));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![object]);
    }
    Ptr::new(object)
}

// Typed from 00ace030
/// Unnamed: the `basic_streambuf<char>` scalar deleting destructor (thiscall, one word,
/// `RET 4`): the destructor body (`00acb6b0`), then with flag bit 0 frees `this`. Returns
/// `this`.
pub fn streambuf_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00ac_b6b0, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ace060
/// Unnamed: the `basic_istringstream<char>` deleting destructor at its virtual base
/// (thiscall, one word, `RET 4`; the stream starts 0x50 below `this`): `00acb610`, the
/// `basic_ios` destructor, and with flag bit 0 frees the stream. Returns the stream.
pub fn istringstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_stream_at_base(e, this, flags, 0x50, istringstream_vbase_destructor)
}

// Typed from 00ace0d0
/// Unnamed: the `basic_stringbuf<char>` scalar deleting destructor (thiscall, one word,
/// `RET 4`): stores the vtable `010a30c0`, frees its buffer ([`stringbuf_tidy`]), runs the
/// stream-buffer destructor (`00acb6b0`) and with flag bit 0 frees `this`. Returns `this`.
pub fn stringbuf_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), STRINGBUF_VTABLE);
    typed_call!(FAMILY, 0x00ac_f9e0, stringbuf_tidy(e, this));
    e.call(0x00ac_b6b0, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ace150
/// Unnamed: the `basic_ifstream<char>` deleting destructor at its virtual base (thiscall,
/// one word, `RET 4`; the stream starts 0x58 below `this`): `00acc8c0`, the `basic_ios`
/// destructor, and with flag bit 0 frees the stream. Returns the stream.
pub fn ifstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_stream_at_base(e, this, flags, 0x58, ifstream_vbase_destructor)
}

// Typed from 00ace1c0
/// Unnamed: the `basic_filebuf<char>` scalar deleting destructor (thiscall, one word,
/// `RET 4`): stores the vtable `010a3138`, closes an open file (byte `+0x48`,
/// [`filebuf_close`]), runs the stream-buffer destructor (`00acb6b0`) and with flag bit 0
/// frees `this`. Returns `this`.
pub fn filebuf_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, FILEBUF_VTABLE);
    if e.mem.u8(base + 0x48) != 0 {
        typed_call!(FAMILY, 0x00ac_fb90, filebuf_close(e, this));
    }
    e.call(0x00ac_b6b0, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

// Typed from 00ace260
/// Unnamed: the `basic_ofstream<char>` deleting destructor at its virtual base (thiscall,
/// one word, `RET 4`; the stream starts 0x54 below `this`): [`ofstream_vbase_destructor`],
/// the `basic_ios` destructor, and with flag bit 0 frees the stream. Returns the stream.
pub fn ofstream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_stream_at_base(e, this, flags, 0x54, ofstream_vbase_destructor)
}

// Typed from 00ace2d0
/// Unnamed: a `basic_ostream<char>` destructor with its virtual base (thiscall). Reads the
/// virtual-base offset from `[[this] + 4]` and stores the vtable `010a318c` at `this +
/// offset`; then stores `010a2fa4` and `010a2f9c` (RTTI `basic_ios`, `ios_base`) at `+4` and
/// destroys the `ios_base` at `+4` (`00ec3205`, cdecl, one word).
pub fn ostream_vbase_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let offset = e.mem.u32(e.mem.u32(base).wrapping_add(4));
    e.mem.set_u32(base.wrapping_add(offset), VTABLE_OSTREAM);
    e.mem.set_u32(base + 4, BASIC_IOS_VTABLE);
    e.mem.set_u32(base + 4, IOS_BASE_VTABLE);
    e.call(IOS_BASE_DTOR, &args![base + 4]);
}

// Typed from 00ace330
/// Unnamed: a `basic_istream<char>` destructor with its `basic_ios` at `+8` (thiscall):
/// stores `010a30a8` at the stream's virtual base, then destroys the `basic_ios` at `+8`
/// (vtables `010a2fa4`, `010a2f9c`, `_Ios_base_dtor`).
pub fn istream_destructor(e: &mut Engine, this: Ptr) {
    let stream = this.addr();
    let ios = stream_base(e, stream);
    e.mem.set_u32(ios, ISTREAM_VTABLE);
    destroy_ios(e, stream + 8);
}

// Typed from 00ace390
/// Unnamed: the `basic_istream<char>::_Ipfx(noskip)` shape (thiscall, one word, `RET 4`;
/// returns `AL`). With a good state it flushes the tied stream (`base + 0x2c`,
/// `00aca3c0`); unless the `noskip` byte is set, with `skipws` (bit 0 of `base + 0x10`) it
/// takes the locale's `ctype` facet ([`ios_getloc`], `00ad38d0`, the local released with
/// `00acb720`) and skips characters whose class bits (the facet's table at `+0x10`, 16-bit
/// entries) have 0x48 set (`00aca9f0`, [`streambuf_snextc`]); an end of file sets `eofbit`
/// (the compiler's always-true test is kept). A state still good returns 1; otherwise it
/// sets `failbit` (with `badbit` when there is no buffer; again an always-true test kept) and
/// returns 0. A C++ exception while skipping goes to [`stream_catch_block`] (`00ace5ef`);
/// one from the tied stream's flush or the facet leaves this function.
pub fn istream_ipfx(e: &mut Engine, this: Ptr, noskip: u32) -> u8 {
    let stream = this.addr();
    if e.mem.u32(stream_base(e, stream) + 8) == 0 {
        let tie = e.mem.u32(stream_base(e, stream) + 0x2c);
        if tie != 0 {
            e.call(0x00ac_a3c0, &args![Ptr::<()>::new(tie)]);
        }
        if low_byte(noskip) == 0 && e.mem.u32(stream_base(e, stream) + 0x10) & 1 != 0 {
            let facet = e.with_stack(4, |e, local| {
                let ios = stream_base(e, stream);
                let locale = typed_call!(FAMILY, 0x00ac_e750, ios_getloc(e, Ptr::new(ios), local));
                let facet = e.call(0x00ad_38d0, &args![locale]).u32();
                e.call(0x00ac_b720, &args![local]);
                facet
            });
            try_catch(
                e,
                |e| {
                    let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                    let mut character = e.call(0x00ac_a9f0, &args![Ptr::<()>::new(buffer)]).u32();
                    loop {
                        if character == 0xffff_ffff {
                            let ios = stream_base(e, stream);
                            // `MOV EDX,1; TEST EDX,EDX; JZ`: the state is the constant 1.
                            let state = std::hint::black_box(1u32);
                            if state != 0 {
                                let mut new_state = e.mem.u32(ios + 8) | state;
                                if e.mem.u32(ios + 0x28) == 0 {
                                    new_state |= 4;
                                }
                                e.call(0x00ac_9ff0, &args![Ptr::<()>::new(ios), new_state, 0]);
                            }
                            break;
                        }
                        let table = e.mem.u32(facet + 0x10);
                        let class = e.mem.u16(table.wrapping_add((character & 0xff) * 2));
                        if class & 0x48 == 0 {
                            break;
                        }
                        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                        character =
                            typed_call!(FAMILY, 0x00ac_e7d0, streambuf_snextc(e, Ptr::new(buffer)));
                    }
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        if e.mem.u32(stream_base(e, stream) + 8) == 0 {
            return 1;
        }
    }
    let ios = stream_base(e, stream);
    // `MOV EAX,2; TEST EAX,EAX; JZ`: the state is the constant 2.
    let state = std::hint::black_box(2u32);
    if state != 0 {
        let mut new_state = e.mem.u32(ios + 8) | state;
        if e.mem.u32(ios + 0x28) == 0 {
            new_state |= 4;
        }
        e.call(0x00ac_9ff0, &args![Ptr::<()>::new(ios), new_state, 0]);
    }
    0
}

// Typed from 00ace750
/// Unnamed: the `ios_base::getloc` shape (thiscall, one word: the locale it fills; `RET 4`).
/// Copies the word of the locale held at `+0x24` into `[out]`, adds a reference to the
/// object it points at ([`facet_incref`]) and returns `out`.
pub fn ios_getloc(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let holder = e.mem.u32(this.addr() + 0x24);
    let facet = e.mem.u32(holder);
    e.mem.set_u32(out.addr(), facet);
    let facet = e.mem.u32(out.addr());
    typed_call!(FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(facet)));
    out
}

// Typed from 00ace790
/// `std::locale::facet::_Incref` (Ghidra library match; thiscall). Under a `_Lockit(0)` it
/// increments the reference count at `+4` unless it is `0xffffffff`.
pub fn facet_incref(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, lock| {
        e.call(LOCKIT_CTOR, &args![lock, 0u32]);
        let count = e.mem.u32(base + 4);
        if count < 0xffff_ffff {
            e.mem.set_u32(base + 4, count + 1);
        }
        e.call(LOCKIT_DTOR, &args![lock]);
    });
}

// Typed from 00ace7d0
/// Unnamed: the `basic_streambuf::snextc()` shape (thiscall). With more than one character
/// left (signed) it moves the read pointer on ([`streambuf_gnpreinc`]) and returns the byte
/// there; otherwise it takes one ([`streambuf_sbumpc`]) and returns -1 at an end of file,
/// else the next one (`00aca9f0`).
pub fn streambuf_snextc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let available = if buffer_at(e, base, 0x20) == 0 {
        0
    } else {
        buffer_at(e, base, 0x30) as i32
    };
    if available > 1 {
        let next = typed_call!(FAMILY, 0x00ac_e9c0, streambuf_gnpreinc(e, this));
        return u32::from(e.mem.u8(next));
    }
    if typed_call!(FAMILY, 0x00ac_e860, streambuf_sbumpc(e, this)) == 0xffff_ffff {
        0xffff_ffff
    } else {
        e.call(0x00ac_a9f0, &args![this]).u32()
    }
}

// Typed from 00ace860
/// Unnamed: the `basic_streambuf::sbumpc()` shape (thiscall): with characters left (signed)
/// the byte at the read pointer, which moves on ([`streambuf_gninc`]); otherwise the
/// buffer's slot `0x14` (`uflow`).
pub fn streambuf_sbumpc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let available = if buffer_at(e, base, 0x20) == 0 {
        0
    } else {
        buffer_at(e, base, 0x30) as i32
    };
    if available > 0 {
        let next = typed_call!(FAMILY, 0x00ac_e970, streambuf_gninc(e, this));
        u32::from(e.mem.u8(next))
    } else {
        e.vcall(base, 0x14, &args![]).u32()
    }
}

// Typed from 00ace8c0
/// Unnamed: the `basic_streambuf::sputc(ch)` shape (thiscall, one word, `RET 4`): with room
/// in the put area (signed) it stores the character byte at the write pointer, which moves
/// on ([`basic_streambuf_pninc`]), and returns the stored byte; otherwise the buffer's slot
/// 4 (`overflow`) with the byte zero-extended.
pub fn streambuf_sputc(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    let base = this.addr();
    let room = if buffer_at(e, base, 0x24) == 0 {
        0
    } else {
        buffer_at(e, base, 0x34) as i32
    };
    if room > 0 {
        let slot = typed_call!(FAMILY, 0x00ac_ea00, basic_streambuf_pninc(e, this));
        e.mem.set_u8(slot, low_byte(character));
        u32::from(e.mem.u8(slot))
    } else {
        e.vcall(base, 4, &args![character & 0xff]).u32()
    }
}

// Typed from 00ace930
/// `std::basic_streambuf<char>::_Gndec` (Ghidra library match; thiscall): one more character
/// in the get area (`[[+0x30]]`), the read pointer (`[[+0x20]]`) one back; returns it.
pub fn basic_streambuf_gndec(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    buffer_add(e, base, 0x30, 1);
    buffer_add(e, base, 0x20, 0xffff_ffff);
    buffer_at(e, base, 0x20)
}

// Typed from 00ace970
/// The `basic_streambuf<char>::_Gninc` shape (one of Ghidra's library matches; thiscall):
/// one character less in the get area, the read pointer one on; returns its old value.
pub fn streambuf_gninc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    buffer_add(e, base, 0x30, 0xffff_ffff);
    let old = buffer_at(e, base, 0x20);
    let target = e.mem.u32(base + 0x20);
    e.mem.set_u32(target, old.wrapping_add(1));
    old
}

// Typed from 00ace9c0
/// Unnamed: the `basic_streambuf::_Gnpreinc` shape (thiscall): one character less in the get
/// area, the read pointer one on; returns its new value.
pub fn streambuf_gnpreinc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    buffer_add(e, base, 0x30, 0xffff_ffff);
    buffer_add(e, base, 0x20, 1);
    buffer_at(e, base, 0x20)
}

// Typed from 00acea00
/// `std::basic_streambuf<char>::_Pninc` (Ghidra library match; thiscall): one place less in
/// the put area (`[[+0x34]]`), the write pointer (`[[+0x24]]`) one on; returns its old value.
pub fn basic_streambuf_pninc(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    buffer_add(e, base, 0x34, 0xffff_ffff);
    let old = buffer_at(e, base, 0x24);
    let target = e.mem.u32(base + 0x24);
    e.mem.set_u32(target, old.wrapping_add(1));
    old
}

/// The insert shape shared by [`vector_string_insert`], [`vector_char_insert`] and
/// [`pair_vector_insert`]: the element index of the position (0 for an empty vector;
/// otherwise a checked start iterator, the position's proxy checked against it, and the
/// signed distance divided by `element`), the insertion of one copy of the value (`insert_n`),
/// then a checked start iterator moved on by that index (`advance`, called by address) written
/// to `out`.
#[allow(clippy::too_many_arguments)]
fn vector_insert_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
    element: i32,
    insert_n: fn(&mut Engine, Ptr, u32, u32, u32, u32),
    advance: u32,
) -> Ptr {
    let base = this.addr();
    let used = e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc)) as i32 / element;
    let index = if used == 0 {
        0
    } else {
        let first = e.mem.u32(base + 0xc);
        let begin = vector_iterator(e, base, first);
        if proxy == 0 || proxy != begin.0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (at.wrapping_sub(begin.1) as i32 / element) as u32
    };
    insert_n(e, this, proxy, at, 1, value);
    let first = e.mem.u32(base + 0xc);
    let begin = vector_iterator(e, base, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), begin.0);
        e.mem.set_u32(iterator.addr() + 4, begin.1);
        e.call(advance, &args![iterator, index]);
        let first = e.mem.u32(iterator.addr());
        let second = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), first);
        e.mem.set_u32(out.addr() + 4, second);
    });
    out
}

// Typed from 00acea50
/// Unnamed: `vector<string>::insert(position, value)` (thiscall, four words: the iterator it
/// fills, the position's two words and the value, `RET 0x10`; elements of 0x1c bytes). Takes
/// the position's index (see [`vector_insert_one`]), inserts one copy ([`vector_string_insert_n`])
/// and returns a checked iterator at that index (`00ad35e0`).
pub fn vector_string_insert(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
) -> Ptr {
    vector_insert_one(
        e,
        this,
        out,
        proxy,
        at,
        value,
        0x1c,
        vector_string_insert_n,
        0x00ad_35e0,
    )
}

// Typed from 00aceb80
/// Unnamed: `vector<string>::erase(first, last)` (thiscall, five words: the iterator it fills
/// and the two iterators' words, `RET 0x14`). Checks both iterators against the vector; when
/// they differ (`00ac0460`) copies the tail down over the range (`00ad5a80`; its three tag
/// words are a zero and two bytes the exe leaves uninitialised, which the callee does not
/// read), destroys the strings left at the end (`0044a730(1, 0)`; a compiled-out free behind
/// `XOR EAX,EAX; AND EAX,1` is kept) and moves the end. Returns the first iterator.
#[allow(clippy::too_many_arguments)]
pub fn vector_string_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let base = this.addr();
    let start = vector_iterator(e, base, first);
    let end = vector_iterator(e, base, last);
    e.with_stack(0x10, |e, frame| {
        let start_at = frame.addr();
        let end_at = frame.addr() + 8;
        e.mem.set_u32(start_at, start.0);
        e.mem.set_u32(start_at + 4, start.1);
        e.mem.set_u32(end_at, end.0);
        e.mem.set_u32(end_at + 4, end.1);
        if e.call(ITERATOR_NOT_EQUAL, &args![start_at, end_at]).bool() {
            let old_last = e.mem.u32(base + 0x10);
            let new_last = e
                .call(
                    COPY_STRINGS,
                    &args![end.1, old_last, start.1, 0u32, 0u32, 0u32],
                )
                .u32();
            let old_last = e.mem.u32(base + 0x10);
            let mut element = new_last;
            while element != old_last {
                e.call(STRING_TIDY, &args![element, 1u32, 0u32]);
                // `XOR EAX,EAX; AND EAX,1; JZ`: this free is compiled out (the constant 0).
                if std::hint::black_box(0u32) & 1 != 0 {
                    e.call(OPERATOR_DELETE, &args![element]);
                }
                element = element.wrapping_add(0x1c);
            }
            e.mem.set_u32(base + 0x10, new_last);
        }
    });
    e.mem.set_u32(out.addr(), start.0);
    e.mem.set_u32(out.addr() + 4, start.1);
    out
}

// Typed from 00aced20
/// Unnamed: `vector<string>::_Buy(count)` (thiscall, one word, `RET 4`; returns `AL`).
/// Clears the three pointers; 0 for no elements. A count above the maximum 0x9249249 (the
/// exe's "maximum or 1" test on that constant is kept) calls `_Xlen` (`00ac0b00`) and
/// returns 1 without allocating; otherwise it allocates the elements (`00ad5310`) and sets
/// first, last and the end of storage (`count * 0x1c` on). Returns 1.
pub fn vector_string_buy(e: &mut Engine, this: Ptr, count: u32) -> u8 {
    let base = this.addr();
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    if count == 0 {
        return 0;
    }
    let maximum = std::hint::black_box(0x0924_9249u32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit < count {
        e.call(VECTOR_TOO_LONG, &args![]);
        return 1;
    }
    let block = e.call(0x00ad_5310, &args![count, 0u32]).u32();
    e.mem.set_u32(base + 0xc, block);
    e.mem.set_u32(base + 0x10, block);
    e.mem
        .set_u32(base + 0x14, count.wrapping_mul(0x1c).wrapping_add(block));
    1
}

// Typed from 00acede0
/// Unnamed: `vector<string>::_Tidy()` (thiscall): with storage it destroys each string from
/// first to last (`0044a730(1, 0)`; a compiled-out free is kept), computes the capacity (not
/// used) and frees the storage (`operator delete`); then clears the three pointers.
pub fn vector_string_tidy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0xc) != 0 {
        let last = e.mem.u32(base + 0x10);
        let mut element = e.mem.u32(base + 0xc);
        while element != last {
            e.call(STRING_TIDY, &args![element, 1u32, 0u32]);
            // `XOR EAX,EAX; AND EAX,1; JZ`: this free is compiled out (the constant 0).
            if std::hint::black_box(0u32) & 1 != 0 {
                e.call(OPERATOR_DELETE, &args![element]);
            }
            element = element.wrapping_add(0x1c);
        }
        // The capacity the exe computes here is never used.
        let _capacity = (e.mem.u32(base + 0x14).wrapping_sub(e.mem.u32(base + 0xc))) as i32 / 0x1c;
        let storage = e.mem.u32(base + 0xc);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
}

// Typed from 00aceeb0
/// Unnamed: `vector<char>::insert(position, value)` (thiscall, four words: the iterator it
/// fills, the position's two words and a pointer to the character, `RET 0x10`): as
/// [`vector_string_insert`] with one-byte elements, [`vector_char_insert_n`] and
/// `00ad36a0`.
pub fn vector_char_insert(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
) -> Ptr {
    vector_insert_one(
        e,
        this,
        out,
        proxy,
        at,
        value,
        1,
        vector_char_insert_n,
        0x00ad_36a0,
    )
}

// Typed from 00acefd0
/// Unnamed: `vector<char>::erase(first, last)` (thiscall, five words: the iterator it fills
/// and the two iterators' words, `RET 0x14`): checks both iterators; when they differ
/// (`00ac0460`) moves the tail down (`00ad5110`) and sets the new end. Returns the first
/// iterator.
#[allow(clippy::too_many_arguments)]
pub fn vector_char_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let base = this.addr();
    let start = vector_iterator(e, base, first);
    let end = vector_iterator(e, base, last);
    e.with_stack(0x10, |e, frame| {
        let start_at = frame.addr();
        let end_at = frame.addr() + 8;
        e.mem.set_u32(start_at, start.0);
        e.mem.set_u32(start_at + 4, start.1);
        e.mem.set_u32(end_at, end.0);
        e.mem.set_u32(end_at + 4, end.1);
        if e.call(ITERATOR_NOT_EQUAL, &args![start_at, end_at]).bool() {
            let old_last = e.mem.u32(base + 0x10);
            let new_last = e.call(0x00ad_5110, &args![end.1, old_last, start.1]).u32();
            e.mem.set_u32(base + 0x10, new_last);
        }
    });
    e.mem.set_u32(out.addr(), start.0);
    e.mem.set_u32(out.addr() + 4, start.1);
    out
}

// Typed from 00acf0b0
/// Unnamed: the string-keyed tree's `_Erase(node)` (thiscall, one word, `RET 4`): for each
/// node down the left spine until the head, erases its right subtree (recursively), destroys
/// its value (`00ad5490`) and frees it (`operator delete`; a second, compiled-out free
/// behind `XOR EDX,EDX; AND EDX,1` is kept as such).
#[allow(clippy::only_used_in_recursion)] // `this` is the ABI's unread first word
pub fn tree_erase(e: &mut Engine, this: Ptr, node: u32) {
    let mut node = node;
    while !tree_is_nil(e, node) {
        let right = e.mem.u32(node + 8);
        tree_erase(e, this, right);
        let next = e.mem.u32(node);
        e.call(0x00ad_5490, &args![Ptr::<()>::new(node)]);
        // `XOR EDX,EDX; AND EDX,1; JZ`: the first delete is compiled out (the constant 0).
        if std::hint::black_box(0u32) & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![node]);
        }
        e.call(OPERATOR_DELETE, &args![node]);
        node = next;
    }
}

// Typed from 00acf120
/// Unnamed: the string-keyed tree's `_Insert(add_left, parent, value)` (thiscall, four
/// words: the iterator it fills, the "add left" byte, the parent node and the value,
/// `RET 0x10`). At the maximum size (`0x4924924 - 1`; the exe's "maximum or 1" test is kept)
/// it throws a `length_error` ("map/set<T> too long"; the game does not return, the model
/// returns `out` after the throw). Otherwise it makes the node ([`tree_buynode`]: head,
/// parent, head, value, colour 0), counts it, links it (as the root and both extremes into
/// an empty tree, else as the parent's left or right child, updating the leftmost or
/// rightmost node), then restores the red-black rules (colour byte `+0x44`: 0 red, 1 black)
/// with recolouring and the rotations [`tree_lrotate`] (left) and [`tree_rrotate`] (right),
/// and blackens the root. Returns a checked iterator at the new node.
pub fn tree_insert_node(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    add_left: u32,
    parent: u32,
    value: u32,
) -> Ptr {
    let base = this.addr();
    let maximum = std::hint::black_box(0x0492_4924u32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit.wrapping_sub(1) <= e.mem.u32(base + 0x1c) {
        e.with_stack(0x58, |e, frame| {
            // Frame: the message string at +0 (0x1c bytes), the exception object at +0x1c.
            let string = frame.addr();
            let object = frame.addr() + 0x1c;
            e.call(STRING_FROM_C, &args![string, MAP_TOO_LONG]);
            e.call(LENGTH_ERROR_CTOR, &args![object, string]);
            e.mem.set_u32(object, VTABLE_LENGTH_ERROR);
            e.call(CXX_THROW_EXCEPTION, &args![object, LENGTH_ERROR_THROW_INFO]);
        });
        return out;
    }
    let head = e.mem.u32(base + 0x18);
    let node = typed_call!(
        FAMILY,
        0x00ad_1960,
        tree_buynode(e, this, head, parent, head, value, 0)
    );
    let size = e.mem.u32(base + 0x1c).wrapping_add(1);
    e.mem.set_u32(base + 0x1c, size);
    let head = e.mem.u32(base + 0x18);
    if parent == head {
        e.mem.set_u32(head + 4, node);
        e.mem.set_u32(head, node);
        e.mem.set_u32(head + 8, node);
    } else if low_byte(add_left) != 0 {
        e.mem.set_u32(parent, node);
        if parent == e.mem.u32(head) {
            e.mem.set_u32(head, node);
        }
    } else {
        e.mem.set_u32(parent + 8, node);
        if parent == e.mem.u32(head + 8) {
            e.mem.set_u32(head + 8, node);
        }
    }
    let colour = |e: &Engine, node: u32| e.mem.u8(node + 0x44);
    let mut current = node;
    while colour(e, e.mem.u32(current + 4)) == 0 {
        let up = e.mem.u32(current + 4);
        let grand = e.mem.u32(up + 4);
        if up == e.mem.u32(grand) {
            let uncle = e.mem.u32(e.mem.u32(e.mem.u32(current + 4) + 4) + 8);
            if colour(e, uncle) == 0 {
                e.mem.set_u8(e.mem.u32(current + 4) + 0x44, 1);
                e.mem.set_u8(uncle + 0x44, 1);
                e.mem
                    .set_u8(e.mem.u32(e.mem.u32(current + 4) + 4) + 0x44, 0);
                current = e.mem.u32(e.mem.u32(current + 4) + 4);
            } else {
                if current == e.mem.u32(e.mem.u32(current + 4) + 8) {
                    current = e.mem.u32(current + 4);
                    typed_call!(FAMILY, 0x00ad_1800, tree_lrotate(e, this, current));
                }
                e.mem.set_u8(e.mem.u32(current + 4) + 0x44, 1);
                e.mem
                    .set_u8(e.mem.u32(e.mem.u32(current + 4) + 4) + 0x44, 0);
                let pivot = e.mem.u32(e.mem.u32(current + 4) + 4);
                typed_call!(FAMILY, 0x00ad_18b0, tree_rrotate(e, this, pivot));
            }
        } else {
            let uncle = e.mem.u32(e.mem.u32(e.mem.u32(current + 4) + 4));
            if colour(e, uncle) == 0 {
                e.mem.set_u8(e.mem.u32(current + 4) + 0x44, 1);
                e.mem.set_u8(uncle + 0x44, 1);
                e.mem
                    .set_u8(e.mem.u32(e.mem.u32(current + 4) + 4) + 0x44, 0);
                current = e.mem.u32(e.mem.u32(current + 4) + 4);
            } else {
                if current == e.mem.u32(e.mem.u32(current + 4)) {
                    current = e.mem.u32(current + 4);
                    typed_call!(FAMILY, 0x00ad_18b0, tree_rrotate(e, this, current));
                }
                e.mem.set_u8(e.mem.u32(current + 4) + 0x44, 1);
                e.mem
                    .set_u8(e.mem.u32(e.mem.u32(current + 4) + 4) + 0x44, 0);
                let pivot = e.mem.u32(e.mem.u32(current + 4) + 4);
                typed_call!(FAMILY, 0x00ad_1800, tree_lrotate(e, this, pivot));
            }
        }
    }
    let root = e.mem.u32(e.mem.u32(base + 0x18) + 4);
    e.mem.set_u8(root + 0x44, 1);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, node);
    if base == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(base);
    e.mem.set_u32(out.addr(), proxy);
    out
}

// Typed from 00acf500
/// Unnamed: a pair of strings' default constructor (thiscall): initialises the strings at
/// `+0` and `+0x1c` (`0044a730(0, 0)`). Returns `this`.
pub fn string_pair_default_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(STRING_TIDY, &args![base, 0u32, 0u32]);
    e.call(STRING_TIDY, &args![base + 0x1c, 0u32, 0u32]);
    this
}

/// Unnamed: `resize(count, value)` of the vector of string pairs (thiscall, fifteen words:
/// the count and the 0x38-byte pair by value, `RET 0x3c`; registered through
/// [`pair_vector_resize_entry`], which puts the pair's words in a stack block as the exe's
/// argument area). Below the count it inserts copies at a checked end iterator
/// ([`pair_vector_insert_n`] with the address of the pair); above it it erases from a
/// checked start iterator moved on by the count (`00ad3750`) to a checked end iterator
/// ([`pair_vector_erase`]; the end is checked first). Then it destroys the pair's two
/// strings (`0044a730(1, 0)`, the second first).
pub fn pair_vector_resize(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let base = this.addr();
    let size = ((e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc))) as i32 / 0x38) as u32;
    if size < count {
        let last = e.mem.u32(base + 0x10);
        let at = vector_iterator(e, base, last);
        let size =
            ((e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc))) as i32 / 0x38) as u32;
        typed_call!(
            FAMILY,
            0x00ad_1c10,
            pair_vector_insert_n(e, this, at.0, at.1, count.wrapping_sub(size), value)
        );
    } else {
        let size =
            ((e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc))) as i32 / 0x38) as u32;
        if count < size {
            let last = e.mem.u32(base + 0x10);
            let end = vector_iterator(e, base, last);
            let first = e.mem.u32(base + 0xc);
            let begin = vector_iterator(e, base, first);
            e.with_stack(0x10, |e, frame| {
                let iterator = frame.addr();
                let out = frame.addr() + 8;
                e.mem.set_u32(iterator, begin.0);
                e.mem.set_u32(iterator + 4, begin.1);
                e.call(0x00ad_3750, &args![Ptr::<()>::new(iterator), count]);
                let from = (e.mem.u32(iterator), e.mem.u32(iterator + 4));
                typed_call!(
                    FAMILY,
                    0x00ad_1a90,
                    pair_vector_erase(e, this, Ptr::new(out), from.0, from.1, end.0, end.1)
                );
            });
        }
    }
    e.call(STRING_TIDY, &args![value + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
}

// Typed from 00acf580
/// The uniform-form entry of [`pair_vector_resize`]: `this`, the count and the pair's
/// fourteen words, copied into a stack block (the exe's argument area) whose address the
/// function uses.
pub fn pair_vector_resize_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let this = Ptr::new(words[0]);
    let count = words[1];
    let pair = &words[2..16];
    e.with_stack(0x38, |e, area| {
        let mut at = area.addr();
        for word in pair {
            e.mem.set_u32(at, *word);
            at = at.wrapping_add(4);
        }
        pair_vector_resize(e, this, count, area.addr());
    });
    Ret::default()
}

// Typed from 00acf7d0
/// Unnamed: `insert(position, value)` of the vector of string pairs (thiscall, four words:
/// the iterator it fills, the position's two words and the pair, `RET 0x10`): as
/// [`vector_string_insert`] with 0x38-byte elements, [`pair_vector_insert_n`] and
/// `00ad3750`.
pub fn pair_vector_insert(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
) -> Ptr {
    vector_insert_one(
        e,
        this,
        out,
        proxy,
        at,
        value,
        0x38,
        pair_vector_insert_n,
        0x00ad_3750,
    )
}

/// The word a file buffer copies to `+0x44` when it opens (`.data`).
const INITIAL_STATE: u32 = 0x011f_6d8c;

// Typed from 00acf900
/// Unnamed: the `basic_stringbuf<char>(string, mode)` constructor (thiscall, two words: the
/// string and the stream open mode, `RET 8`). Constructs the stream buffer
/// ([`streambuf_construct`]), stores the vtable `010a30c0`, turns the mode into the buffer's
/// state (4 without `in`, 2 without `out`, 8 with bit 3, 0x10 with bit 2) and initialises the
/// buffer from the string's characters (inline below capacity 0x10, length `+0x14`) with it
/// ([`stringbuf_init`]). Returns `this`.
pub fn stringbuf_construct(e: &mut Engine, this: Ptr, name: u32, mode: u32) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00ad_0630, streambuf_construct(e, this));
    e.mem.set_u32(base, STRINGBUF_VTABLE);
    let mut flags = 0u32;
    if mode & 1 == 0 {
        flags |= 4;
    }
    if mode & 2 == 0 {
        flags |= 2;
    }
    if mode & 8 != 0 {
        flags |= 8;
    }
    if mode & 4 != 0 {
        flags |= 0x10;
    }
    let length = e.mem.u32(name + 0x14);
    let characters = if e.mem.u32(name + 0x18) < 0x10 {
        name + 4
    } else {
        e.mem.u32(name + 4)
    };
    typed_call!(
        FAMILY,
        0x00ad_2500,
        stringbuf_init(e, this, characters, length, flags)
    );
    this
}

// Typed from 00acf9e0
/// Unnamed: the `basic_stringbuf<char>::_Tidy()` shape (thiscall). When it owns its buffer
/// (bit 0 of `+0x40`) it reads the end of the put or get area (the sum is not used) and frees
/// the buffer (`[[+0x10]]`, `operator delete`); then it clears the six area pointers (through
/// `+0x10`, `+0x20`, `+0x30`, `+0x14`, `+0x24`, `+0x34`), `+0x3c` and the ownership bit.
pub fn stringbuf_tidy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x40) & 1 != 0 {
        let put = e.mem.u32(e.mem.u32(base + 0x24));
        // The end of the area the exe computes here is never used.
        let _end = if put != 0 {
            put.wrapping_add(e.mem.u32(e.mem.u32(base + 0x34)))
        } else {
            e.mem
                .u32(e.mem.u32(base + 0x20))
                .wrapping_add(e.mem.u32(e.mem.u32(base + 0x30)))
        };
        let _start = e.mem.u32(e.mem.u32(base + 0x10));
        let buffer = e.mem.u32(e.mem.u32(base + 0x10));
        e.call(OPERATOR_DELETE, &args![buffer]);
    }
    for slot in [0x10u32, 0x20, 0x30, 0x14, 0x24, 0x34] {
        let target = e.mem.u32(base + slot);
        e.mem.set_u32(target, 0);
    }
    e.mem.set_u32(base + 0x3c, 0);
    let flags = e.mem.u32(base + 0x40) & 0xffff_fffe;
    e.mem.set_u32(base + 0x40, flags);
}

// Typed from 00acfab0
/// Unnamed: the `basic_filebuf<char>::open(name, mode, protection)` shape (thiscall, three
/// words, `RET 0xc`). Returns 0 when a file is already open or `_Fiopen` fails; otherwise
/// initialises the buffer on the file ([`filebuf_init`] with mode 1), takes the locale
/// ([`streambuf_getloc`] into a stack local), keeps its converter facet (`00ad4fd0`) unless
/// the facet's slot 4 (`always_noconv`, `AL`) says no conversion is needed (then `+0x3c` is
/// 0), re-initialising the pointers ([`streambuf_init`]) when it keeps it, releases the local
/// (`00acb720`) and returns `this`.
pub fn filebuf_open(e: &mut Engine, this: Ptr, name: u32, mode: u32, protection: u32) -> Ptr {
    let base = this.addr();
    if e.mem.u32(base + 0x4c) != 0 {
        return Ptr::new(0);
    }
    let file = e.call(FIOPEN, &args![name, mode, protection]).u32();
    if file == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00ac_fc10, filebuf_init(e, this, file, 1));
    e.with_stack(4, |e, local| {
        let locale = typed_call!(FAMILY, 0x00ad_06e0, streambuf_getloc(e, this, local));
        let converter = e.call(0x00ad_4fd0, &args![locale]).u32();
        if e.vcall(converter, 4, &args![]).bool() {
            e.mem.set_u32(base + 0x3c, 0);
        } else {
            e.mem.set_u32(base + 0x3c, converter);
            typed_call!(FAMILY, 0x00ad_0720, streambuf_init(e, this));
        }
        e.call(0x00ac_b720, &args![local]);
    });
    this
}

// Typed from 00acfb90
/// Unnamed: the `basic_filebuf<char>::close()` shape (thiscall). Without a file the result
/// is 0; otherwise it finishes writing ([`filebuf_endwrite`]) and closes the file (`fclose`),
/// the result being `this` unless either failed. Then it resets the buffer without a file
/// ([`filebuf_init`] with mode 2). Returns the result.
pub fn filebuf_close(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let mut result = base;
    if e.mem.u32(base + 0x4c) == 0 {
        result = 0;
    } else {
        if typed_call!(FAMILY, 0x00ac_fcd0, filebuf_endwrite(e, this)) == 0 {
            result = 0;
        }
        let file = e.mem.u32(base + 0x4c);
        if e.call(CRT_FCLOSE, &args![file]).u32() != 0 {
            result = 0;
        }
    }
    typed_call!(FAMILY, 0x00ac_fc10, filebuf_init(e, this, 0, 2));
    Ptr::new(result)
}

// Typed from 00acfc10
/// Unnamed: the `basic_filebuf` `_Init(file, mode)` shape (thiscall, two words, `RET 8`).
/// Sets the byte at `+0x48` to `mode == 1` and the byte at `+0x41` to 0 and resets the buffer
/// pointers ([`streambuf_init`]); with a file it points the pointer slots at the file's own
/// (`+0x10`/`+0x14` at `file + 8`, `+0x20`/`+0x24` at `file`, `+0x30`/`+0x34` at `file + 4`;
/// the compiler's always-true test is kept). Stores the file at `+0x4c`, the word at
/// `011f6d8c` at `+0x44` and 0 at `+0x3c`.
pub fn filebuf_init(e: &mut Engine, this: Ptr, file: u32, mode: u32) {
    let base = this.addr();
    e.mem.set_u8(base + 0x48, (mode == 1) as u8);
    e.mem.set_u8(base + 0x41, 0);
    typed_call!(FAMILY, 0x00ad_0720, streambuf_init(e, this));
    // `MOV EAX,1; TEST EAX,EAX; JZ`: the second condition is the constant 1.
    let always = std::hint::black_box(1u32);
    if file != 0 && always != 0 {
        let pointers = file.wrapping_add(8);
        let middle = file.wrapping_add(4);
        e.mem.set_u32(base + 0x10, pointers);
        e.mem.set_u32(base + 0x14, pointers);
        e.mem.set_u32(base + 0x20, file);
        e.mem.set_u32(base + 0x24, file);
        e.mem.set_u32(base + 0x30, middle);
        e.mem.set_u32(base + 0x34, middle);
    }
    e.mem.set_u32(base + 0x4c, file);
    let state = e.global::<u32>(INITIAL_STATE);
    e.mem.set_u32(base + 0x44, state);
    e.mem.set_u32(base + 0x3c, 0);
}

// Typed from 00acfcd0
/// Unnamed: the `basic_filebuf<char>::_Endwrite()` shape (thiscall; returns `AL`). Without a
/// converter or without pending output (byte `+0x41`) it returns 1. It flushes the put area
/// through slot 4 (`overflow(-1)`; -1 returns 0), then lets the converter's slot `0x18`
/// (`unshift`) write its closing sequence into an 8-character string ([`string_assign_fill`],
/// pointers through `00ad3550`/`00ad2f30`): 0 clears the pending byte and goes on as 1; with
/// 1 it writes what was produced (`fwrite`, 0 when short), returns 1 once nothing is pending,
/// and grows the string by 8 (`00aadeb0`) when nothing was produced before trying again; 3
/// returns 1; anything else 0. The string is destroyed on every way out.
pub fn filebuf_endwrite(e: &mut Engine, this: Ptr) -> u8 {
    let base = this.addr();
    if e.mem.u32(base + 0x3c) == 0 || e.mem.u8(base + 0x41) == 0 {
        return 1;
    }
    if e.vcall(base, 4, &args![0xffff_ffffu32]).u32() == 0xffff_ffff {
        return 0;
    }
    e.with_stack(0x50, |e, frame| {
        // Frame (the exe's `EBP - 0x60` at +0): checked iterators at +0, +8, +0x10 and +0x18,
        // the string at +0x2c, the converter's "to next" at +0x4c.
        let frame = frame.addr();
        let string = frame + 0x2c;
        let to_next = frame + 0x4c;
        e.call(STRING_TIDY, &args![string, 0u32, 0u32]);
        typed_call!(
            FAMILY,
            0x00ad_0360,
            string_assign_fill(e, Ptr::new(string), 8, 0)
        );
        let result = loop {
            let iterator = Ptr::<()>::new(frame + 0x18);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let first = e.call(0x00ad_2f30, &args![iterator]).u32();
            let size = e.mem.u32(string + 0x14);
            let iterator = Ptr::<()>::new(frame + 0x10);
            let data = string_chars(e, string);
            e.call(0x00ad_3550, &args![iterator, data, string]);
            let to = e.call(0x00ad_2f30, &args![iterator]).u32();
            let converter = e.mem.u32(base + 0x3c);
            let converted = e
                .vcall(
                    converter,
                    0x18,
                    &args![base + 0x44, to, first.wrapping_add(size), to_next],
                )
                .u32();
            match converted {
                0 | 1 => {
                    if converted == 0 {
                        e.mem.set_u8(base + 0x41, 0);
                    }
                    let iterator = Ptr::<()>::new(frame + 8);
                    let data = string_chars(e, string);
                    e.call(0x00ad_3550, &args![iterator, data, string]);
                    let start = e.call(0x00ad_2f30, &args![iterator]).u32();
                    let produced = e.mem.u32(to_next).wrapping_sub(start);
                    if produced != 0 {
                        let iterator = Ptr::<()>::new(frame);
                        let data = string_chars(e, string);
                        e.call(0x00ad_3550, &args![iterator, data, string]);
                        let start = e.call(0x00ad_2f30, &args![iterator]).u32();
                        let file = e.mem.u32(base + 0x4c);
                        let written = e
                            .call(CRT_FWRITE, &args![start, 1u32, produced, file])
                            .u32();
                        if produced != written {
                            break 0;
                        }
                    }
                    if e.mem.u8(base + 0x41) == 0 {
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

/// `00ad26f0` (the vector of 0x18-byte elements' insert copies) as the fn pointer
/// [`vector_insert_one`] takes, called by address.
fn insert_n_18(e: &mut Engine, this: Ptr, proxy: u32, at: u32, count: u32, value: u32) {
    e.call(0x00ad_26f0, &args![this, proxy, at, count, value]);
}

// Typed from 00acffe0
/// Unnamed: `insert(position, value)` of the vector of 0x18-byte elements (thiscall, four
/// words: the iterator it fills, the position's two words and the value, `RET 0x10`): as
/// [`vector_string_insert`] with 0x18-byte elements, `00ad26f0` and `00ad3810`.
pub fn vector_insert_18(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    value: u32,
) -> Ptr {
    vector_insert_one(
        e,
        this,
        out,
        proxy,
        at,
        value,
        0x18,
        insert_n_18,
        0x00ad_3810,
    )
}

// Typed from 00ad0110
/// Unnamed: `erase(first, last)` of the vector of 0x18-byte elements (thiscall, five words:
/// the iterator it fills and the two iterators' words, `RET 0x14`): checks both iterators;
/// when they differ (`00ac0460`) copies the tail down (`00ad5180`), destroys what is left at
/// the end ([`destroy_string_vectors`]) and sets the new end. Returns the first iterator.
#[allow(clippy::too_many_arguments)]
pub fn vector_erase_18(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let base = this.addr();
    let start = vector_iterator(e, base, first);
    let end = vector_iterator(e, base, last);
    e.with_stack(0x10, |e, frame| {
        let start_at = frame.addr();
        let end_at = frame.addr() + 8;
        e.mem.set_u32(start_at, start.0);
        e.mem.set_u32(start_at + 4, start.1);
        e.mem.set_u32(end_at, end.0);
        e.mem.set_u32(end_at + 4, end.1);
        if e.call(ITERATOR_NOT_EQUAL, &args![start_at, end_at]).bool() {
            let old_last = e.mem.u32(base + 0x10);
            let new_last = e.call(0x00ad_5180, &args![end.1, old_last, start.1]).u32();
            let old_last = e.mem.u32(base + 0x10);
            typed_call!(
                FAMILY,
                0x00ad_2640,
                destroy_string_vectors(e, this, new_last, old_last)
            );
            e.mem.set_u32(base + 0x10, new_last);
        }
    });
    e.mem.set_u32(out.addr(), start.0);
    e.mem.set_u32(out.addr() + 4, start.1);
    out
}

// Typed from 00ad0210
/// Unnamed: the `basic_ostream<char>::sentry` constructor (thiscall, one word: the stream,
/// `RET 4`): the shared sentry part (`00ad2fa0`); with a good state it flushes the tied
/// stream (`base + 0x2c`, `00aca3c0`); the byte at `+4` says whether the state is good.
/// Returns `this`.
pub fn ostream_sentry_construct(e: &mut Engine, this: Ptr, stream: Ptr) -> Ptr {
    e.call(0x00ad_2fa0, &args![this, stream]);
    let stream = stream.addr();
    if e.mem.u32(stream_base(e, stream) + 8) == 0 {
        let tie = e.mem.u32(stream_base(e, stream) + 0x2c);
        if tie != 0 {
            e.call(0x00ac_a3c0, &args![Ptr::<()>::new(tie)]);
        }
    }
    let good = e.mem.u32(stream_base(e, stream) + 8) == 0;
    e.mem.set_u8(this.addr() + 4, good as u8);
    this
}

// Typed from 00ad02f0
/// Unnamed: the `basic_ostream<char>::sentry` destructor (thiscall): unless
/// `uncaught_exception()` (`00ec3241`, `AL`) it lets the stream flush when asked
/// ([`ostream_osfx`]); then the shared sentry part is destroyed (`00aca9a0`).
pub fn ostream_sentry_destructor(e: &mut Engine, this: Ptr) {
    if !e.call(UNCAUGHT_EXCEPTION, &args![]).bool() {
        let stream = e.mem.u32(this.addr());
        typed_call!(FAMILY, 0x00ad_03e0, ostream_osfx(e, Ptr::new(stream)));
    }
    e.call(0x00ac_a9a0, &args![this]);
}

// Typed from 00ad0360
/// Unnamed: `basic_string<char>::assign(count, character)` (thiscall, two words, `RET 8`). A
/// count equal to `npos` (`010173f0`) calls `_Xlen` (`00ec30b0`); when `_Grow(count, 0)`
/// (`0044a8d0`, its `AL`) has room it fills the string (`00aae180(0, count, character)`, the
/// character byte zero-extended), stores the size at `+0x14` and a terminating zero after
/// it. Returns `this`.
pub fn string_assign_fill(e: &mut Engine, this: Ptr, count: u32, character: u32) -> Ptr {
    let base = this.addr();
    if count == e.global::<u32>(STRING_NPOS) {
        e.call(STRING_TOO_LONG, &args![]);
    }
    if e.call(STRING_GROW, &args![base, count, 0u32]).bool() {
        e.call(STRING_FILL, &args![base, 0u32, count, character & 0xff]);
        e.mem.set_u32(base + 0x14, count);
        let data = string_chars(e, base);
        e.mem.set_u8(data.wrapping_add(count), 0);
    }
    this
}

// Typed from 00ad03e0
/// Unnamed: the `basic_ostream<char>::_Osfx()` shape (thiscall): with `unitbuf` (bit 1 of
/// `base + 0x10`) it flushes the stream (`00aca3c0`). A C++ exception there is swallowed
/// (`catch(...) {}`, `00ad0449`).
pub fn ostream_osfx(e: &mut Engine, this: Ptr) {
    try_catch(
        e,
        |e| {
            if e.mem.u32(stream_base(e, this.addr()) + 0x10) & 2 != 0 {
                e.call(0x00ac_a3c0, &args![this]);
            }
        },
        |_, _| {},
    );
}

// Typed from 00ad0470
/// Unnamed: the `basic_ios::init(buffer, add_standard)` shape (thiscall, two words, `RET 8`).
/// Initialises the `ios_base` part ([`ios_base_init`]), stores the stream buffer at `+0x28`
/// and 0 at `+0x2c`, and the fill character `widen(' ')` (`00ad30c0` with 0x20) as the byte
/// at `+0x30`. Without a buffer it sets `badbit` (`clear(state | 4, 0)`; the compiler's
/// always-true test is kept). With the `add_standard` byte set it registers the stream
/// (`00ec31b3`, cdecl, one word); otherwise it clears `+4`.
pub fn basic_ios_init(e: &mut Engine, this: Ptr, buffer: u32, add_standard: u32) {
    let base = this.addr();
    typed_call!(FAMILY, 0x00ad_0550, ios_base_init(e, this));
    e.mem.set_u32(base + 0x28, buffer);
    e.mem.set_u32(base + 0x2c, 0);
    let fill = e.call(0x00ad_30c0, &args![this, 0x20u32]).u32();
    e.mem.set_u8(base + 0x30, low_byte(fill));
    // `MOV EAX,4; TEST EAX,EAX; JZ`: the second condition is the constant 4.
    let always = std::hint::black_box(4u32);
    if e.mem.u32(base + 0x28) == 0 && always != 0 {
        let state = e.mem.u32(base + 8) | 4;
        let state = if e.mem.u32(base + 0x28) == 0 {
            state | 4
        } else {
            state
        };
        e.call(0x00ac_9ff0, &args![this, state, 0]);
    }
    if low_byte(add_standard) != 0 {
        e.call(0x00ec_31b3, &args![base]);
    } else {
        e.mem.set_u32(base + 4, 0);
    }
}

// Typed from 00ad0550
/// Unnamed: the `ios_base::_Init` shape (thiscall). Clears `+0x24`, `+4` and `+0xc`, stores
/// the format flags 0x201 at `+0x10` and the precision 6 at `+0x14`, clears `+0x18` to
/// `+0x20`, runs `clear(0, 0)` (`00ac9ff0`) and stores a new locale (see [`new_locale`]) at
/// `+0x24`.
pub fn ios_base_init(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0x201);
    e.mem.set_u32(base + 0x14, 6);
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0);
    e.call(0x00ac_9ff0, &args![this, 0, 0]);
    let locale = new_locale(e);
    e.mem.set_u32(base + 0x24, locale);
}

// Typed from 00ad0630
/// Unnamed: the `basic_streambuf<char>` constructor (thiscall). Stores the vtable
/// `010a30fc`, constructs the mutex at `+4` (`00ec3246`, thiscall), stores a new locale (see
/// [`new_locale`]) at `+0x38` and resets the buffer pointers ([`streambuf_init`]). Returns
/// `this`.
pub fn streambuf_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, STREAMBUF_VTABLE);
    e.call(0x00ec_3246, &args![base + 4]);
    let locale = new_locale(e);
    e.mem.set_u32(base + 0x38, locale);
    typed_call!(FAMILY, 0x00ad_0720, streambuf_init(e, this));
    this
}

// Typed from 00ad06e0
/// Unnamed: the `basic_streambuf::getloc()` shape (thiscall, one word: the locale it fills,
/// `RET 4`): copies the word of the buffer's locale (`[+0x38]`) into `[out]`, adds a
/// reference to the object it points at ([`facet_incref`]) and returns `out`.
pub fn streambuf_getloc(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let holder = e.mem.u32(this.addr() + 0x38);
    let facet = e.mem.u32(holder);
    e.mem.set_u32(out.addr(), facet);
    let facet = e.mem.u32(out.addr());
    typed_call!(FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(facet)));
    out
}

// Typed from 00ad0720
/// Unnamed: the stream buffer's `_Init()` (thiscall). Points the six pointer slots at its
/// own storage (`+0x10` at `+8`, `+0x14` at `+0xc`, `+0x20` at `+0x18`, `+0x24` at `+0x1c`,
/// `+0x30` at `+0x28`, `+0x34` at `+0x2c`), then clears the words they point at, in the exe's
/// order (through `+0x14`, `+0x24`, `+0x34`, `+0x10`, `+0x20`, `+0x30`).
pub fn streambuf_init(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 0x10, base + 8);
    e.mem.set_u32(base + 0x14, base + 0xc);
    e.mem.set_u32(base + 0x20, base + 0x18);
    e.mem.set_u32(base + 0x24, base + 0x1c);
    e.mem.set_u32(base + 0x30, base + 0x28);
    e.mem.set_u32(base + 0x34, base + 0x2c);
    for slot in [0x14u32, 0x24, 0x34, 0x10, 0x20, 0x30] {
        let target = e.mem.u32(base + slot);
        e.mem.set_u32(target, 0);
    }
}

// Typed from 00ad07c0
/// Unnamed: `vector<string>::_Insert_n(position, count, value)` (thiscall, four words: the
/// position's proxy (not read) and pointer, the count and the value string, `RET 0x10`;
/// elements of 0x1c bytes). Nothing for a count of 0; past the maximum (0x9249249; the exe's
/// "maximum or 1" tests are kept) `_Xlen` (`00ac0b00`). Without room it allocates half again
/// the capacity (0 when that would pass the maximum) or the needed size, whichever is larger
/// (`00ad5310`), copies the front (`00ad66e0`), fills the copies (`00ad5b00`), copies the
/// back (`00ad5dd0`), destroys and frees the old elements and points the vector at the new
/// storage. With room it works on a copy of the value (`0044a730(0, 0)`, `0044a580`): when
/// the insertion passes the end it copies the tail out (`00ad66e0`), fills the rest past the
/// old end (`00ad5b00`) and assigns the copy over the moved part; otherwise it copies the
/// last `count` elements out to the end (`00ad66e0`), moves the middle back (`00ad5250`) and
/// assigns the copy over the gap. The copy is destroyed. The tag words of the range helpers
/// are a zero and a byte the exe leaves uninitialised, which none of them reads.
pub fn vector_string_insert_n(
    e: &mut Engine,
    this: Ptr,
    _proxy: u32,
    at: u32,
    count: u32,
    value: u32,
) {
    let base = this.addr();
    let allocator = base + 8;
    let capacity = if e.mem.u32(base + 0xc) == 0 {
        0
    } else {
        vector_count(e, base, 0x14, 0x1c)
    };
    if count == 0 {
        return;
    }
    let maximum = std::hint::black_box(0x0924_9249u32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit.wrapping_sub(vector_count(e, base, 0x10, 0x1c)) < count {
        e.call(VECTOR_TOO_LONG, &args![]);
        return;
    }
    if capacity < vector_count(e, base, 0x10, 0x1c).wrapping_add(count) {
        let maximum = std::hint::black_box(0x0924_9249u32);
        let limit = if maximum > 0 { maximum } else { 1 };
        let mut new_capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        if new_capacity < vector_count(e, base, 0x10, 0x1c).wrapping_add(count) {
            new_capacity = vector_count(e, base, 0x10, 0x1c).wrapping_add(count);
        }
        let block = e.call(0x00ad_5310, &args![new_capacity, 0u32]).u32();
        let first = e.mem.u32(base + 0xc);
        let mut next = e
            .call(
                COPY_CONSTRUCT_STRINGS,
                &args![first, at, block, allocator, 0u32, 0u32],
            )
            .u32();
        e.call(
            0x00ad_5b00,
            &args![next, count, value, allocator, 0u32, 0u32],
        );
        next = count.wrapping_mul(0x1c).wrapping_add(next);
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_5dd0, &args![at, last, next, allocator]);
        let new_size = vector_count(e, base, 0x10, 0x1c).wrapping_add(count);
        if e.mem.u32(base + 0xc) != 0 {
            let last = e.mem.u32(base + 0x10);
            let mut element = e.mem.u32(base + 0xc);
            while element != last {
                e.call(STRING_TIDY, &args![element, 1u32, 0u32]);
                // `XOR EDX,EDX; AND EDX,1; JZ`: this free is compiled out (the constant 0).
                if std::hint::black_box(0u32) & 1 != 0 {
                    e.call(OPERATOR_DELETE, &args![element]);
                }
                element = element.wrapping_add(0x1c);
            }
            // The capacity the exe computes here is never used.
            let _old_capacity = vector_count(e, base, 0x14, 0x1c);
            let storage = e.mem.u32(base + 0xc);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        e.mem.set_u32(
            base + 0x14,
            new_capacity.wrapping_mul(0x1c).wrapping_add(block),
        );
        e.mem
            .set_u32(base + 0x10, new_size.wrapping_mul(0x1c).wrapping_add(block));
        e.mem.set_u32(base + 0xc, block);
        return;
    }
    e.with_stack(0x1c, |e, copy| {
        let copy = copy.addr();
        e.call(STRING_TIDY, &args![copy, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![copy, value, 0u32, npos]);
        let after = (e.mem.u32(base + 0x10).wrapping_sub(at) as i32 / 0x1c) as u32;
        if after < count {
            let last = e.mem.u32(base + 0x10);
            e.call(
                COPY_CONSTRUCT_STRINGS,
                &args![
                    at,
                    last,
                    count.wrapping_mul(0x1c).wrapping_add(at),
                    allocator,
                    0u32,
                    0u32
                ],
            );
            let last = e.mem.u32(base + 0x10);
            let after = (last.wrapping_sub(at) as i32 / 0x1c) as u32;
            e.call(
                0x00ad_5b00,
                &args![last, count.wrapping_sub(after), copy, allocator, 0u32, 0u32],
            );
            let last = count
                .wrapping_mul(0x1c)
                .wrapping_add(e.mem.u32(base + 0x10));
            e.mem.set_u32(base + 0x10, last);
            let stop = e
                .mem
                .u32(base + 0x10)
                .wrapping_sub(count.wrapping_mul(0x1c));
            let mut element = at;
            while element != stop {
                let npos = e.global::<u32>(STRING_NPOS);
                e.call(STRING_ASSIGN, &args![element, copy, 0u32, npos]);
                element = element.wrapping_add(0x1c);
            }
        } else {
            let old_last = e.mem.u32(base + 0x10);
            let last = e.mem.u32(base + 0x10);
            let moved = old_last.wrapping_sub(count.wrapping_mul(0x1c));
            let new_last = e
                .call(
                    COPY_CONSTRUCT_STRINGS,
                    &args![moved, old_last, last, allocator, 0u32, 0u32],
                )
                .u32();
            e.mem.set_u32(base + 0x10, new_last);
            e.call(
                0x00ad_5250,
                &args![
                    at,
                    old_last.wrapping_sub(count.wrapping_mul(0x1c)),
                    old_last
                ],
            );
            let stop = count.wrapping_mul(0x1c).wrapping_add(at);
            let mut element = at;
            while element != stop {
                let npos = e.global::<u32>(STRING_NPOS);
                e.call(STRING_ASSIGN, &args![element, copy, 0u32, npos]);
                element = element.wrapping_add(0x1c);
            }
        }
        e.call(STRING_TIDY, &args![copy, 1u32, 0u32]);
    });
}

// Typed from 00ad10e0
/// Unnamed: `vector<char>::_Insert_n(position, count, value)` (thiscall, four words: the
/// position's proxy (not read) and pointer, the count and a pointer to the character,
/// `RET 0x10`). Nothing for a count of 0; past the maximum (-1; the exe's "maximum or 1"
/// tests are kept) `_Xlen` (`00ac0b00`). Without room it allocates half again the capacity
/// (0 when that would pass the maximum) or the needed size (`0065f7a0`), copies the front
/// (`00ad6ab0`), fills the new characters (`00ac3300`), copies the back, frees the old
/// storage and points the vector at the new one. With room it copies the character first:
/// when the insertion passes the end it copies the tail out (`00ad5e20`), fills the rest past
/// the old end ([`vector_char_ufill`]) and sets the moved part; otherwise it copies the last
/// `count` characters out to the end (`00ad5e20`), moves the middle back (`00ab4490`) and
/// sets the gap.
pub fn vector_char_insert_n(
    e: &mut Engine,
    this: Ptr,
    _proxy: u32,
    at: u32,
    count: u32,
    value: u32,
) {
    let base = this.addr();
    let allocator = base + 8;
    let size = |e: &Engine| e.mem.u32(base + 0x10).wrapping_sub(e.mem.u32(base + 0xc));
    let capacity = if e.mem.u32(base + 0xc) == 0 {
        0
    } else {
        e.mem.u32(base + 0x14).wrapping_sub(e.mem.u32(base + 0xc))
    };
    if count == 0 {
        return;
    }
    let maximum = std::hint::black_box(0xffff_ffffu32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit.wrapping_sub(size(e)) < count {
        e.call(VECTOR_TOO_LONG, &args![]);
        return;
    }
    if capacity < size(e).wrapping_add(count) {
        let maximum = std::hint::black_box(0xffff_ffffu32);
        let limit = if maximum > 0 { maximum } else { 1 };
        let mut new_capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        if new_capacity < size(e).wrapping_add(count) {
            new_capacity = size(e).wrapping_add(count);
        }
        let block = e
            .call(ALLOCATE_CHARACTERS, &args![allocator, new_capacity])
            .u32();
        let first = e.mem.u32(base + 0xc);
        let mut next = e
            .call(0x00ad_6ab0, &args![first, at, block, allocator])
            .u32();
        e.call(FILL_BYTES, &args![next, count, value]);
        next = next.wrapping_add(count);
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_6ab0, &args![at, last, next, allocator]);
        let new_size = size(e).wrapping_add(count);
        if e.mem.u32(base + 0xc) != 0 {
            // The capacity the exe computes here is never used.
            let _old_capacity = e.mem.u32(base + 0x14).wrapping_sub(e.mem.u32(base + 0xc));
            let storage = e.mem.u32(base + 0xc);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        e.mem.set_u32(base + 0x14, block.wrapping_add(new_capacity));
        e.mem.set_u32(base + 0x10, block.wrapping_add(new_size));
        e.mem.set_u32(base + 0xc, block);
        return;
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let character = e.mem.u8(value);
        e.mem.set_u8(local, character);
        if e.mem.u32(base + 0x10).wrapping_sub(at) < count {
            let last = e.mem.u32(base + 0x10);
            e.call(
                COPY_BYTES,
                &args![at, last, at.wrapping_add(count), allocator],
            );
            let last = e.mem.u32(base + 0x10);
            let rest = count.wrapping_sub(e.mem.u32(base + 0x10).wrapping_sub(at));
            typed_call!(
                FAMILY,
                0x00ad_1740,
                vector_char_ufill(e, this, last, rest, local)
            );
            let last = e.mem.u32(base + 0x10).wrapping_add(count);
            e.mem.set_u32(base + 0x10, last);
            let stop = e.mem.u32(base + 0x10).wrapping_sub(count);
            let mut slot = at;
            while slot != stop {
                let character = e.mem.u8(local);
                e.mem.set_u8(slot, character);
                slot = slot.wrapping_add(1);
            }
        } else {
            let old_last = e.mem.u32(base + 0x10);
            let last = e.mem.u32(base + 0x10);
            let new_last = e
                .call(
                    COPY_BYTES,
                    &args![old_last.wrapping_sub(count), old_last, last, allocator],
                )
                .u32();
            e.mem.set_u32(base + 0x10, new_last);
            e.call(
                COPY_BYTES_BACKWARD,
                &args![at, old_last.wrapping_sub(count), old_last],
            );
            let stop = at.wrapping_add(count);
            let mut slot = at;
            while slot != stop {
                let character = e.mem.u8(local);
                e.mem.set_u8(slot, character);
                slot = slot.wrapping_add(1);
            }
        }
    });
}

// Typed from 00ad1740
/// Unnamed: `vector<char>::_Ufill(destination, count, value)` (thiscall on the vector, which
/// it does not read; three words, `RET 0xc`): fills the bytes (`00ac3300`) and returns
/// `destination + count`.
pub fn vector_char_ufill(
    e: &mut Engine,
    _this: Ptr,
    destination: u32,
    count: u32,
    value: u32,
) -> u32 {
    e.call(FILL_BYTES, &args![destination, count, value]);
    destination.wrapping_add(count)
}

// Typed from 00ad1790
/// Unnamed: the string-keyed tree's `_Lbound(key)` (thiscall, one word, `RET 4`): from the
/// root, goes right while the node's key is less than `key` (`00ac9da0` negative), else
/// remembers the node and goes left; returns the last node remembered (the head when none).
pub fn tree_lbound(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let base = this.addr();
    let mut node = e.mem.u32(e.mem.u32(base + 0x18) + 4);
    let mut bound = e.mem.u32(base + 0x18);
    while !tree_is_nil(e, node) {
        if (e
            .call(
                0x00ac_9da0,
                &args![Ptr::<()>::new(node + 0xc), Ptr::<()>::new(key)],
            )
            .u32() as i32)
            < 0
        {
            node = e.mem.u32(node + 8);
        } else {
            bound = node;
            node = e.mem.u32(node);
        }
    }
    bound
}

// Typed from 00ad1800
/// Unnamed: the string-keyed tree's `_Lrotate(node)` (thiscall, one word, `RET 4`): the
/// node's right child takes its place (the child's left subtree becomes the node's right,
/// re-parented unless it is the head; the root, or the parent's matching link, points at the
/// child) and the node becomes the child's left child.
pub fn tree_lrotate(e: &mut Engine, this: Ptr, node: u32) {
    let base = this.addr();
    let child = e.mem.u32(node + 8);
    let inner = e.mem.u32(child);
    e.mem.set_u32(node + 8, inner);
    if !tree_is_nil(e, e.mem.u32(child)) {
        let inner = e.mem.u32(child);
        e.mem.set_u32(inner + 4, node);
    }
    let parent = e.mem.u32(node + 4);
    e.mem.set_u32(child + 4, parent);
    let head = e.mem.u32(base + 0x18);
    if node == e.mem.u32(head + 4) {
        e.mem.set_u32(head + 4, child);
    } else {
        let parent = e.mem.u32(node + 4);
        if node == e.mem.u32(parent) {
            e.mem.set_u32(parent, child);
        } else {
            e.mem.set_u32(parent + 8, child);
        }
    }
    e.mem.set_u32(child, node);
    e.mem.set_u32(node + 4, child);
}

// Typed from 00ad18b0
/// Unnamed: the string-keyed tree's `_Rrotate(node)` (thiscall, one word, `RET 4`): the
/// mirror of [`tree_lrotate`] with the left child.
pub fn tree_rrotate(e: &mut Engine, this: Ptr, node: u32) {
    let base = this.addr();
    let child = e.mem.u32(node);
    let inner = e.mem.u32(child + 8);
    e.mem.set_u32(node, inner);
    if !tree_is_nil(e, e.mem.u32(child + 8)) {
        let inner = e.mem.u32(child + 8);
        e.mem.set_u32(inner + 4, node);
    }
    let parent = e.mem.u32(node + 4);
    e.mem.set_u32(child + 4, parent);
    let head = e.mem.u32(base + 0x18);
    if node == e.mem.u32(head + 4) {
        e.mem.set_u32(head + 4, child);
    } else {
        let parent = e.mem.u32(node + 4);
        if node == e.mem.u32(parent + 8) {
            e.mem.set_u32(parent + 8, child);
        } else {
            e.mem.set_u32(parent, child);
        }
    }
    e.mem.set_u32(child + 8, node);
    e.mem.set_u32(node + 4, child);
}

// Typed from 00ad1960
/// Unnamed: the string-keyed tree's `_Buynode(left, parent, right, value, colour)` (thiscall,
/// five words, `RET 0x14`): allocates one node (`00ad5370` with 1); when that succeeded it
/// stores the three links, copy-constructs the value at `+0xc` (`00ad3000`), stores the
/// colour byte at `+0x44` and clears "is nil" (`+0x45`). Returns the allocation.
#[allow(clippy::too_many_arguments)]
pub fn tree_buynode(
    e: &mut Engine,
    _this: Ptr,
    left: u32,
    parent: u32,
    right: u32,
    value: u32,
    colour: u32,
) -> u32 {
    let node = e.call(0x00ad_5370, &args![1u32, 0u32]).u32();
    if node != 0 {
        e.mem.set_u32(node, left);
        e.mem.set_u32(node + 4, parent);
        e.mem.set_u32(node + 8, right);
        e.call(0x00ad_3000, &args![Ptr::<()>::new(node + 0xc), value]);
        e.mem.set_u8(node + 0x44, low_byte(colour));
        e.mem.set_u8(node + 0x45, 0);
    }
    node
}

// Typed from 00ad1a50
/// Unnamed: a checked tree iterator's constructor (thiscall, two words: the node and the
/// tree, `RET 8`): zeroes `+0`, stores the node at `+4`, calls `_invalid_parameter_noinfo`
/// for a null tree and stores the tree's proxy (its word `+0`) at `+0`. Returns `this`.
pub fn tree_iterator_construct(e: &mut Engine, this: Ptr, node: u32, tree: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, node);
    if tree.addr() == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(tree.addr());
    e.mem.set_u32(base, proxy);
    this
}

// Typed from 00ad1a90
/// Unnamed: `erase(first, last)` of the vector of string pairs (thiscall, five words: the
/// iterator it fills and the two iterators' words, `RET 0x14`): checks both iterators; when
/// they differ (`00ac0460`) copies the tail down (`00ad5ec0`; its tag words are a zero and
/// two bytes the exe leaves uninitialised, which it does not read), destroys the pairs left
/// at the end (`00ad6a30` with 0) and moves the end. Returns the first iterator.
#[allow(clippy::too_many_arguments)]
pub fn pair_vector_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let base = this.addr();
    let start = vector_iterator(e, base, first);
    let end = vector_iterator(e, base, last);
    e.with_stack(0x10, |e, frame| {
        let start_at = frame.addr();
        let end_at = frame.addr() + 8;
        e.mem.set_u32(start_at, start.0);
        e.mem.set_u32(start_at + 4, start.1);
        e.mem.set_u32(end_at, end.0);
        e.mem.set_u32(end_at + 4, end.1);
        if e.call(ITERATOR_NOT_EQUAL, &args![start_at, end_at]).bool() {
            let old_last = e.mem.u32(base + 0x10);
            let new_last = e
                .call(
                    0x00ad_5ec0,
                    &args![end.1, old_last, start.1, 0u32, 0u32, 0u32],
                )
                .u32();
            let old_last = e.mem.u32(base + 0x10);
            let mut element = new_last;
            while element != old_last {
                e.call(0x00ad_6a30, &args![Ptr::<()>::new(element), 0u32]);
                element = element.wrapping_add(0x38);
            }
            e.mem.set_u32(base + 0x10, new_last);
        }
    });
    e.mem.set_u32(out.addr(), start.0);
    e.mem.set_u32(out.addr() + 4, start.1);
    out
}

// Typed from 00ad1c10
/// Unnamed: `_Insert_n(position, count, value)` of the vector of string pairs (thiscall, four
/// words: the position's proxy (not read) and pointer, the count and the pair, `RET 0x10`;
/// elements of 0x38 bytes, maximum 0x4924924): as [`vector_string_insert_n`] with the pair
/// helpers - allocation `00ad53d0`, copies `00ad6b10` and `00ad5f80`, fill `00ad5bd0`,
/// destruction `00ad6a30` (with 0), the value's copy made with `00ad3000` and assigned with
/// `00ad6190`, the backward move `00ad6000`; the copy's two strings are destroyed
/// (`0044a730(1, 0)`, the second first). The tag words of the range helpers are zeros and
/// bytes the exe leaves uninitialised; only `00ad6000` reads one, and only to pass it on to a
/// helper that does not read it.
pub fn pair_vector_insert_n(
    e: &mut Engine,
    this: Ptr,
    _proxy: u32,
    at: u32,
    count: u32,
    value: u32,
) {
    let base = this.addr();
    let allocator = base + 8;
    let capacity = if e.mem.u32(base + 0xc) == 0 {
        0
    } else {
        vector_count(e, base, 0x14, 0x38)
    };
    if count == 0 {
        return;
    }
    let maximum = std::hint::black_box(0x0492_4924u32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit.wrapping_sub(vector_count(e, base, 0x10, 0x38)) < count {
        e.call(VECTOR_TOO_LONG, &args![]);
        return;
    }
    if capacity < vector_count(e, base, 0x10, 0x38).wrapping_add(count) {
        let maximum = std::hint::black_box(0x0492_4924u32);
        let limit = if maximum > 0 { maximum } else { 1 };
        let mut new_capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        if new_capacity < vector_count(e, base, 0x10, 0x38).wrapping_add(count) {
            new_capacity = vector_count(e, base, 0x10, 0x38).wrapping_add(count);
        }
        let block = e.call(0x00ad_53d0, &args![new_capacity, 0u32]).u32();
        let first = e.mem.u32(base + 0xc);
        let mut next = e
            .call(0x00ad_6b10, &args![first, at, block, allocator])
            .u32();
        e.call(
            0x00ad_5bd0,
            &args![next, count, value, allocator, 0u32, 0u32],
        );
        next = count.wrapping_mul(0x38).wrapping_add(next);
        let last = e.mem.u32(base + 0x10);
        e.call(0x00ad_5f80, &args![at, last, next, allocator]);
        let new_size = vector_count(e, base, 0x10, 0x38).wrapping_add(count);
        if e.mem.u32(base + 0xc) != 0 {
            let last = e.mem.u32(base + 0x10);
            let mut element = e.mem.u32(base + 0xc);
            while element != last {
                e.call(0x00ad_6a30, &args![Ptr::<()>::new(element), 0u32]);
                element = element.wrapping_add(0x38);
            }
            // The capacity the exe computes here is never used.
            let _old_capacity = vector_count(e, base, 0x14, 0x38);
            let storage = e.mem.u32(base + 0xc);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        e.mem.set_u32(
            base + 0x14,
            new_capacity.wrapping_mul(0x38).wrapping_add(block),
        );
        e.mem
            .set_u32(base + 0x10, new_size.wrapping_mul(0x38).wrapping_add(block));
        e.mem.set_u32(base + 0xc, block);
        return;
    }
    e.with_stack(0x38, |e, copy| {
        let copy = copy.addr();
        e.call(0x00ad_3000, &args![Ptr::<()>::new(copy), value]);
        let after = (e.mem.u32(base + 0x10).wrapping_sub(at) as i32 / 0x38) as u32;
        if after < count {
            let last = e.mem.u32(base + 0x10);
            e.call(
                0x00ad_6b10,
                &args![
                    at,
                    last,
                    count.wrapping_mul(0x38).wrapping_add(at),
                    allocator
                ],
            );
            let last = e.mem.u32(base + 0x10);
            let after = (last.wrapping_sub(at) as i32 / 0x38) as u32;
            e.call(
                0x00ad_5bd0,
                &args![last, count.wrapping_sub(after), copy, allocator, 0u32, 0u32],
            );
            let last = count
                .wrapping_mul(0x38)
                .wrapping_add(e.mem.u32(base + 0x10));
            e.mem.set_u32(base + 0x10, last);
            let stop = e
                .mem
                .u32(base + 0x10)
                .wrapping_sub(count.wrapping_mul(0x38));
            let mut element = at;
            while element != stop {
                e.call(0x00ad_6190, &args![Ptr::<()>::new(element), copy]);
                element = element.wrapping_add(0x38);
            }
        } else {
            let old_last = e.mem.u32(base + 0x10);
            let last = e.mem.u32(base + 0x10);
            let moved = old_last.wrapping_sub(count.wrapping_mul(0x38));
            let new_last = e
                .call(0x00ad_5f80, &args![moved, old_last, last, allocator])
                .u32();
            e.mem.set_u32(base + 0x10, new_last);
            e.call(
                0x00ad_6000,
                &args![
                    at,
                    old_last.wrapping_sub(count.wrapping_mul(0x38)),
                    old_last,
                    0u32,
                    0u32,
                    0u32
                ],
            );
            let stop = count.wrapping_mul(0x38).wrapping_add(at);
            let mut element = at;
            while element != stop {
                e.call(0x00ad_6190, &args![Ptr::<()>::new(element), copy]);
                element = element.wrapping_add(0x38);
            }
        }
        e.call(STRING_TIDY, &args![copy + 0x1c, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![copy, 1u32, 0u32]);
    });
}

// Typed from 00ad2500
/// Unnamed: the `basic_stringbuf<char>::_Init(characters, count, state)` shape (thiscall,
/// three words, `RET 0xc`). Clears the high-water mark (`+0x3c`) and stores the state at
/// `+0x40`. With characters and not both "constant" and "no reading" (state bits 1 and 2) it
/// allocates a copy (`0065fa30`, `memcpy_s`), puts the mark at its end, sets the read area
/// over it unless reading is off, and unless the buffer is constant the write area (its
/// pointer at the end with bit 4, "at end"), a missing read area then becoming an empty one
/// at the copy; and marks the copy as owned (bit 0).
pub fn stringbuf_init(e: &mut Engine, this: Ptr, characters: u32, count: u32, state: u32) {
    let base = this.addr();
    let set = |e: &mut Engine, slot: u32, value: u32| {
        let target = e.mem.u32(base + slot);
        e.mem.set_u32(target, value);
    };
    e.mem.set_u32(base + 0x3c, 0);
    e.mem.set_u32(base + 0x40, state);
    if count == 0 || e.mem.u32(base + 0x40) & 6 == 6 {
        return;
    }
    let copy = e.call(ALLOCATE_CHARACTER_BLOCK, &args![count, 0u32]).u32();
    e.call(MEMCPY_S, &args![copy, count, characters, count]);
    e.mem.set_u32(base + 0x3c, copy.wrapping_add(count));
    if e.mem.u32(base + 0x40) & 4 == 0 {
        set(e, 0x10, copy);
        set(e, 0x20, copy);
        set(e, 0x30, copy.wrapping_add(count).wrapping_sub(copy));
    }
    if e.mem.u32(base + 0x40) & 2 == 0 {
        let next = if e.mem.u32(base + 0x40) & 0x10 != 0 {
            copy.wrapping_add(count)
        } else {
            copy
        };
        set(e, 0x14, copy);
        set(e, 0x24, next);
        set(e, 0x34, copy.wrapping_add(count).wrapping_sub(next));
        if e.mem.u32(e.mem.u32(base + 0x20)) == 0 {
            set(e, 0x10, copy);
            set(e, 0x20, 0);
            set(e, 0x30, copy);
        }
    }
    let state = e.mem.u32(base + 0x40) | 1;
    e.mem.set_u32(base + 0x40, state);
}

// Typed from 00ad2640
/// Unnamed: `_Destroy(first, last)` of the vector of string vectors (thiscall on the vector,
/// which it does not read; two words, `RET 8`; elements of 0x18 bytes): for each element it
/// empties the string vector ([`vector_string_tidy`]) and frees its proxy (the word at `+0`,
/// `operator delete`); a compiled-out free of the element (`XOR ECX,ECX; AND ECX,1`) is kept.
pub fn destroy_string_vectors(e: &mut Engine, _this: Ptr, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        typed_call!(
            FAMILY,
            0x00ac_ede0,
            vector_string_tidy(e, Ptr::new(element))
        );
        let proxy = e.mem.u32(element);
        e.call(OPERATOR_DELETE, &args![proxy]);
        // `XOR ECX,ECX; AND ECX,1; JZ`: this free is compiled out (the constant 0).
        if std::hint::black_box(0u32) & 1 != 0 {
            e.call(OPERATOR_DELETE, &args![element]);
        }
        element = element.wrapping_add(0x18);
    }
}

// ---- The rest of `algs.obj` (00ad26f0..00ad6b60): the remaining vector
// specialisations, the locale and ctype facets, the codecvt and stream code, the
// string range algorithms and the checked iterators. ----

/// The facet vtables (`.rdata`): `locale::facet`, `ctype_base`, `ctype<char>`,
/// `codecvt<char, char, int>` and `codecvt_base`.
const VTABLE_FACET: u32 = 0x010a_31fc;
const VTABLE_CTYPE_BASE: u32 = 0x010a_31f4;
const VTABLE_CTYPE: u32 = 0x010a_31c4;
const VTABLE_CODECVT: u32 = 0x010a_3204;
const VTABLE_CODECVT_BASE: u32 = 0x010a_3228;
/// The facet registration (`00ec3599`, cdecl, one word).
const FACET_REGISTER: u32 = 0x00ec_3599;
/// The CRT's `_Tolower` (`00ec379c`) and `_Toupper` (`00ec3909`): cdecl, the character
/// (zero-extended) and the `_Ctypevec`; the result is `AL`.
const CRT_TOLOWER: u32 = 0x00ec_379c;
const CRT_TOUPPER: u32 = 0x00ec_3909;
/// The cached `ctype<char>` and `codecvt<char, char, int>` facets, their facet ids and the
/// facet id counter (`.data`).
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CTYPE_ID: u32 = 0x0126_fba4;
const FACET_ID_COUNTER: u32 = 0x0126_fba0;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const CODECVT_ID: u32 = 0x011c_33e0;
/// The `bad_cast` constructor (`00ec79c4`, thiscall, one word: the message), its message and
/// throw information.
const BAD_CAST_CTOR: u32 = 0x00ec_79c4;
const MESSAGE_BAD_CAST: u32 = 0x010a_31b4;
const BAD_CAST_THROW_INFO: u32 = 0x0116_cdb8;

// Typed from 00ad3a10
/// `std::locale::_Getfacet(id)` (Ghidra library match; thiscall, one word, `RET 4`): the
/// entry `id` of the implementation's facet table (`+8`, count `+0xc`) when `id` is below the
/// count, else 0; when that is 0 and the implementation's byte at `+0x14` is set, the same
/// lookup in the global locale implementation (`00ec34d4`).
pub fn locale_getfacet(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let implementation = e.mem.u32(this.addr());
    let found = if id < e.mem.u32(implementation + 0xc) {
        let table = e.mem.u32(implementation + 8);
        e.mem.u32(table.wrapping_add(id.wrapping_mul(4)))
    } else {
        0
    };
    if found != 0 || e.mem.u8(e.mem.u32(this.addr()) + 0x14) == 0 {
        return found;
    }
    let global = e.call(GLOBAL_LOCALE, &args![]).u32();
    if id < e.mem.u32(global + 0xc) {
        let table = e.mem.u32(global + 8);
        e.mem.u32(table.wrapping_add(id.wrapping_mul(4)))
    } else {
        0
    }
}

// Typed from 00ad3e60
/// Unnamed: `locale::name()` (thiscall, one word: the string it fills; `RET 4`). Initialises
/// the string (`0044a730(0, 0)`), assigns it the implementation's name string at `+0x18`
/// (`0044a580(source, 0, npos)`, `npos` read from `010173f0`) and returns it.
pub fn locale_name(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let source = e.mem.u32(this.addr()).wrapping_add(0x18);
    e.call(STRING_TIDY, &args![out, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![out, source, 0u32, npos]);
    out
}

// Typed from 00ad3ca0
/// Unnamed: the `_Locinfo(name)` constructor (thiscall, one word: the name string; `RET 4`).
/// Constructs its `_Lockit(0)` at `+0`, initialises the strings at `+4`, `+0x20`, `+0x3c` and
/// `+0x58` (`0044a730(0, 0)`), then runs `_Locinfo_ctor(this, name)` (`00ec3740`, cdecl).
/// Returns `this`.
pub fn locinfo_construct(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    let base = this.addr();
    e.call(LOCKIT_CTOR, &args![base, 0u32]);
    for offset in [4u32, 0x20, 0x3c, 0x58] {
        e.call(STRING_TIDY, &args![base + offset, 0u32, 0u32]);
    }
    e.call(0x00ec_3740, &args![base, name]);
    this
}

// Typed from 00ad3db0
/// Unnamed: the `_Locinfo` destructor (thiscall): `_Locinfo_dtor(this)` (`00ec35d7`, cdecl),
/// destroys the strings at `+0x58`, `+0x3c`, `+0x20` and `+4` (`0044a730(1, 0)`) and the
/// `_Lockit` at `+0`.
pub fn locinfo_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(0x00ec_35d7, &args![base]);
    for offset in [0x58u32, 0x3c, 0x20, 4] {
        e.call(STRING_TIDY, &args![base + offset, 1u32, 0u32]);
    }
    e.call(LOCKIT_DTOR, &args![base]);
}

// Typed from 00ad3aa0
/// Unnamed: `ctype<char>::_Getcat(slot, locale)` (cdecl, two words). When the slot is set and
/// holds 0 it allocates 0x18 bytes; when that succeeds it takes the locale's name
/// ([`locale_name`] into a stack string), builds a `_Locinfo` from it ([`locinfo_construct`]),
/// stores the vtables `010a31fc`, `010a31f4`, `010a31c4` (0 at `+4` after the first) and copies
/// the four words of `__Getctype` (`00ec38a9` on a stack `_Ctypevec`) to `+8`. The block (or
/// 0) goes into the slot; the `_Locinfo` ([`locinfo_destroy`]) and the string
/// (`0044a730(1, 0)`) are destroyed when they were built. Returns 2.
pub fn ctype_getcat(e: &mut Engine, slot: Ptr, locale: Ptr) -> u32 {
    if slot.addr() == 0 || e.mem.u32(slot.addr()) != 0 {
        return 2;
    }
    e.with_stack(0xf4, |e, frame| {
        // Frame: the `_Ctypevec` at +0 (0x10 bytes), the name string at +0x64, the `_Locinfo`
        // at +0x80.
        let ctype_vector = frame.addr();
        let string = frame.addr() + 0x64;
        let locinfo = frame.addr() + 0x80;
        let mut built = 0u32;
        let block = e.call(OPERATOR_NEW, &args![0x18u32]).u32();
        let made = if block != 0 {
            let name = typed_call!(
                FAMILY,
                0x00ad_3e60,
                locale_name(e, locale, Ptr::new(string))
            );
            built |= 1;
            typed_call!(
                FAMILY,
                0x00ad_3ca0,
                locinfo_construct(e, Ptr::new(locinfo), name.addr())
            );
            built |= 2;
            e.mem.set_u32(block, VTABLE_FACET);
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block, VTABLE_CTYPE_BASE);
            e.mem.set_u32(block, VTABLE_CTYPE);
            let vector = e.call(0x00ec_38a9, &args![ctype_vector]).u32();
            let words = [
                e.mem.u32(vector),
                e.mem.u32(vector + 4),
                e.mem.u32(vector + 8),
                e.mem.u32(vector + 0xc),
            ];
            for (offset, word) in [0u32, 4, 8, 0xc].into_iter().zip(words) {
                e.mem.set_u32(block + 8 + offset, word);
            }
            block
        } else {
            0
        };
        e.mem.set_u32(slot.addr(), made);
        if built & 2 != 0 {
            built &= !2;
            typed_call!(FAMILY, 0x00ad_3db0, locinfo_destroy(e, Ptr::new(locinfo)));
        }
        if built & 1 != 0 {
            e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        }
    });
    2
}

// Typed from 00ad38d0
/// Unnamed: `std::use_facet<ctype<char>>(locale)` (cdecl, one word). Under a `_Lockit(0)` it
/// reads the cached facet `011f6d90`; when the facet id `0126fba4` is 0 it gives it the next
/// id from `0126fba0` (checked again under a second `_Lockit(0)`). It looks the id up in the
/// locale ([`locale_getfacet`]); when that finds none it takes the cached facet, or when there
/// is none makes one ([`ctype_getcat`] on the cache local): a result of -1 throws `bad_cast`
/// (`00ec79c4` with `"bad cast"` `010a31b4`, throw information `0116cdb8`; the game does not
/// return, the code after it returns 0), otherwise the new facet becomes the cached one, gets
/// a reference ([`facet_incref`]) and is registered (`00ec3599`, cdecl). Returns the facet.
pub fn use_facet_ctype(e: &mut Engine, locale: Ptr) -> Ptr {
    e.with_stack(0x20, |e, frame| {
        // Frame: the inner lock at +0, the `bad_cast` object at +8 (0xc bytes), the cache local
        // at +0x18 and the outer lock at +0x1c.
        let inner_lock = frame.addr();
        let bad_cast = frame.addr() + 8;
        let cached_at = frame.addr() + 0x18;
        let outer_lock = frame.addr() + 0x1c;
        e.call(LOCKIT_CTOR, &args![outer_lock, 0u32]);
        let cached = e.global::<u32>(CACHED_CTYPE);
        e.mem.set_u32(cached_at, cached);
        if e.global::<u32>(CTYPE_ID) == 0 {
            e.call(LOCKIT_CTOR, &args![inner_lock, 0u32]);
            if e.global::<u32>(CTYPE_ID) == 0 {
                let next = e.global::<u32>(FACET_ID_COUNTER).wrapping_add(1);
                e.set_global(FACET_ID_COUNTER, next);
                let id = e.global::<u32>(FACET_ID_COUNTER);
                e.set_global(CTYPE_ID, id);
            }
            e.call(LOCKIT_DTOR, &args![inner_lock]);
        }
        let id = e.global::<u32>(CTYPE_ID);
        let mut facet = typed_call!(FAMILY, 0x00ad_3a10, locale_getfacet(e, locale, id));
        if facet == 0 {
            let cached = e.mem.u32(cached_at);
            if cached != 0 {
                facet = cached;
            } else if typed_call!(
                FAMILY,
                0x00ad_3aa0,
                ctype_getcat(e, Ptr::new(cached_at), locale)
            ) == 0xffff_ffff
            {
                e.call(BAD_CAST_CTOR, &args![bad_cast, MESSAGE_BAD_CAST]);
                e.call(CXX_THROW_EXCEPTION, &args![bad_cast, BAD_CAST_THROW_INFO]);
            } else {
                facet = e.mem.u32(cached_at);
                let made = e.mem.u32(cached_at);
                e.set_global(CACHED_CTYPE, made);
                let made = e.mem.u32(cached_at);
                typed_call!(FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(made)));
                e.call(FACET_REGISTER, &args![made]);
            }
        }
        e.call(LOCKIT_DTOR, &args![outer_lock]);
        Ptr::new(facet)
    })
}

// Typed from 00ad30c0
/// The map names this body `std::ios_base::eof` (`cg`); it is the `basic_ios::widen(ch)` shape
/// (thiscall, one word, `RET 4`): gets the stream's locale into a 4-byte local
/// ([`ios_getloc`]), its `ctype<char>` facet ([`use_facet_ctype`]), releases the local
/// (`00acb720`) and returns the facet's slot `0x18` called with the character byte
/// (zero-extended).
pub fn basic_ios_widen(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.with_stack(4, |e, local| {
        let locale = typed_call!(FAMILY, 0x00ac_e750, ios_getloc(e, this, local));
        let facet = typed_call!(FAMILY, 0x00ad_38d0, use_facet_ctype(e, locale));
        e.call(0x00ac_b720, &args![local]);
        e.vcall(facet.addr(), 0x18, &args![character & 0xff]).u32()
    })
}

// Typed from 00ad33c0
/// Unnamed (thiscall, one stack word it does not read, `RET 4`): allocates one word through
/// `0044d670` (cdecl; called with the two words 1 and 0), stores `this` in it when the
/// allocation succeeded, and stores the block (or 0) at `+0`. Returns `this`.
pub fn vector_proxy_construct(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let block = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    let stored = if block != 0 {
        e.mem.set_u32(block, this.addr());
        block
    } else {
        0
    };
    e.mem.set_u32(this.addr(), stored);
    this
}

// Typed from 00ad3eb0
/// `std::locale::facet` scalar deleting destructor (the map's vtable name; thiscall, one
/// word, `RET 4`): stores the vtable `010a31fc` and with flag bit 0 frees `this`. Returns
/// `this`.
pub fn locale_facet_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_FACET);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ad3ee0
/// `std::ctype_base` scalar deleting destructor (the map's vtable name; thiscall, one word,
/// `RET 4`): stores the vtables `010a31f4` then `010a31fc` and with flag bit 0 frees `this`.
/// Returns `this`.
pub fn ctype_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CTYPE_BASE);
    e.mem.set_u32(this.addr(), VTABLE_FACET);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// Converts each byte of `[first, last)` in place through `convert` (the CRT's `_Tolower` or
/// `_Toupper`, with the facet's `_Ctypevec` at `+8`) and returns `last`.
fn ctype_convert_range(e: &mut Engine, this: Ptr, first: u32, last: u32, convert: u32) -> u32 {
    let mut at = first;
    while at != last {
        let character = u32::from(e.mem.u8(at));
        let converted = e.call(convert, &args![character, this.addr() + 8]).u8();
        e.mem.set_u8(at, converted);
        at = at.wrapping_add(1);
    }
    at
}

// Typed from 00ad3f20
/// `std::ctype<char>::do_tolower(char)` (Ghidra library match; thiscall, one word, `RET 4`):
/// `_Tolower(ch, this + 8)`, its `EAX` returned.
pub fn ctype_do_tolower(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.call(CRT_TOLOWER, &args![character & 0xff, this.addr() + 8])
        .u32()
}

// Typed from 00ad3f50
/// `std::ctype<char>::do_tolower(char *, const char *)` (Ghidra library match; thiscall, two
/// words, `RET 8`): lowers each character in place; returns the end.
pub fn ctype_do_tolower_range(e: &mut Engine, this: Ptr, first: u32, last: u32) -> u32 {
    ctype_convert_range(e, this, first, last, CRT_TOLOWER)
}

// Typed from 00ad3f90
/// `std::ctype<char>::do_toupper(char)` (Ghidra library match; thiscall, one word, `RET 4`):
/// `_Toupper(ch, this + 8)`, its `EAX` returned.
pub fn ctype_do_toupper(e: &mut Engine, this: Ptr, character: u32) -> u32 {
    e.call(CRT_TOUPPER, &args![character & 0xff, this.addr() + 8])
        .u32()
}

// Typed from 00ad3fc0
/// `std::ctype<char>::do_toupper(char *, const char *)` (Ghidra library match; thiscall, two
/// words, `RET 8`): raises each character in place; returns the end.
pub fn ctype_do_toupper_range(e: &mut Engine, this: Ptr, first: u32, last: u32) -> u32 {
    ctype_convert_range(e, this, first, last, CRT_TOUPPER)
}

// Typed from 00ad4000
/// Unnamed (thiscall, one word, `RET 4`): returns the low byte of its argument (`MOV AL`), the
/// shape of `ctype<char>::do_widen`.
pub fn ctype_do_widen_char(_e: &mut Engine, _this: Ptr, value: u32) -> u8 {
    low_byte(value)
}

// Typed from 00ad4010
/// `std::ctype<char>::do_widen(first, last, destination)` (Ghidra library match; thiscall,
/// three words, `RET 0xc`): the facet's slot `0x1c` (`_Do_widen_s`) with the size
/// `last - first`; returns its `EAX`.
pub fn ctype_do_widen_range(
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

// Typed from 00ad4040
/// Unnamed: the `ctype<char>::_Do_widen_s(first, last, destination, size)` shape (thiscall,
/// four words, `RET 0x10`): `_invalid_parameter_noinfo` when the size is below the length;
/// copies the characters (`memcpy_s`) and returns `last`.
pub fn ctype_do_widen_range_inner(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    last: u32,
    destination: u32,
    size: u32,
) -> u32 {
    if size < last.wrapping_sub(first) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let length = last.wrapping_sub(first);
    e.call(MEMCPY_S, &args![destination, size, first, length]);
    last
}

// Typed from 00ad4080
/// Unnamed: the `ctype<char>::do_narrow(ch, default)` shape (thiscall, two words, the second
/// not read, `RET 8`): returns the character byte (`MOV AL`).
pub fn ctype_do_narrow_char(_e: &mut Engine, _this: Ptr, character: u32, _unused_2: u32) -> u8 {
    low_byte(character)
}

// Typed from 00ad4090
/// `std::ctype<char>::do_narrow(first, last, default, destination)` (Ghidra library match;
/// thiscall, four words, `RET 0x10`): the facet's slot `0x28` (`_Do_narrow_s`) with the
/// default byte zero-extended and the size `last - first`; returns its `EAX`.
pub fn ctype_do_narrow_range(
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
/// Unnamed: the `ctype<char>::_Do_narrow_s(first, last, default, destination, size)` shape
/// (thiscall, five words, the default not read, `RET 0x14`): `_invalid_parameter_noinfo`
/// when the size is below the length; copies the characters (`memcpy_s`) and returns `last`.
#[allow(clippy::too_many_arguments)]
pub fn ctype_do_narrow_range_inner(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    last: u32,
    _unused_3: u32,
    destination: u32,
    size: u32,
) -> u32 {
    if size < last.wrapping_sub(first) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let length = last.wrapping_sub(first);
    e.call(MEMCPY_S, &args![destination, size, first, length]);
    last
}

// Typed from 00ad41a0
/// Unnamed: the `ctype_base` destructor (thiscall): stores the vtables `010a31f4` then
/// `010a31fc`.
pub fn ctype_base_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CTYPE_BASE);
    e.mem.set_u32(this.addr(), VTABLE_FACET);
}

// Typed from 00ad41c0
/// `std::ctype<char>::_Tidy` (Ghidra library match; thiscall): with a positive delete flag at
/// `+0x14` frees the table at `+0x10` with `_free` (`00ecd291`), with a negative one with
/// `operator delete`.
pub fn ctype_tidy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let flag = e.mem.u32(base + 0x14) as i32;
    if flag > 0 {
        let table = e.mem.u32(base + 0x10);
        e.call(0x00ec_d291, &args![table]);
    } else if flag < 0 {
        let table = e.mem.u32(base + 0x10);
        e.call(OPERATOR_DELETE, &args![table]);
    }
}

// Typed from 00ad4110
/// Unnamed: the `ctype<char>` scalar deleting destructor (thiscall, one word, `RET 4`). Stores
/// the vtable `010a31c4`, frees the table ([`ctype_tidy`]), stores `010a31f4` and `010a31fc`
/// and with flag bit 0 frees `this` (`operator delete`). Returns `this`.
pub fn ctype_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_CTYPE);
    typed_call!(FAMILY, 0x00ad_41c0, ctype_tidy(e, this));
    e.mem.set_u32(base, VTABLE_CTYPE_BASE);
    e.mem.set_u32(base, VTABLE_FACET);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

// Typed from 00ad4fd0
/// Unnamed: `std::use_facet<codecvt<char, char, int>>(locale)` (cdecl, one word): as
/// [`use_facet_ctype`] with the cached facet `011f6d94`, the id `011c33e0` (from the counter
/// `0126fba0`) and [`codecvt_getcat`] to make one. A failed make throws `bad_cast` (the game
/// does not return; the model goes on as the code after the throw does).
pub fn use_facet_codecvt(e: &mut Engine, locale: Ptr) -> Ptr {
    e.with_stack(0x20, |e, frame| {
        // Frame: the inner lock at +0, the `bad_cast` object at +8 (0xc bytes), the cache local
        // at +0x18 and the outer lock at +0x1c.
        let inner_lock = frame.addr();
        let bad_cast = frame.addr() + 8;
        let cached_at = frame.addr() + 0x18;
        let outer_lock = frame.addr() + 0x1c;
        e.call(LOCKIT_CTOR, &args![outer_lock, 0u32]);
        let cached = e.global::<u32>(CACHED_CODECVT);
        e.mem.set_u32(cached_at, cached);
        if e.global::<u32>(CODECVT_ID) == 0 {
            e.call(LOCKIT_CTOR, &args![inner_lock, 0u32]);
            if e.global::<u32>(CODECVT_ID) == 0 {
                let next = e.global::<u32>(FACET_ID_COUNTER).wrapping_add(1);
                e.set_global(FACET_ID_COUNTER, next);
                let id = e.global::<u32>(FACET_ID_COUNTER);
                e.set_global(CODECVT_ID, id);
            }
            e.call(LOCKIT_DTOR, &args![inner_lock]);
        }
        let id = e.global::<u32>(CODECVT_ID);
        let mut facet = typed_call!(FAMILY, 0x00ad_3a10, locale_getfacet(e, locale, id));
        if facet == 0 {
            let cached = e.mem.u32(cached_at);
            if cached != 0 {
                facet = cached;
            } else {
                if typed_call!(
                    FAMILY,
                    0x00ad_5500,
                    codecvt_getcat(e, cached_at, locale.addr())
                ) == 0xffff_ffff
                {
                    e.call(BAD_CAST_CTOR, &args![bad_cast, MESSAGE_BAD_CAST]);
                    e.call(CXX_THROW_EXCEPTION, &args![bad_cast, BAD_CAST_THROW_INFO]);
                }
                facet = e.mem.u32(cached_at);
                let made = e.mem.u32(cached_at);
                e.set_global(CACHED_CODECVT, made);
                let made = e.mem.u32(cached_at);
                typed_call!(FAMILY, 0x00ac_e790, facet_incref(e, Ptr::new(made)));
                e.call(FACET_REGISTER, &args![made]);
            }
        }
        e.call(LOCKIT_DTOR, &args![outer_lock]);
        Ptr::new(facet)
    })
}

// Typed from 00ad5500
/// Unnamed: `codecvt<char, char, int>::_Getcat(slot, locale)` (cdecl, two words). When the
/// slot is set and holds 0 it allocates 8 bytes; when that succeeds it takes the locale's
/// name ([`locale_name`] into a stack string), builds a `_Locinfo` from it
/// ([`locinfo_construct`]) and stores the vtables `010a31fc` (0 at `+4` after it), `010a3228`
/// and `010a3204`. The block (or 0) goes into the slot; the `_Locinfo` ([`locinfo_destroy`])
/// and the string (`0044a730(1, 0)`) are destroyed when they were built. Returns 2.
pub fn codecvt_getcat(e: &mut Engine, slot: u32, locale: u32) -> u32 {
    if slot == 0 || e.mem.u32(slot) != 0 {
        return 2;
    }
    e.with_stack(0x90, |e, frame| {
        // Frame: the name string at +0 (0x1c bytes), the `_Locinfo` at +0x1c.
        let string = frame.addr();
        let locinfo = frame.addr() + 0x1c;
        let mut built = 0u32;
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        let made = if block != 0 {
            let name = typed_call!(
                FAMILY,
                0x00ad_3e60,
                locale_name(e, Ptr::new(locale), Ptr::new(string))
            );
            built |= 1;
            typed_call!(
                FAMILY,
                0x00ad_3ca0,
                locinfo_construct(e, Ptr::new(locinfo), name.addr())
            );
            built |= 2;
            e.mem.set_u32(block, VTABLE_FACET);
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block, VTABLE_CODECVT_BASE);
            e.mem.set_u32(block, VTABLE_CODECVT);
            block
        } else {
            0
        };
        e.mem.set_u32(slot, made);
        if built & 2 != 0 {
            built &= !2;
            typed_call!(FAMILY, 0x00ad_3db0, locinfo_destroy(e, Ptr::new(locinfo)));
        }
        if built & 1 != 0 {
            e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        }
    });
    2
}

// Typed from 00ad5670
/// `std::codecvt_base` scalar deleting destructor (the map's vtable name; thiscall, one word,
/// `RET 4`): stores the vtables `010a3228` then `010a31fc` and with flag bit 0 frees `this`.
/// Returns `this`.
pub fn codecvt_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CODECVT_BASE);
    e.mem.set_u32(this.addr(), VTABLE_FACET);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ad56b0
/// `std::codecvt<char, char, int>::do_in` (the map's vtable name; thiscall, seven words:
/// state, from, from end, from next, to, to end, to next; `RET 0x1c`): "no conversion":
/// stores `from` in `from next` and `to` in `to next`; returns 3.
#[allow(clippy::too_many_arguments)]
pub fn codecvt_do_in(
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
/// `std::codecvt<char, char, int>::do_unshift` (the map's vtable name; thiscall, four words:
/// state, to, to end, to next; `RET 0x10`): stores `to` in `to next`; returns 3.
pub fn codecvt_do_unshift(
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
/// `std::codecvt<char, char, int>::do_length` (Ghidra library match; thiscall, four words:
/// state, first, last, maximum; `RET 0x10`): the smaller of the maximum and `last - first`
/// (unsigned).
pub fn codecvt_do_length(
    _e: &mut Engine,
    _this: Ptr,
    _state: u32,
    first: u32,
    last: u32,
    maximum: u32,
) -> u32 {
    if maximum < last.wrapping_sub(first) {
        maximum
    } else {
        last.wrapping_sub(first)
    }
}

// Typed from 00ad5730
/// `std::codecvt<char, char, int>` scalar deleting destructor (the map's vtable name;
/// thiscall, one word, `RET 4`): stores the vtables `010a3204`, `010a3228` and `010a31fc` and
/// with flag bit 0 frees `this`. Returns `this`.
pub fn codecvt_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_CODECVT);
    e.mem.set_u32(this.addr(), VTABLE_CODECVT_BASE);
    e.mem.set_u32(this.addr(), VTABLE_FACET);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The stream buffer's mutex lock (`00ec3277`, thiscall).
const MUTEX_LOCK: u32 = 0x00ec_3277;
/// `00ad68c0` (cdecl, six words: source first, source last, destination, allocator and two tag
/// words it does not read): copy-constructs a range of strings; returns the destination's end.
const COPY_CONSTRUCT_STRINGS_TAGGED: u32 = 0x00ad_68c0;
/// `00ad61e0` (thiscall, one word: the source): a string vector's assignment.
const ASSIGN_STRING_VECTOR: u32 = 0x00ad_61e0;
/// `00ad6bb0` (thiscall, one word: the source): the string's assignment.
const STRING_ASSIGN_COPY: u32 = 0x00ad_6bb0;
/// `00ad6990` (cdecl: destination, source): copy-constructs one string.
const CONSTRUCT_STRING: u32 = 0x00ad_6990;
/// `00a0c570` (thiscall, three words: string, offset, count): the string's `append`.
const STRING_APPEND_STRING: u32 = 0x00a0_c570;
/// `memmove_s` (`00ec7ce3`, cdecl: destination, its size, source, count).
const MEMMOVE_S: u32 = 0x00ec_7ce3;
/// The `bad_alloc` the allocation helpers throw: the `exception` constructor from a message
/// pointer (`00ec78f1`, thiscall, one word: the address of the pointer), its vtable and its
/// throw information.
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const VTABLE_BAD_ALLOC: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;

// Typed from 00ad26f0
/// Unnamed: `_Insert_n(position, count, value)` of the vector of string vectors (thiscall,
/// four words: the position's proxy (not read) and pointer, the count and the value,
/// `RET 0x10`; elements of 0x18 bytes, maximum 0xaaaaaaa): as [`vector_string_insert_n`] with
/// the string-vector helpers - allocation [`allocate_string_vectors`], copies
/// [`uninit_copy_vectors`] and [`uninit_copy_vectors_tagged`], fill
/// [`uninit_fill_vectors`], the old elements destroyed with [`destroy_string_vectors`], the
/// value's copy made with [`copy_string_vector`] and assigned with `00ad61e0`, the backward
/// move [`assign_vectors_backward`]. The copy is emptied ([`vector_string_tidy`]) and its
/// proxy freed (`00702220` in the first in-place case, `operator delete` in the second).
pub fn vector_vector_string_insert_n(
    e: &mut Engine,
    this: Ptr,
    _proxy: u32,
    at: u32,
    count: u32,
    value: u32,
) {
    let base = this.addr();
    let allocator = base + 8;
    let capacity = if e.mem.u32(base + 0xc) == 0 {
        0
    } else {
        vector_count(e, base, 0x14, 0x18)
    };
    if count == 0 {
        return;
    }
    let maximum = std::hint::black_box(0x0aaa_aaaau32);
    let limit = if maximum > 0 { maximum } else { 1 };
    if limit.wrapping_sub(vector_count(e, base, 0x10, 0x18)) < count {
        e.call(VECTOR_TOO_LONG, &args![]);
        return;
    }
    if capacity < vector_count(e, base, 0x10, 0x18).wrapping_add(count) {
        let maximum = std::hint::black_box(0x0aaa_aaaau32);
        let limit = if maximum > 0 { maximum } else { 1 };
        let mut new_capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        if new_capacity < vector_count(e, base, 0x10, 0x18).wrapping_add(count) {
            new_capacity = vector_count(e, base, 0x10, 0x18).wrapping_add(count);
        }
        let block = typed_call!(
            FAMILY,
            0x00ad_5430,
            allocate_string_vectors(e, new_capacity, 0)
        );
        let first = e.mem.u32(base + 0xc);
        let mut next = typed_call!(
            FAMILY,
            0x00ad_6b60,
            uninit_copy_vectors_tagged(e, first, at, block, allocator)
        );
        typed_call!(
            FAMILY,
            0x00ad_5cc0,
            uninit_fill_vectors(e, next, count, value, allocator, 0, 0)
        );
        next = count.wrapping_mul(0x18).wrapping_add(next);
        let last = e.mem.u32(base + 0x10);
        typed_call!(
            FAMILY,
            0x00ad_6040,
            uninit_copy_vectors(e, at, last, next, allocator)
        );
        let new_size = vector_count(e, base, 0x10, 0x18).wrapping_add(count);
        if e.mem.u32(base + 0xc) != 0 {
            let first = e.mem.u32(base + 0xc);
            let last = e.mem.u32(base + 0x10);
            typed_call!(
                FAMILY,
                0x00ad_2640,
                destroy_string_vectors(e, this, first, last)
            );
            // The capacity the exe computes here is never used.
            let _old_capacity = vector_count(e, base, 0x14, 0x18);
            let storage = e.mem.u32(base + 0xc);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        e.mem.set_u32(
            base + 0x14,
            new_capacity.wrapping_mul(0x18).wrapping_add(block),
        );
        e.mem
            .set_u32(base + 0x10, new_size.wrapping_mul(0x18).wrapping_add(block));
        e.mem.set_u32(base + 0xc, block);
        return;
    }
    e.with_stack(0x18, |e, copy| {
        let copy = copy.addr();
        typed_call!(
            FAMILY,
            0x00ad_3150,
            copy_string_vector(e, Ptr::new(copy), value)
        );
        let after = (e.mem.u32(base + 0x10).wrapping_sub(at) as i32 / 0x18) as u32;
        if after < count {
            let last = e.mem.u32(base + 0x10);
            typed_call!(
                FAMILY,
                0x00ad_6b60,
                uninit_copy_vectors_tagged(
                    e,
                    at,
                    last,
                    count.wrapping_mul(0x18).wrapping_add(at),
                    allocator,
                )
            );
            let last = e.mem.u32(base + 0x10);
            let after = (last.wrapping_sub(at) as i32 / 0x18) as u32;
            typed_call!(
                FAMILY,
                0x00ad_5cc0,
                uninit_fill_vectors(e, last, count.wrapping_sub(after), copy, allocator, 0, 0)
            );
            let last = count
                .wrapping_mul(0x18)
                .wrapping_add(e.mem.u32(base + 0x10));
            e.mem.set_u32(base + 0x10, last);
            let stop = e
                .mem
                .u32(base + 0x10)
                .wrapping_sub(count.wrapping_mul(0x18));
            let mut element = at;
            while element != stop {
                e.call(ASSIGN_STRING_VECTOR, &args![element, copy]);
                element = element.wrapping_add(0x18);
            }
            typed_call!(FAMILY, 0x00ac_ede0, vector_string_tidy(e, Ptr::new(copy)));
            e.call(FREE_PROXY, &args![copy]);
        } else {
            let old_last = e.mem.u32(base + 0x10);
            let last = e.mem.u32(base + 0x10);
            let moved = old_last.wrapping_sub(count.wrapping_mul(0x18));
            let new_last = typed_call!(
                FAMILY,
                0x00ad_6040,
                uninit_copy_vectors(e, moved, old_last, last, allocator)
            );
            e.mem.set_u32(base + 0x10, new_last);
            typed_call!(
                FAMILY,
                0x00ad_60c0,
                assign_vectors_backward(
                    e,
                    at,
                    old_last.wrapping_sub(count.wrapping_mul(0x18)),
                    old_last,
                    0,
                    0,
                    0,
                )
            );
            let stop = count.wrapping_mul(0x18).wrapping_add(at);
            let mut element = at;
            while element != stop {
                e.call(ASSIGN_STRING_VECTOR, &args![element, copy]);
                element = element.wrapping_add(0x18);
            }
            typed_call!(FAMILY, 0x00ac_ede0, vector_string_tidy(e, Ptr::new(copy)));
            let proxy = e.mem.u32(copy);
            e.call(OPERATOR_DELETE, &args![proxy]);
        }
    });
}

// Typed from 00ad2f30
/// Unnamed: a checked string iterator's `operator*` address (thiscall; the string `+0`, the
/// pointer `+4`). Unless the string word is -4 it calls `_invalid_parameter_noinfo` for a null
/// string and for a pointer at or past the string's end; returns the pointer.
pub fn string_iterator_address(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base) != 0xffff_fffc {
        if e.mem.u32(base) == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let string = e.mem.u32(base);
        let end = string_chars(e, string).wrapping_add(e.mem.u32(e.mem.u32(base) + 0x14));
        if e.mem.u32(base + 4) >= end {
            e.call(INVALID_PARAMETER, &args![]);
        }
    }
    e.mem.u32(base + 4)
}

// Typed from 00ad2fa0
/// Unnamed: the stream sentry's shared constructor (thiscall, one word: the stream, `RET 4`):
/// stores the stream at `+0` and, when its buffer (`base + 0x28`) is set, locks the buffer's
/// mutex at `+4` (`00ec3277`). Returns `this`.
pub fn istream_sentry_construct(e: &mut Engine, this: Ptr, stream: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), stream.addr());
    let stream = e.mem.u32(this.addr());
    let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
    if buffer != 0 {
        let stream = e.mem.u32(this.addr());
        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
        e.call(MUTEX_LOCK, &args![buffer + 4]);
    }
    this
}

// Typed from 00ad3000
/// Unnamed: a pair of strings' copy constructor (thiscall, one word: the source pair,
/// `RET 4`): each of the strings at `+0` and `+0x1c` is initialised (`0044a730(0, 0)`) and
/// assigned the source's (`0044a580(source, 0, npos)`). Returns `this`.
pub fn string_pair_copy_construct(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ac_b310,
        string_pair_construct(e, this, source, source.wrapping_add(0x1c))
    )
}

// Typed from 00ad3150
/// Unnamed: `vector<string>` copy constructor (thiscall, one word: the source vector,
/// `RET 4`). Makes the proxy ([`vector_proxy_construct`]; the exe passes `this` as its unread
/// word), reserves the source's size ([`vector_string_buy`]) and, when that returned nonzero,
/// copies the source's strings between checked iterators (the end checked first) into the
/// storage (`00ad68c0`; its tag words are a zero and a byte the exe leaves uninitialised,
/// which it does not read), storing the end at `+0x10`. Returns `this`.
pub fn copy_string_vector(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00ad_33c0, vector_proxy_construct(e, this, base));
    let count = vector_count(e, source, 0x10, 0x1c);
    if typed_call!(FAMILY, 0x00ac_ed20, vector_string_buy(e, this, count)) != 0 {
        let last = e.mem.u32(source + 0x10);
        let end = vector_iterator(e, source, last);
        let first = e.mem.u32(source + 0xc);
        let begin = vector_iterator(e, source, first);
        let destination = e.mem.u32(base + 0xc);
        let new_last = e
            .call(
                COPY_CONSTRUCT_STRINGS_TAGGED,
                &args![begin.1, end.1, destination, base + 8, 0u32, 0u32],
            )
            .u32();
        e.mem.set_u32(base + 0x10, new_last);
    }
    this
}

// Typed from 00ad3450
/// Unnamed: a checked tree iterator's `operator--` (thiscall; proxy `+0`, node `+4`). A null
/// proxy calls `_invalid_parameter_noinfo` first. From the head it goes to the rightmost
/// node (the head's `+8`; still the head means `_invalid_parameter_noinfo`); with a left
/// child to that child's rightmost node; otherwise up while it is its parent's left child,
/// then to the parent (`_invalid_parameter_noinfo`, and no step, when it stopped on the
/// head).
pub fn tree_iterator_decrement(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let node = e.mem.u32(base + 4);
    if tree_is_nil(e, node) {
        let rightmost = e.mem.u32(node + 8);
        e.mem.set_u32(base + 4, rightmost);
        if tree_is_nil(e, e.mem.u32(base + 4)) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        return;
    }
    if !tree_is_nil(e, e.mem.u32(node)) {
        let mut child = e.mem.u32(node);
        while !tree_is_nil(e, e.mem.u32(child + 8)) {
            child = e.mem.u32(child + 8);
        }
        e.mem.set_u32(base + 4, child);
        return;
    }
    let mut parent;
    loop {
        parent = e.mem.u32(e.mem.u32(base + 4) + 4);
        if !tree_is_nil(e, parent) && e.mem.u32(base + 4) == e.mem.u32(parent) {
            e.mem.set_u32(base + 4, parent);
        } else {
            break;
        }
    }
    if tree_is_nil(e, e.mem.u32(base + 4)) {
        e.call(INVALID_PARAMETER, &args![]);
    } else {
        e.mem.set_u32(base + 4, parent);
    }
}

// Typed from 00ad3550
/// Unnamed: a checked string iterator's constructor (thiscall, two words: the pointer and
/// the string, `RET 8`). Zeroes `+0`; calls `_invalid_parameter_noinfo` for a null string or
/// pointer, or a pointer outside the string's characters (end included); stores the string
/// at `+0` and the pointer at `+4`. Returns `this`.
pub fn string_iterator_construct(e: &mut Engine, this: Ptr, pointer: u32, string: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    if string == 0
        || pointer == 0
        || string_chars(e, string) > pointer
        || pointer > string_chars(e, string).wrapping_add(e.mem.u32(string + 0x14))
    {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.set_u32(base, string);
    e.mem.set_u32(base + 4, pointer);
    this
}

/// A checked vector iterator's `operator+=(count)` for elements of `element` bytes: a null
/// proxy calls `_invalid_parameter_noinfo`; the vector is the proxy's word (0 for no proxy);
/// a target past the vector's last element or before its first calls it too. The pointer
/// (`+4`) moves to the target. Returns `this`.
fn vector_iterator_advance(e: &mut Engine, this: Ptr, count: u32, element: u32) -> Ptr {
    let base = this.addr();
    if e.mem.u32(base) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let vector = |e: &Engine| {
        let proxy = e.mem.u32(base);
        if proxy != 0 {
            e.mem.u32(proxy)
        } else {
            0
        }
    };
    let target = |e: &Engine| {
        count
            .wrapping_mul(element)
            .wrapping_add(e.mem.u32(base + 4))
    };
    let owner = vector(e);
    if target(e) > e.mem.u32(owner + 0x10) {
        e.call(INVALID_PARAMETER, &args![]);
    } else {
        let owner = vector(e);
        if target(e) < e.mem.u32(owner + 0xc) {
            e.call(INVALID_PARAMETER, &args![]);
        }
    }
    let moved = target(e);
    e.mem.set_u32(base + 4, moved);
    this
}

// Typed from 00ad35e0
/// Unnamed: a checked `vector<string>` iterator's `operator+=(count)` (thiscall, one word,
/// `RET 4`; elements of 0x1c bytes; see [`vector_iterator_advance`]).
pub fn iterator_advance_string_vector(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    vector_iterator_advance(e, this, count, 0x1c)
}

// Typed from 00ad36a0
/// Unnamed: a checked `vector<char>` iterator's `operator+=(count)` (thiscall, one word,
/// `RET 4`; one-byte elements).
pub fn iterator_advance_char(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    vector_iterator_advance(e, this, count, 1)
}

// Typed from 00ad3750
/// Unnamed: a checked iterator's `operator+=(count)` over the vector of string pairs
/// (thiscall, one word, `RET 4`; elements of 0x38 bytes).
pub fn iterator_advance_pair(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    vector_iterator_advance(e, this, count, 0x38)
}

// Typed from 00ad3810
/// Unnamed: a checked iterator's `operator+=(count)` over the vector of string vectors
/// (thiscall, one word, `RET 4`; elements of 0x18 bytes).
pub fn iterator_advance_string_vector18(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    vector_iterator_advance(e, this, count, 0x18)
}

/// The concatenation both `operator+` shapes share: a copy of `left` (`0044a730(0, 0)`,
/// `0044a580`), `append` applied to it, the result assigned to `out` (initialised first) and
/// the copy destroyed. Returns `out`.
fn concatenate(
    e: &mut Engine,
    out: u32,
    left: u32,
    join: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    e.with_stack(0x1c, |e, copy| {
        let copy = copy.addr();
        e.call(STRING_TIDY, &args![copy, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![copy, left, 0u32, npos]);
        let joined = join(e, copy);
        e.call(STRING_TIDY, &args![out, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![out, joined, 0u32, npos]);
        e.call(STRING_TIDY, &args![copy, 1u32, 0u32]);
    });
    out
}

// Typed from 00ad4210
/// Unnamed: `operator+(string, const char *)` (cdecl: the result string, the left string, the
/// text): appends the text (`strlen`, `00a0c430`) to a copy of the left string and assigns
/// that to the result. Returns the result.
pub fn string_concat_cstr(e: &mut Engine, out: u32, left: u32, text: u32) -> u32 {
    concatenate(e, out, left, |e, copy| {
        let length = e.call(CRT_STRLEN, &args![text]).u32();
        e.call(STRING_APPEND_CHARS, &args![copy, text, length])
            .u32()
    })
}

// Typed from 00ad42e0
/// Unnamed: `operator+(string, string)` (cdecl: the result, the left string, the right
/// string): appends the right string (`00a0c570(right, 0, -1)`) to a copy of the left one and
/// assigns that to the result. Returns the result.
pub fn string_concat_string(e: &mut Engine, out: u32, left: u32, right: u32) -> u32 {
    concatenate(e, out, left, |e, copy| {
        e.call(
            STRING_APPEND_STRING,
            &args![copy, right, 0u32, 0xffff_ffffu32],
        )
        .u32()
    })
}

// Typed from 00ad5110
/// Unnamed: `vector<char>`'s copy of `[first, last)` to `destination` (cdecl, three words):
/// `memmove_s` of the length when it is positive (signed); returns `destination + length`.
pub fn copy_bytes_forward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let length = last.wrapping_sub(first);
    let end = destination.wrapping_add(length);
    if (length as i32) > 0 {
        e.call(MEMMOVE_S, &args![destination, length, first, length]);
    }
    end
}

// Typed from 00ad5180
/// Unnamed: the copy of a range of string vectors (cdecl: first, last, destination; elements
/// of 0x18 bytes): assigns each (`00ad61e0`) in order; returns the destination's end.
pub fn assign_string_vector_range(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / 0x18) as u32)
        .wrapping_mul(0x18)
        .wrapping_add(destination);
    let mut to = destination;
    let mut from = first;
    while from != last {
        e.call(ASSIGN_STRING_VECTOR, &args![to, from]);
        to = to.wrapping_add(0x18);
        from = from.wrapping_add(0x18);
    }
    end
}

// Typed from 00ad5250
/// Unnamed: the backward copy of a range of strings (cdecl: first, last, destination end;
/// elements of 0x1c bytes): assigns each (`00ad6bb0`) from the back; returns the
/// destination's start.
pub fn assign_string_range_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
) -> u32 {
    let start = destination
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x1c) as u32).wrapping_mul(0x1c));
    let mut to = destination;
    let mut from = last;
    while first != from {
        from = from.wrapping_sub(0x1c);
        to = to.wrapping_sub(0x1c);
        e.call(STRING_ASSIGN_COPY, &args![to, from]);
    }
    start
}

/// The `std::_Allocate<T>(count)` shape (cdecl, two words: the count and a null pointer it
/// does not read): a count of 0 allocates 0 bytes; when `0xffffffff / count` is below the
/// element size it throws `bad_alloc` (the game does not return; the model allocates after
/// the throw as the code after it does); allocates `count * size` (`operator new`).
fn allocate_elements(e: &mut Engine, count: u32, element: u32) -> u32 {
    // A count of 0 is stored back as 0 (`JA`; no change) and skips the size test.
    if count != 0 && 0xffff_ffff / count < element {
        e.with_stack(0x10, |e, frame| {
            // Frame: the null message pointer at +0, the exception object at +4.
            let message = frame.addr();
            let object = frame.addr() + 4;
            e.call(EXCEPTION_FROM_MESSAGE, &args![object, message]);
            e.mem.set_u32(object, VTABLE_BAD_ALLOC);
            e.call(CXX_THROW_EXCEPTION, &args![object, BAD_ALLOC_THROW_INFO]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(element)])
        .u32()
}

// Typed from 00ad5310
/// Unnamed: `std::_Allocate<string>(count)` (cdecl, two words; elements of 0x1c bytes; see
/// [`allocate_elements`]).
pub fn allocate_strings(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x1c)
}

// Typed from 00ad5370
/// Unnamed: `std::_Allocate` of the string-keyed tree's nodes (cdecl, two words; 0x48 bytes
/// each).
pub fn allocate_tree_nodes(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x48)
}

// Typed from 00ad53d0
/// Unnamed: `std::_Allocate` of string pairs (cdecl, two words; 0x38 bytes each).
pub fn allocate_string_pairs(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x38)
}

// Typed from 00ad5430
/// Unnamed: `std::_Allocate` of string vectors (cdecl, two words; 0x18 bytes each).
pub fn allocate_string_vectors(e: &mut Engine, count: u32, _unused_1: u32) -> u32 {
    allocate_elements(e, count, 0x18)
}

// Typed from 00ad5490
/// Unnamed: the string-keyed tree node's value destructor (thiscall on the node): destroys
/// the pair of strings at `+0xc` (`0044a730(1, 0)` on `+0x28`, then on `+0xc`).
pub fn tree_node_value_destructor(e: &mut Engine, this: Ptr) {
    let value = this.addr() + 0xc;
    e.call(STRING_TIDY, &args![value + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
}

// Typed from 00ad5b00
/// Unnamed: `_Uninit_fill_n` of strings (cdecl, six words: destination, count, value and three
/// it does not read): copy-constructs the value into each of `count` 0x1c-byte slots
/// (`00ad6990`).
pub fn uninit_fill_strings(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut destination = destination;
    let mut count = count;
    while count > 0 {
        e.call(CONSTRUCT_STRING, &args![destination, value]);
        count -= 1;
        destination = destination.wrapping_add(0x1c);
    }
}

// Typed from 00ad5bd0
/// Unnamed: `_Uninit_fill_n` of string pairs (cdecl, six words: destination, count, value and
/// three it does not read): copy-constructs the value ([`string_pair_copy_construct`]) into
/// each non-null 0x38-byte slot.
pub fn uninit_fill_pairs(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut destination = destination;
    let mut count = count;
    while count > 0 {
        if destination != 0 {
            typed_call!(
                FAMILY,
                0x00ad_3000,
                string_pair_copy_construct(e, Ptr::new(destination), value)
            );
        }
        count -= 1;
        destination = destination.wrapping_add(0x38);
    }
}

// Typed from 00ad5cc0
/// Unnamed: `_Uninit_fill_n` of string vectors (cdecl, six words: destination, count, value
/// and three it does not read): copy-constructs the value ([`copy_string_vector`]) into each
/// non-null 0x18-byte slot.
pub fn uninit_fill_vectors(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    let mut destination = destination;
    let mut count = count;
    while count > 0 {
        if destination != 0 {
            typed_call!(
                FAMILY,
                0x00ad_3150,
                copy_string_vector(e, Ptr::new(destination), value)
            );
        }
        count -= 1;
        destination = destination.wrapping_add(0x18);
    }
}

/// The forwarders below pass their four words on with two tag words: a zero and a byte the
/// exe copies from uninitialised stack, which the callees do not read.
fn forward_range(
    e: &mut Engine,
    target: u32,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        target,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad5dd0
/// Unnamed: `_Uninitialized_copy` of strings (cdecl, four words: first, last, destination,
/// allocator): forwards to `00ad66e0` and returns its `EAX`.
pub fn uninit_copy_strings(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    forward_range(
        e,
        COPY_CONSTRUCT_STRINGS,
        first,
        last,
        destination,
        allocator,
    )
}

// Typed from 00ad5ec0
/// Unnamed: the copy of a range of string pairs (cdecl, six words: first, last, destination
/// and three it does not read): assigns both strings of each pair (`0044a580(source, 0,
/// npos)`) in order; returns the destination's end.
pub fn assign_pair_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / 0x38) as u32)
        .wrapping_mul(0x38)
        .wrapping_add(destination);
    let mut to = destination;
    let mut from = first;
    while from != last {
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![to, from, 0u32, npos]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![to + 0x1c, from + 0x1c, 0u32, npos]);
        to = to.wrapping_add(0x38);
        from = from.wrapping_add(0x38);
    }
    end
}

// Typed from 00ad5f80
/// Unnamed: `_Uninitialized_copy` of string pairs (cdecl, four words): forwards to
/// `00ad6d30` and returns its `EAX`.
pub fn uninit_copy_pairs(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    forward_range(e, 0x00ad_6d30, first, last, destination, allocator)
}

// Typed from 00ad6000
/// Unnamed: `_Copy_backward` of string pairs (cdecl, six words: first, last, destination end,
/// a tag byte and two words it does not read): forwards to `00ad6800` with the tag byte
/// (zero-extended), a byte of its own uninitialised stack (0 here; `00ad6800` reads neither)
/// and 0; returns its `EAX`.
pub fn copy_pairs_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    tag: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    e.call(
        0x00ad_6800,
        &args![first, last, destination, tag & 0xff, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad6040
/// Unnamed: `_Uninitialized_copy` of string vectors (cdecl, four words): forwards to
/// `00ad6e20` and returns its `EAX`.
pub fn uninit_copy_vectors(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    forward_range(e, 0x00ad_6e20, first, last, destination, allocator)
}

// Typed from 00ad60c0
/// Unnamed: `_Copy_backward` of string vectors (cdecl, six words: first, last, destination
/// end and three it does not read): assigns each (`00ad61e0`) from the back; returns the
/// destination's start.
pub fn assign_vectors_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let start = destination
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x18) as u32).wrapping_mul(0x18));
    let mut to = destination;
    let mut from = last;
    while first != from {
        from = from.wrapping_sub(0x18);
        to = to.wrapping_sub(0x18);
        e.call(ASSIGN_STRING_VECTOR, &args![to, from]);
    }
    start
}

// Typed from 00ad6190
/// Unnamed: a pair of strings' assignment (thiscall, one word: the source pair, `RET 4`):
/// assigns both strings (`0044a580(source, 0, npos)`). Returns `this`.
pub fn pair_assign(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![base, source, 0u32, npos]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![base + 0x1c, source.wrapping_add(0x1c), 0u32, npos],
    );
    this
}

// Typed from 00ad6a30
/// Unnamed: a pair of strings' scalar deleting destructor (thiscall, one word, `RET 4`):
/// destroys the strings at `+0x1c` and `+0` (`0044a730(1, 0)`) and with flag bit 0 frees
/// `this`. Returns `this`.
pub fn string_pair_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.call(STRING_TIDY, &args![base + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![base, 1u32, 0u32]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![base]);
    }
    this
}

// Typed from 00ad6ab0
/// Unnamed: `_Uninitialized_copy` of bytes (cdecl, four words: first, last, destination and
/// the allocator it does not read): `memmove_s` of the length when it is not 0; returns
/// `destination + length`.
pub fn uninit_copy_bytes(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
) -> u32 {
    let length = last.wrapping_sub(first);
    let end = destination.wrapping_add(length);
    if length > 0 {
        e.call(MEMMOVE_S, &args![destination, length, first, length]);
    }
    end
}

// Typed from 00ad6b10
/// Unnamed: `_Uninitialized_copy` of string pairs (cdecl, four words): forwards to
/// `00ad6d30` and returns its `EAX`.
pub fn uninit_copy_pairs_tagged(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    forward_range(e, 0x00ad_6d30, first, last, destination, allocator)
}

// Typed from 00ad6b60
/// Unnamed: `_Uninitialized_copy` of string vectors (cdecl, four words): forwards to
/// `00ad6e20` and returns its `EAX`.
pub fn uninit_copy_vectors_tagged(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    forward_range(e, 0x00ad_6e20, first, last, destination, allocator)
}

/// Sets `state` on a stream's `basic_ios` (see [`basic_ios_setstate`]).
fn stream_setstate(e: &mut Engine, stream: u32, state: u32) {
    let base = stream_base(e, stream);
    typed_call!(
        FAMILY,
        0x00ac_a4e0,
        basic_ios_setstate(e, Ptr::new(base), state, 0)
    );
}

/// Writes `count` copies of the stream's fill character (`base + 0x30`) through
/// [`streambuf_sputc`]; returns `badbit` (4) when one fails. `count` is decremented as the
/// exe's loop does (`signed` says whether it tests `> 0` signed or `!= 0`).
fn write_fill(e: &mut Engine, stream: u32, count: &mut u32, signed: bool) -> u32 {
    while if signed {
        (*count as i32) > 0
    } else {
        *count != 0
    } {
        let fill = u32::from(e.mem.u8(stream_base(e, stream) + 0x30));
        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
        if typed_call!(
            FAMILY,
            0x00ac_e8c0,
            streambuf_sputc(e, Ptr::new(buffer), fill)
        ) == 0xffff_ffff
        {
            return 4;
        }
        *count = count.wrapping_sub(1);
    }
    0
}

/// The tail both `operator<<` shapes share: the state to the stream, the flush unless an
/// exception is in flight ([`ostream_osfx`]) and the sentry's destruction.
fn finish_output(e: &mut Engine, stream: u32, sentry: u32, state: u32) {
    stream_setstate(e, stream, state);
    if !e.call(UNCAUGHT_EXCEPTION, &args![]).bool() {
        let owner = e.mem.u32(sentry);
        typed_call!(FAMILY, 0x00ad_03e0, ostream_osfx(e, Ptr::new(owner)));
    }
    typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, Ptr::new(sentry)));
}

// Typed from 00ad43a0
/// Unnamed: `operator>>(istream &, string &)` (cdecl: the stream and the string). With a good
/// input sentry ([`istream_sentry_construct`], [`istream_ipfx`] skipping white space) it takes
/// the locale's `ctype` facet ([`use_facet_ctype`]), empties the string (`0044a690(0, npos)`)
/// and reads characters ([`streambuf_sgetc`], [`streambuf_snextc`]) up to the width
/// (`base + 0x18` when positive and below `0xfffffffe`, else `0xfffffffe`; the exe's "maximum
/// or 1" tests are kept) until an end of file (`eofbit`) or a white-space class character
/// (bits 0x48), appending each (`00aadeb0(1, ch)`). Then it clears the width, sets `failbit`
/// when nothing was read and gives the state to the stream; the sentry is destroyed
/// ([`sentry_destructor`]). A C++ exception while reading goes to [`stream_catch_block`]
/// (`00ad467f`); one from the facet or the erase leaves this function. Returns the stream.
pub fn string_extract_from_stream(e: &mut Engine, stream: u32, string: u32) -> u32 {
    e.with_stack(0xc, |e, frame| {
        // Frame: the sentry at +0 (8 bytes), the locale local at +8.
        let sentry = frame.addr();
        let local = frame.addr() + 8;
        let mut state = 0u32;
        let mut changed = false;
        typed_call!(
            FAMILY,
            0x00ad_2fa0,
            istream_sentry_construct(e, Ptr::new(sentry), Ptr::new(stream))
        );
        let owner = e.mem.u32(sentry);
        let good = typed_call!(FAMILY, 0x00ac_e390, istream_ipfx(e, Ptr::new(owner), 0));
        e.mem.set_u8(sentry + 4, good);
        if good != 0 {
            let ios = stream_base(e, stream);
            let locale = typed_call!(
                FAMILY,
                0x00ac_e750,
                ios_getloc(e, Ptr::new(ios), Ptr::new(local))
            );
            let facet = typed_call!(FAMILY, 0x00ad_38d0, use_facet_ctype(e, locale));
            e.call(0x00ac_b720, &args![Ptr::<()>::new(local)]);
            e.call(STRING_ERASE, &args![string, 0u32, 0xffff_ffffu32]);
            try_catch(
                e,
                |e| {
                    let width = e.mem.u32(stream_base(e, stream) + 0x18);
                    let largest = || {
                        let maximum = std::hint::black_box(0xffff_ffffu32);
                        let limit = if maximum > 0 { maximum } else { 1 };
                        if limit > 1 {
                            limit - 1
                        } else {
                            1
                        }
                    };
                    let mut left = if (width as i32) > 0 && width < largest() {
                        e.mem.u32(stream_base(e, stream) + 0x18)
                    } else {
                        largest()
                    };
                    let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                    let mut character =
                        typed_call!(FAMILY, 0x00ac_a9f0, streambuf_sgetc(e, Ptr::new(buffer)));
                    while left > 0 {
                        if character == 0xffff_ffff {
                            state |= 1;
                            break;
                        }
                        let table = e.mem.u32(facet.addr() + 0x10);
                        if e.mem.u16(table.wrapping_add((character & 0xff) * 2)) & 0x48 != 0 {
                            break;
                        }
                        e.call(STRING_APPEND_FILL, &args![string, 1u32, character & 0xff]);
                        changed = true;
                        left -= 1;
                        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                        character =
                            typed_call!(FAMILY, 0x00ac_e7d0, streambuf_snextc(e, Ptr::new(buffer)));
                    }
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        let ios = stream_base(e, stream);
        e.mem.set_u32(ios + 0x18, 0);
        if !changed {
            state |= 2;
        }
        stream_setstate(e, stream, state);
        typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, Ptr::new(sentry)));
    });
    stream
}

// Typed from 00ad47f0
/// Unnamed: `operator<<(ostream &, const char *)` (cdecl: the stream and the text). The pad
/// is the width (`base + 0x18`) less the length (`strlen`) when the width is larger (signed),
/// else 0. With a good output sentry ([`ostream_sentry_construct`]) it pads before the text
/// unless left-adjusted (`adjustfield` 0x1c0 is 0x40), writes the text through the buffer's
/// slot `0x20` (`sputn`; a short count is `badbit`), pads after it and clears the width; a bad
/// sentry is `badbit`. A C++ exception while writing goes to [`stream_catch_block`]
/// (`00ad4a5a`). Then the shared tail (state, flush, sentry). Returns the stream.
pub fn ostream_write_cstr(e: &mut Engine, stream: u32, text: u32) -> u32 {
    let mut state = 0u32;
    let length = e.call(CRT_STRLEN, &args![text]).u32();
    let width = e.mem.u32(stream_base(e, stream) + 0x18) as i32;
    let mut pad = if width > 0 && width > length as i32 {
        (e.mem.u32(stream_base(e, stream) + 0x18)).wrapping_sub(length)
    } else {
        0
    };
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        typed_call!(
            FAMILY,
            0x00ad_0210,
            ostream_sentry_construct(e, Ptr::new(sentry), Ptr::new(stream))
        );
        if e.mem.u8(sentry + 4) == 0 {
            state |= 4;
        } else {
            try_catch(
                e,
                |e| {
                    if e.mem.u32(stream_base(e, stream) + 0x10) & 0x1c0 != 0x40 {
                        state |= write_fill(e, stream, &mut pad, true);
                    }
                    if state == 0 {
                        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                        if e.vcall(buffer, 0x20, &args![text, length]).u32() != length {
                            state |= 4;
                        }
                    }
                    if state == 0 {
                        state |= write_fill(e, stream, &mut pad, true);
                    }
                    let ios = stream_base(e, stream);
                    e.mem.set_u32(ios + 0x18, 0);
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        finish_output(e, stream, sentry, state);
    });
    stream
}

// Typed from 00ad4ba0
/// Unnamed: `operator<<(ostream &, const string &)` (cdecl: the stream and the string). The
/// pad is the width less the string's length (`+0x14`) when the width is positive and larger
/// (unsigned), else 0. With a good output sentry it pads unless left-adjusted, writes the
/// string's characters one by one ([`streambuf_sputc`]; an index past the length calls
/// `_invalid_parameter_noinfo`), pads after it and clears the width; failures are `badbit`.
/// A C++ exception while writing goes to [`stream_catch_block`] (`00ad4e8a`). Then the shared
/// tail. Returns the stream.
pub fn ostream_write_string(e: &mut Engine, stream: u32, string: u32) -> u32 {
    let mut state = 0u32;
    let length = e.mem.u32(string + 0x14);
    let width = e.mem.u32(stream_base(e, stream) + 0x18);
    let mut pad = if (width as i32) > 0 && e.mem.u32(stream_base(e, stream) + 0x18) > length {
        e.mem
            .u32(stream_base(e, stream) + 0x18)
            .wrapping_sub(length)
    } else {
        0
    };
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        typed_call!(
            FAMILY,
            0x00ad_0210,
            ostream_sentry_construct(e, Ptr::new(sentry), Ptr::new(stream))
        );
        if e.mem.u8(sentry + 4) == 0 {
            state |= 4;
        } else {
            try_catch(
                e,
                |e| {
                    if e.mem.u32(stream_base(e, stream) + 0x10) & 0x1c0 != 0x40 {
                        state |= write_fill(e, stream, &mut pad, false);
                    }
                    if state == 0 {
                        let mut index = 0u32;
                        while index < length {
                            if e.mem.u32(string + 0x14) < index {
                                e.call(INVALID_PARAMETER, &args![]);
                            }
                            let character =
                                u32::from(e.mem.u8(string_chars(e, string).wrapping_add(index)));
                            let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                            if typed_call!(
                                FAMILY,
                                0x00ac_e8c0,
                                streambuf_sputc(e, Ptr::new(buffer), character)
                            ) == 0xffff_ffff
                            {
                                state |= 4;
                                break;
                            }
                            index += 1;
                        }
                    }
                    if state == 0 {
                        state |= write_fill(e, stream, &mut pad, false);
                    }
                    let ios = stream_base(e, stream);
                    e.mem.set_u32(ios + 0x18, 0);
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        finish_output(e, stream, sentry, state);
    });
    stream
}

// Typed from 00ad5770
/// Unnamed: `std::getline(istream &, string &, char delimiter)` (cdecl, three words). With a
/// good input sentry ([`istream_sentry_construct`], [`istream_ipfx`] without skipping) it
/// empties the string and reads characters ([`streambuf_sgetc`], [`streambuf_snextc`]): an
/// end of file sets `eofbit`; the delimiter is taken ([`streambuf_sbumpc`]) and ends the line;
/// a string at the maximum length (`0xfffffffe`; the exe's "maximum or 1" tests are kept)
/// sets `failbit`; anything else is appended (`00aadeb0(1, ch)`). A C++ exception while
/// reading goes to [`stream_catch_block`] (`00ad5947`). Nothing taken sets `failbit`. The
/// state goes to the stream and the sentry is destroyed. Returns the stream.
pub fn string_getline(e: &mut Engine, stream: u32, string: u32, delimiter: u32) -> u32 {
    e.with_stack(8, |e, sentry| {
        let sentry = sentry.addr();
        let mut state = 0u32;
        let mut changed = false;
        typed_call!(
            FAMILY,
            0x00ad_2fa0,
            istream_sentry_construct(e, Ptr::new(sentry), Ptr::new(stream))
        );
        let owner = e.mem.u32(sentry);
        let good = typed_call!(FAMILY, 0x00ac_e390, istream_ipfx(e, Ptr::new(owner), 1));
        e.mem.set_u8(sentry + 4, good);
        if good != 0 {
            try_catch(
                e,
                |e| {
                    e.call(STRING_ERASE, &args![string, 0u32, 0xffff_ffffu32]);
                    let delimiter = delimiter & 0xff;
                    let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                    let mut character =
                        typed_call!(FAMILY, 0x00ac_a9f0, streambuf_sgetc(e, Ptr::new(buffer)));
                    loop {
                        if character == 0xffff_ffff {
                            state |= 1;
                            break;
                        }
                        if character == delimiter {
                            changed = true;
                            let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                            typed_call!(FAMILY, 0x00ac_e860, streambuf_sbumpc(e, Ptr::new(buffer)));
                            break;
                        }
                        let maximum = std::hint::black_box(0xffff_ffffu32);
                        let limit = if maximum > 0 { maximum } else { 1 };
                        let largest = if limit > 1 { limit - 1 } else { 1 };
                        if largest <= e.mem.u32(string + 0x14) {
                            state |= 2;
                            break;
                        }
                        e.call(STRING_APPEND_FILL, &args![string, 1u32, character & 0xff]);
                        changed = true;
                        let buffer = e.mem.u32(stream_base(e, stream) + 0x28);
                        character =
                            typed_call!(FAMILY, 0x00ac_e7d0, streambuf_snextc(e, Ptr::new(buffer)));
                    }
                },
                |e, _| stream_catch_block(e, stream),
            );
        }
        if !changed {
            state |= 2;
        }
        stream_setstate(e, stream, state);
        typed_call!(FAMILY, 0x00ac_a9a0, sentry_destructor(e, Ptr::new(sentry)));
    });
    stream
}
