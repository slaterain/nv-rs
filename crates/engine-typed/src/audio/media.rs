//! `FalloutAudioMedia`'s channel statics and the functions over them: the critical section, the
//! clear/pause/query setters, the channel word readers and the thread array's release.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::fistp_chop64;
use engine_core::{args, entry, typed_call, Engine};

/// `operator new` (cdecl, one word).
const ALLOCATE: u32 = 0x0040_1000;
/// `operator delete` (cdecl, one word).
const DEALLOCATE: u32 = 0x0040_1030;
/// `strcpy_s(dest, size, src)` (cdecl).
const STRCPY_S: u32 = 0x0040_6d30;
/// Enters a `BSCriticalSection` (`this`, one word).
const CRITICAL_SECTION_ENTER: u32 = 0x0045_38a0;
/// Leaves a `BSCriticalSection` (`this`).
const CRITICAL_SECTION_LEAVE: u32 = 0x0045_38c0;
/// Imported `WaitForSingleObject`.
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
/// Imported `SetEvent`.
const SET_EVENT: u32 = 0x00fd_f0d0;
/// Imported `CoInitializeEx`.
const CO_INITIALIZE_EX: u32 = 0x00fd_f458;
/// Imported `CoCreateInstance`.
const CO_CREATE_INSTANCE: u32 = 0x00fd_f46c;
/// `_ftol2_sse`: the value in ST0 as a leading `f64` argument.
const FTOL: u32 = 0x00ec_62c0;
/// The game's printf-style log (cdecl, variadic).
const LOG: u32 = 0x005b_5e40;

/// `FalloutAudioMedia::CriticalSection` (Xbox PDB static).
const CRITICAL_SECTION: u32 = 0x011d_d3d8;
/// The two `FAMThread`s (an array allocated by `Startup`, with its count
/// in the word before it).
const THREADS: u32 = 0x011d_d1f4;
/// The channel the next opened file goes to: 0 = A, 1 = B.
const NEXT_CHANNEL: u32 = 0x011d_d36c;
/// Byte set by `00830640` and cleared by `00830660`; nonzero pauses playback.
const PAUSE_BYTE: u32 = 0x011d_d312;
/// Byte read by `00830ad0` and `0082fb70`.
const MEDIA_HOLD_BYTE: u32 = 0x011d_d313;
/// Byte `008300c0` reads: when set, only media type 8 opens.
const OPEN_BLOCKED_BYTE: u32 = 0x011d_cfa5;
/// Number of running `00830b30` threads.
const THREAD_COUNT: u32 = 0x011d_d370;
/// A word `0082fb70` clears.
const MUSIC_RESET: u32 = 0x011d_d374;
/// An object `0082fb70` keeps (from the region's slot 0x34).
const CURRENT_MEDIA_OBJECT: u32 = 0x011d_d378;
/// An object `0082fb70` uses in place of the region list lookup when set.
const REGION_MEDIA_OVERRIDE: u32 = 0x011d_d380;
/// Event handle `0082fb70` signals and each playing thread waits on.
const UPDATE_EVENT: u32 = 0x011d_d3b0;
/// The thread info passed to a starting `FAMThread`: ID, then channel.
const THREAD_INFO: u32 = 0x011d_d3c4;
const THREAD_INFO_CHANNEL: u32 = 0x011d_d3c8;
/// Next media ID (incremented per opened file).
const NEXT_MEDIA_ID: u32 = 0x011a_163c;
/// `"NONE"`.
const NONE_TEXT: u32 = 0x0101_a6c0;

/// The statics of one channel.
struct Channel {
    volume: u32,
    fade_start_volume: u32,
    fade_end_volume: u32,
    attenuation: u32,
    flags: u32,
    file_name: u32,
    kind: u32,
    synch_start: u32,
    current_position: u32,
    duration: u32,
    sub_duration: u32,
    fade_time: u32,
    fade_end: u32,
    last_update: u32,
    id: u32,
}

const CHANNEL_A: Channel = Channel {
    volume: 0x011d_d300,
    fade_start_volume: 0x011d_d304,
    fade_end_volume: 0x011d_d308,
    attenuation: 0x011d_d30c,
    flags: 0x011d_d310,
    file_name: 0x011d_d0f0,
    kind: 0x011d_d314,
    synch_start: 0x011d_d318,
    current_position: 0x011d_d31c,
    duration: 0x011d_d320,
    sub_duration: 0x011d_d324,
    fade_time: 0x011d_d328,
    fade_end: 0x011d_d32c,
    last_update: 0x011d_d330,
    id: 0x011d_d334,
};

const CHANNEL_B: Channel = Channel {
    volume: 0x011d_d338,
    fade_start_volume: 0x011d_d33c,
    fade_end_volume: 0x011d_d340,
    attenuation: 0x011d_d344,
    flags: 0x011d_d311,
    file_name: 0x011d_d1f8,
    kind: 0x011d_d348,
    synch_start: 0x011d_d34c,
    current_position: 0x011d_d350,
    duration: 0x011d_d354,
    sub_duration: 0x011d_d358,
    fade_time: 0x011d_d35c,
    fade_end: 0x011d_d360,
    last_update: 0x011d_d364,
    id: 0x011d_d368,
};

fn global_byte(e: &Engine, addr: u32) -> u8 {
    e.global::<u8>(addr)
}

fn global_float(e: &Engine, addr: u32) -> f32 {
    quiet(e.global::<f32>(addr))
}

fn channel_words(c: &Channel) -> [u32; 9] {
    [
        c.kind,
        c.synch_start,
        c.current_position,
        c.duration,
        c.sub_duration,
        c.fade_time,
        c.fade_end,
        c.last_update,
        c.id,
    ]
}

fn clear_channel(e: &mut Engine, c: &Channel, words: &[u32]) {
    e.set_global(c.volume, 0.0f32);
    e.set_global(c.fade_start_volume, 0.0f32);
    e.set_global(c.fade_end_volume, 0.0f32);
    e.set_global(c.attenuation, 0.0f32);
    e.set_global(c.flags, 0u8);
    e.call(STRCPY_S, &args![c.file_name, 0x104u32, NONE_TEXT]);
    for &w in words {
        e.set_global(w, 0u32);
    }
}

// Typed from 00830470
pub fn fn_00830470(e: &mut Engine) {
    e.call(CRITICAL_SECTION_ENTER, &args![CRITICAL_SECTION, 0u32]);
}

// Typed from 00830490
pub fn fn_00830490(e: &mut Engine) {
    e.call(CRITICAL_SECTION_LEAVE, &args![CRITICAL_SECTION]);
}

// Typed from 0082fa30
pub fn fallout_audio_media_media_clear(e: &mut Engine) {
    clear_channel(e, &CHANNEL_A, &channel_words(&CHANNEL_A));
    clear_channel(e, &CHANNEL_B, &channel_words(&CHANNEL_B));
    e.set_global(NEXT_CHANNEL, 0u32);
}

// Typed from 008304a0
pub fn fallout_audio_media_media_close(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    typed_call!(FAMILY, 0x0082_fa30, fallout_audio_media_media_clear(e));
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 008304c0
pub fn fn_008304c0(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let a = global_byte(e, CHANNEL_A.flags) & !2;
    e.set_global(CHANNEL_A.flags, a);
    let b = global_byte(e, CHANNEL_B.flags) & !2;
    e.set_global(CHANNEL_B.flags, b);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 008305e0
pub fn fallout_audio_media_media_pause(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let a = global_byte(e, CHANNEL_A.flags) | 4;
    e.set_global(CHANNEL_A.flags, a);
    let b = global_byte(e, CHANNEL_B.flags) | 4;
    e.set_global(CHANNEL_B.flags, b);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 00830610
pub fn fallout_audio_media_media_un_pause(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let a = global_byte(e, CHANNEL_A.flags) & !4;
    e.set_global(CHANNEL_A.flags, a);
    let b = global_byte(e, CHANNEL_B.flags) & !4;
    e.set_global(CHANNEL_B.flags, b);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 00830640
pub fn fn_00830640(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    e.set_global(PAUSE_BYTE, 1u8);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 00830660
pub fn fn_00830660(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    e.set_global(PAUSE_BYTE, 0u8);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 00830750
pub fn fallout_audio_media_media_is_playing(
    e: &mut Engine,
    kind: i32,
    ignore_fading: bool,
) -> bool {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let mask = if ignore_fading { 2 } else { 8 };
    let playing = |e: &Engine, c: &Channel| {
        e.global::<u32>(c.id) != 0
            && (kind == 0 || e.global::<i32>(c.kind) == kind)
            && global_byte(e, c.flags) & mask == 0
    };
    let result = playing(e, &CHANNEL_A) || playing(e, &CHANNEL_B);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
    result
}

/// A word of the channel last opened (A when the next channel is 1, B when it is 0), if it has an
/// ID; with `kind` nonzero, only if it plays that type.
fn last_opened_word(e: &mut Engine, kind: i32, word_a: u32, word_b: u32) -> u32 {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let mut value = 0;
    let next: u32 = e.global(NEXT_CHANNEL);
    let a_id: u32 = e.global(CHANNEL_A.id);
    let b_id: u32 = e.global(CHANNEL_B.id);
    if kind == 0 {
        if next == 1 && a_id != 0 {
            value = e.global(word_a);
        } else if next == 0 && b_id != 0 {
            value = e.global(word_b);
        }
    }
    if next == 1 && a_id != 0 && e.global::<i32>(CHANNEL_A.kind) == kind {
        value = e.global(word_a);
    } else if next == 0 && b_id != 0 && e.global::<i32>(CHANNEL_B.kind) == kind {
        value = e.global(word_b);
    }
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
    value
}

// Typed from 008308c0
pub fn fn_008308c0(e: &mut Engine, kind: i32) -> u32 {
    last_opened_word(e, kind, CHANNEL_A.duration, CHANNEL_B.duration)
}

// Typed from 00830970
pub fn fn_00830970(e: &mut Engine, kind: i32) -> u32 {
    last_opened_word(e, kind, CHANNEL_A.sub_duration, CHANNEL_B.sub_duration)
}

// Typed from 00830a20
pub fn fn_00830a20(e: &mut Engine, kind: i32) -> u32 {
    last_opened_word(
        e,
        kind,
        CHANNEL_A.current_position,
        CHANNEL_B.current_position,
    )
}

// Typed from 00830ad0
pub fn fn_00830ad0(e: &mut Engine) -> bool {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let result = (e.global::<u32>(CHANNEL_A.id) != 0 && e.global::<u32>(CHANNEL_A.kind) == 7)
        || (e.global::<u32>(CHANNEL_B.id) != 0 && e.global::<u32>(CHANNEL_B.kind) == 7)
        || global_byte(e, MEDIA_HOLD_BYTE) != 0;
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
    result
}

// Typed from 0082f790
pub fn fam_thread_wait(e: &mut Engine, this: Ptr) -> u32 {
    let event = e.mem.u32(this.addr().wrapping_add(0x30));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, 0xffff_ffffu32])
        .u32()
}

// Typed from 0082f9c0
pub fn fn_0082f9c0(e: &mut Engine) {
    let threads: u32 = e.global(THREADS);
    if threads != 0 {
        if e.mem.u32(threads.wrapping_sub(4)) != 0 {
            e.vcall(threads, 0, &args![3u32]);
        } else {
            e.call(DEALLOCATE, &args![threads.wrapping_sub(4)]);
        }
    }
    e.set_global(THREADS, 0u32);
}

// Typed from 00830050
pub fn fn_00830050(e: &mut Engine, this: Ptr) -> bool {
    let value = e.mem.f32(this.addr() + 0x24);
    value as f64 > e.global::<f64>(0x0101_2060)
}

// Typed from 00830080
pub fn fn_00830080(e: &mut Engine, this: Ptr) -> f32 {
    let value = e.mem.f32(this.addr() + 0x24);
    if value as f64 > e.global::<f64>(0x0101_2060) {
        -value
    } else {
        quiet(value)
    }
}

/// A float the exe copies through `FLD` and `FSTP`: a signaling NaN comes
/// out quiet.
fn quiet(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

/// `FAMThread` start: stores the thread info and wakes the thread (`0082f760`, `thiscall`, one
/// word).
const FAM_THREAD_START: u32 = 0x0082_f760;
/// Imported `CloseHandle`.
const CLOSE_HANDLE: u32 = 0x00fd_f07c;

// Typed from 0082f6c0
pub fn fn_0082f6c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_cbe8);
    let state = e.mem.u32(this.addr() + 0x3c);
    e.mem.set_u32(this.addr() + 0x3c, state & !1);
    e.call(FAM_THREAD_START, &args![this, this.addr() + 0x34]);
    while e.mem.u32(this.addr() + 0x3c) & 2 != 0 {
        e.call(0x0040_fca0, &args![10u32]);
    }
    let event = e.mem.u32(this.addr() + 0x30);
    e.call(CLOSE_HANDLE, &args![event]);
    e.call(0x00aa_63c0, &args![this]);
}

// Typed from 0082f950
pub fn fam_thread_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let this_addr = this.addr();
    if flags & 2 != 0 {
        let count = e.mem.u32(this_addr.wrapping_sub(4));
        e.call(0x00ec_5fce, &args![this, 0x4cu32, count, 0x0082_f6c0u32]);
        if flags & 1 != 0 {
            e.call(DEALLOCATE, &args![this_addr.wrapping_sub(4)]);
        }
        this_addr.wrapping_sub(4)
    } else {
        typed_call!(FAMILY, 0x0082_f6c0, fn_0082f6c0(e, this));
        if flags & 1 != 0 {
            e.call(DEALLOCATE, &args![this]);
        }
        this_addr
    }
}

// Typed from 0082ffd0
pub fn fn_0082ffd0(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x0082_fff0, fn_0082fff0(e, quiet(value)))
}

// Typed from 0082fff0
#[allow(clippy::cast_possible_truncation)] // The double stored as a float, as the x87 stores it.
pub fn fn_0082fff0(e: &mut Engine, value: f32) -> f32 {
    e.call(0x00ec_bc80, &args![quiet(value) as f64]).f64() as f32
}

/// The media open ([`fn_008300c0`]) and `FalloutAudioMedia::ThreadProc`
/// ([`fallout_audio_media_thread_proc`]), called by address.
const OPEN_MEDIA: u32 = 0x0083_00c0;

// Typed from 00830010
pub fn fn_00830010(e: &mut Engine, object: Ptr) {
    if object.is_null() {
        return;
    }
    let attenuation = typed_call!(FAMILY, 0x0083_0080, fn_00830080(e, object));
    let looping = typed_call!(FAMILY, 0x0083_0050, fn_00830050(e, object));
    let file_name = e.call(0x0059_1a40, &args![object]).u32();
    e.call(
        OPEN_MEDIA,
        &args![
            6i32,
            file_name,
            1000u32,
            looping as u8,
            0u8,
            attenuation,
            0u32
        ],
    );
}

// Typed from 0082f830
pub fn fallout_audio_media_startup(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![0x9cu32]).u32();
    let threads = if block != 0 {
        e.mem.set_u32(block, 2);
        e.call(
            0x00ec_782f,
            &args![block + 4, 0x4cu32, 2u32, 0x0082_f610u32, 0x0082_f6c0u32],
        );
        block + 4
    } else {
        0
    };
    e.set_global(THREADS, threads);
    let first: u32 = e.global(THREADS);
    e.call(0x00aa_6430, &args![first, 0x4000u32, 0x0107_cc08u32, 0u32]);
    let first: u32 = e.global(THREADS);
    e.call(0x00aa_6560, &args![first, 1u32]);
    let second = e.global::<u32>(THREADS).wrapping_add(0x4c);
    e.call(0x00aa_6430, &args![second, 0x4000u32, 0x0107_cbf0u32, 0u32]);
    let second = e.global::<u32>(THREADS).wrapping_add(0x4c);
    e.call(0x00aa_6560, &args![second, 1u32]);
    let first: u32 = e.global(THREADS);
    e.call(0x00aa_6550, &args![first, 0u32]);
    let second = e.global::<u32>(THREADS).wrapping_add(0x4c);
    e.call(0x00aa_6550, &args![second, 0u32]);
}

/// `BSAudio::QInstance` (map name): the object the audio clock is read from.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
/// Millisecond clock read from that object (`0063d040`, `thiscall`).
const AUDIO_CLOCK: u32 = 0x0063_d040;
/// The media thread's work, started by [`fam_thread_thread_proc`].
const MEDIA_THREAD_PROC: u32 = 0x0083_0b30;

/// The audio clock: `BSAudio::QInstance()` then `0063d040` on it.
fn audio_clock(e: &mut Engine) -> u32 {
    let audio = e.call(AUDIO_INSTANCE, &[]).u32();
    e.call(AUDIO_CLOCK, &args![audio]).u32()
}

/// `00830680`'s work for one channel.
fn fade_out_channel(e: &mut Engine, c: &Channel, fade_time: u32, kind: i32, now: u32) {
    if (e.global::<i32>(c.kind) == kind || kind == 0) && global_byte(e, c.flags) & 8 == 0 {
        let flags = global_byte(e, c.flags) | 0x18;
        e.set_global(c.flags, flags);
        let volume = e.global::<f32>(c.volume);
        e.set_global(c.fade_start_volume, volume);
        e.set_global(c.fade_end_volume, 0.0f32);
        e.set_global(c.fade_time, fade_time);
        let end = now.wrapping_add(e.global::<u32>(c.fade_time));
        e.set_global(c.fade_end, end);
    }
}

// Typed from 00830680
pub fn fn_00830680(e: &mut Engine, fade_time: u32, kind: i32) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let now = audio_clock(e);
    fade_out_channel(e, &CHANNEL_A, fade_time, kind, now);
    fade_out_channel(e, &CHANNEL_B, fade_time, kind, now);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 0082f7b0
pub fn fam_thread_thread_proc(e: &mut Engine, this: Ptr) -> u32 {
    let state = e.mem.u32(this.addr() + 0x3c);
    e.mem.set_u32(this.addr() + 0x3c, state | 2);
    while e.mem.u32(this.addr() + 0x3c) & 1 != 0 {
        typed_call!(FAMILY, 0x0082_f790, fam_thread_wait(e, this));
        e.call(0x00c8_0130, &args![this.addr() + 0x40]);
        if e.mem.u32(this.addr() + 0x3c) & 1 != 0 {
            e.call(MEDIA_THREAD_PROC, &args![this.addr() + 0x34]);
        }
    }
    let state = e.mem.u32(this.addr() + 0x3c);
    e.mem.set_u32(this.addr() + 0x3c, state & !2);
    e.call(0x00c8_0240, &args![this.addr() + 0x40]);
    0
}

// Typed from 0082f010
pub fn fn_0082f010(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let this_addr = this.addr();
    e.call(0x0082_f240, &args![this]);
    e.mem.set_u32(this_addr, 0x0107_cb4c);
    e.call(0x0044_fae0, &args![this_addr + 0x10c]);
    e.mem.set_u32(this_addr + 0x130, 0);
    e.mem.set_u32(this_addr + 0x134, 0);
    e.call(STRCPY_S, &args![this_addr + 4, 0x104u32, name]);
    let file = e
        .call(0x00af_df20, &args![this_addr + 4, 0u32, 0x4000u32, 8u32])
        .u32();
    e.mem.set_u32(this_addr + 0x108, file);
    let file = e.mem.u32(this_addr + 0x108);
    let usable = file != 0 && e.call(0x0089_05f0, &args![file]).bool();
    if !usable {
        let file = e.mem.u32(this_addr + 0x108);
        if file != 0 {
            e.vcall(file, 0, &args![1u32]);
        }
        e.mem.set_u32(this_addr + 0x108, 0);
    }
    this
}

// Typed from 00831de0
pub fn fn_00831de0(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0083_1e00, &args![this.addr() + 0x14]).bool()
}

// Typed from 0082fec0
#[allow(clippy::cast_possible_truncation)] // Each float the exe stores is rounded here too.
pub fn fn_0082fec0(e: &mut Engine, kind: i32, attenuation: f32) -> f32 {
    let base = if kind == 8 {
        let p = e.call(0x0040_3e20, &args![0x011d_d084u32]).u32();
        quiet(e.mem.f32(p))
    } else if kind == 7 {
        let audio = e.call(AUDIO_INSTANCE, &[]).u32();
        e.call(0x00ad_7ae0, &args![audio]).f64() as f32
    } else {
        let audio = e.call(AUDIO_INSTANCE, &[]).u32();
        e.call(0x00ad_7ab0, &args![audio]).f64() as f32
    };
    let level = typed_call!(FAMILY, 0x0082_ffd0, fn_0082ffd0(e, base)) as f64;
    let two_thousand: f64 = e.global(0x0107_3490);
    let hundred: f64 = e.global(0x0101_7a40);
    let mut decibels = (level * two_thousand + attenuation as f64 * hundred) as f32;
    if (decibels as f64) < e.global::<f64>(0x0102_d268) {
        decibels = global_float(e, 0x0107_cc20);
    } else if decibels as f64 > e.global::<f64>(0x0101_2060) {
        decibels = 0.0;
    }
    let exponent = (decibels as f64 / two_thousand) as f32;
    let ten = global_float(e, 0x0101_7b78);
    let factor = e.call(0x004d_d130, &args![ten, quiet(exponent)]).f64() as f32;
    let audio = e.call(AUDIO_INSTANCE, &[]).u32();
    let master = e.call(0x00ad_79f0, &args![audio]).f64();
    let mut volume = (master * factor as f64) as f32;
    if (volume as f64) < e.global::<f64>(0x0103_2980) {
        volume = global_float(e, 0x0101_41cc);
    } else if volume as f64 > hundred {
        volume = global_float(e, 0x0101_6410);
    }
    volume
}

/// `008304f0`'s work for the channel last opened (`stopped`) and the other one (`kept`).
fn stop_channel(e: &mut Engine, stopped: &Channel, kept: &Channel) {
    let flags = global_byte(e, stopped.flags) | 2;
    e.set_global(stopped.flags, flags);
    let kind: i32 = e.global(stopped.kind);
    let attenuation = global_float(e, stopped.attenuation);
    let volume = typed_call!(FAMILY, 0x0082_fec0, fn_0082fec0(e, kind, attenuation));
    e.set_global(stopped.volume, volume);
    e.set_global(stopped.synch_start, 0u32);
    e.set_global(stopped.fade_time, 0u32);
    e.set_global(stopped.fade_end, 0u32);
    e.set_global(stopped.current_position, 0u32);
    let flags = global_byte(e, kept.flags) | 1;
    e.set_global(kept.flags, flags);
}

// Typed from 008304f0
pub fn fn_008304f0(e: &mut Engine) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    if e.global::<u32>(NEXT_CHANNEL) == 0 {
        stop_channel(e, &CHANNEL_B, &CHANNEL_A);
    } else {
        stop_channel(e, &CHANNEL_A, &CHANNEL_B);
    }
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

// Typed from 00831e20
pub fn fn_00831e20(e: &mut Engine, this: Ptr, stream: Ptr, media_type: Ptr, result: Ptr) -> Ptr {
    let this_addr = this.addr();
    e.call(0x009f_ddf0, &args![this, 0u32, 0u32, stream, result]);
    e.mem.set_u32(this_addr, 0x0107_cdac);
    e.mem.set_u32(this_addr + 0xc, 0x0107_cd6c);
    e.mem.set_u32(this_addr + 0x10, 0x0107_cd54);
    e.call(0x009f_9d30, &args![this_addr + 0x1a0, media_type]);
    this
}

// Typed from 0082fb70
pub fn fn_0082fb70(e: &mut Engine) {
    let event: u32 = e.global(UPDATE_EVENT);
    e.call(SET_EVENT, &args![event]);
    if global_byte(e, MEDIA_HOLD_BYTE) != 0 {
        return;
    }
    if typed_call!(
        FAMILY,
        0x0083_0750,
        fallout_audio_media_media_is_playing(e, 6i32, true)
    ) || typed_call!(
        FAMILY,
        0x0083_0750,
        fallout_audio_media_media_is_playing(e, 8i32, true)
    ) {
        if e.global::<u32>(MUSIC_RESET) != 0 {
            e.set_global(MUSIC_RESET, 0u32);
        }
        return;
    }
    let current_kind: u32 = if e.global::<u32>(NEXT_CHANNEL) == 0 {
        e.global(CHANNEL_B.kind)
    } else {
        e.global(CHANNEL_A.kind)
    };
    let now = audio_clock(e);
    let combat_manager: u32 = e.global(0x011f_1958);
    let in_combat = if combat_manager == 0 {
        0u8
    } else {
        e.call(0x0099_2d90, &args![combat_manager]).u8()
    };
    if e.call(0x0070_27b0, &args![0x3efu32]).bool() {
        return;
    }
    let media_object: u32 = e.global(CURRENT_MEDIA_OBJECT);
    if media_object != 0 {
        let media_object: u32 = e.global(CURRENT_MEDIA_OBJECT);
        if media_object == 0 {
            return;
        }
        if e.call(
            0x0059_7990,
            &args![media_object, now, in_combat as u32, 0u32],
        )
        .bool()
        {
            return;
        }
    }
    if e.global::<u32>(CURRENT_MEDIA_OBJECT) != 0 {
        e.set_global(CURRENT_MEDIA_OBJECT, 0u32);
    }

    let player: u32 = e.global(0x011d_ea3c);
    let mut player_branch = player == 0;
    if !player_branch {
        let first = e.call(0x0096_98a0, &args![player]).u32();
        if first != 0 {
            let player: u32 = e.global(0x011d_ea3c);
            let second = e.call(0x0096_98a0, &args![player]).u32();
            if e.call(0x0059_5600, &args![second, in_combat as u32]).bool() {
                player_branch = true;
            }
        }
    }

    if !player_branch {
        e.set_global(MUSIC_RESET, 0u32);
        let process: u32 = e.global(0x011d_cfb4);
        if process == 0 || e.call(0x0067_33e0, &args![process]).u32() == 0 {
            return;
        }
        if typed_call!(
            FAMILY,
            0x0083_0750,
            fallout_audio_media_media_is_playing(e, 2i32, true)
        ) {
            typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 1000u32, 2i32));
        }
        if typed_call!(
            FAMILY,
            0x0083_0750,
            fallout_audio_media_media_is_playing(e, 3i32, true)
        ) {
            typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 1000u32, 3i32));
        }
        let process: u32 = e.global(0x011d_cfb4);
        let location = e.call(0x0067_33e0, &args![process]).u32();
        let override_object: u32 = e.global(REGION_MEDIA_OVERRIDE);
        let region = if override_object != 0 {
            override_object
        } else {
            let list = e.call(0x0096_11e0, &args![location]).u32();
            e.call(0x004f_35b0, &args![list, 7u32]).u32()
        };
        if region == 0 {
            return;
        }
        if in_combat != 0 && e.global::<u32>(CURRENT_MEDIA_OBJECT) == 0 {
            let object = e.vcall(region, 0x34, &[]).u32();
            e.set_global(CURRENT_MEDIA_OBJECT, object);
            if e.global::<u32>(CURRENT_MEDIA_OBJECT) != 0 {
                let object: u32 = e.global(CURRENT_MEDIA_OBJECT);
                e.call(0x0059_5cb0, &args![object]);
            }
        }
        if e.global::<u32>(CURRENT_MEDIA_OBJECT) != 0 {
            let object: u32 = e.global(CURRENT_MEDIA_OBJECT);
            if object == 0 {
                return;
            }
            if e.call(0x0059_7990, &args![object, now, in_combat as u32, 0u32])
                .bool()
            {
                return;
            }
        }
        e.set_global(CURRENT_MEDIA_OBJECT, 0u32);
        if e.vcall(region, 0x30, &[]).u32() != 0 && current_kind == 0 {
            let object = e.vcall(region, 0x30, &[]).u32();
            e.call(0x0059_7990, &args![object, now, 0u32, 0u32]);
        }
        return;
    }

    let player: u32 = e.global(0x011d_ea3c);
    if player == 0 {
        return;
    }
    if e.vcall(player, 0x22c, &args![0u32]).bool() {
        typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 1000u32, 0i32));
    } else if typed_call!(
        FAMILY,
        0x0083_0750,
        fallout_audio_media_media_is_playing(e, 0i32, true)
    ) && !typed_call!(FAMILY, 0x0083_0ad0, fn_00830ad0(e))
        && e.global::<u32>(MUSIC_RESET) == 0
    {
        typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 5000u32, 4i32));
        typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 5000u32, 5i32));
        typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 5000u32, 2i32));
        typed_call!(FAMILY, 0x0083_0680, fn_00830680(e, 5000u32, 3i32));
    }
}

// Typed from 008300c0
#[allow(clippy::too_many_arguments)]
pub fn fn_008300c0(
    e: &mut Engine,
    kind: i32,
    file_name: Ptr,
    fade_time: u32,
    looping: u8,
    force: u8,
    attenuation: f32,
    synch_time: u32,
) {
    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    if kind == 9 {
        typed_call!(FAMILY, 0x0082_fa30, fallout_audio_media_media_clear(e));
        typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
        return;
    }
    if kind != 8 && global_byte(e, OPEN_BLOCKED_BYTE) != 0 {
        typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
        return;
    }
    if file_name.is_null() || e.mem.i8(file_name.addr()) == 0 {
        typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
        return;
    }
    if force == 0 {
        let next: u32 = e.global(NEXT_CHANNEL);
        let refused = (kind < e.global::<i32>(CHANNEL_A.kind) && next == 1)
            || (kind < e.global::<i32>(CHANNEL_B.kind) && next == 0);
        if refused {
            e.call(LOG, &args![0x0107_cc54u32]);
            typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
            return;
        }
    }
    let exists = e.with_stack(0x15c, |e, file| {
        e.call(0x00b0_0260, &args![file, file_name, 0u32, 0x4000u32, 0u32]);
        let exists = e.call(0x00af_fc60, &args![file]).bool();
        if !exists {
            e.call(LOG, &args![0x0107_cc24u32, file_name]);
            typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
        }
        e.call(0x00af_f240, &args![file]);
        exists
    });
    if !exists {
        return;
    }
    let now = audio_clock(e);
    let flags: u8 = if looping != 0 { 0x30 } else { 0x10 };
    let (opened, other, next_after) = if e.global::<u32>(NEXT_CHANNEL) == 0 {
        (&CHANNEL_A, &CHANNEL_B, 1u32)
    } else {
        (&CHANNEL_B, &CHANNEL_A, 0u32)
    };
    e.set_global(opened.volume, 0.0f32);
    e.set_global(opened.fade_start_volume, 0.0f32);
    let target = typed_call!(
        FAMILY,
        0x0082_fec0,
        fn_0082fec0(e, kind, quiet(attenuation))
    );
    e.set_global(opened.fade_end_volume, target);
    e.set_global(opened.attenuation, quiet(attenuation));
    e.set_global(opened.flags, flags);
    e.call(STRCPY_S, &args![opened.file_name, 0x104u32, file_name]);
    e.set_global(opened.kind, kind);
    e.set_global(opened.synch_start, synch_time);
    e.set_global(opened.fade_time, fade_time);
    let fade_end = now.wrapping_add(e.global::<u32>(opened.fade_time));
    e.set_global(opened.fade_end, fade_end);
    e.set_global(opened.last_update, 0u32);
    let id: u32 = e.global(NEXT_MEDIA_ID);
    e.set_global(opened.id, id);
    let id: u32 = e.global(NEXT_MEDIA_ID);
    e.set_global(THREAD_INFO, id);
    let id: u32 = e.global(NEXT_MEDIA_ID);
    e.set_global(NEXT_MEDIA_ID, id.wrapping_add(1));
    let next: u32 = e.global(NEXT_CHANNEL);
    e.set_global(THREAD_INFO_CHANNEL, next);
    let thread = next
        .wrapping_mul(0x4c)
        .wrapping_add(e.global::<u32>(THREADS));
    e.call(FAM_THREAD_START, &args![thread, THREAD_INFO]);
    e.set_global(NEXT_CHANNEL, next_after);
    let other_flags = global_byte(e, other.flags) | 0x18;
    e.set_global(other.flags, other_flags);
    let other_volume = global_float(e, other.volume);
    e.set_global(other.fade_start_volume, other_volume);
    e.set_global(other.fade_end_volume, 0.0f32);
    let time: u32 = e.global(opened.fade_time);
    e.set_global(other.fade_time, time);
    let end: u32 = e.global(opened.fade_end);
    e.set_global(other.fade_end, end);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
}

/// `00830b30`'s stack frame: the locals it passes by address, as offsets below its frame pointer.
mod frame {
    /// Bytes reserved below the frame pointer.
    pub const SIZE: u32 = 0x2b0;
    /// The file name (`char[260]`).
    pub const FILE_NAME: u32 = 0x154;
    /// The media type the reader is built with (majortype, subtype, ...).
    pub const MEDIA_TYPE: u32 = 0x1d4;
    /// The result word the reader constructor gets.
    pub const RESULT: u32 = 0x1d8;
    /// Filter graph (IID `{56a8689f-...}`).
    pub const GRAPH: u32 = 0x188;
    /// Graph builder (IID `{56a868a9-...}`).
    pub const BUILDER: u32 = 0x164;
    /// Basic audio (IID `{56a868b3-...}`).
    pub const AUDIO: u32 = 0x3c;
    /// Media control (IID `{56a868b1-...}`).
    pub const CONTROL: u32 = 0x16c;
    /// Media position (IID `{56a868b2-...}`).
    pub const POSITION: u32 = 0x18;
    /// Media events (IID `{56a868b6-...}`).
    pub const EVENTS: u32 = 0x24;
    /// The `double` seconds the position calls write.
    pub const SECONDS: u32 = 0x34;
    /// Event code and its two parameters.
    pub const EVENT_CODE: u32 = 0x1ec;
    pub const EVENT_PARAM_1: u32 = 0x1e0;
    pub const EVENT_PARAM_2: u32 = 0x1e8;
}

/// What `00830b30` copies from its channel under the lock each round.
#[derive(Default)]
struct ChannelView {
    fade_start: f32,
    attenuation: f32,
    flags: u8,
    kind: i32,
    synch_start: u32,
    fade_time: u32,
    fade_end: u32,
}

/// Publishes the thread's volume, clock and positions to its channel and reads the channel's
/// settings back (both channels: 0 = A, else B).
#[allow(clippy::too_many_arguments)]
fn exchange_channel(
    e: &mut Engine,
    channel: u32,
    volume: f32,
    now: u32,
    position: u32,
    duration: u32,
    sub_duration: u32,
) -> ChannelView {
    let c = if channel == 0 { &CHANNEL_A } else { &CHANNEL_B };
    e.set_global(c.volume, quiet(volume));
    e.set_global(c.last_update, now);
    e.set_global(c.current_position, position);
    e.set_global(c.duration, duration);
    e.set_global(c.sub_duration, sub_duration);
    ChannelView {
        fade_start: global_float(e, c.fade_start_volume),
        attenuation: global_float(e, c.attenuation),
        flags: global_byte(e, c.flags),
        kind: e.global(c.kind),
        synch_start: e.global(c.synch_start),
        fade_time: e.global(c.fade_time),
        fade_end: e.global(c.fade_end),
    }
}

/// Calls the media position's `get_Duration` (slot 0x1C) or `get_CurrentPosition` (slot 0x24) and
/// converts the seconds to ms; 0 when the graph or the position interface is missing.
fn position_ms(e: &mut Engine, ebp: u32, slot: u32) -> u32 {
    let graph = e.mem.u32(ebp - frame::GRAPH);
    let position = e.mem.u32(ebp - frame::POSITION);
    if graph == 0 || position == 0 {
        return 0;
    }
    e.vcall(position, slot, &args![ebp - frame::SECONDS]);
    let seconds = e.mem.f64(ebp - frame::SECONDS);
    let thousand: f64 = e.global(0x0101_7b70);
    milliseconds(seconds, thousand)
}

/// `seconds * 1000.0` converted with `FISTP qword` under truncation, low word kept: the x87
/// "integer indefinite" (low word 0) for NaN and values outside the 64-bit range.
fn milliseconds(seconds: f64, thousand: f64) -> u32 {
    let value = seconds * thousand;
    if value.is_nan()
        || value >= 9_223_372_036_854_775_808.0
        || value < -9_223_372_036_854_775_808.0
    {
        0
    } else {
        let [a, b, c, d, ..] = fistp_chop64(value).to_le_bytes();
        u32::from_le_bytes([a, b, c, d])
    }
}

/// A COM call's `HRESULT` failed (negative).
fn failed(result: u32) -> bool {
    (result as i32) < 0
}

/// A channel is no longer the one the thread at `channel` with `id` plays: another file took its
/// place or its stop bit (0x01) is set.
fn thread_should_stop(e: &Engine, channel: u32, id: u32) -> bool {
    (channel == 0
        && (id != e.global::<u32>(CHANNEL_A.id) || global_byte(e, CHANNEL_A.flags) & 1 != 0))
        || (channel == 1
            && (id != e.global::<u32>(CHANNEL_B.id) || global_byte(e, CHANNEL_B.flags) & 1 != 0))
}

/// Copies 16 bytes (a GUID) from `.rdata` into game memory, as four words.
fn copy_guid(e: &mut Engine, to: u32, from: u32) {
    for i in 0..4 {
        let word: u32 = e.global(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 00830b30
pub fn fallout_audio_media_thread_proc(e: &mut Engine, info: Ptr) -> u32 {
    e.with_stack(frame::SIZE, |e, block| {
        thread_proc_body(e, info, block.addr() + frame::SIZE)
    })
}

#[allow(clippy::cast_possible_truncation)] // Each float the exe stores is rounded here too.
fn thread_proc_body(e: &mut Engine, info: Ptr, ebp: u32) -> u32 {
    let channel = e.mem.u32(info.addr() + 4);
    let id = e.mem.u32(info.addr());
    let mut playing = true;
    let mut volume = 0.0f32;
    let mut position = 0u32;
    let mut duration = 0u32;

    let setting = e.call(0x0043_d4d0, &args![0x011d_cfd4u32]).u32();
    let base = e.mem.u32(setting);
    let tolerance = e
        .call(0x0064_7b70, &args![0x1f4u32, base.wrapping_add(0x1f4)])
        .u32();

    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    let count: u32 = e.global(THREAD_COUNT);
    e.set_global(THREAD_COUNT, count.wrapping_add(1));
    if thread_should_stop(e, channel, id) {
        playing = false;
    }
    let mut now = audio_clock(e);
    exchange_channel(e, channel, volume, now, position, duration, 0);
    let source = if channel == 0 {
        CHANNEL_A.file_name
    } else {
        CHANNEL_B.file_name
    };
    e.call(STRCPY_S, &args![ebp - frame::FILE_NAME, 0x104u32, source]);
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));

    for slot in [
        frame::GRAPH,
        frame::BUILDER,
        frame::AUDIO,
        frame::POSITION,
        frame::EVENTS,
        frame::CONTROL,
    ] {
        e.mem.set_u32(ebp - slot, 0);
    }
    let mut reader = 0u32;
    e.mem.set_f64(ebp - frame::SECONDS, 0.0);

    let block = e.call(ALLOCATE, &args![0x138u32]).u32();
    let stream = if block != 0 {
        typed_call!(
            FAMILY,
            0x0082_f010,
            fn_0082f010(e, Ptr::new(block), Ptr::new(ebp - frame::FILE_NAME))
        )
        .addr()
    } else {
        0
    };
    if !e.call(0x0040_4d30, &args![stream]).bool() {
        e.call(LOG, &args![0x0107_cd2cu32]);
        playing = false;
    } else {
        e.mem.set_u32(ebp - frame::RESULT, 0);
        let media_type = ebp - frame::MEDIA_TYPE;
        e.call(0x009f_9c70, &args![media_type]);
        copy_guid(e, media_type, 0x0107_cae8);
        if e.call(0x0048_12f0, &args![ebp - frame::FILE_NAME, 0x0103_3ad8u32])
            .u32()
            != 0
        {
            copy_guid(e, media_type + 0x10, 0x0107_caf8);
        } else {
            playing = false;
            e.call(LOG, &args![0x0107_cd04u32, ebp - frame::FILE_NAME]);
        }
        if playing {
            let block = e.call(ALLOCATE, &args![0x1e8u32]).u32();
            reader = if block != 0 {
                typed_call!(
                    FAMILY,
                    0x0083_1e20,
                    fn_00831e20(
                        e,
                        Ptr::new(block),
                        Ptr::new(stream),
                        Ptr::new(media_type),
                        Ptr::new(ebp - frame::RESULT),
                    )
                )
                .addr()
            } else {
                0
            };
            e.vcall(reader.wrapping_add(0xc), 4, &[]);
            e.call(CO_INITIALIZE_EX, &args![0u32, 0u32]);
            let result = e
                .call(
                    CO_CREATE_INSTANCE,
                    &args![
                        0x0107_cb18u32,
                        0u32,
                        1u32,
                        0x0109_3c0cu32,
                        ebp - frame::GRAPH
                    ],
                )
                .u32();
            e.mem.set_u32(ebp - frame::RESULT, result);
            if failed(result) {
                playing = false;
            }
            let filter = if reader != 0 { reader + 0xc } else { 0 };
            let graph = e.mem.u32(ebp - frame::GRAPH);
            let result = e.vcall(graph, 0xc, &args![filter, 0u32]).u32();
            if failed(result) {
                playing = false;
            }
            let graph = e.mem.u32(ebp - frame::GRAPH);
            let result = e
                .vcall(graph, 0, &args![0x0109_3b5cu32, ebp - frame::BUILDER])
                .u32();
            if failed(result) {
                playing = false;
            }
            let pin = e.vcall(reader, 0x1c, &args![0u32]).u32();
            let pin = if pin != 0 { pin + 0xc } else { 0 };
            let builder = e.mem.u32(ebp - frame::BUILDER);
            if failed(e.vcall(builder, 0x30, &args![pin]).u32()) {
                playing = false;
            }
            for (object, iid, out) in [
                (frame::BUILDER, 0x0107_cad8u32, frame::AUDIO),
                (frame::GRAPH, 0x0107_caa8, frame::CONTROL),
                (frame::BUILDER, 0x0107_cac8, frame::POSITION),
                (frame::BUILDER, 0x0107_cab8, frame::EVENTS),
            ] {
                let this = e.mem.u32(ebp - object);
                let result = e.vcall(this, 0, &args![iid, ebp - out]).u32();
                e.mem.set_u32(ebp - frame::RESULT, result);
                if failed(result) {
                    playing = false;
                }
            }
        }
        e.call(0x009f_9c60, &args![media_type]);
    }

    let sub_duration = position_ms(e, ebp, 0x1c);

    let thousand: f64 = e.global(0x0101_7b70);
    while playing {
        let event: u32 = e.global(UPDATE_EVENT);
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![event, 100u32]);
        typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
        now = audio_clock(e);
        position = position_ms(e, ebp, 0x24);
        duration = position_ms(e, ebp, 0x1c);
        let view = exchange_channel(e, channel, volume, now, position, duration, sub_duration);
        typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));

        let target = if view.flags & 8 != 0 {
            0.0f32
        } else {
            typed_call!(
                FAMILY,
                0x0082_fec0,
                fn_0082fec0(e, view.kind, view.attenuation)
            )
        };
        if view.flags & 0x10 != 0 && now < view.fade_end {
            let remaining = if view.fade_time > 0 {
                (view.fade_end as f64 - now as f64) / view.fade_time as f64
            } else {
                0.0
            };
            let mut fraction = remaining as f32;
            fraction = if (fraction as f64) < e.global::<f64>(0x0101_2070) {
                fraction
            } else {
                1.0
            };
            fraction = if fraction as f64 > e.global::<f64>(0x0101_2060) {
                fraction
            } else {
                0.0
            };
            volume = if view.flags & 8 != 0 {
                (fraction as f64 * view.fade_start as f64) as f32
            } else {
                ((1.0 - fraction as f64) * (target as f64 - view.fade_start as f64)
                    + view.fade_start as f64) as f32
            };
        } else {
            let step: f64 = e.global(0x0103_c7c8);
            if target < volume {
                volume = (volume as f64 - step) as f32;
                volume = if target < volume { volume } else { target };
            } else if target > volume {
                volume = (volume as f64 + step) as f32;
                volume = if target > volume { volume } else { target };
            }
        }
        if view.flags & 8 != 0 && (volume as f64) < e.global::<f64>(0x0101_6408) {
            playing = false;
        }

        let audio = e.mem.u32(ebp - frame::AUDIO);
        if audio != 0 {
            let level = if (volume as f64) < e.global::<f64>(0x0103_2980) {
                0xffff_d8f0u32
            } else {
                let decibels = typed_call!(FAMILY, 0x0082_ffd0, fn_0082ffd0(e, volume)) as f64
                    * e.global::<f64>(0x0107_3490);
                e.call(FTOL, &args![decibels]).u32()
            };
            e.vcall(audio, 0x1c, &args![level]);
        }

        if view.synch_start != 0 {
            let current = position_ms(e, ebp, 0x24);
            let clock = audio_clock(e);
            let mut expected = clock.wrapping_sub(view.synch_start);
            while expected > duration {
                expected -= duration;
            }
            if clock < view.synch_start {
                expected = 0;
                e.call(LOG, &args![0x0107_ccc0u32, clock, view.synch_start]);
            }
            let difference = current.abs_diff(expected);
            let fits = i32::try_from(difference).map_or(true, |d| d < 80000);
            if difference > tolerance && (fits || current == 0) {
                e.call(LOG, &args![0x0107_cc8cu32, difference, expected, current]);
                expected = expected.wrapping_add(50);
                let graph = e.mem.u32(ebp - frame::GRAPH);
                let position_object = e.mem.u32(ebp - frame::POSITION);
                if graph != 0 && position_object != 0 {
                    let seconds = expected as f64 / thousand;
                    e.vcall(position_object, 0x20, &args![seconds]);
                }
            }
        }

        let builder = e.mem.u32(ebp - frame::BUILDER);
        let control = e.mem.u32(ebp - frame::CONTROL);
        let position_object = e.mem.u32(ebp - frame::POSITION);
        if view.flags & 2 != 0 {
            if builder != 0 && control != 0 {
                e.vcall(control, 0x24, &[]);
            }
        } else {
            let pause = view.flags & 4 != 0 || global_byte(e, PAUSE_BYTE) != 0 || {
                let audio = e.call(AUDIO_INSTANCE, &[]).u32();
                typed_call!(FAMILY, 0x0083_1de0, fn_00831de0(e, Ptr::new(audio)))
            };
            if pause {
                if builder != 0 && control != 0 {
                    e.vcall(control, 0x20, &[]);
                }
            } else if position_object != 0 && control != 0 {
                e.vcall(control, 0x1c, &[]);
            }
        }

        let events = e.mem.u32(ebp - frame::EVENTS);
        if events == 0 {
            playing = false;
        } else {
            loop {
                let events = e.mem.u32(ebp - frame::EVENTS);
                let result = e
                    .vcall(
                        events,
                        0x20,
                        &args![
                            ebp - frame::EVENT_CODE,
                            ebp - frame::EVENT_PARAM_1,
                            ebp - frame::EVENT_PARAM_2,
                            0u32
                        ],
                    )
                    .u32();
                if failed(result) {
                    break;
                }
                let code = e.mem.i32(ebp - frame::EVENT_CODE);
                if code > 0 && code <= 3 {
                    let first_param = e.mem.u32(ebp - frame::EVENT_PARAM_1);
                    let second_param = e.mem.u32(ebp - frame::EVENT_PARAM_2);
                    e.vcall(events, 0x30, &args![code, first_param, second_param]);
                    if view.flags & 0x20 != 0 {
                        let builder = e.mem.u32(ebp - frame::BUILDER);
                        let control = e.mem.u32(ebp - frame::CONTROL);
                        if builder != 0 && control != 0 {
                            e.vcall(control, 0x24, &[]);
                        }
                        let graph = e.mem.u32(ebp - frame::GRAPH);
                        let position_object = e.mem.u32(ebp - frame::POSITION);
                        if graph != 0 && position_object != 0 {
                            e.vcall(position_object, 0x20, &args![0.0f64]);
                        }
                        let position_object = e.mem.u32(ebp - frame::POSITION);
                        let control = e.mem.u32(ebp - frame::CONTROL);
                        if view.flags & 2 == 0 && position_object != 0 && control != 0 {
                            e.vcall(control, 0x1c, &[]);
                        }
                    } else {
                        playing = false;
                    }
                }
                let code = e.mem.u32(ebp - frame::EVENT_CODE);
                let first_param = e.mem.u32(ebp - frame::EVENT_PARAM_1);
                let second_param = e.mem.u32(ebp - frame::EVENT_PARAM_2);
                let events = e.mem.u32(ebp - frame::EVENTS);
                e.vcall(events, 0x30, &args![code, first_param, second_param]);
            }
        }

        typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
        if thread_should_stop(e, channel, id) {
            playing = false;
        }
        typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));
    }

    typed_call!(FAMILY, 0x0083_0470, fn_00830470(e));
    if channel == 0 && id == e.global::<u32>(CHANNEL_A.id) {
        clear_channel(e, &CHANNEL_A, &channel_words(&CHANNEL_A));
    } else if channel == 1 && id == e.global::<u32>(CHANNEL_B.id) {
        clear_channel(e, &CHANNEL_B, &channel_words(&CHANNEL_B));
    }
    let count: u32 = e.global(THREAD_COUNT);
    e.set_global(THREAD_COUNT, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x0083_0490, fn_00830490(e));

    for slot in [
        frame::EVENTS,
        frame::POSITION,
        frame::CONTROL,
        frame::AUDIO,
        frame::BUILDER,
        frame::GRAPH,
    ] {
        let object = e.mem.u32(ebp - slot);
        if object != 0 {
            e.vcall(object, 8, &[]);
            e.mem.set_u32(ebp - slot, 0);
        }
    }
    if reader != 0 {
        e.vcall(reader + 0xc, 8, &[]);
    }
    if stream != 0 {
        e.vcall(stream, 0, &args![1u32]);
    }
    0
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0083_0470, fn_00830470()),
        entry!(0x0083_0490, fn_00830490()),
        entry!(0x0083_04a0, fallout_audio_media_media_close()),
        entry!(0x0083_04c0, fn_008304c0()),
        entry!(0x0083_05e0, fallout_audio_media_media_pause()),
        entry!(0x0083_0610, fallout_audio_media_media_un_pause()),
        entry!(0x0083_0640, fn_00830640()),
        entry!(0x0083_0660, fn_00830660()),
        entry!(0x0083_0750, fallout_audio_media_media_is_playing(i32, bool) -> bool),
        entry!(0x0083_08c0, fn_008308c0(i32) -> u32),
        entry!(0x0083_0970, fn_00830970(i32) -> u32),
        entry!(0x0083_0a20, fn_00830a20(i32) -> u32),
        entry!(0x0083_0ad0, fn_00830ad0() -> bool),
        entry!(0x0082_fa30, fallout_audio_media_media_clear()),
        entry!(0x0082_f790, fam_thread_wait(Ptr) -> u32),
        entry!(0x0082_f9c0, fn_0082f9c0()),
        entry!(0x0083_0050, fn_00830050(Ptr) -> bool),
        entry!(0x0083_0080, fn_00830080(Ptr) -> f32),
        entry!(0x0082_f010, fn_0082f010(Ptr, Ptr) -> Ptr),
        entry!(0x0082_f6c0, fn_0082f6c0(Ptr)),
        entry!(0x0082_ffd0, fn_0082ffd0(f32) -> f32),
        entry!(0x0082_fff0, fn_0082fff0(f32) -> f32),
        entry!(0x0083_0010, fn_00830010(Ptr)),
        entry!(0x0082_f830, fallout_audio_media_startup()),
        entry!(0x0083_0680, fn_00830680(u32, i32)),
        entry!(0x0082_f7b0, fam_thread_thread_proc(Ptr) -> u32),
        entry!(0x0082_f950, fam_thread_vector_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x0082_fb70, fn_0082fb70()),
        entry!(0x0082_fec0, fn_0082fec0(i32, f32) -> f32),
        entry!(0x0083_00c0, fn_008300c0(i32, Ptr, u32, u8, u8, f32, u32)),
        entry!(0x0083_04f0, fn_008304f0()),
        entry!(0x0083_0b30, fallout_audio_media_thread_proc(Ptr) -> u32),
        entry!(0x0083_1de0, fn_00831de0(Ptr) -> bool),
        entry!(0x0083_1e20, fn_00831e20(Ptr, Ptr, Ptr, Ptr) -> Ptr),
    ]
}
