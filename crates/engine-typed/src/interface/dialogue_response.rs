//! The `DialogueResponse` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/dialogueresponse.rs`, which these functions replace at the same
//! addresses): the response's constructors, its older save format's size, writer and reader,
//! its newer writer and reader, and the string-length forwarder.
//!
//! Native as the rest of the family is: the plain word reads and the `BSStringT` constructor
//! are done in place, the family's own functions are called with `typed_call!`, and every
//! other call the exe makes stays a call by address, in the exe's order. The exception
//! frames (`FS:[0]` and the /GS cookie check) are not translated, as in the translation.

use engine_core::prelude::*;
use engine_core::typed_call;

layout! {
    /// `DialogueResponse` (Xbox PDB), 0x2c bytes (the PC code allocates 0x2c).
    pub struct DialogueResponse: 0x2c {
        /// `cText` (Xbox PDB): a `BSStringT<char>`.
        0x00 cText: u32,
        /// `eEmotion` (Xbox PDB).
        0x08 eEmotion: u32,
        /// `uiEmotion` (Xbox PDB).
        0x0C uiEmotion: u32,
        /// `cVoice` (Xbox PDB): a `BSStringT<char>`.
        0x10 cVoice: u32,
        /// `pSpeakerIdle` (Xbox PDB): `TESIdleForm*`.
        0x18 pSpeakerIdle: u32,
        /// `pListenIdle` (Xbox PDB): `TESIdleForm*`.
        0x1C pListenIdle: u32,
        /// `pVoiceSound` (Xbox PDB): `TESSound*`.
        0x20 pVoiceSound: u32,
        /// `bUseEmotion` (Xbox PDB).
        0x24 bUseEmotion: u8,
        /// `nResponseID` (Xbox PDB).
        0x28 nResponseID: u32,
    }
}

/// The `BSStringT<char>` `Set` from a C string `004037f0` (`thiscall`, two words), `Set` from a
/// string `00438470` (`thiscall`, one word) and the destructor `004037d0`.
const STRING_SET_TEXT: u32 = 0x0040_37f0;
const STRING_SET: u32 = 0x0043_8470;
const STRING_DESTRUCTOR: u32 = 0x0040_37d0;
/// `TESResponse::GetResponseText` (engine map, `00616de0`, `thiscall`).
const GET_RESPONSE_TEXT: u32 = 0x0061_6de0;
/// `0083d8b0` (`thiscall`, one word: the string to fill): the text as shown.
const DISPLAY_STRING: u32 = 0x0083_d8b0;
/// The constructor's `RET 0x14` (`0x83D413`, JohnnyGuitar's `DialogueResponseOverride` jump): a
/// seam on both paths with the response and the five arguments.
const RESPONSE_BUILT_SITE: u32 = 0x0083_d413;
/// Getters of the response record, done in place as the family does them: `0059bb30` (the word
/// at +0x24), `0044edb0` (the word at +0x10) and `00843150` (the byte at +0x14); `006174b0`
/// stays a call.
const RECORD_ID: u32 = 0x0061_74b0;
/// `TESTopic::GetOwnerTopic` (engine map, `0061a310`, `cdecl`, one word).
const GET_OWNER_TOPIC: u32 = 0x0061_a310;
/// `00616f40` (`thiscall`, five words): fills the voice file name.
const VOICE_FILE_NAME: u32 = 0x0061_6f40;
/// `BGSSaveGameBuffer::SaveString` (`00865e70`, two words), the raw write `00865e50`
/// (three words: address, size, 0) and `SaveFormID_ov2` (`00865df0`, two words).
const SAVE_STRING: u32 = 0x0086_5e70;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
/// The save/load singleton holder (`011de45c`) and its `thiscall` write (`008579b0`) and read
/// (`008579e0`), both (address, size).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_WRITE: u32 = 0x0085_79b0;
const LOAD_READ: u32 = 0x0085_79e0;
/// The empty C string (`01011584`).
const EMPTY_STRING: u32 = 0x0101_1584;
/// `BGSLoadGameBuffer` readers (`thiscall` on the buffer): `LoadString` (`008649a0`, one word:
/// where the characters go), the raw read `00864980` (address, size) and `LoadFormID`
/// (`008648a0`).
const LOAD_STRING: u32 = 0x0086_49a0;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// `004839c0` (`cdecl`, one word) and `__RTDynamicCast` (`00ec43fb`, `cdecl`: object, 0,
/// source type, target type, 0) with the source type `01183028` and the targets of the idles
/// (`01186a18`) and the voice sound (`011832fc`).
const FORM_CAST_SOURCE: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FORM_TYPE: u32 = 0x0118_3028;
const IDLE_TYPE: u32 = 0x0118_6a18;
const SOUND_TYPE: u32 = 0x0118_32fc;
/// The security cookie (`011c16bc`) and `__security_check_cookie` (`00ec408c`, fastcall).
const SECURITY_COOKIE: u32 = 0x011c_16bc;
const SECURITY_CHECK_COOKIE: u32 = 0x00ec_408c;

/// The word at +0 (`00559450`), with JIP LN NVSE's null check.
fn word_at_0(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        return leaf::word_at_0_of_null(e);
    }
    e.mem.u32(at)
}

/// The word at +4 (`00726070`).
fn word_at_4(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(4))
}

/// The word at +0x20 (`007af430`).
fn word_at_20(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0x20))
}

/// `BSStringT<char>`'s constructor (`004037b0`, which the family does in place): the 8 bytes
/// of an empty string.
fn string_construct(e: &mut Engine, string: u32) {
    e.mem.set_u32(string, 0);
    e.mem.set_u16(string.wrapping_add(4), 0);
    e.mem.set_u16(string.wrapping_add(6), 0);
}

/// `memset(at, 0, count)` (`00403d30` forwards to the runtime's `_memset`).
fn zero_bytes(e: &mut Engine, at: u32, count: u32) {
    let mut i = 0;
    while i < count {
        e.mem.set_u8(at.wrapping_add(i), 0);
        i += 1;
    }
}

/// The save/load singleton.
fn save_load(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME)
}

/// `__RTDynamicCast(004839c0(form), 0, 01183028, target, 0)`.
fn cast_form(e: &mut Engine, form: u32, target: u32) -> u32 {
    let object = e.call(FORM_CAST_SOURCE, &args![form]).u32();
    e.call(DYNAMIC_CAST, &args![object, 0u32, FORM_TYPE, target, 0u32])
        .u32()
}

// Typed from 0083d890
/// A forwarder: it hands `this` (`ECX`) to `004048e0` of unit effectitem (the cached string
/// length, calculated when the field holds the sentinel 0xffff), and returns its result (a
/// `u32`).
pub fn fn_0083d890(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0040_48e0, &args![this]).u32()
}

// Typed from 0083d1e0
/// `DialogueResponse::DialogueResponse` (engine map; `thiscall`): constructs `cText` and
/// `cVoice` (`004037b0`) and clears the two idles, `eEmotion`, `uiEmotion`, the voice sound and
/// `nResponseID` (`bUseEmotion` is left as it is). Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_response_default_constructor(
    e: &mut Engine,
    this: Ptr<DialogueResponse>,
) -> Ptr<DialogueResponse> {
    string_construct(e, this.addr());
    string_construct(e, this.addr().wrapping_add(0x10));
    e.set(this, DialogueResponse::pSpeakerIdle, 0);
    e.set(this, DialogueResponse::pListenIdle, 0);
    e.set(this, DialogueResponse::eEmotion, 0);
    e.set(this, DialogueResponse::uiEmotion, 0);
    e.set(this, DialogueResponse::pVoiceSound, 0);
    e.set(this, DialogueResponse::nResponseID, 0);
    this
}

// Typed from 0083d420
/// Unnamed (`thiscall`): the response's size in the older save format as a 16-bit value: the
/// low bytes of the two string lengths ([`fn_0083d890`] on `cText` and `cVoice`) plus one
/// each, plus 4 and 4 (`AX`).
pub fn fn_0083d420(e: &mut Engine, this: Ptr<DialogueResponse>) -> u16 {
    let mut size = 0u16;
    for string in [0u32, 0x10] {
        #[allow(clippy::cast_possible_truncation)]
        let length = typed_call!(
            super::FAMILY,
            0x0083_d890,
            fn_0083d890(e, Ptr::new(this.addr().wrapping_add(string)))
        ) as u8;
        size = size.wrapping_add(u16::from(length)).wrapping_add(1);
    }
    size.wrapping_add(4).wrapping_add(4)
}

// Typed from 0083d490
/// Unnamed (`thiscall`): saves the response the older way through the `TESSaveLoadGame` at
/// `011de45c`: for `cText` and `cVoice` a length byte (the low byte of [`fn_0083d890`]) and,
/// when not 0, that many characters (`00559450`, the string's characters); then `eEmotion` and
/// `uiEmotion` (4 bytes each).
pub fn fn_0083d490(e: &mut Engine, this: Ptr<DialogueResponse>) {
    e.with_stack(4, |e, length_at| {
        for string in [0u32, 0x10] {
            let string = this.addr().wrapping_add(string);
            #[allow(clippy::cast_possible_truncation)]
            let length =
                typed_call!(super::FAMILY, 0x0083_d890, fn_0083d890(e, Ptr::new(string))) as u8;
            e.mem.set_u8(length_at.addr(), length);
            let saver = save_load(e);
            e.call(SAVE_WRITE, &args![saver, length_at, 1u32]);
            let length = e.mem.u8(length_at.addr());
            if length != 0 {
                let chars = word_at_0(e, string);
                let saver = save_load(e);
                e.call(SAVE_WRITE, &args![saver, chars, u32::from(length)]);
            }
        }
    });
    for offset in [8u32, 0xc] {
        let saver = save_load(e);
        e.call(
            SAVE_WRITE,
            &args![saver, this.addr().wrapping_add(offset), 4u32],
        );
    }
}

// Typed from 0083d550
/// Unnamed (`thiscall`): loads the response the older way through the `TESSaveLoadGame` at
/// `011de45c`: for `cText` and `cVoice` a length byte and, when not 0, that many characters into
/// a zeroed 0x104-byte stack buffer (`memset`), the string set from it (`004037f0` with 0); a 0
/// length sets the empty string (`01011584`). Then `eEmotion` and `uiEmotion` (4 bytes each).
///
/// The /GS cookie check is not translated.
pub fn fn_0083d550(e: &mut Engine, this: Ptr<DialogueResponse>) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    e.with_stack(0x210, |e, frame| {
        let lengths = frame.addr();
        let buffers = [frame.addr() + 4, frame.addr() + 0x108];
        for (k, string) in [0u32, 0x10].into_iter().enumerate() {
            let length_at = lengths + k as u32;
            let loader = save_load(e);
            e.call(LOAD_READ, &args![loader, length_at, 1u32]);
            let length = e.mem.u8(length_at);
            let target = this.addr().wrapping_add(string);
            if length != 0 {
                let buffer = buffers[k];
                zero_bytes(e, buffer, 0x104);
                let length = e.mem.u8(length_at);
                let loader = save_load(e);
                e.call(LOAD_READ, &args![loader, buffer, u32::from(length)]);
                e.call(STRING_SET_TEXT, &args![target, buffer, 0u32]);
            } else {
                e.call(STRING_SET_TEXT, &args![target, EMPTY_STRING, 0u32]);
            }
        }
    });
    for offset in [8u32, 0xc] {
        let loader = save_load(e);
        e.call(
            LOAD_READ,
            &args![loader, this.addr().wrapping_add(offset), 4u32],
        );
    }
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
}

// Typed from 0083d280
/// The `DialogueResponse` constructor (unnamed in the engine map; `DialogueItem`'s
/// constructor calls it on 0x2c-byte blocks; `thiscall`, `RET 0x14`: quest, an unread
/// word, info, speaker, the response record). Constructs `cText` and `cVoice`. Without a
/// record it clears the idles, emotion, sound and id and sets `bUseEmotion`. With one:
/// `cText` is set from the record's text (`TESResponse::GetResponseText` into a stack
/// string, `0083d8b0` into a second one, `BSStringT::Set`), the emotion from its words +0
/// and +4, `cVoice` from `00616f40` (speaker, quest, the info's owner topic, info), and the
/// idles, sound, `bUseEmotion` and `nResponseID` from the record's getters. Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_response_constructor(
    e: &mut Engine,
    this: Ptr<DialogueResponse>,
    quest: u32,
    topic: u32,
    info: u32,
    speaker: u32,
    record: u32,
) -> Ptr<DialogueResponse> {
    let text = this.addr() + DialogueResponse::cText.off;
    let voice = this.addr() + DialogueResponse::cVoice.off;
    string_construct(e, text);
    string_construct(e, voice);
    if record == 0 {
        e.set(this, DialogueResponse::pSpeakerIdle, 0);
        e.set(this, DialogueResponse::pListenIdle, 0);
        e.set(this, DialogueResponse::eEmotion, 0);
        e.set(this, DialogueResponse::uiEmotion, 0);
        e.set(this, DialogueResponse::pVoiceSound, 0);
        e.set(this, DialogueResponse::bUseEmotion, 1);
        e.set(this, DialogueResponse::nResponseID, 0);
        e.site(
            RESPONSE_BUILT_SITE,
            &[this.addr(), quest, topic, info, speaker, record],
        );
        return this;
    }
    e.with_stack(0x10, |e, locals| {
        let shown = locals.addr();
        let raw = shown + 8;
        string_construct(e, raw);
        let response_text = e.call(GET_RESPONSE_TEXT, &args![record]).u32();
        e.call(STRING_SET_TEXT, &args![raw, response_text, 0u32]);
        let shown = e.call(DISPLAY_STRING, &args![raw, shown]).u32();
        e.call(STRING_SET, &args![text, shown]);
        e.call(STRING_DESTRUCTOR, &args![locals]);
        let emotion = word_at_0(e, record);
        e.set(this, DialogueResponse::eEmotion, emotion);
        let value = word_at_4(e, record);
        e.set(this, DialogueResponse::uiEmotion, value);
        let owner = e.call(GET_OWNER_TOPIC, &args![info]).u32();
        e.call(
            VOICE_FILE_NAME,
            &args![record, speaker, quest, owner, info, voice],
        );
        let idle = word_at_20(e, record);
        e.set(this, DialogueResponse::pSpeakerIdle, idle);
        // 0059bb30: the word at +0x24.
        let idle = e.mem.u32(record.wrapping_add(0x24));
        e.set(this, DialogueResponse::pListenIdle, idle);
        // 0044edb0: the word at +0x10.
        let sound = e.mem.u32(record.wrapping_add(0x10));
        e.set(this, DialogueResponse::pVoiceSound, sound);
        // 00843150: the byte at +0x14.
        let use_emotion = e.mem.u8(record.wrapping_add(0x14));
        e.set(this, DialogueResponse::bUseEmotion, use_emotion);
        let id = e.call(RECORD_ID, &args![record]).u32();
        e.set(this, DialogueResponse::nResponseID, id);
        e.call(STRING_DESTRUCTOR, &args![raw]);
    });
    e.site(
        RESPONSE_BUILT_SITE,
        &[this.addr(), quest, topic, info, speaker, record],
    );
    this
}

// Typed from 0083d690
/// `DialogueResponse::SaveGame` (engine map; `thiscall`, `RET 4`: the save buffer): saves
/// `cText` and `cVoice` (their character pointers, `SaveString` with 0), `eEmotion` and
/// `uiEmotion` (4 bytes each), `bUseEmotion` (1 byte), and the form ids of the two idles
/// and the voice sound.
pub fn dialogue_response_save_game(e: &mut Engine, this: Ptr<DialogueResponse>, buffer: u32) {
    for string in [0u32, 0x10] {
        let chars = word_at_0(e, this.addr().wrapping_add(string));
        e.call(SAVE_STRING, &args![buffer, chars, 0u32]);
    }
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x24, 1)] {
        e.call(
            SAVE_DATA,
            &args![buffer, this.addr().wrapping_add(offset), size, 0u32],
        );
    }
    for field in [
        DialogueResponse::pSpeakerIdle,
        DialogueResponse::pListenIdle,
        DialogueResponse::pVoiceSound,
    ] {
        let form = e.get(this, field);
        e.call(SAVE_FORM_ID, &args![buffer, form, 0u32]);
    }
}

// Typed from 0083d740
/// `DialogueResponse::LoadGame` (engine map; `thiscall`, `RET 4`: the load buffer): `cText` and
/// `cVoice` from `LoadString` (into one 0x3ec-byte stack buffer, then `004037f0` with 0),
/// `eEmotion` and `uiEmotion` (4 bytes each) and `bUseEmotion` (1 byte), then the two idles and
/// the voice sound from `LoadFormID`, each cast to its type.
///
/// The /GS cookie check is not translated.
pub fn dialogue_response_load_game(e: &mut Engine, this: Ptr<DialogueResponse>, buffer: u32) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    let base = this.addr();
    e.with_stack(0x3ec, |e, text| {
        for string in [0u32, 0x10] {
            e.call(LOAD_STRING, &args![buffer, text]);
            e.call(STRING_SET_TEXT, &args![base + string, text, 0u32]);
        }
    });
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x24, 1)] {
        e.call(LOAD_DATA, &args![buffer, base + offset, size]);
    }
    for (field, target) in [
        (DialogueResponse::pSpeakerIdle, IDLE_TYPE),
        (DialogueResponse::pListenIdle, IDLE_TYPE),
        (DialogueResponse::pVoiceSound, SOUND_TYPE),
    ] {
        let form = e.call(LOAD_FORM_ID, &args![buffer]).u32();
        let cast = cast_form(e, form, target);
        e.set(this, field, cast);
    }
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0083_d890, fn_0083d890(Ptr) -> u32),
        entry!(
            0x0083_d1e0,
            dialogue_response_default_constructor(Ptr<DialogueResponse>) -> Ptr<DialogueResponse>
        ),
        entry!(0x0083_d420, fn_0083d420(Ptr<DialogueResponse>) -> u16),
        entry!(0x0083_d490, fn_0083d490(Ptr<DialogueResponse>)),
        entry!(0x0083_d550, fn_0083d550(Ptr<DialogueResponse>)),
        entry!(
            0x0083_d280,
            dialogue_response_constructor(
                Ptr<DialogueResponse>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<DialogueResponse>
        ),
        entry!(
            0x0083_d690,
            dialogue_response_save_game(Ptr<DialogueResponse>, u32)
        ),
        entry!(
            0x0083_d740,
            dialogue_response_load_game(Ptr<DialogueResponse>, u32)
        ),
    ]
}
