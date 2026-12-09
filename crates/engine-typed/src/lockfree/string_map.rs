//! The string maps (`LockFreeStringMap` and `LockFreeCaseInsensitiveStringMap`, Xbox PDB) the model
//! loader keeps its models and KF models in: the key's lower-cased copy, the members that look a
//! name up, add it or remove it through a lower-cased copy, the key's copy into an iterator, the two
//! key compares, the name's hash, and the key iterators' constructors and `ClearKey`.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Each lower-cased copy is the exe's
//! own loop: every character sign-extended to `tolower` (`00ec67aa`), the byte it answers stored,
//! then a terminator. The members that copy into a 1000-byte buffer on their stack do it without a
//! bound, as the exe does (`004493f2`); their stack cookie check (`00ec408c`) is not run, as in the
//! translation. Called with `typed_call!`: `tolower`, `strcmp`, the text's length, `operator new`,
//! the memory context's scope, the bucket count and the maps' own locked members. Called by address:
//! `strcpy_s` (`00406d30`) and the iterators' base constructors (`0044cb70`, `0044cbb0`), which have
//! no native body yet.

use super::layout::LockFreeMap;
use super::{map, FAMILY};
use crate::{crt, forms, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The memory context of the key's copy: its number, mode, source file name (at `010171a0`) and
/// line.
const COPY_CONTEXT: u32 = 6;
const COPY_MODE: u8 = 1;
const COPY_SOURCE: u32 = 0x0101_71a0;
const COPY_LINE: u32 = 0x1fd;
/// The bytes the lower-cased name gets on the stack (the exe's 1000, `004493e9`).
const NAME_BUFFER: u32 = 1000;
/// The size the key copy gives `strcpy_s`.
const KEY_COPY_SIZE: u32 = 0x100;
/// The hash's multiplier (`shl 5` plus itself, `00449782`).
const HASH_MULTIPLIER: u32 = 0x21;
/// The key iterators' words: the key pointer (+8) and the key's inline buffer (+0x10).
const ITERATOR_KEY: u32 = 8;
const ITERATOR_BUFFER: u32 = 0x10;
/// The two key iterators: their base constructors and vtables.
const MODEL_ITERATOR_BASE: u32 = 0x0044_cb70;
const MODEL_ITERATOR_VTABLE: u32 = 0x0101_7288;
const KF_ITERATOR_BASE: u32 = 0x0044_cbb0;
const KF_ITERATOR_VTABLE: u32 = 0x0101_72a0;

/// `tolower` of a character, sign-extended as the exe's `movsx` gives it.
fn lowered(e: &mut Engine, character: u8) -> u32 {
    let widened = i32::from(character as i8) as u32;
    typed_call!(crt::FAMILY, 0x00ec_67aa, crt::string::tolower(e, widened))
}

/// The lower-cased copy of `source` and its terminator, written to `destination`.
fn lowercase_into(e: &mut Engine, source: u32, destination: u32) {
    let (mut from, mut to) = (source, destination);
    loop {
        let character = e.mem.u8(from);
        if character == 0 {
            break;
        }
        let byte = lowered(e, character).to_le_bytes()[0];
        e.mem.set_u8(to, byte);
        from = from.wrapping_add(1);
        to = to.wrapping_add(1);
    }
    e.mem.set_u8(to, 0);
}

/// Runs `body` with the lower-cased copy of `text` in the 1000-byte buffer on the stack.
fn with_lowercase<R>(e: &mut Engine, text: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(NAME_BUFFER, |e, buffer| {
        lowercase_into(e, text, buffer.addr());
        body(e, buffer.addr())
    })
}

// Typed from 004492f0
/// The key's lower-cased copy in a block of its own (`thiscall(text)`, `RET 4`; `this` not read):
/// in the memory context 6, `operator new` of the text's length (`0044a670`) and one, the copy.
/// Answers the block.
pub fn copy_key(e: &mut Engine, _this: u32, text: u32) -> u32 {
    e.with_stack(4, |e, scope| {
        let _: Ptr = typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, COPY_CONTEXT, COPY_MODE, COPY_SOURCE, COPY_LINE)
        );
        let length = typed_call!(
            forms::FAMILY,
            0x0044_a670,
            forms::debug_string::text_length(e, text)
        );
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, length.wrapping_add(1))
        )
        .addr();
        lowercase_into(e, text, block);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
        block
    })
}

// Typed from 004493d0
/// The case-insensitive find (`thiscall(text, value out)`, `RET 8`): [`map::find_word`] with the
/// lower-cased text, its `AL` answered.
pub fn find_lowercase(e: &mut Engine, this: Ptr<LockFreeMap>, text: u32, value_out: u32) -> u8 {
    with_lowercase(e, text, |e, name| {
        typed_call!(
            FAMILY,
            0x0044_9530,
            map::find_word(e, this, name, Ptr::new(value_out))
        )
    })
}

// Typed from 00449460
/// The case-insensitive add (`thiscall(text, value, replace)`, `RET 0xc`): [`map::add_word`] with
/// the lower-cased text, its `AL` answered.
pub fn add_lowercase(
    e: &mut Engine,
    this: Ptr<LockFreeMap>,
    text: u32,
    value: u32,
    replace: u8,
) -> u8 {
    with_lowercase(e, text, |e, name| {
        typed_call!(
            FAMILY,
            0x0044_9580,
            map::add_word(e, this, name, value, replace)
        )
    })
}

// Typed from 004497f0
/// The case-insensitive removal (`thiscall(text)`, `RET 4`; slot +0x14 of the case-insensitive
/// maps): [`map::remove_string`] with the lower-cased text, its `AL` answered.
pub fn remove_lowercase(e: &mut Engine, this: Ptr<LockFreeMap>, text: u32) -> u8 {
    with_lowercase(e, text, |e, name| {
        typed_call!(FAMILY, 0x0044_95d0, map::remove_string(e, this, name))
    })
}

// Typed from 00449500
/// The key copied into the buffer `destination` points at (`thiscall(source, destination)`,
/// `RET 8`; `this` not read): `strcpy_s` of at most 0x100 bytes.
pub fn copy_key_into(e: &mut Engine, _this: u32, source: u32, destination: u32) {
    let buffer = e.mem.u32(destination);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), KEY_COPY_SIZE, Ptr::new(source))
    );
}

// Typed from 004496d0
/// Whether the first key is not below the second (`thiscall(first, second)`, `RET 8`, `AL`;
/// `this` not read): `strcmp` not negative.
pub fn key_not_below(e: &mut Engine, _this: u32, first: u32, second: u32) -> bool {
    typed_call!(
        crt::FAMILY,
        0x00ec_6da0,
        crt::string::strcmp(e, first, second)
    ) >= 0
}

// Typed from 00449880
/// Whether two keys are equal (`thiscall(first, second)`, `RET 8`, `EAX` 1 or 0; `this` not read):
/// `strcmp` is 0.
pub fn keys_equal(e: &mut Engine, _this: u32, first: u32, second: u32) -> bool {
    typed_call!(
        crt::FAMILY,
        0x00ec_6da0,
        crt::string::strcmp(e, first, second)
    ) == 0
}

// Typed from 00449750
/// The bucket of a name (`thiscall(text)`, `RET 4`): over its characters the hash times 0x21 plus
/// `tolower` of the character, then the remainder by the bucket count (`0044ddc0`, the word at +8),
/// unsigned and with no test of 0 (`div` at `004497a7`).
pub fn hash(e: &mut Engine, this: u32, text: u32) -> u32 {
    let mut hash: u32 = 0;
    let mut at = text;
    loop {
        let character = e.mem.u8(at);
        if character == 0 {
            break;
        }
        let low = lowered(e, character);
        hash = hash.wrapping_mul(HASH_MULTIPLIER).wrapping_add(low);
        at = at.wrapping_add(1);
    }
    let buckets = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    hash % buckets
}

/// A key iterator's constructor: its base's, its vtable, its key pointing at its inline buffer,
/// which is emptied. Answers `this`.
fn key_iterator_new(e: &mut Engine, this: u32, base: u32, vtable: u32) -> u32 {
    e.call(base, &args![this]);
    e.mem.set_u32(this, vtable);
    let buffer = this.wrapping_add(ITERATOR_BUFFER);
    e.mem.set_u32(this.wrapping_add(ITERATOR_KEY), buffer);
    e.mem.set_u8(buffer, 0);
    this
}

// Typed from 004498e0
/// The model map's key iterator's constructor (`thiscall`).
pub fn model_iterator_new(e: &mut Engine, this: u32) -> u32 {
    key_iterator_new(e, this, MODEL_ITERATOR_BASE, MODEL_ITERATOR_VTABLE)
}

// Typed from 00449920
/// `LockFreeStringMap<Model_P>::LockFreeStringMapIterator::ClearKey` (Xbox PDB; `thiscall`): the
/// inline key emptied.
pub fn clear_key(e: &mut Engine, this: u32) {
    e.mem.set_u8(this.wrapping_add(ITERATOR_BUFFER), 0);
}

// Typed from 00449960
/// The KF model map's key iterator's constructor (`thiscall`).
pub fn kf_iterator_new(e: &mut Engine, this: u32) -> u32 {
    key_iterator_new(e, this, KF_ITERATOR_BASE, KF_ITERATOR_VTABLE)
}
