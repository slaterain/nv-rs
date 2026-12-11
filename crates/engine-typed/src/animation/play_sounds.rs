//! `BSAnimGroupSequence::PlaySounds` (Xbox PDB): the text keys of a sequence's animation played
//! inside the sequence's time window - sounds by name, moving-sound stops and hit shaders - with
//! the sound handles each gets. The window is [begin, end), wrapping when begin is past end; a key
//! outside it is skipped. Every sound is started at the actor's node (or its fallback), follows
//! that node, and is placed at its position; an actor's sound that is neither 2D nor flagged must
//! pass a position test first.
//!
//! **Native.** The exe's order of work and calls, as the translation has it: the window and key
//! loop, the string cuts (the carriage return and the space after the name, restored after), the
//! node lookup and the sound handle. The frame's address-taken locals keep the translation's
//! offsets. Calls that are native go as typed calls (`004ef990`, `004ef970` here; the leaf
//! family's word getters); everything else stays by address, as the translation calls it.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The message prefixes and their lengths: `"Sound: "`, `"Enum: StopSounds "`, `"Enum:
/// HitShader"`.
const SOUND_PREFIX: u32 = 0x0102_38a8;
const STOP_SOUNDS_PREFIX: u32 = 0x0102_3894;
const HIT_SHADER_PREFIX: u32 = 0x0102_3884;
/// `FLT_MAX` (a float, negated after loading), the player, the data handler and the zero point
/// copied as a sound's default position.
const FLOAT_MAX: u32 = 0x0102_3850;
const PLAYER: u32 = 0x011d_ea3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEFAULT_POSITION: u32 = 0x011f_426c;
/// `_strnicmp`, `strchr`, a string copy into a 32-byte buffer, and a sound handle's destructor.
const STRNICMP: u32 = 0x00ec_7ec0;
const STRCHR: u32 = 0x0043_b9d0;
const COPY_STRING: u32 = 0x0040_46f0;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// The window's begin and end, the text keys, a key's time, its text, the fixed string's
/// characters, the sound by name, the actor's node, the audio object, the moving-sound stop, the
/// hit shader, the sound's data and flags, the position test, the handle by numeric id, its
/// assignment, its node and position setters and its 3D flag.
const WINDOW_BEGIN: u32 = 0x0050_7b00;
const WINDOW_END: u32 = 0x0059_8040;
const TEXT_KEYS: u32 = 0x0070_0300;
const KEY_LIST: u32 = 0x0049_5f30;
const KEY_TEXT: u32 = 0x0071_7e50;
const FIXED_STRING_CHARS: u32 = 0x0043_b1b0;
const SOUND_BY_NAME: u32 = 0x0046_16c0;
const ACTOR_NODE: u32 = 0x1d0;
const AUDIO: u32 = 0x0045_3a70;
const STOP_MOVING_SOUNDS: u32 = 0x00ad_8570;
const PLAY_HIT_SHADER: u32 = 0x0096_2290;
const SOUND_DATA: u32 = 0x004e_75d0;
const SOUND_FLAGS: u32 = 0x005e_39b0;
const CAN_PLAY_AT: u32 = 0x0082_eca0;
const HANDLE_BY_ID: u32 = 0x00ad_73b0;
const HANDLE_ASSIGN: u32 = 0x0041_8900;
const HANDLE_CTOR: u32 = 0x0041_a250;
const NODE_POSITION: u32 = 0x0045_bb80;
const HANDLE_SET_NODE: u32 = 0x00ad_8f20;
const HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const HANDLE_SET_3D: u32 = 0x00ad_8830;
/// The fixed string's constructor and destructor, the key time, and the state test.
const FIXED_STRING_MAKE: u32 = 0x0043_8170;
const FIXED_STRING_FREE: u32 = 0x0043_81b0;
const KEY_TIME: u32 = 0x006a_7f50;
const STATE_TEST: u32 = 0x0080_41a0;
/// The tail's checks: a sequence's word, a time and something else.
const AFTER_KEYS: u32 = 0x0059_bb30;
const LIMIT: u32 = 0x0063_9aa0;
const END: u32 = 0x0059_8040;
const OTHER: u32 = 0x0050_8100;

/// The frame's size below EBP; every address-taken local lives at `frame + FRAME - offset`.
const FRAME: u32 = 0x1c0;

/// The x87 condition bits `FCOM`/`FUCOM` leave in `AH` after `FNSTSW AX` for `st0` compared with
/// `st1`: C0 (0x01) for less, C3 (0x40) for equal, C3|C2|C0 (0x45) for unordered, none for greater.
fn fpu_compare(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 < st1 {
        0x01
    } else if st0 == st1 {
        0x40
    } else {
        0
    }
}

/// The x86 parity flag of `TEST AH,mask`: set when the masked byte has an even number of bits.
fn parity_even(value: u8) -> bool {
    value.count_ones() % 2 == 0
}

// Typed from 004eef00
/// `BSAnimGroupSequence::PlaySounds` (`cdecl(sequence, actor)`, result in `AL`): false for a null
/// sequence or one whose state is not 1; the keys in the window handled (see [`keys`]); then,
/// when the sequence's word at `0059bb30` is zero, false; when its `00639aa0` time is `-FLT_MAX`
/// or `00598040` is below `00508100`, false; else true.
pub fn play_sounds(e: &mut Engine, sequence: Ptr, actor: Ptr) -> bool {
    if sequence.is_null() || e.call(STATE_TEST, &args![sequence]).u32() != 1 {
        return false;
    }
    e.with_stack(FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + FRAME - offset;
        keys(e, sequence, actor, &at);
    });
    if e.call(AFTER_KEYS, &args![sequence]).u32() == 0 {
        return false;
    }
    let limit = e.call(LIMIT, &args![sequence]).f64();
    let negative_max = -x87_load32(e.mem.u32(FLOAT_MAX));
    if !parity_even(fpu_compare(negative_max, limit) & 0x44) {
        return false;
    }
    let end = e.call(END, &args![sequence]).f64();
    let other = e.call(OTHER, &args![sequence]).f64();
    fpu_compare(other, end) & 0x41 != 0
}

/// The text-key loop of `PlaySounds`, with the frame's address-taken locals at `at(offset below
/// EBP)`.
fn keys(e: &mut Engine, sequence: Ptr, actor: Ptr, at: &dyn Fn(u32) -> u32) {
    let begin_bits = {
        let value = e.call(WINDOW_BEGIN, &args![sequence]).f64();
        x87_store32(value)
    };
    let end_bits = {
        let value = e.call(WINDOW_END, &args![sequence]).f64();
        x87_store32(value)
    };
    let begin = x87_load32(begin_bits);
    let end = x87_load32(end_bits);
    let max = -x87_load32(e.mem.u32(FLOAT_MAX));
    if !parity_even(fpu_compare(begin, max) & 0x44)
        || !parity_even(fpu_compare(end, max) & 0x44)
        || !parity_even(fpu_compare(end, begin) & 0x44)
    {
        return;
    }
    let wrapped = fpu_compare(begin, end) & 0x41 == 0;
    let count_slot = at(0x20);
    e.mem.set_u32(count_slot, 0);
    let mut text_keys = 0u32;
    if e.call(TEXT_KEYS, &args![sequence]).u32() != 0 {
        let holder = e.call(TEXT_KEYS, &args![sequence]).u32();
        text_keys = e.call(KEY_LIST, &args![holder, count_slot]).u32();
    }
    let mut index = 0u32;
    while index < e.mem.u32(count_slot) {
        let key = text_keys.wrapping_add(index.wrapping_mul(8));
        let text_handle = e.call(KEY_TEXT, &args![key]).u32();
        let text = e.call(FIXED_STRING_CHARS, &args![text_handle]).u32();
        if text != 0 {
            key_play(e, actor, key, text, begin, end, wrapped, at);
        }
        index = index.wrapping_add(1);
    }
}

/// The node of `actor` named by the 32-byte string at `name` (`actor`'s slot 0x1d0, then that
/// object's slot 0x9c with the name as a fixed string built at `fixed` and released), or with
/// [`global_word`]'s value when the name is empty.
fn find_node(e: &mut Engine, actor: Ptr, name: u32, fixed: u32) -> u32 {
    if e.mem.u8(name) != 0 {
        let object = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
        let handle = e.call(FIXED_STRING_MAKE, &args![fixed, name]).u32();
        let node = e.vcall(object, 0x9c, &args![handle]).u32();
        e.call(FIXED_STRING_FREE, &args![fixed]);
        node
    } else {
        let object = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
        let fallback = typed_call!(
            FAMILY,
            0x004e_f990,
            super::anim_group_sequence::global_word(e)
        );
        e.vcall(object, 0x9c, &args![fallback]).u32()
    }
}

/// One text key of `PlaySounds`, from the window test to the restored space.
#[allow(clippy::too_many_arguments)]
fn key_play(
    e: &mut Engine,
    actor: Ptr,
    key: u32,
    text: u32,
    begin: f64,
    end: f64,
    wrapped: bool,
    at: &dyn Fn(u32) -> u32,
) {
    let time = x87_load32(x87_store32(e.call(KEY_TIME, &args![key]).f64()));
    let mut play = false;
    let mut node = 0u32;
    let normal_window = |play: &mut bool| {
        if parity_even(fpu_compare(begin, time) & 0x41) {
            return;
        }
        if fpu_compare(end, time) & 0x41 != 0 {
            return;
        }
        *play = true;
    };
    if wrapped {
        if !parity_even(fpu_compare(begin, time) & 0x05) {
            play = true;
        } else if fpu_compare(end, time) & 0x01 != 0 {
            normal_window(&mut play);
        } else {
            play = true;
        }
    } else {
        normal_window(&mut play);
    }
    if play && e.call(STRNICMP, &args![SOUND_PREFIX, text, 7u32]).u32() != 0 {
        play = false;
        if e.call(STRNICMP, &args![STOP_SOUNDS_PREFIX, text, 0x11u32])
            .u32()
            == 0
        {
            let buffer = at(0x84);
            e.mem.set_u8(buffer, 0);
            let carriage_return = e.call(STRCHR, &args![text, 0xdu32]).u32();
            if carriage_return != 0 {
                e.mem.set_u8(carriage_return, 0);
            }
            let rest = text.wrapping_add(0x10);
            if e.mem.u8(rest) != 0 && e.mem.u8(rest.wrapping_add(1)) != 0 {
                e.call(COPY_STRING, &args![buffer, rest.wrapping_add(1)]);
            }
            if carriage_return != 0 {
                e.mem.set_u8(carriage_return, 0xd);
            }
            if e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32() != 0 {
                node = find_node(e, actor, buffer, at(0xb8));
                if node == 0 {
                    node = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
                }
            }
            if node != 0 {
                let audio = e.call(AUDIO, &args![]).u32();
                e.call(
                    STOP_MOVING_SOUNDS,
                    &args![audio, node, 1.0f32.to_bits(), 0x4000_0000u32],
                );
            }
        } else if e
            .call(STRNICMP, &args![HIT_SHADER_PREFIX, text, 0xfu32])
            .u32()
            == 0
        {
            let player = e.mem.u32(PLAYER);
            e.call(PLAY_HIT_SHADER, &args![player, actor]);
        }
    }
    let mut sound = 0u32;
    let mut space = 0u32;
    let name = at(0x4c);
    e.mem.set_u8(name, 0);
    if play {
        let carriage_return = e.call(STRCHR, &args![text, 0xdu32]).u32();
        if carriage_return != 0 {
            e.mem.set_u8(carriage_return, 0);
        }
        space = e.call(STRCHR, &args![text.wrapping_add(7), 0x20u32]).u32();
        if space != 0 {
            e.call(COPY_STRING, &args![name, space.wrapping_add(1)]);
            e.mem.set_u8(space, 0);
        }
        let data_handler = e.mem.u32(DATA_HANDLER);
        sound = e
            .call(SOUND_BY_NAME, &args![data_handler, text.wrapping_add(7)])
            .u32();
        if carriage_return != 0 {
            e.mem.set_u8(carriage_return, 0xd);
        }
    }
    if sound != 0 {
        sound_play(e, actor, sound, node, at);
    }
    if space != 0 {
        e.mem.set_u8(space, 0x20);
    }
}

/// The sound's data word at `+4` of what `004e75d0(sound, out)` returns.
fn data_flags(e: &mut Engine, sound: u32, out: u32) -> u32 {
    let data = e.call(SOUND_DATA, &args![sound, out]).u32();
    e.mem.u32(data.wrapping_add(4))
}

/// Makes the sound handle at `handle` from `sound` with `flags`: the handle by numeric id into the
/// temporary at `temp`, assigned to `handle`, and the temporary destroyed.
fn make_handle(e: &mut Engine, handle: u32, sound: u32, flags: u32, temp: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    let audio = e.call(AUDIO, &args![]).u32();
    let made = e
        .call(HANDLE_BY_ID, &args![audio, temp, form_id, flags])
        .u32();
    e.call(HANDLE_ASSIGN, &args![handle, made]);
    e.call(SOUND_HANDLE_DESTROY, &args![temp]);
}

/// The playing part of `PlaySounds` for a found sound.
fn sound_play(e: &mut Engine, actor: Ptr, sound: u32, node: u32, at: &dyn Fn(u32) -> u32) {
    let mut node = node;
    let handle = at(0xb4);
    e.call(HANDLE_CTOR, &args![handle]);
    let mut position = [
        e.mem.u32(DEFAULT_POSITION),
        e.mem.u32(DEFAULT_POSITION.wrapping_add(4)),
        e.mem.u32(DEFAULT_POSITION.wrapping_add(8)),
    ];
    let data = data_flags(e, sound, at(0xdc));
    let mut flags = e.call(SOUND_FLAGS, &args![data]).u32();
    let two_d =
        data_flags(e, sound, at(0x100)) & 0x40 != 0 && data_flags(e, sound, at(0x124)) & 0x800 == 0;
    let flagged = flags & 0x10 != 0;
    if actor.addr() == e.mem.u32(PLAYER) {
        flags |= 0x0020_0000;
    }
    if !actor.is_null() && e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32() != 0 {
        node = find_node(e, actor, at(0x4c), at(0x128));
        if flagged && node == 0 {
            node = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
        }
        if node != 0 {
            typed_call!(
                FAMILY,
                0x004e_f970,
                super::anim_group_sequence::set_flag_20000(e, Ptr::new(node), 1)
            );
        }
        let object = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
        typed_call!(
            FAMILY,
            0x004e_f970,
            super::anim_group_sequence::set_flag_20000(e, Ptr::new(object), 1)
        );
        let source = if node != 0 {
            e.call(NODE_POSITION, &args![node]).u32()
        } else {
            let object = e.vcall(actor.addr(), ACTOR_NODE, &args![]).u32();
            e.call(NODE_POSITION, &args![object]).u32()
        };
        for (word, slot) in position.iter_mut().zip(0u32..) {
            *word = e.mem.u32(source.wrapping_add(4 * slot));
        }
    }
    let audible = actor.is_null()
        || flagged
        || two_d
        || e.call(
            CAN_PLAY_AT,
            &args![
                sound,
                position[0],
                position[1],
                position[2],
                1.0f32.to_bits()
            ],
        )
        .u8()
            != 0;
    if !actor.is_null() && audible {
        if flagged {
            make_handle(e, handle, sound, flags | 0x4000_2002, at(0x134));
        } else if data_flags(e, sound, at(0x158)) & 0x40 != 0 {
            make_handle(e, handle, sound, flags | 0x4000_2101, at(0x164));
        } else {
            make_handle(e, handle, sound, flags | 0x4000_2102, at(0x170));
        }
    } else if actor.is_null() {
        if flagged {
            make_handle(e, handle, sound, flags | 0x4000_0022, at(0x17c));
        } else if data_flags(e, sound, at(0x1a0)) & 0x40 != 0 {
            make_handle(e, handle, sound, flags | 0x4000_0121, at(0x1ac));
        } else {
            make_handle(e, handle, sound, flags | 0x4000_0122, at(0x1b8));
        }
    }
    if node != 0 {
        e.call(HANDLE_SET_NODE, &args![handle, node]);
    }
    e.call(
        HANDLE_SET_POSITION,
        &args![
            handle,
            x87_quiet_bits(position[0]),
            x87_quiet_bits(position[1]),
            x87_quiet_bits(position[2])
        ],
    );
    e.call(HANDLE_SET_3D, &args![handle, u32::from(flagged)]);
    e.call(SOUND_HANDLE_DESTROY, &args![handle]);
}
