//! `BSWin32GameSound` (RTTI `.?AVBSWin32GameSound@@`, vtable `010a3bf4`): the PC class over
//! `BSGameSound` (Xbox PDB; its first 0x198 bytes), with the `IDirectSound8`, its buffers and the
//! streaming state after them. Translated from
//! `crates/engine-fallout-unplaced-b/src/units/unplaced/run_00aeabf0.rs`, whose comments say
//! where each PC-only field was read.

use super::FAMILY;
use crate::native::{float_precision, round_to_24_bits, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp_chop, fistp_chop64, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The audio manager (`BSAudioManager *`) whose `+0x38` is the `IDirectSound8`.
const AUDIO_MANAGER: u32 = 0x011f_6d98;
/// `memset` / `memcpy` (CRT, `cdecl`).
const MEMSET: u32 = 0x00ec_61c0;
const MEMCPY: u32 = 0x00ec_44d0;
/// `BSGameSound`'s 3D tests (`bsgamesound.cpp`).
const IS_3D: u32 = 0x00ae_9cf0;
const IS_3D_OTHER: u32 = 0x00ae_9d10;
/// `rand` (CRT).
const RAND: u32 = 0x00ec_adb8;
/// `BSGameSound`'s after-play step.
const AFTER_PLAY: u32 = 0x00ae_9af0;
/// `BSAudioManager::QInstance` and the manager's volume scale for a sound type.
const MANAGER_INSTANCE: u32 = 0x00ad_9060;
const MANAGER_SCALE: u32 = 0x00ad_ac30;
/// `log10` and `_ftol2` (CRT).
const LOG10: u32 = 0x00ec_bc80;
const FTOL2: u32 = 0x00ec_62c0;
/// The `double` constants the volume reads: 0, 1, 100, the minimum volume, the decibel scale
/// (`log10` to hundredths) and the reverb scale; and the `float` floor a quiet sound gets.
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
const HUNDRED: u32 = 0x0101_7a40;
const MINIMUM: u32 = 0x0101_dae8;
const DECIBEL_SCALE: u32 = 0x0107_3490;
const REVERB_SCALE: u32 = 0x0102_d268;
const FLOOR: u32 = 0x0107_18c0;
/// The game's message printer (`cdecl`, variable arguments) and the seek warning it prints.
const PRINT: u32 = 0x005b_5e40;
const SEEK_WARNING: u32 = 0x010a_3e70;
/// `1000.0` (`double`).
const THOUSAND: u32 = 0x0101_7b70;
/// The attenuation curve's scale (`-2000.0`) and the level of a zero point (`5000.0`), `double`s.
const CURVE_SCALE: u32 = 0x010a_3e68;
const CURVE_ZERO: u32 = 0x010a_3e60;
/// The default distances (`float`s): the far one (`1e9`) the 3D buffer gets, and the near one.
const FAR_DISTANCE: u32 = 0x010a_3dcc;
const NEAR_DISTANCE: u32 = 0x010a_3e58;
/// DirectSound's quietest volume (`DSBVOLUME_MIN`), in hundredths of a decibel.
const SILENT: i32 = -10000;
/// `E_FAIL`.
const E_FAIL: u32 = 0x8000_4005;

// `BSGameSound` fields (Xbox PDB names, PC offsets).
const SOUND_TYPE_FLAGS: u32 = 0x08;
const STATE_FLAGS: u32 = 0x10;
const STATIC_ATTENUATION: u32 = 0x18;
const REVERB_ATTENUATION: u32 = 0x1a;
const SYSTEM_ATTENUATION: u32 = 0x1c;
const DISTANCE_ATTENUATION: u32 = 0x1e;
const FADER_ATTENUATION: u32 = 0x20;
const CURRENT_VOLUME: u32 = 0x24;
const DURATION: u32 = 0x14;
const MAX_DISTANCE: u32 = 0x13c;
const MIN_DISTANCE: u32 = 0x140;
const SOUND_SIZE: u32 = 0x14c;
const MOD_SAMPLES_PER_SECOND: u32 = 0x15a;

// `BSWin32GameSound`'s own fields.
/// The `IDirectSound8` the sound was made with.
const DIRECT_SOUND: u32 = 0x198;
/// The sound's `IDirectSoundBuffer8`.
const BUFFER: u32 = 0x19c;
/// A second `IDirectSoundBuffer` played and stopped along with the first.
const SECOND_BUFFER: u32 = 0x1a0;
/// The `IDirectSound3DBuffer`.
const BUFFER_3D: u32 = 0x1d4;
/// Five attenuation-curve levels (`i16`, `+0x20c` to `+0x214`).
const ATTENUATION_CURVE: u32 = 0x20c;
/// The emitter position (`NiPoint3`) and whether it was set (a byte).
const POSITION: u32 = 0x218;
const POSITION_SET: u32 = 0x224;
/// The sample data's size in bytes (the buffer's length).
const DATA_BYTES: u32 = 0x1dc;
/// The streaming state: its state number (`+0`), the bytes queued (`+4`), the stream's length
/// (`+8`) and its two blocks (`+0x18`, `+0x1c`).
const STREAM: u32 = 0x228;

// `IDirectSoundBuffer` slots.
const GET_FORMAT: u32 = 0x14;
const GET_FREQUENCY: u32 = 0x20;
const LOCK: u32 = 0x2c;
const PLAY: u32 = 0x30;
const SET_CURRENT_POSITION: u32 = 0x34;
const STOP: u32 = 0x48;
const SET_VOLUME: u32 = 0x3c;
const SET_FREQUENCY: u32 = 0x44;
// `IDirectSound3DBuffer` slots.
const SET_MAX_DISTANCE: u32 = 0x40;
const SET_MIN_DISTANCE: u32 = 0x44;
const UNLOCK: u32 = 0x4c;

fn field(e: &Engine, this: Ptr, offset: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(offset))
}

fn set_field(e: &mut Engine, this: Ptr, offset: u32, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(offset), value);
}

fn state(e: &Engine, this: Ptr) -> u32 {
    field(e, this, STATE_FLAGS)
}

fn set_state(e: &mut Engine, this: Ptr, value: u32) {
    set_field(e, this, STATE_FLAGS, value);
}

/// `iSoundTypeFlags` bit 0x4000000 or 0x2000000: a streamed sound.
fn is_streaming(e: &Engine, this: Ptr) -> bool {
    field(e, this, SOUND_TYPE_FLAGS) & 0x0600_0000 != 0
}

/// A COM call on the object whose pointer is at `this + offset`.
fn com(e: &mut Engine, this: Ptr, offset: u32, slot: u32, words: &[u32]) -> u32 {
    let object = field(e, this, offset);
    e.vcall(object, slot, words).u32()
}

fn double_at(e: &Engine, address: u32) -> f64 {
    f64::from_bits(e.mem.u64(address))
}

/// `BSGameSound`'s 3D test: either of the two flags.
fn is_3d(e: &mut Engine, this: Ptr) -> bool {
    e.call(IS_3D, &args![this]).bool() || e.call(IS_3D_OTHER, &args![this]).bool()
}

/// Whether the sound has its buffer and its device, the test every buffer call starts with.
fn has_buffer(e: &Engine, this: Ptr) -> bool {
    field(e, this, BUFFER) != 0 && field(e, this, DIRECT_SOUND) != 0
}

// Typed from 00af1ba0
/// Makes sure the sound has its `IDirectSound8` (`+0x198`), taking the audio manager's (`+0x38`)
/// when it has none. Answers whether it has one.
pub fn ensure_device(e: &mut Engine, this: Ptr) -> u8 {
    if field(e, this, DIRECT_SOUND) != 0 {
        return 1;
    }
    let manager = e.mem.u32(AUDIO_MANAGER);
    let device = e.mem.u32(manager.wrapping_add(0x38));
    if device == 0 {
        return 0;
    }
    set_field(e, this, DIRECT_SOUND, device);
    1
}

// Typed from 00af13f0
/// `SetInaudible` (slot `0x14`): bit 0x20000 of `iStateFlags` follows the low byte of
/// `inaudible`.
pub fn set_inaudible(e: &mut Engine, this: Ptr, inaudible: u32) {
    let flags = state(e, this);
    let flags = if inaudible & 0xff != 0 {
        flags | 0x0002_0000
    } else {
        flags & !0x0002_0000
    };
    set_state(e, this, flags);
}

// Typed from 00aefcf0
/// `SetEmitterPosition` (slot `0x4c`, three `float`s): hands them to the slot `0x50` overload,
/// each loaded and stored as a `float` by the x87 (a signalling NaN comes out quiet).
pub fn set_emitter_position(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let words = [x, y, z].map(|v| x87_quiet_bits(v.to_bits()));
    e.vcall(this.addr(), 0x50, &words);
}

// Typed from 00aefd20
/// `GetEmitterPosition` (slot `0x54`): a 3D sound copies its position (`+0x218`) to `result`,
/// any other writes zeros. Returns `result`.
pub fn emitter_position(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let is_3d = e.call(IS_3D, &args![this]).bool() || e.call(IS_3D_OTHER, &args![this]).bool();
    for word in 0..3 {
        let value = if is_3d {
            field(e, this, POSITION + 4 * word)
        } else {
            0
        };
        e.mem.set_u32(result.addr().wrapping_add(4 * word), value);
    }
    result
}

// Typed from 00af1c00
/// Fills `length` bytes of the buffer at `offset`: locks one region (`Lock`), copies
/// `data + source` into it, or zeros when `source` is 0, and unlocks it. A failed lock answers 0.
pub fn fill_buffer(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    offset: u32,
    length: u32,
    source: u32,
) -> u8 {
    e.with_stack(8, |e, locals| {
        let region = locals.addr();
        let region_bytes = region + 4;
        let locked = com(
            e,
            this,
            BUFFER,
            LOCK,
            &[offset, length, region, region_bytes, 0, 0, 0],
        );
        if (locked as i32) < 0 {
            return 0;
        }
        let target = e.mem.u32(region);
        if source != 0 {
            e.call(MEMCPY, &args![target, data.wrapping_add(source), length]);
        } else {
            e.call(MEMSET, &args![target, 0u32, length]);
        }
        let pointer = e.mem.u32(region);
        let bytes = e.mem.u32(region_bytes);
        com(e, this, BUFFER, UNLOCK, &[pointer, bytes, 0, 0]);
        1
    })
}

// Typed from 00aed420
/// `Pause` (slot `0x34`): stops both buffers; on success sets bit 0x40 of `iStateFlags` (paused)
/// and clears 0x20 (playing). Without a buffer or device the answer is `E_FAIL`'s: 0.
pub fn pause(e: &mut Engine, this: Ptr) -> u32 {
    let mut result = E_FAIL;
    if has_buffer(e, this) {
        result = com(e, this, BUFFER, STOP, &[]);
        if field(e, this, SECOND_BUFFER) != 0 {
            com(e, this, SECOND_BUFFER, STOP, &[]);
        }
    }
    let ok = (result as i32) >= 0;
    if ok {
        let flags = state(e, this) | 0x40;
        set_state(e, this, flags & !0x20);
    }
    u32::from(ok)
}

// Typed from 00aed4c0
/// `Stop` (slot `0x38`). A streamed sound with a stream not in state 5 or 6 is parked in state
/// 4, one in state 5 or 6 is left alone; anything else stops both buffers and rewinds them,
/// clearing bit 0x20 of `iStateFlags` on success. Bit 0x40 (paused) is cleared either way.
pub fn stop(e: &mut Engine, this: Ptr) -> u32 {
    let mut result = E_FAIL;
    if has_buffer(e, this) {
        let stream = field(e, this, STREAM);
        if is_streaming(e, this) && stream != 0 {
            let at = e.mem.u32(stream);
            if at != 5 && at != 6 {
                e.mem.set_u32(stream, 4);
            }
        } else {
            result = com(e, this, BUFFER, STOP, &[]);
            com(e, this, BUFFER, SET_CURRENT_POSITION, &[0]);
            if field(e, this, SECOND_BUFFER) != 0 {
                com(e, this, SECOND_BUFFER, STOP, &[]);
                com(e, this, SECOND_BUFFER, SET_CURRENT_POSITION, &[0]);
            }
            if (result as i32) >= 0 {
                let flags = state(e, this);
                set_state(e, this, flags & !0x20);
            }
        }
        if state(e, this) & 0x40 != 0 {
            let flags = state(e, this);
            set_state(e, this, flags & !0x40);
        }
    }
    u32::from((result as i32) >= 0)
}

// Typed from 00aed080
/// `Play` (slot `0x30`, `looping` in its low byte). With a buffer and a device: a sound with type
/// bit 0x10 starts at a random place (`rand() % (size - 1)`) and loops; a streamed one, unless it
/// is paused (slot `0xc`) with its stream in state 5, loops and is refilled from the stream
/// first. Both buffers play, and `BSGameSound`'s after-play step runs. Success sets bit 0x20 of
/// `iStateFlags` (playing) and clears 0x40 (paused); the volume is set again either way (slot
/// `0x3c` with `fCurrentVolume`). Answers whether the play succeeded.
pub fn play(e: &mut Engine, this: Ptr, looping: u32) -> u32 {
    let mut looping = looping & 0xff != 0;
    let mut result = E_FAIL;
    if has_buffer(e, this) {
        if field(e, this, SOUND_TYPE_FLAGS) & 0x10 != 0 {
            looping = true;
            let size = field(e, this, SOUND_SIZE);
            let random = e.call(RAND, &[]).u32();
            com(
                e,
                this,
                BUFFER,
                SET_CURRENT_POSITION,
                &[random % size.wrapping_sub(1)],
            );
        } else if is_streaming(e, this) {
            let paused_in_5 = e.vcall(this.addr(), 0xc, &[]).bool() && {
                let stream = field(e, this, STREAM);
                stream != 0 && e.mem.u32(stream) == 5
            };
            if !paused_in_5 {
                looping = true;
                refill_from_stream(e, this);
            }
        }
        let flags = u32::from(looping);
        result = com(e, this, BUFFER, PLAY, &[0, 0, flags]);
        if field(e, this, SECOND_BUFFER) != 0 {
            com(e, this, SECOND_BUFFER, PLAY, &[0, 0, flags]);
        }
        e.call(AFTER_PLAY, &args![this]);
    }
    if (result as i32) >= 0 {
        let flags = state(e, this) | 0x20;
        set_state(e, this, flags & !0x40);
    }
    let volume = x87_quiet_bits(field(e, this, CURRENT_VOLUME));
    e.vcall(this.addr(), SET_VOLUME, &[volume]);
    u32::from((result as i32) >= 0)
}

/// `Play`'s refill of a streamed sound whose stream has data and is in a state other than 1 and
/// 2: rewinds the buffer and fills it from the stream's first block, all of the buffer (state 1)
/// when the stream is longer, else the stream and then the second block after it (state 2).
fn refill_from_stream(e: &mut Engine, this: Ptr) {
    let stream = field(e, this, STREAM);
    if stream == 0 {
        return;
    }
    let at = e.mem.u32(stream);
    if e.mem.u32(stream + 0x18) == 0 || at == 1 || at == 2 {
        return;
    }
    com(e, this, BUFFER, SET_CURRENT_POSITION, &[0]);
    let stream = field(e, this, STREAM);
    let length = e.mem.u32(stream + 8);
    let bytes = field(e, this, DATA_BYTES);
    let first = e.mem.u32(stream + 0x18);
    if length > bytes {
        typed_call!(
            FAMILY,
            0x00af_1c00,
            fill_buffer(e, this, 0, 0, bytes, first)
        );
        let bytes = field(e, this, DATA_BYTES);
        let stream = field(e, this, STREAM);
        e.mem.set_u32(stream + 4, bytes);
        e.mem.set_u32(stream, 1);
    } else {
        let rest = bytes.wrapping_sub(length);
        typed_call!(
            FAMILY,
            0x00af_1c00,
            fill_buffer(e, this, 0, 0, length, first)
        );
        let stream = field(e, this, STREAM);
        let second = e.mem.u32(stream + 0x1c);
        let length = e.mem.u32(stream + 8);
        typed_call!(
            FAMILY,
            0x00af_1c00,
            fill_buffer(e, this, 0, length, rest, second)
        );
        let stream = field(e, this, STREAM);
        let length = e.mem.u32(stream + 8);
        e.mem.set_u32(stream + 4, length.wrapping_add(rest));
        e.mem.set_u32(stream, 2);
    }
}

/// The volume's hundredths of a decibel before the attenuations: `log10(volume)` (stored as a
/// `float`) times the decibel scale, at the thread's precision, as `_ftol2` gets it.
fn decibels<R: Real>(e: &Engine, log: u32) -> f64 {
    (R::load(log) * R::narrow(double_at(e, DECIBEL_SCALE))).wide()
}

/// The second buffer's reverb level: `iReverbAttenuation / 100` stored as a `float`, times the
/// reverb scale, truncated. The constants are whole numbers, exact as `float`s.
fn reverb_level<R: Real>(e: &Engine, this: Ptr) -> i32 {
    let reverb = R::narrow(f64::from(e.mem.u16(this.addr() + REVERB_ATTENUATION)));
    let reverb = (reverb / R::narrow(double_at(e, HUNDRED))).store();
    let scaled = R::load(reverb) * R::narrow(double_at(e, REVERB_SCALE));
    fistp_chop64(scaled.wide()) as i32
}

/// DirectSound's volume range: `[-10000, -1]`.
fn clamp_volume(value: i32) -> i32 {
    value.clamp(SILENT, -1)
}

// Typed from 00aed660
/// `SetVolume` (slot `0x3c`, answer in `AL`). Stores `fCurrentVolume`; with a buffer, the volume
/// is clamped to `[0, 1]`, scaled by the audio manager for the sound's type, lowered to the floor
/// for an unfocused sound (state bit 0x10000 without 0x200, no type bit 0x1000) or one below the
/// minimum, and turned into hundredths of a decibel less the static, system and fader
/// attenuations (and the distance one for a 3D sound), clamped to DirectSound's range; the second
/// buffer adds the reverb level. A muted sound (state bit 0x400) gets the quietest on both.
/// Answers whether the main buffer's `SetVolume` succeeded.
pub fn set_volume(e: &mut Engine, this: Ptr, volume: f32) -> u8 {
    let volume = x87_quiet_bits(volume.to_bits());
    set_field(e, this, CURRENT_VOLUME, volume);
    if field(e, this, BUFFER) == 0 {
        return 0;
    }
    // `[0, 1]`: a NaN is kept as it is.
    let value = f64::from(f32::from_bits(volume));
    let mut bits = if value > double_at(e, ONE) {
        1.0f32.to_bits()
    } else {
        volume
    };
    if f64::from(f32::from_bits(bits)) < double_at(e, ZERO) {
        bits = 0;
    }
    let manager = e.call(MANAGER_INSTANCE, &[]).u32();
    let kind = field(e, this, SOUND_TYPE_FLAGS);
    let scaled = e.call(MANAGER_SCALE, &[manager, bits, kind]).f64();
    let mut bits = x87_quiet_bits(to_float(scaled).to_bits());
    let flags = state(e, this);
    let floor = x87_quiet_bits(e.mem.u32(FLOOR));
    if flags & 0x200 == 0
        && flags & 0x0001_0000 != 0
        && field(e, this, SOUND_TYPE_FLAGS) & 0x1000 == 0
    {
        bits = floor;
    }
    if f64::from(f32::from_bits(bits)) < double_at(e, MINIMUM) {
        bits = floor;
    }
    let log = e.call(LOG10, &args![f64::from(f32::from_bits(bits))]).f64();
    let log = x87_quiet_bits(to_float(log).to_bits());
    let hundredths = if float_precision() {
        decibels::<f32>(e, log)
    } else {
        decibels::<f64>(e, log)
    };
    let mut main = e.call(FTOL2, &args![hundredths]).u32() as i32;
    let base = this.addr();
    let attenuation = i32::from(e.mem.u16(base + STATIC_ATTENUATION))
        + i32::from(e.mem.u16(base + SYSTEM_ATTENUATION))
        + i32::from(e.mem.u16(base + FADER_ATTENUATION));
    main = main.wrapping_sub(attenuation);
    if is_3d(e, this) {
        main = main.wrapping_sub(i32::from(e.mem.u16(base + DISTANCE_ATTENUATION)));
    }
    let main = clamp_volume(main);
    let reverb = if float_precision() {
        reverb_level::<f32>(e, this)
    } else {
        reverb_level::<f64>(e, this)
    };
    let (main, second) = if state(e, this) & 0x400 != 0 {
        (SILENT, SILENT)
    } else {
        (main, clamp_volume(main.wrapping_add(reverb)))
    };
    if field(e, this, SECOND_BUFFER) != 0 {
        com(e, this, SECOND_BUFFER, SET_VOLUME, &[second as u32]);
    }
    let result = com(e, this, BUFFER, SET_VOLUME, &[main as u32]);
    u8::from((result as i32) >= 0)
}

/// A division as the running thread's x87 makes it: rounded once to a `float`'s 24 bits on main
/// (the operands here are whole numbers over small divisors, never close enough to a halfway
/// point for the `f64` step to round differently), to a double elsewhere.
fn divide(a: f64, b: f64) -> f64 {
    let q = a / b;
    if float_precision() {
        round_to_24_bits(q)
    } else {
        q
    }
}

/// A `float` that the exe loads and keeps as it is (a signalling NaN comes out quiet).
fn quiet(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

// Typed from 00aefda0
/// `SetMinMax` (slot `0x5c`). When `max` or `min` differs from `fMaxDist`/`fMinDist` (a NaN
/// differs), both are stored and a placed sound is moved to its position again (slot `0x4c`).
/// For a 3D sound with a 3D buffer and a device, the buffer gets the far distance as both its
/// minimum and maximum, immediately, and `fMinDist`/`fMaxDist` become `min`/`max` when above 0,
/// else the near and far defaults.
pub fn set_min_max(e: &mut Engine, this: Ptr, min: f32, max: f32) {
    let same =
        |e: &Engine, offset: u32, value: f32| f32::from_bits(field(e, this, offset)) == value;
    if !same(e, MAX_DISTANCE, max) || !same(e, MIN_DISTANCE, min) {
        set_field(e, this, MAX_DISTANCE, x87_quiet_bits(max.to_bits()));
        set_field(e, this, MIN_DISTANCE, x87_quiet_bits(min.to_bits()));
        if e.mem.u8(this.addr() + POSITION_SET) != 0 {
            let point = [0, 4, 8].map(|word| field(e, this, POSITION + word));
            e.vcall(this.addr(), 0x4c, &point);
        }
    }
    if !e.call(IS_3D, &args![this]).bool()
        || field(e, this, BUFFER_3D) == 0
        || field(e, this, DIRECT_SOUND) == 0
    {
        return;
    }
    let zero = double_at(e, ZERO);
    let far = quiet(e, FAR_DISTANCE);
    com(e, this, BUFFER_3D, SET_MIN_DISTANCE, &[far, 0]);
    let new_min = if f64::from(min) > zero {
        x87_quiet_bits(min.to_bits())
    } else {
        quiet(e, NEAR_DISTANCE)
    };
    set_field(e, this, MIN_DISTANCE, new_min);
    let far = quiet(e, FAR_DISTANCE);
    com(e, this, BUFFER_3D, SET_MAX_DISTANCE, &[far, 0]);
    let new_max = if f64::from(max) > zero {
        x87_quiet_bits(max.to_bits())
    } else {
        quiet(e, FAR_DISTANCE)
    };
    set_field(e, this, MAX_DISTANCE, new_max);
}

/// One point of the attenuation curve: `log10(v / 100)` (both stored as `float`s) times the
/// curve's scale, at the thread's precision.
fn curve_level<R: Real>(e: &Engine, log: u32) -> f64 {
    (R::load(log) * R::narrow(double_at(e, CURVE_SCALE))).wide()
}

// Typed from 00aeff60
/// `SetAttenuationCurve` (slot `0x60`, five words whose low halves are read): each non-zero
/// point `v` becomes `log10(v / 100) * -2000` truncated, a zero one 5000; the levels go to
/// `+0x20c` to `+0x214`.
pub fn set_attenuation_curve(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32, f: u32) {
    for (index, value) in [a, b, c, d, f].into_iter().enumerate() {
        let value = value & 0xffff;
        let level = if value != 0 {
            let ratio = to_float(divide(f64::from(value), double_at(e, HUNDRED)));
            let log = e.call(LOG10, &args![f64::from(ratio)]).f64();
            let log = x87_quiet_bits(to_float(log).to_bits());
            if float_precision() {
                curve_level::<f32>(e, log)
            } else {
                curve_level::<f64>(e, log)
            }
        } else {
            double_at(e, CURVE_ZERO)
        };
        let at = this.addr() + ATTENUATION_CURVE + 2 * index as u32;
        e.mem.set_u16(at, fistp_chop(level) as u16);
    }
}

/// `iModSamplesPerSecond * ratio` at the thread's precision, truncated to 64 bits.
fn frequency<R: Real>(rate: u16, ratio: f32) -> i64 {
    fistp_chop64((R::narrow(f64::from(rate)) * R::load(ratio.to_bits())).wide())
}

// Typed from 00af01e0
/// `SetFrequency` (slot `0x64`): `iModSamplesPerSecond * ratio` truncated (its low word, unsigned),
/// clamped to `[100, 200000]`, goes to the buffer's `SetFrequency` when there are a buffer and a
/// device. Answers whether that succeeded.
pub fn set_frequency(e: &mut Engine, this: Ptr, ratio: f32) -> u32 {
    let rate = e.mem.u16(this.addr() + MOD_SAMPLES_PER_SECOND);
    let product = if float_precision() {
        frequency::<f32>(rate, ratio)
    } else {
        frequency::<f64>(rate, ratio)
    };
    let hertz = (product as u32).clamp(100, 200_000);
    let mut result = E_FAIL;
    if has_buffer(e, this) {
        result = com(e, this, BUFFER, SET_FREQUENCY, &[hertz]);
    }
    u32::from((result as i32) >= 0)
}

// Typed from 00af0290
/// `GetFrequency` (slot `0x68`, in `ST0`): the buffer's frequency over `iModSamplesPerSecond`,
/// stored as a `float`; 1.0 without a buffer and a device or when the call fails.
pub fn frequency_ratio(e: &mut Engine, this: Ptr) -> f64 {
    let ratio = e.with_stack(4, |e, local| {
        let hertz = local.addr();
        if !has_buffer(e, this) || (com(e, this, BUFFER, GET_FREQUENCY, &[hertz]) as i32) < 0 {
            return 1.0f32;
        }
        let value = f64::from(e.mem.u32(hertz));
        let rate = f64::from(e.mem.u16(this.addr() + MOD_SAMPLES_PER_SECOND));
        to_float(divide(value, rate))
    });
    f64::from(ratio)
}

// Typed from 00af0320
/// `Seek` (slot `0x6c`, milliseconds). Without a buffer, or at or past the duration, prints the
/// seek warning with both in seconds. Otherwise the position becomes
/// `ms * _ftol2(nAvgBytesPerSec / 1000)` bytes, from the buffer's format (read into a zeroed
/// 0x12-byte `WAVEFORMATEX`).
pub fn seek(e: &mut Engine, this: Ptr, milliseconds: u32) {
    let thousand = double_at(e, THOUSAND);
    let duration = field(e, this, DURATION);
    if field(e, this, BUFFER) == 0 || milliseconds >= duration {
        let duration = divide(f64::from(duration as i32), thousand);
        let position = divide(f64::from(milliseconds), thousand);
        e.call(PRINT, &args![SEEK_WARNING, position, duration]);
        return;
    }
    e.with_stack(0x14, |e, local| {
        let format = local.addr();
        e.call(MEMSET, &args![format, 0u32, 0x12u32]);
        com(e, this, BUFFER, GET_FORMAT, &[format, 0x12, 0]);
        let average = f64::from(e.mem.u32(format + 8));
        let per_millisecond = e.call(FTOL2, &args![divide(average, thousand)]).u32();
        com(
            e,
            this,
            BUFFER,
            SET_CURRENT_POSITION,
            &[milliseconds.wrapping_mul(per_millisecond)],
        );
    });
}

/// The functions typed so far, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_1ba0, ensure_device(Ptr) -> u8),
        entry!(0x00af_13f0, set_inaudible(Ptr, u32)),
        entry!(0x00ae_fcf0, set_emitter_position(Ptr, f32, f32, f32)),
        entry!(0x00ae_fd20, emitter_position(Ptr, Ptr) -> Ptr),
        entry!(0x00af_1c00, fill_buffer(Ptr, u32, u32, u32, u32) -> u8),
        entry!(0x00ae_d420, pause(Ptr) -> u32),
        entry!(0x00ae_d4c0, stop(Ptr) -> u32),
        entry!(0x00ae_d080, play(Ptr, u32) -> u32),
        entry!(0x00ae_d660, set_volume(Ptr, f32) -> u8),
        entry!(0x00ae_fda0, set_min_max(Ptr, f32, f32)),
        entry!(0x00ae_ff60, set_attenuation_curve(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00af_01e0, set_frequency(Ptr, f32) -> u32),
        entry!(0x00af_0290, frequency_ratio(Ptr) -> f64),
        entry!(0x00af_0320, seek(Ptr, u32)),
    ]
}
