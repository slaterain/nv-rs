//! `BSWin32GameSound` (RTTI `.?AVBSWin32GameSound@@`, vtable `010a3bf4`): the PC class over
//! `BSGameSound` (Xbox PDB; its first 0x198 bytes), with the `IDirectSound8`, its buffers and the
//! streaming state after them. Translated from
//! `crates/engine-fallout-unplaced-b/src/units/unplaced/run_00aeabf0.rs`, whose comments say
//! where each PC-only field was read.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::FAMILY;
use crate::native::{float_precision, round_to_24_bits, to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, fistp_chop64, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The audio manager (`BSAudioManager *`) whose `+0x38` is the `IDirectSound8`.
const AUDIO_MANAGER: u32 = 0x011f_6d98;
/// `memset` / `memcpy` (CRT, `cdecl`).
const MEMSET: u32 = 0x00ec_61c0;
const MEMCPY: u32 = 0x00ec_44d0;
/// `BSGameSound`'s 3D tests.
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
/// The memory manager the sound allocates from and frees to, and its free.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const FREE: u32 = 0x00aa_4060;
/// `BSWin32GameSound`'s vtable and `BSGameSound`'s destructor.
const VTABLE: u32 = 0x010a_3bf4;
const GAME_SOUND_DESTRUCTOR: u32 = 0x00ae_93f0;
/// How many second buffers are alive (the destructors count it down).
const SECOND_BUFFERS: u32 = 0x011f_7128;
/// `fseek` (CRT) and `ov_read` / `ov_clear` (the Ogg Vorbis import thunks).
const FSEEK: u32 = 0x00ec_b65a;
const OV_READ: u32 = 0x00ee_8204;
const OV_CLEAR: u32 = 0x00ee_81e6;
/// `BSGameSound`'s constructor, the memory manager's allocation, `strlen` / `strcpy_s` (CRT),
/// and the point a new sound is placed at.
const GAME_SOUND_CONSTRUCTOR: u32 = 0x00ae_9360;
const ALLOCATE: u32 = 0x00aa_3e40;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x00ec_65a6;
const START_POSITION: u32 = 0x011f_426c;
/// `FileFinder::GetFile_ov2` (name, 0, 0x4000, 8), the close warning, and the table of `fseek`
/// origins the I/O procedure maps to the file's seek modes.
const GET_FILE: u32 = 0x00af_df20;
const CLOSE_WARNING: u32 = 0x010a_3eb0;
const SEEK_MODES: u32 = 0x010a_2480;
/// `strcpy`, `tolower` and `strstr` (CRT); `BSFile::Close`; the Ogg Vorbis import thunks
/// `ov_open_callbacks`, `ov_info`, `ov_seekable` and `ov_pcm_total`; and the extensions looked
/// for (`.ogg`, `.mp3`, `.wav`).
const STRCPY: u32 = 0x00ec_6370;
const TOLOWER: u32 = 0x00ec_67aa;
const STRSTR: u32 = 0x00ec_7750;
const CLOSE_FILE: u32 = 0x00af_fd10;
const OV_OPEN_CALLBACKS: u32 = 0x00ee_81fe;
const OV_INFO: u32 = 0x00ee_81f8;
const OV_SEEKABLE: u32 = 0x00ee_81f2;
const OV_PCM_TOTAL: u32 = 0x00ee_81ec;
const OGG: u32 = 0x010a_3dbc;
const MP3: u32 = 0x0103_3ad8;
const WAV: u32 = 0x0107_ce2c;
/// The point helpers: `a - b` into a result (`0043_9ef0`), its length (`0045_7990`), `v * s`
/// (`004a_3760`) and `a + b` (`0043_9e90`); and `fabs` (CRT).
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_SCALE: u32 = 0x004a_3760;
const POINT_ADD: u32 = 0x0043_9e90;
const FABS: u32 = 0x00ec_6cde;
/// Game units to DirectSound's; how much farther than `fMaxDist` `UpdateEmitterPosition` still
/// uses the curve (1.1 as a `float`); the narrowest range with a curve (10); and the quarter
/// points of the range (0.25, 0.5, 0.75). All `double`s.
const UNIT_SCALE: u32 = 0x010a_3be8;
const NEAR_ONLY_LIMIT: u32 = 0x0102_90f8;
const NARROWEST_RANGE: u32 = 0x0102_0758;
const QUARTERS: [u32; 3] = [0x0102_90b0, 0x0101_1588, 0x0101_de30];
/// `BSGameSound`'s step after a sound is opened (`this`, 1).
const SET_OPENED: u32 = 0x00ae_9c50;
/// Whether second buffers are allowed (a byte), how many may live, the null GUID, the
/// interfaces asked for (`IDirectSoundBuffer8`, `IDirectSound3DBuffer`, the effect's) and the
/// reverb effect's GUID.
const SECOND_BUFFERS_ALLOWED: u32 = 0x011f_7134;
const SECOND_BUFFER_LIMIT: u32 = 0x011f_7140;
const GUID_NULL: u32 = 0x0109_3f04;
const IID_BUFFER_8: u32 = 0x0110_0f94;
const IID_3D_BUFFER: u32 = 0x0110_0fb4;
const IID_EFFECT: u32 = 0x0110_0fd4;
const REVERB_GUID: u32 = 0x0110_1004;
/// WinMM's imports (`mmioOpenA`, `mmioDescend`, `mmioClose`, `mmioRead`, `mmioAscend`,
/// `mmioGetInfo`, `mmioAdvance`) and `MMIOERR_CHUNKNOTFOUND`.
const MMIO_OPEN: u32 = 0x00fd_f318;
const MMIO_DESCEND: u32 = 0x00fd_f31c;
const MMIO_CLOSE: u32 = 0x00fd_f320;
const MMIO_READ: u32 = 0x00fd_f324;
const MMIO_ASCEND: u32 = 0x00fd_f328;
const MMIO_GET_INFO: u32 = 0x00fd_f32c;
const MMIO_ADVANCE: u32 = 0x00fd_f330;
const CHUNK_NOT_FOUND: u32 = 0x109;
/// `BSGameSound::CalculateHashes`, the placeholders for a missing file (the silent loop, the
/// voice, the radio), the messages (file missing, forced to 2D, no `smpl` chunk), the HRTF
/// algorithm's GUID and the double 0.2 (a widened float).
const CALCULATE_HASHES: u32 = 0x00ae_9d50;
const SILENT_LOOP: u32 = 0x010a_3d20;
const MISSING_VOICE: u32 = 0x010a_3d3c;
const MISSING_RADIO: u32 = 0x010a_3d68;
const OPEN_FAILED: u32 = 0x010a_3d9c;
const MULTI_CHANNEL: u32 = 0x010a_3cd0;
const MISSING_SMPL: u32 = 0x010a_3c68;
const HRTF_GUID: u32 = 0x0110_0fe4;
const FIFTH: u32 = 0x0101_8a90;
/// `Open`'s frame.
const OPEN_FRAME: u32 = 0x1a0;
/// The four-character codes: `"WAV "`'s I/O procedure, `fmt `, `data` and `smpl`.
const FOURCC_WAV: u32 = 0x0056_4157;
const FMT: u32 = 0x2074_6d66;
const DATA: u32 = 0x6174_6164;
const SMPL: u32 = 0x6c70_6d73;
/// `BSGameSound::Prepare`; the messages when `CreateSoundBuffer` fails (a multi-channel 3D
/// sound, a buffer too small, `0x887800b4`); the 3D buffer's distance and the start coordinate
/// (`float`s), `FLT_MAX`; the effect's GUID and interface, and its parameters' sources.
const GAME_SOUND_PREPARE: u32 = 0x00ae_9de0;
const MULTI_CHANNEL_3D: u32 = 0x010a_3e10;
const TOO_SMALL: u32 = 0x010a_3dd0;
const DSERR_BUFFERTOOSMALL: u32 = 0x8878_00b4;
const START_COORDINATE: u32 = 0x010a_3dc8;
const FLT_MAX: u32 = 0x0101_6970;
const EFFECT_GUID: u32 = 0x0110_0ff4;
const IID_EFFECT_PARAMETERS: u32 = 0x0110_0fc4;
const EFFECT_FIRST: u32 = 0x011f_7158;
const EFFECT_WIDE: u32 = 0x0103_0020;
const EFFECT_MIDDLE: u32 = 0x010a_3dc4;
/// `BSGameSound::Copy`.
const GAME_SOUND_COPY: u32 = 0x00ae_97a0;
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
/// `uiAudioDataSize` (`+0x148`).
const AUDIO_DATA_SIZE: u32 = 0x148;
/// `iSynchStartTime` (`+0x15c`) and `iCleanupDelayInMS` (`+0x160`).
const SYNCH_START_TIME: u32 = 0x15c;
const CLEANUP_DELAY: u32 = 0x160;
/// `uiSamplesPerSecond` (`+0x34`) and `iModSamplesPerSecond` (`+0x15a`), 16-bit.
const SAMPLES_PER_SECOND: u32 = 0x34;
const MOD_SAMPLES_PER_SECOND: u32 = 0x15a;
/// How far the listener is (`+0x150`), and a beam's far end (`vBeamEnd`, `+0x17c`).
const DISTANCE_TO_LISTENER: u32 = 0x150;
const BEAM_END: u32 = 0x17c;
/// `pFilename` (0x104 bytes).
const FILENAME: u32 = 0x36;
const MAX_DISTANCE: u32 = 0x13c;
const MIN_DISTANCE: u32 = 0x140;
const SOUND_SIZE: u32 = 0x14c;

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
/// The `DSBUFFERDESC` (0x24 bytes).
const BUFFER_DESC: u32 = 0x1a4;
/// The effect's parameters (five `float`s) and its object.
const EFFECT_PARAMETERS: u32 = 0x1f0;
const EFFECT: u32 = 0x208;
/// The reverb buffer's effect object and the sound's own environment.
const REVERB_EFFECT: u32 = 0x1e0;
const ENVIRONMENT_TYPE: u32 = 0x154;
/// The loop points (`+0x174`, `+0x178`), the 3D algorithm's GUID (`+0x1b8`) and the buffer
/// `CreateSoundBuffer` made (`+0x1cc`).
const LOOP_START: u32 = 0x174;
const LOOP_END: u32 = 0x178;
const ALGORITHM_GUID: u32 = 0x1b8;
const CREATED_BUFFER: u32 = 0x1cc;
/// The `DSBUFFERDESC`'s flags and buffer size.
const BUFFER_FLAGS: u32 = 0x1a8;
const BUFFER_BYTES: u32 = 0x1ac;
/// The format block (`WAVEFORMATEX`) and the sample data, from the memory manager.
const WAVE_FORMAT: u32 = 0x1b4;
const SAMPLE_DATA: u32 = 0x1c8;
/// Other buffers: `+0x1d8` is released with the others, `+0x1d0` only cleared.
const BUFFER_1D0: u32 = 0x1d0;
const BUFFER_1D8: u32 = 0x1d8;
/// Two words the constructors clear.
const WORD_204: u32 = 0x204;
const WORD_208: u32 = 0x208;
/// The sample data's size in bytes (the buffer's length).
const DATA_BYTES: u32 = 0x1dc;
/// The streaming state: its state number (`+0`), the bytes queued (`+4`), the stream's length
/// (`+8`) and its two blocks (`+0x18`, `+0x1c`).
const STREAM: u32 = 0x228;
/// The Ogg Vorbis reader (0x2e0 bytes: the `OggVorbis_File`, then its file at `+0x2d0` and
/// whether it is open at `+0x2dc`).
const OGG_READER: u32 = 0x22c;
const READER_FILE: u32 = 0x2d0;
const READER_OPEN: u32 = 0x2dc;

// `IDirectSoundBuffer` slots.
const GET_FORMAT: u32 = 0x14;
const LOCK: u32 = 0x2c;
const GET_CURRENT_POSITION: u32 = 0x10;
const GET_STATUS: u32 = 0x24;
const PLAY: u32 = 0x30;
const SET_CURRENT_POSITION: u32 = 0x34;
const RELEASE: u32 = 0x8;
const STOP: u32 = 0x48;
const SET_VOLUME: u32 = 0x3c;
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
pub fn fill_sound_buffer(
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
            fill_sound_buffer(e, this, 0, 0, bytes, first)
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
            fill_sound_buffer(e, this, 0, 0, length, first)
        );
        let stream = field(e, this, STREAM);
        let second = e.mem.u32(stream + 0x1c);
        let length = e.mem.u32(stream + 8);
        typed_call!(
            FAMILY,
            0x00af_1c00,
            fill_sound_buffer(e, this, 0, length, rest, second)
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
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn reverb_level<R: Real>(e: &Engine, this: Ptr) -> i32 {
    let reverb = R::narrow(f64::from(e.mem.u16(this.addr() + REVERB_ATTENUATION)));
    let reverb = (reverb / R::narrow(double_at(e, HUNDRED))).store();
    let scaled = R::load(reverb) * R::narrow(double_at(e, REVERB_SCALE));
    let chopped: i64 = fistp_chop64(scaled.wide());
    chopped as i32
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
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
pub fn set_attenuation_curve(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32, f: u32) {
    for (offset, value) in [0u32, 2, 4, 6, 8].into_iter().zip([a, b, c, d, f]) {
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
        let at = this.addr() + ATTENUATION_CURVE + offset;
        let chopped: i32 = fistp_chop(level);
        e.mem.set_u16(at, chopped as u16);
    }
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
        let seconds = divide(f64::from(duration as i32), thousand);
        let position = divide(f64::from(milliseconds), thousand);
        e.call(PRINT, &args![SEEK_WARNING, position, seconds]);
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

/// Releases the COM object at `this + offset` until its count reaches 0, then clears the field.
fn release_all(e: &mut Engine, this: Ptr, offset: u32) {
    while com(e, this, offset, RELEASE, &[]) != 0 {}
    set_field(e, this, offset, 0);
}

/// Frees `block` to the memory manager.
fn free(e: &mut Engine, block: u32) {
    e.call(FREE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00aeafb0
/// The destructor body: the vtable is stored, the buffer, the 3D buffer, the second buffer
/// (counted down once) and `+0x1d8` are released, the format block, the sample data and the
/// streaming state (its blocks at `+0x18`, `+0x20` and `+0x1c` first) freed, the Ogg reader
/// destroyed and freed, and `BSGameSound`'s destructor runs. The translation's
/// `NV_AUDIO_CHECK` diagnostic (not exe behaviour) takes no notes here: to use it, turn this
/// family off.
pub fn destroy(e: &mut Engine, this: Ptr) {
    set_field(e, this, 0, VTABLE);
    for offset in [BUFFER, BUFFER_3D] {
        if field(e, this, offset) != 0 {
            release_all(e, this, offset);
        }
    }
    if field(e, this, SECOND_BUFFER) != 0 {
        let count = e.mem.u32(SECOND_BUFFERS);
        e.mem.set_u32(SECOND_BUFFERS, count.wrapping_sub(1));
        release_all(e, this, SECOND_BUFFER);
    }
    if field(e, this, BUFFER_1D8) != 0 {
        release_all(e, this, BUFFER_1D8);
    }
    for offset in [WAVE_FORMAT, SAMPLE_DATA] {
        let block = field(e, this, offset);
        if block != 0 {
            free(e, block);
            set_field(e, this, offset, 0);
        }
    }
    let stream = field(e, this, STREAM);
    if stream != 0 {
        for inner in [0x18, 0x20, 0x1c] {
            let block = e.mem.u32(stream + inner);
            if block != 0 {
                free(e, block);
            }
        }
        free(e, stream);
    }
    let reader = field(e, this, OGG_READER);
    if reader != 0 {
        typed_call!(FAMILY, 0x00af_1d80, destroy_reader(e, Ptr::new(reader)));
        free(e, reader);
        set_field(e, this, OGG_READER, 0);
    }
    e.call(GAME_SOUND_DESTRUCTOR, &args![this]);
}

// Typed from 00af1cc0
/// The scalar deleting destructor (slot 0): the destructor body and, for bit 0 of `flags`, the
/// memory manager's free. Returns `this`.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ae_afb0, destroy(e, this));
    if flags & 1 != 0 {
        free(e, this.addr());
    }
    this
}

// Typed from 00af1af0
/// Lets go of the second buffer (counted down, stopped and released) and of `+0x1d8`.
pub fn release_second_buffers(e: &mut Engine, this: Ptr) {
    if field(e, this, SECOND_BUFFER) != 0 {
        let count = e.mem.u32(SECOND_BUFFERS);
        e.mem.set_u32(SECOND_BUFFERS, count.wrapping_sub(1));
        com(e, this, SECOND_BUFFER, STOP, &[]);
        release_all(e, this, SECOND_BUFFER);
    }
    if field(e, this, BUFFER_1D8) != 0 {
        release_all(e, this, BUFFER_1D8);
    }
}

// Typed from 00aefd90
/// Slot `0x58`: does nothing with its three words.
pub fn ignore_three(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32) {}

/// The Ogg seek callbacks' body (`cdecl`: file, a 64-bit offset whose high word is not read,
/// origin): -1 for no file, otherwise `fseek`'s answer.
fn seek_file(e: &mut Engine, file: u32, offset: u32, origin: u32) -> i32 {
    if file == 0 {
        return -1;
    }
    e.call(FSEEK, &[file, offset, origin]).i32()
}

// Typed from 00aeabf0
/// A seek callback (in the tables at `011acc1c` and `011acc2c`).
pub fn seek_callback(e: &mut Engine, file: u32, offset: u32, _high: u32, origin: u32) -> i32 {
    seek_file(e, file, offset, origin)
}

// Typed from 00af1cf0
/// The same seek callback, a second copy (in the tables at `011acc7c` and `011acc8c`).
pub fn seek_callback_2(e: &mut Engine, file: u32, offset: u32, _high: u32, origin: u32) -> i32 {
    seek_file(e, file, offset, origin)
}

// Typed from 00af1d20
/// The Ogg reader's constructor: everything cleared (the `OggVorbis_File`, its file, the open
/// byte and the two words after the file). Returns `this`.
pub fn construct_reader(e: &mut Engine, this: Ptr) -> Ptr {
    set_field(e, this, 0x2d4, 0);
    set_field(e, this, 0x2d8, 0);
    e.call(MEMSET, &args![this, 0u32, 0x2d0u32]);
    e.mem.set_u8(this.addr() + READER_OPEN, 0);
    set_field(e, this, READER_FILE, 0);
    this
}

// Typed from 00af1d80
/// The Ogg reader's destructor body: an open stream is cleared (`ov_clear`), and its file is
/// deleted (slot 0 with 1) and cleared. The `NV_AUDIO_CHECK` diagnostic takes no notes here.
pub fn destroy_reader(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + READER_OPEN) != 0 {
        e.call(OV_CLEAR, &args![this]);
    }
    let file = field(e, this, READER_FILE);
    if file != 0 {
        e.vcall(file, 0, &[1]);
        set_field(e, this, READER_FILE, 0);
    }
}

// Typed from 00af2100
/// Decodes the reader's stream into `buffer` (`ov_read`, 16-bit little-endian signed samples)
/// until more than `length` bytes are done; a read of 0 ends it. Returns the bytes done. (A
/// stream that gives nothing from the start loops for ever, as in the exe.)
pub fn decode(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> u32 {
    let mut length = length;
    e.with_stack(4, |e, section| {
        let mut done = 0u32;
        while done <= length {
            let at = buffer.wrapping_add(done);
            let read = e
                .call(
                    OV_READ,
                    &args![
                        this,
                        at,
                        length.wrapping_sub(done),
                        0u32,
                        2u32,
                        1u32,
                        section
                    ],
                )
                .u32();
            done = done.wrapping_add(read);
            if read == 0 {
                length = 0;
            }
        }
        done
    })
}

// Typed from 00af2180
/// The Ogg read callback (`cdecl`: buffer, size, count, file): 0 without a file; otherwise the
/// file's read function (`+8`) for `size * count` bytes, and its position (`+4`) moves on by what
/// it read, which is the answer.
pub fn read_callback(e: &mut Engine, buffer: u32, size: u32, count: u32, file: u32) -> u32 {
    read_file(e, buffer, size, count, file)
}

/// The body of [`read_callback`], which `io_procedure` has inlined.
fn read_file(e: &mut Engine, buffer: u32, size: u32, count: u32, file: u32) -> u32 {
    if file == 0 {
        return 0;
    }
    e.with_stack(4, |e, one| {
        e.mem.set_u32(one.addr(), 1);
        let read = e.mem.u32(file + 8);
        let bytes = size.wrapping_mul(count);
        let result = e.call(read, &args![file, buffer, bytes, one, 1u32]).u32();
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(result));
        result
    })
}

// Typed from 00af2200
/// The Ogg seek callback for the reader's file (`cdecl`: file, a 64-bit offset whose high word is
/// not read, whence): -1 without a file; otherwise the file's seek (slot `0x14`), and 0.
pub fn seek_reader_file(e: &mut Engine, file: u32, offset: u32, _high: u32, whence: u32) -> u32 {
    if file == 0 {
        return u32::MAX;
    }
    e.vcall(file, 0x14, &[offset, whence]);
    0
}

// Typed from 00af2290
/// The Ogg tell callback (`cdecl`, file): 0 without a file, else its position (`+0x38`, or
/// `+0x150` when that is -1).
pub fn tell_callback(e: &mut Engine, file: u32) -> u32 {
    if file == 0 {
        return 0;
    }
    match e.mem.u32(file + 0x38) {
        u32::MAX => e.mem.u32(file + 0x150),
        position => position,
    }
}

/// What both constructors do after the vtable: the PC fields cleared, the position from the
/// start point, the `DSBUFFERDESC` cleared with a new 0x12-byte format block, the default
/// attenuation curve, and no stream or Ogg reader.
fn construct_fields(e: &mut Engine, this: Ptr) {
    for offset in [
        DATA_BYTES,
        BUFFER,
        SECOND_BUFFER,
        BUFFER_3D,
        BUFFER_1D8,
        BUFFER_1D0,
        DIRECT_SOUND,
        WORD_204,
        WORD_208,
    ] {
        set_field(e, this, offset, 0);
    }
    e.mem.set_u8(this.addr() + POSITION_SET, 0);
    for word in [0, 4, 8] {
        let value = e.mem.u32(START_POSITION + word);
        set_field(e, this, POSITION + word, value);
    }
    e.call(MEMSET, &args![this.addr() + BUFFER_DESC, 0u32, 0x24u32]);
    let format = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x12u32]).u32();
    set_field(e, this, WAVE_FORMAT, format);
    set_field(e, this, SAMPLE_DATA, 0);
    for (offset, level) in [0u32, 2, 4, 6, 8]
        .into_iter()
        .zip([0u16, 600, 1400, 2600, 5000])
    {
        e.mem
            .set_u16(this.addr() + ATTENUATION_CURVE + offset, level);
    }
    set_field(e, this, STREAM, 0);
    set_field(e, this, OGG_READER, 0);
}

// Typed from 00aeac20
/// The constructor with a name: `BSGameSound`'s constructor, the vtable, `name` copied into
/// `pFilename` (0x104 zero bytes without one), JIP LN NVSE's seam after the copy (its G108 fix
/// keeps the sound's form and frequency factor at the end of the name's buffer), then the PC
/// fields. The `NV_AUDIO_CHECK` diagnostic takes no notes here. Returns `this`.
pub fn construct_named(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    e.call(GAME_SOUND_CONSTRUCTOR, &args![this]);
    set_field(e, this, 0, VTABLE);
    let filename = this.addr() + FILENAME;
    if name == 0 {
        e.call(MEMSET, &args![filename, 0u32, 0x104u32]);
    } else {
        let length = e.call(STRLEN, &args![name]).u32().wrapping_add(1);
        e.call(STRCPY_S, &args![filename, length, name]);
    }
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x00ae_acaa, &[this.addr()]);
    }
    construct_fields(e, this);
    this
}

// Typed from 00aeae10
/// The constructor without a name (no caller or vtable entry in the exe): `BSGameSound`'s
/// constructor, the vtable and the PC fields. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(GAME_SOUND_CONSTRUCTOR, &args![this]);
    set_field(e, this, 0, VTABLE);
    construct_fields(e, this);
    this
}

/// A file's position: `+0x38`, or `+0x150` when that is -1.
fn file_position(e: &Engine, file: u32) -> u32 {
    match e.mem.u32(file + 0x38) {
        u32::MAX => e.mem.u32(file + 0x150),
        position => position,
    }
}

// Typed from 00af0400
/// The WinMM I/O procedure over the game's file system (`stdcall`: `MMIOINFO`, message, two
/// words). `adwInfo[0]` (`+0x30`) holds the file and `lDiskOffset` (`+0x2c`) the position.
/// `MMIOM_OPEN` finds the file by name (0x101 when missing or not open, deleting it);
/// `MMIOM_CLOSE` deletes it (0x104, with a warning, without one); `MMIOM_READ` reads through the
/// file's read function and moves both positions on by what it read, the answer (0x105 without
/// a file); `MMIOM_SEEK` seeks the file with the mode for the origin (0x107 without a file) and
/// keeps its position. `MMIOM_WRITE` and anything else answer 0x10c.
pub fn io_procedure(e: &mut Engine, info: u32, message: u32, first: u32, second: u32) -> u32 {
    match message {
        3 => {
            let file = e.call(GET_FILE, &args![first, 0u32, 0x4000u32, 8u32]).u32();
            if file == 0 || e.mem.u8(file + 0x2c) == 0 {
                if file != 0 {
                    e.vcall(file, 0, &[1]);
                }
                return 0x101;
            }
            e.mem.set_u32(info + 0x2c, 0);
            e.mem.set_u32(info + 0x30, file);
            0
        }
        4 => {
            let file = e.mem.u32(info + 0x30);
            if file == 0 {
                e.call(PRINT, &args![CLOSE_WARNING]);
                return 0x104;
            }
            e.vcall(file, 0, &[1]);
            0
        }
        0 => {
            let file = e.mem.u32(info + 0x30);
            if file == 0 {
                return 0x105;
            }
            let result = read_file(e, first, second, 1, file);
            let offset = e.mem.u32(info + 0x2c);
            e.mem.set_u32(info + 0x2c, offset.wrapping_add(result));
            result
        }
        2 => {
            let index = match second {
                0 => 0,
                2 => 2,
                _ => 1,
            };
            let mode = e.mem.u32(SEEK_MODES + 4 * index);
            let file = e.mem.u32(info + 0x30);
            if file == 0 {
                return 0x107;
            }
            e.vcall(file, 0x14, &[first, mode]);
            let position = file_position(e, file);
            e.mem.set_u32(info + 0x2c, position);
            0
        }
        _ => 0x10c,
    }
}

/// Deletes the reader's file (slot 0 with 1), when it has one, and clears the word.
fn drop_reader_file(e: &mut Engine, this: Ptr) {
    let file = field(e, this, READER_FILE);
    if file != 0 {
        e.vcall(file, 0, &[1]);
    }
    set_field(e, this, READER_FILE, 0);
}

// Typed from 00af1e00
/// Opens the reader's Ogg Vorbis stream for `name` (answer in `AL`). The name is copied and its
/// first 0x103 bytes lowered (`tolower`, one call each); without `.ogg` in it, a `.mp3` or `.wav`
/// becomes `.ogg` (neither: 0). The file must be found and open, else it is deleted and the
/// answer is 0. The stream opens over the read, seek and tell callbacks (`00af2180`, `00af2200`,
/// `00af2290`); a failure closes, deletes and clears the file and answers 0. Otherwise the stream
/// is marked open, its info kept (`+0x2d8`) and, for a seekable stream, its sample count
/// (`+0x2d4`). Answers 1. The `NV_AUDIO_CHECK` diagnostic takes no notes here.
pub fn open_reader(e: &mut Engine, this: Ptr, name: u32) -> u8 {
    e.with_stack(0x110, |e, frame| {
        let path = frame.addr();
        e.call(STRCPY, &args![path, name]);
        for index in 0..0x103 {
            let byte = e.mem.u8(path + index) as i8 as i32 as u32;
            let lowered = e.call(TOLOWER, &args![byte]).u8();
            e.mem.set_u8(path + index, lowered);
        }
        if e.call(STRSTR, &args![path, OGG]).u32() == 0 {
            let mut found = e.call(STRSTR, &args![path, MP3]).u32();
            if found == 0 {
                found = e.call(STRSTR, &args![path, WAV]).u32();
            }
            if found == 0 {
                return 0;
            }
            for (at, byte) in [(1, b'o'), (2, b'g'), (3, b'g')] {
                e.mem.set_u8(found + at, byte);
            }
        }
        let file = e
            .call(GET_FILE, &args![path, 0u32, 0x4000u32, 0x10u32])
            .u32();
        set_field(e, this, READER_FILE, file);
        if file == 0 || e.mem.u8(file + 0x2c) == 0 {
            if file != 0 {
                drop_reader_file(e, this);
            }
            return 0;
        }
        let callbacks = [0x00af_2180u32, 0x00af_2200, 0, 0x00af_2290];
        let failed = e
            .call(
                OV_OPEN_CALLBACKS,
                &args![
                    file,
                    this,
                    0u32,
                    0u32,
                    callbacks[0],
                    callbacks[1],
                    callbacks[2],
                    callbacks[3]
                ],
            )
            .u32();
        if failed != 0 {
            e.call(CLOSE_FILE, &args![file]);
            drop_reader_file(e, this);
            return 0;
        }
        e.mem.set_u8(this.addr() + READER_OPEN, 1);
        let info = e.call(OV_INFO, &args![this, u32::MAX]).u32();
        set_field(e, this, 0x2d8, info);
        if e.call(OV_SEEKABLE, &args![this]).u32() != 0 {
            let total = e.call(OV_PCM_TOTAL, &args![this, 0u32]).u32();
            set_field(e, this, 0x2d4, total);
        }
        1
    })
}

/// Whether the audio manager has a listener (`+0x10`).
fn listener_present(e: &Engine) -> bool {
    let manager = e.mem.u32(AUDIO_MANAGER);
    e.mem.u32(manager.wrapping_add(0x10)) != 0
}

/// The listener's point (its slot `0xc`).
fn listener_point(e: &mut Engine) -> u32 {
    let manager = e.mem.u32(AUDIO_MANAGER);
    let listener = e.mem.u32(manager.wrapping_add(0x10));
    e.vcall(listener, 0xc, &[]).u32()
}

/// The listener's position, as three words.
fn listener_position(e: &mut Engine) -> [u32; 3] {
    let point = listener_point(e);
    [0, 4, 8].map(|word| e.mem.u32(point + word))
}

/// Whether the sound follows a beam (type bit 0x10000000 and state bit 0x8000).
fn is_beam(e: &Engine, this: Ptr) -> bool {
    field(e, this, SOUND_TYPE_FLAGS) & 0x1000_0000 != 0 && state(e, this) & 0x8000 != 0
}

/// The length of the point `from - to`, stored as a `float`; `scratch` holds the difference.
fn distance_between(e: &mut Engine, from: u32, scratch: u32, to: u32) -> u32 {
    let difference = e.call(POINT_SUBTRACT, &args![from, scratch, to]).u32();
    to_float(e.call(POINT_LENGTH, &args![difference]).f64()).to_bits()
}

/// `SetPosition` (slot `0x4c`) on the 3D buffer at `this + offset`: the point's axes scaled
/// to DirectSound's units (each stored as a `float`) in the order `x`, `z`, `y`, deferred.
fn set_3d_position<R: Real>(e: &mut Engine, this: Ptr, offset: u32, point: [u32; 3]) {
    let scale = R::narrow(double_at(e, UNIT_SCALE));
    let [x, y, z] = point.map(|axis| (R::load(axis) * scale).store());
    com(e, this, offset, 0x4c, &[x, z, y, 1]);
}

/// [`set_3d_position`] on the 3D buffer and, when there is one, on `+0x1d8`.
fn place_3d_buffers<R: Real>(e: &mut Engine, this: Ptr, point: [u32; 3]) {
    set_3d_position::<R>(e, this, BUFFER_3D, point);
    if field(e, this, BUFFER_1D8) != 0 {
        set_3d_position::<R>(e, this, BUFFER_1D8, point);
    }
}

/// The point of the beam (the position to `vBeamEnd`) closest to the listener: the position
/// when the listener is not ahead of it, the end when at or past it, else the projection.
fn beam_point<R: Real>(e: &mut Engine, this: Ptr) -> [u32; 3] {
    let base = this.addr();
    e.with_stack(0x48, |e, locals| {
        let heard = locals.addr();
        let direction = heard + 0xc;
        let relative = heard + 0x18;
        let scratch = heard + 0x24;
        let product = heard + 0x30;
        let projected = heard + 0x3c;
        let listener = listener_position(e);
        for (word, value) in [0, 4, 8].into_iter().zip(listener) {
            e.mem.set_u32(heard + word, value);
        }
        for (into, from) in [(direction, base + BEAM_END), (relative, heard)] {
            let result = e
                .call(POINT_SUBTRACT, &args![from, scratch, base + POSITION])
                .u32();
            for word in [0, 4, 8] {
                let value = e.mem.u32(result + word);
                e.mem.set_u32(into + word, value);
            }
        }
        let along = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, relative, direction)
        );
        if f64::from(along) <= double_at(e, ZERO) {
            return [0, 4, 8].map(|word| field(e, this, POSITION + word));
        }
        let length = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, direction, direction)
        );
        if along >= length {
            return [0, 4, 8].map(|word| field(e, this, BEAM_END + word));
        }
        let fraction = (R::load(along.to_bits()) / R::load(length.to_bits())).store();
        let scaled = e
            .call(
                POINT_SCALE,
                &args![product, x87_quiet_bits(fraction), direction],
            )
            .u32();
        let sum = e
            .call(POINT_ADD, &args![base + POSITION, projected, scaled])
            .u32();
        [0, 4, 8].map(|word| e.mem.u32(sum + word))
    })
}

/// The distance attenuation for the listener at `distance`: 10000 outside `fMaxDist`; when
/// the range is wider than 10 (and, for `near_only`, the listener nearer than 1.1 times
/// `fMaxDist`), interpolated over the attenuation curve between the range's quarter points
/// (truncated), else 0.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn distance_attenuation<R: Real>(e: &mut Engine, this: Ptr, distance: u32, near_only: bool) -> u16 {
    let max = R::load(field(e, this, MAX_DISTANCE));
    let min = R::load(field(e, this, MIN_DISTANCE));
    let range = (max - min).store();
    let absolute = to_float(e.call(FABS, &args![R::load(range).wide()]).f64());
    let d = R::load(distance);
    let inside = !(max <= d);
    let far = near_only && !(d < max * R::narrow(double_at(e, NEAR_ONLY_LIMIT)));
    if !(f64::from(absolute) > double_at(e, NARROWEST_RANGE)) || far {
        return if inside { 0 } else { 10000 };
    }
    if !inside {
        return 10000;
    }
    let [first, second, third] = QUARTERS
        .map(|factor| R::load(((max - min) * R::narrow(double_at(e, factor)) + min).store()));
    let zero = double_at(e, ZERO);
    let base = this.addr() + ATTENUATION_CURVE;
    // From the top: the band (lower, upper) and the curve points it lies between.
    let bands = [
        (third, max, 3),
        (second, third, 2),
        (first, second, 1),
        (min, first, 0),
    ];
    for (lower, upper, point) in bands {
        if !(lower < d) || !((upper - lower).wide() > zero) {
            continue;
        }
        let ratio = (d - lower) / (upper - lower);
        let start = i32::from(e.mem.u16(base + 2 * point));
        let difference = i32::from(e.mem.u16(base + 2 * point + 2)) - start;
        let level = ratio * R::narrow(f64::from(difference)) + R::narrow(f64::from(start));
        let chopped: i32 = fistp_chop(level.wide());
        return chopped as u16;
    }
    0
}

/// Stores the distance attenuation (`+0x1e`) for `distance` and applies the volume (slot `0x3c`).
fn attenuate_for(e: &mut Engine, this: Ptr, distance: u32, near_only: bool) {
    let level = if float_precision() {
        distance_attenuation::<f32>(e, this, distance, near_only)
    } else {
        distance_attenuation::<f64>(e, this, distance, near_only)
    };
    e.mem.set_u16(this.addr() + DISTANCE_ATTENUATION, level);
    apply_volume(e, this);
}

/// Applies the current volume again (slot `0x3c`).
fn apply_volume(e: &mut Engine, this: Ptr) {
    let volume = quiet(e, this.addr() + CURRENT_VOLUME);
    e.vcall(this.addr(), 0x3c, &[volume]);
}

// Typed from 00aef090
/// `SetEmitterPosition` (slot `0x50`, three `float`s), for a 3D sound with a device. With a
/// listener, a sound with type bit 0x40000 takes the listener's position, and a position that
/// differs from the stored one (a NaN differs) is stored. The sound is marked placed. The 3D
/// buffers get the position when it moved and the sound is no beam; a beam sound with a listener
/// gets its beam's point closest to the listener. The distance to the listener (`+0x150`) is
/// measured again (from that point for a beam), the distance attenuation set and the volume
/// applied once more.
pub fn place(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    if float_precision() {
        place_at::<f32>(e, this, [x, y, z]);
    } else {
        place_at::<f64>(e, this, [x, y, z]);
    }
}

fn place_at<R: Real>(e: &mut Engine, this: Ptr, at: [f32; 3]) {
    let start = [0, 4, 8].map(|word| e.mem.u32(START_POSITION + word));
    let mut point = start;
    let mut listener = start;
    let mut changed = false;
    if !is_3d(e, this) || field(e, this, DIRECT_SOUND) == 0 {
        return;
    }
    let mut position = at.map(f32::to_bits);
    if listener_present(e) {
        listener = listener_position(e);
        if field(e, this, SOUND_TYPE_FLAGS) & 0x4_0000 != 0 {
            position = listener.map(x87_quiet_bits);
        }
        let differs = [0, 4, 8].into_iter().zip(position).any(|(word, value)| {
            f32::from_bits(value) != f32::from_bits(field(e, this, POSITION + word))
        });
        if differs {
            for (word, value) in [0, 4, 8].into_iter().zip(position) {
                set_field(e, this, POSITION + word, x87_quiet_bits(value));
            }
            changed = true;
        }
    }
    e.mem.set_u8(this.addr() + POSITION_SET, 1);
    if field(e, this, BUFFER_3D) != 0 {
        if !is_beam(e, this) && changed {
            place_3d_buffers::<R>(e, this, position);
        } else if listener_present(e) && is_beam(e, this) {
            point = beam_point::<R>(e, this);
            place_3d_buffers::<R>(e, this, point);
        }
    }
    let distance = e.with_stack(0x20, |e, locals| {
        let start = locals.addr();
        let scratch = start + 0xc;
        for (word, value) in [0, 4, 8].into_iter().zip(listener) {
            e.mem.set_u32(start + word, value);
        }
        let length = distance_between(e, start, scratch, this.addr() + POSITION);
        set_field(e, this, DISTANCE_TO_LISTENER, x87_quiet_bits(length));
        let mut distance = quiet(e, this.addr() + DISTANCE_TO_LISTENER);
        if is_beam(e, this) && listener_present(e) {
            let heard = listener_point(e);
            for (word, value) in [0, 4, 8].into_iter().zip(point) {
                e.mem.set_u32(start + word, value);
            }
            distance = distance_between(e, start, scratch, heard);
        }
        distance
    });
    attenuate_for(e, this, distance, false);
    apply_volume(e, this);
}

// Typed from 00aed990
/// `UpdateEmitterPosition` (slot `0x40`), for a 3D sound with a listener. A sound with type bit
/// 0x40000 puts its 3D buffers at the listener's position; a beam sound at its beam's point
/// closest to the listener. The distance to the listener is measured again (from that point for
/// a beam, else from the position), the distance attenuation set (the curve only while the
/// listener is nearer than 1.1 times `fMaxDist`) and the volume applied once more.
pub fn update_position(e: &mut Engine, this: Ptr) {
    if float_precision() {
        update_position_at::<f32>(e, this);
    } else {
        update_position_at::<f64>(e, this);
    }
}

fn update_position_at<R: Real>(e: &mut Engine, this: Ptr) {
    let mut point = [0, 4, 8].map(|word| e.mem.u32(START_POSITION + word));
    if !is_3d(e, this) || !listener_present(e) {
        return;
    }
    if field(e, this, SOUND_TYPE_FLAGS) & 0x4_0000 != 0 {
        let position = listener_position(e).map(x87_quiet_bits);
        if field(e, this, BUFFER_3D) != 0 {
            place_3d_buffers::<R>(e, this, position);
        }
    } else if is_beam(e, this) {
        point = beam_point::<R>(e, this);
        if field(e, this, BUFFER_3D) != 0 {
            place_3d_buffers::<R>(e, this, point);
        }
    }
    let mut distance = quiet(e, this.addr() + DISTANCE_TO_LISTENER);
    let beam = is_beam(e, this) && listener_present(e);
    if beam || listener_present(e) {
        distance = e.with_stack(0x18, |e, locals| {
            let start = locals.addr();
            let heard = listener_point(e);
            let from = if beam {
                for (word, value) in [0, 4, 8].into_iter().zip(point) {
                    e.mem.set_u32(start + word, value);
                }
                start
            } else {
                this.addr() + POSITION
            };
            distance_between(e, from, start + 0xc, heard)
        });
        set_field(e, this, DISTANCE_TO_LISTENER, x87_quiet_bits(distance));
    }
    attenuate_for(e, this, distance, true);
    apply_volume(e, this);
}

/// Changes the sound's type flags.
fn update_kind(e: &mut Engine, this: Ptr, change: impl Fn(u32) -> u32) {
    let kind = change(field(e, this, SOUND_TYPE_FLAGS));
    set_field(e, this, SOUND_TYPE_FLAGS, kind);
}

// Typed from 00aebff0
/// Opens the sound as an Ogg Vorbis stream. A new reader (`+0x22c`) opens `pFilename`; a failure
/// destroys and frees it and answers 0. A streaming sound with type bit 0x2000 or 0x1000 gets
/// type bit 0x10, and the streaming bits are cleared. The format becomes 16-bit PCM at the
/// stream's rate and channel count (0 and 1 without its info), the buffer size
/// `samples * 2 * channels`, and the samples are decoded into a zeroed block, half a second
/// larger for a sound with type bit 0x400000 or 0x100000 (whose duration gains 500 ms too). The
/// duration is `size / (channels * 2) / (rate / 1000)`. The buffer flags are 0x40 (a 2D sound)
/// for a 2D or multi-channel sound, else 0x30010, with 0x2a0. Answers the opened step's answer.
/// The `NV_AUDIO_CHECK` diagnostic takes no notes here.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
pub fn open_ogg(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x2e0u32]).u32();
    let reader = if block != 0 {
        typed_call!(FAMILY, 0x00af_1d20, construct_reader(e, Ptr::new(block))).addr()
    } else {
        0
    };
    set_field(e, this, OGG_READER, reader);
    let opened = typed_call!(
        FAMILY,
        0x00af_1e00,
        open_reader(e, Ptr::new(reader), this.addr() + FILENAME)
    );
    if opened == 0 {
        let reader = field(e, this, OGG_READER);
        if reader != 0 {
            typed_call!(FAMILY, 0x00af_1d80, destroy_reader(e, Ptr::new(reader)));
            free(e, reader);
        }
        set_field(e, this, OGG_READER, 0);
        return 0;
    }
    if is_streaming(e, this) && field(e, this, SOUND_TYPE_FLAGS) & 0x3000 != 0 {
        update_kind(e, this, |kind| kind | 0x10);
    }
    update_kind(e, this, |kind| kind & !0x0600_0000);
    let preload = field(e, this, SOUND_TYPE_FLAGS) & 0x50_0000 != 0;
    set_field(e, this, BUFFER_DESC, 0x24);
    let info = e.mem.u32(reader + 0x2d8);
    let (rate, channels) = match info {
        0 => (0, 1),
        info => (e.mem.u32(info + 8), e.mem.u32(info + 4)),
    };
    let format = field(e, this, WAVE_FORMAT);
    e.mem.set_u16(format + 0x10, 0);
    e.mem.set_u16(format, 1);
    e.mem.set_u32(format + 4, rate);
    e.mem.set_u16(format + 0xe, 0x10);
    e.mem.set_u16(format + 2, channels as u16);
    let block_align = 2 * u32::from(channels as u16);
    e.mem.set_u16(format + 0xc, block_align as u16);
    let average = (block_align & 0xffff).wrapping_mul(rate);
    e.mem.set_u32(format + 8, average);
    let bytes = e
        .mem
        .u32(reader + 0x2d4)
        .wrapping_shl(1)
        .wrapping_mul(channels);
    set_field(e, this, BUFFER_BYTES, bytes);
    set_field(e, this, DATA_BYTES, bytes);
    let half_second = average >> 1;
    let size = if preload {
        half_second.wrapping_add(bytes)
    } else {
        bytes
    };
    let data = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    set_field(e, this, SAMPLE_DATA, data);
    e.call(MEMSET, &args![data, 0u32, size]);
    let rate16 = rate as u16;
    e.mem.set_u16(this.addr() + SAMPLES_PER_SECOND, rate16);
    e.mem.set_u16(this.addr() + MOD_SAMPLES_PER_SECOND, rate16);
    let frames = bytes / channels.wrapping_shl(1);
    let per_millisecond = (i32::from(rate16) / 1000) as u32;
    set_field(e, this, DURATION, frames / per_millisecond);
    typed_call!(
        FAMILY,
        0x00af_2100,
        decode(e, Ptr::new(reader), data, bytes)
    );
    let flags = if field(e, this, SOUND_TYPE_FLAGS) & 1 != 0 || channels > 1 {
        update_kind(e, this, |kind| (kind & !2) | 1);
        0x40
    } else {
        0x30010
    };
    set_field(e, this, BUFFER_FLAGS, flags | 0x2a0);
    if preload {
        let bytes = half_second.wrapping_add(bytes);
        set_field(e, this, BUFFER_BYTES, bytes);
        set_field(e, this, DATA_BYTES, bytes);
        let duration = field(e, this, DURATION).wrapping_add(500);
        set_field(e, this, DURATION, duration);
    }
    e.call(SET_OPENED, &args![this, 1u32]).u32()
}

// Typed from 00af2230
/// A close callback for a file (`cdecl`; no caller or vtable entry in the exe): -1 for no
/// file; otherwise `BSFile::Close`, its deleting destructor (slot 0 with 1), and 0.
pub fn close_callback(e: &mut Engine, file: u32) -> i32 {
    if file == 0 {
        return -1;
    }
    e.call(CLOSE_FILE, &args![file]);
    e.vcall(file, 0, &[1]);
    0
}

/// The audio manager's environment object (`+0x10`), 0 without one.
fn environment_object(e: &Engine) -> u32 {
    let manager = e.mem.u32(AUDIO_MANAGER);
    e.mem.u32(manager.wrapping_add(0x10))
}

/// Four words at `from` copied to `to`.
fn copy_guid(e: &mut Engine, to: u32, from: u32) {
    for word in [0, 4, 8, 12] {
        let value = e.mem.u32(from + word);
        e.mem.set_u32(to + word, value);
    }
}

// Typed from 00af1430
/// Adds the second (reverb) buffer (answer in `AL`), for a sound without type bit 0x20, when
/// second buffers are allowed, with a device and a buffer, an environment that answers non-zero
/// (slot `0x2c`), no streaming, and fewer second buffers than the limit. A buffer of the same
/// format and a quarter longer is made (the count goes up first), its `IDirectSoundBuffer8`
/// (`+0x1a0`) and 3D buffer (`+0x1d8`) asked for, the reverb set and its effect (`+0x1e0`) told
/// the environment minus 1 (the manager's, else the sound's). Both buffers are locked whole; the
/// new one is cleared and given the sound's bytes. Answers 1 once the new buffer was locked; a
/// failure before frees the format block and answers 0.
pub fn add_second_buffer(e: &mut Engine, this: Ptr) -> u8 {
    if field(e, this, SOUND_TYPE_FLAGS) & 0x20 != 0
        || e.mem.u8(SECOND_BUFFERS_ALLOWED) == 0
        || field(e, this, DIRECT_SOUND) == 0
        || field(e, this, BUFFER) == 0
    {
        return 0;
    }
    let environment = environment_object(e);
    if environment == 0 {
        return 0;
    }
    if e.vcall(environment, 0x2c, &[]).u32() == 0 || is_streaming(e, this) {
        return 0;
    }
    if e.mem.u32(SECOND_BUFFER_LIMIT) <= e.mem.u32(SECOND_BUFFERS) {
        return 0;
    }
    e.with_stack(0x80, |e, frame| {
        let at = |offset: u32| frame.addr() + 0x80 - offset;
        make_second_buffer(e, this, at)
    })
}

/// The buffer part of [`add_second_buffer`], with its locals at `at(offset)`.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn make_second_buffer(e: &mut Engine, this: Ptr, at: impl Fn(u32) -> u32) -> u8 {
    let base = this.addr();
    let description = at(0x38);
    e.call(MEMSET, &args![description, 0u32, 0x24u32]);
    e.mem.set_u32(description, 0x24);
    let flags = if field(e, this, SOUND_TYPE_FLAGS) & 1 != 0 {
        0x40
    } else {
        0x30010
    };
    e.mem.set_u32(description + 4, flags | 0x2a0);
    let bytes = field(e, this, DATA_BYTES);
    // `FILD` of the size times the double 0.25, at the thread's precision, truncated.
    let quarter = f64::from(bytes) * double_at(e, QUARTERS[0]);
    let quarter = if float_precision() {
        round_to_24_bits(quarter)
    } else {
        quarter
    };
    let chopped: i64 = fistp_chop64(quarter);
    let longer = (chopped as u32).wrapping_add(bytes);
    e.mem.set_u32(description + 8, longer);
    copy_guid(e, description + 0x14, GUID_NULL);
    let format = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x12u32]).u32();
    e.mem.set_u32(description + 0x10, format);
    let (new_lock, new_bytes, new_second, new_second_bytes) =
        (at(0x68), at(0x3c), at(0x60), at(0x6c));
    com(e, this, BUFFER, GET_FORMAT, &[format, 0x12, new_bytes]);
    let count = e.mem.u32(SECOND_BUFFERS);
    e.mem.set_u32(SECOND_BUFFERS, count.wrapping_add(1));
    let made = com(
        e,
        this,
        DIRECT_SOUND,
        0xc,
        &[description, base + BUFFER_1D0, 0],
    );
    if (made as i32) < 0 {
        free(e, format);
        return 0;
    }
    com(
        e,
        this,
        BUFFER_1D0,
        0,
        &[IID_BUFFER_8, base + SECOND_BUFFER],
    );
    if field(e, this, SECOND_BUFFER) == 0 {
        free(e, format);
        return 0;
    }
    com(
        e,
        this,
        SECOND_BUFFER,
        0,
        &[IID_3D_BUFFER, base + BUFFER_1D8],
    );
    let effect = at(0x5c);
    for (word, value) in [(0, 0x20), (4, 0), (0x18, 0), (0x1c, 0)] {
        e.mem.set_u32(effect + word, value);
    }
    copy_guid(e, effect + 8, REVERB_GUID);
    com(e, this, SECOND_BUFFER, 0x54, &[1, effect, 0]);
    let found = com(
        e,
        this,
        SECOND_BUFFER,
        0x5c,
        &[REVERB_GUID, 0, IID_EFFECT, base + REVERB_EFFECT],
    );
    if found as i32 >= 0 {
        let mut environment = field(e, this, ENVIRONMENT_TYPE);
        let object = environment_object(e);
        if object != 0 {
            environment = e.vcall(object, 0x2c, &[]).u32();
        }
        if environment != 0 {
            com(e, this, REVERB_EFFECT, 0x14, &[environment.wrapping_sub(1)]);
        }
    }
    e.mem.set_u32(new_bytes, 0);
    let new = [new_lock, new_bytes, new_second, new_second_bytes];
    let locked = com(
        e,
        this,
        SECOND_BUFFER,
        LOCK,
        &[0, 0, new[0], new[1], new[2], new[3], 2],
    );
    if (locked as i32) < 0 {
        free(e, format);
        return 0;
    }
    let old = [at(0x10), at(4), at(8), at(0xc)];
    let source = com(
        e,
        this,
        BUFFER,
        LOCK,
        &[0, 0, old[0], old[1], old[2], old[3], 2],
    );
    if source as i32 >= 0 {
        let target = e.mem.u32(new_lock);
        e.call(MEMSET, &args![target, 0u32, longer]);
        let bytes = field(e, this, BUFFER_BYTES);
        let from = e.mem.u32(old[0]);
        e.call(MEMCPY, &args![target, from, bytes]);
        let words = old.map(|local| e.mem.u32(local));
        com(e, this, BUFFER, UNLOCK, &words);
    }
    let words = new.map(|local| e.mem.u32(local));
    com(e, this, SECOND_BUFFER, UNLOCK, &words);
    free(e, format);
    1
}

/// Changes the sound's state flags.
fn update_state(e: &mut Engine, this: Ptr, change: impl Fn(u32) -> u32) {
    let flags = change(state(e, this));
    set_state(e, this, flags);
}

/// Whether the sound loops or streams (type bit 0x10 or a streaming bit).
fn loops_or_streams(e: &Engine, this: Ptr) -> bool {
    field(e, this, SOUND_TYPE_FLAGS) & 0x10 != 0 || is_streaming(e, this)
}

fn opened(e: &mut Engine, this: Ptr, opened: u32) -> u32 {
    e.call(SET_OPENED, &args![this, opened]).u32()
}

// Typed from 00aeb270
/// `Open` (slot `0x24`). Sets state bit 0x1000; without a device the open fails. A sound with
/// type bit 0x1000, 0x2000, 4, 0x400000, 0x100000 or 0x800 is first tried as an Ogg Vorbis
/// stream. Otherwise the file is read as a wave through WinMM (see [`open_wave`]). Answers the
/// opened step's answer, or 0 in `AL` (the rest from `mmioClose`) for a bad `fmt ` chunk. The
/// `NV_AUDIO_CHECK` diagnostic takes no notes here.
pub fn open(e: &mut Engine, this: Ptr) -> u32 {
    update_state(e, this, |flags| flags | 0x1000);
    if typed_call!(FAMILY, 0x00af_1ba0, ensure_device(e, this)) == 0 {
        return opened(e, this, 0);
    }
    let wants_stream = field(e, this, SOUND_TYPE_FLAGS) & 0x0050_3804 != 0;
    if wants_stream && typed_call!(FAMILY, 0x00ae_bff0, open_ogg(e, this)) & 0xff != 0 {
        return opened(e, this, 1);
    }
    e.with_stack(OPEN_FRAME, |e, frame| {
        open_wave(e, this, |offset| frame.addr() + OPEN_FRAME - offset)
    })
}

/// `strcpy_s` of a placeholder over `pFilename`, the hashes again, and `mmioOpenA` of it.
fn reopen_as(e: &mut Engine, this: Ptr, replacement: u32, info: u32) -> u32 {
    let filename = this.addr() + FILENAME;
    e.call(STRCPY_S, &args![filename, 0x40u32, replacement]);
    e.call(CALCULATE_HASHES, &args![this, 1u32]);
    e.call(MMIO_OPEN, &args![filename, info, 0x10000u32]).u32()
}

fn set_algorithm(e: &mut Engine, this: Ptr, guid: u32) {
    copy_guid(e, this.addr() + ALGORITHM_GUID, guid);
}

/// The wave part of [`open`], with its locals at `at(offset)`. A `.mp3` or `.ogg` name becomes
/// `.wav`, opened with the I/O procedure (`00af0400`); a missing file is reported and replaced
/// by the radio (types 0x400000/0x100000), voice (type 4) or, for a looping or streaming sound,
/// the silent loop (the streaming bits cleared). The `RIFF`, `fmt ` (at least 16 bytes, PCM) and
/// `data` chunks give the format, rates, size and duration; a multi-channel 3D sound becomes 2D
/// (reported unless type bit 0x8000000). The buffer flags are 0x40 or 0x30010 (with the HRTF
/// algorithm when the manager's `+0x60` is set), with 0x2a0. A sound that neither loops nor
/// streams is padded: up to 250 ms when 150 ms or shorter (dropping flag 0x200), plus
/// `min(1000 ms, max(500 ms, size * 0.2))`. The samples are copied byte by byte into a zeroed
/// block; a streaming sound reads its loop points from the `smpl` chunk.
fn open_wave(e: &mut Engine, this: Ptr, at: impl Fn(u32) -> u32) -> u32 {
    let filename = this.addr() + FILENAME;
    let mut extension = e.call(STRSTR, &args![filename, MP3]).u32();
    if extension == 0 {
        extension = e.call(STRSTR, &args![filename, OGG]).u32();
    }
    if extension != 0 {
        for (offset, byte) in [(1, b'w'), (2, b'a'), (3, b'v')] {
            e.mem.set_u8(extension + offset, byte);
        }
    }
    set_field(e, this, CREATED_BUFFER, 0);
    let info = at(0xf0);
    e.call(MEMSET, &args![info, 0u32, 0x48u32]);
    e.mem.set_u32(info + 4, FOURCC_WAV);
    e.mem.set_u32(info + 8, 0x00af_0400);
    let mut file = e.call(MMIO_OPEN, &args![filename, info, 0x10000u32]).u32();
    if file == 0 {
        e.call(PRINT, &args![OPEN_FAILED, filename]);
        let kind = field(e, this, SOUND_TYPE_FLAGS);
        file = if kind & 0x50_0000 != 0 {
            reopen_as(e, this, MISSING_RADIO, info)
        } else if kind & 4 != 0 {
            reopen_as(e, this, MISSING_VOICE, info)
        } else if loops_or_streams(e, this) {
            update_kind(e, this, |kind| kind & !0x0600_0000);
            reopen_as(e, this, SILENT_LOOP, info)
        } else {
            0
        };
        if file == 0 {
            return opened(e, this, 0);
        }
    }
    let close = |e: &mut Engine| e.call(MMIO_CLOSE, &args![file, 0u32]).u32();
    let riff = at(0x9c);
    let chunk = at(0x38);
    if e.call(MMIO_DESCEND, &args![file, riff, 0u32, 0u32]).u32() == CHUNK_NOT_FOUND {
        close(e);
        return opened(e, this, 0);
    }
    e.mem.set_u32(chunk, FMT);
    let found = e
        .call(MMIO_DESCEND, &args![file, chunk, riff, 0x10u32])
        .u32();
    if found == CHUNK_NOT_FOUND || e.mem.u32(chunk + 4) < 0x10 {
        return close(e) & 0xffff_ff00;
    }
    let wave = at(0x14);
    e.call(MMIO_READ, &args![file, wave, 0x10u32]);
    if e.mem.u16(wave) != 1 {
        return close(e) & 0xffff_ff00;
    }
    e.call(MMIO_ASCEND, &args![file, chunk, 0u32]);
    e.mem.set_u32(chunk, DATA);
    e.call(MMIO_DESCEND, &args![file, chunk, riff, 0x10u32]);
    let data_size = e.mem.u32(chunk + 4);
    set_field(e, this, DATA_BYTES, data_size);
    set_field(e, this, SOUND_SIZE, data_size);
    set_field(e, this, BUFFER_DESC, 0x24);
    let kind = field(e, this, SOUND_TYPE_FLAGS);
    if e.mem.u16(wave + 2) > 1 && (kind & 1 == 0 || kind & 2 != 0) {
        update_kind(e, this, |kind| (kind | 1) & !2);
        if field(e, this, SOUND_TYPE_FLAGS) & 0x0800_0000 == 0 {
            e.call(PRINT, &args![MULTI_CHANNEL, filename]);
        }
    }
    if field(e, this, SOUND_TYPE_FLAGS) & 1 != 0 {
        set_field(e, this, BUFFER_FLAGS, 0x40);
        set_algorithm(e, this, GUID_NULL);
    } else {
        set_field(e, this, BUFFER_FLAGS, 0x30010);
        // The exe copies 0x18 words of the manager's settings (`+0x40`) and tests the ninth.
        let manager = e.mem.u32(AUDIO_MANAGER);
        let hrtf = e.mem.u32(manager.wrapping_add(0x60)) != 0;
        set_algorithm(e, this, if hrtf { HRTF_GUID } else { GUID_NULL });
    }
    let flags = field(e, this, BUFFER_FLAGS) | 0x2a0;
    set_field(e, this, BUFFER_FLAGS, flags);
    set_field(e, this, BUFFER_BYTES, data_size);
    let format = field(e, this, WAVE_FORMAT);
    e.call(MEMCPY, &args![format, wave, 0x10u32]);
    e.mem.set_u16(format + 0x10, 0);
    let rate = e.mem.u16(format + 4);
    e.mem.set_u16(this.addr() + SAMPLES_PER_SECOND, rate);
    e.mem.set_u16(this.addr() + MOD_SAMPLES_PER_SECOND, rate);
    let per_millisecond = (i32::from(rate) / 1000) as u32;
    let bytes_per_sample = (i32::from(e.mem.u16(format + 0xe)) / 8) as u32;
    let duration = data_size / bytes_per_sample / per_millisecond;
    set_field(e, this, DURATION, duration);
    let mut padding = 0u32;
    if duration as i32 <= 0x96 && !loops_or_streams(e, this) {
        let flags = field(e, this, BUFFER_FLAGS) & !0x200;
        set_field(e, this, BUFFER_FLAGS, flags);
        padding = 0xfa_u32
            .wrapping_sub(duration)
            .wrapping_mul(bytes_per_sample)
            .wrapping_mul(per_millisecond);
    }
    if !loops_or_streams(e, this) {
        let tail = if float_precision() {
            tail_padding::<f32>(e, data_size, bytes_per_sample, per_millisecond)
        } else {
            tail_padding::<f64>(e, data_size, bytes_per_sample, per_millisecond)
        };
        padding = padding.wrapping_add(tail);
    }
    let total = data_size.wrapping_add(padding);
    let samples = e.call(ALLOCATE, &args![MEMORY_MANAGER, total]).u32();
    set_field(e, this, SAMPLE_DATA, samples);
    if samples == 0 {
        close(e);
        return opened(e, this, 0);
    }
    e.call(MEMSET, &args![samples, 0u32, total]);
    let reader = at(0x88);
    e.call(MMIO_GET_INFO, &args![file, reader, 0u32]);
    let mut index = 0u32;
    while index < e.mem.u32(chunk + 4) {
        if e.mem.u32(reader + 0x1c) == e.mem.u32(reader + 0x20)
            && e.call(MMIO_ADVANCE, &args![file, reader, 0u32]).u32() != 0
        {
            close(e);
            return opened(e, this, 0);
        }
        let next = e.mem.u32(reader + 0x1c);
        let byte = e.mem.u8(next);
        e.mem.set_u8(samples.wrapping_add(index), byte);
        e.mem.set_u32(reader + 0x1c, next.wrapping_add(1));
        index = index.wrapping_add(1);
    }
    let bytes = padding.wrapping_add(data_size);
    for offset in [DATA_BYTES, BUFFER_BYTES, SOUND_SIZE] {
        set_field(e, this, offset, bytes);
    }
    set_field(
        e,
        this,
        DURATION,
        bytes / bytes_per_sample / per_millisecond,
    );
    if is_streaming(e, this) {
        e.call(MMIO_ASCEND, &args![file, chunk, 0u32]);
        e.mem.set_u32(chunk, SMPL);
        let found = e
            .call(MMIO_DESCEND, &args![file, chunk, riff, 0x10u32])
            .u32();
        if found == CHUNK_NOT_FOUND {
            e.mem.set_u32(chunk, FMT);
            close(e);
            e.call(PRINT, &args![MISSING_SMPL, filename]);
            return opened(e, this, 0);
        }
        let sample_chunk = at(0x130);
        e.call(MMIO_READ, &args![file, sample_chunk, 0x3cu32]);
        let start = e.mem.u32(sample_chunk + 0x2c);
        let end = e.mem.u32(sample_chunk + 0x30);
        set_field(e, this, LOOP_START, start);
        set_field(e, this, LOOP_END, end);
    }
    close(e);
    opened(e, this, 1)
}

/// The tail padding: `min(1000 ms, max(500 ms, size * 0.2))` of samples, truncated by the 64-bit
/// `FISTP` (its low word). The sizes come in by `FILD`, exact; the product rounds at the
/// thread's precision (0.2 is a widened float, so the `f64` product is exact below 2^29 bytes).
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn tail_padding<R: Real>(
    e: &Engine,
    size: u32,
    bytes_per_sample: u32,
    per_millisecond: u32,
) -> u32 {
    let samples = |milliseconds: u32| {
        f64::from(
            bytes_per_sample
                .wrapping_mul(milliseconds)
                .wrapping_mul(per_millisecond),
        )
    };
    let (half_second, second) = (samples(500), samples(1000));
    let scaled = R::narrow(f64::from(size) * double_at(e, FIFTH)).wide();
    let at_least_half = if half_second < scaled {
        scaled
    } else {
        half_second
    };
    let amount = if second <= at_least_half {
        second
    } else {
        at_least_half
    };
    let chopped: i64 = fistp_chop64(amount);
    chopped as u32
}

fn failed(e: &mut Engine, this: Ptr) -> bool {
    opened(e, this, 0) & 0xff != 0
}

/// Frees the sample data, when there is any, and clears the word.
fn free_samples(e: &mut Engine, this: Ptr) {
    let data = field(e, this, SAMPLE_DATA);
    if data != 0 {
        free(e, data);
        set_field(e, this, SAMPLE_DATA, 0);
    }
}

// Typed from 00aec530
/// `Prepare` (slot `0x28`): without a device it fails. A 3D sound gets distance attenuation
/// 10000. Sample data goes to a new buffer ([`prepare_buffer`]); a sound of 150 ms or more adds
/// the reverb buffer, type bit 0x80000 the effect ([`prepare_effect`]), and `BSGameSound`'s
/// `Prepare` answers. Every failure answers `AL` of the failed opened step.
pub fn prepare(e: &mut Engine, this: Ptr) -> bool {
    if field(e, this, DIRECT_SOUND) == 0 {
        return failed(e, this);
    }
    let format = field(e, this, WAVE_FORMAT);
    let bytes_per_sample = (i32::from(e.mem.u16(format + 0xe)) / 8) as u32;
    if is_3d(e, this) {
        e.mem.set_u16(this.addr() + DISTANCE_ATTENUATION, 10000);
    }
    if field(e, this, SAMPLE_DATA) != 0 && !prepare_buffer(e, this, bytes_per_sample) {
        return failed(e, this);
    }
    if field(e, this, DURATION) as i32 >= 0x96 {
        typed_call!(FAMILY, 0x00af_1430, add_second_buffer(e, this));
    }
    if field(e, this, SOUND_TYPE_FLAGS) & 0x8_0000 != 0 {
        prepare_effect(e, this);
    }
    e.call(GAME_SOUND_PREPARE, &args![this]).bool()
}

/// The buffer: a streaming sound is split first ([`prepare_stream`]); a short sound (below
/// 150 ms) that loops or streams drops buffer flag 0x200. The buffer is made (a failure prints
/// the multi-channel 3D or the too-small message and frees the data), its
/// `IDirectSoundBuffer8` asked for and, for a 3D sound, its 3D buffer set up (the far distance,
/// the start position through slot `0x50`, `FLT_MAX` away, the made buffer silent). Locked, it
/// gets the stream's intro (state 1 when the intro is longer than the buffer, else 2) or all the
/// data; then the data is freed and the volume applied. False when the open fails.
fn prepare_buffer(e: &mut Engine, this: Ptr, bytes_per_sample: u32) -> bool {
    if is_streaming(e, this) {
        prepare_stream(e, this, bytes_per_sample);
    }
    if (field(e, this, DURATION) as i32) < 0x96 && loops_or_streams(e, this) {
        let flags = field(e, this, BUFFER_FLAGS) & !0x200;
        set_field(e, this, BUFFER_FLAGS, flags);
    }
    let base = this.addr();
    let created = com(
        e,
        this,
        DIRECT_SOUND,
        0xc,
        &[base + BUFFER_DESC, base + CREATED_BUFFER, 0],
    );
    if (created as i32) < 0 {
        let channels = e.mem.u16(field(e, this, WAVE_FORMAT) + 2);
        if field(e, this, SOUND_TYPE_FLAGS) & 2 != 0 && channels > 1 {
            e.call(
                PRINT,
                &args![MULTI_CHANNEL_3D, u32::from(channels), base + FILENAME],
            );
        } else if created == DSERR_BUFFERTOOSMALL {
            e.call(PRINT, &args![TOO_SMALL, base + FILENAME]);
        }
        free_samples(e, this);
        return false;
    }
    com(e, this, CREATED_BUFFER, 0, &[IID_BUFFER_8, base + BUFFER]);
    if field(e, this, BUFFER) != 0 && field(e, this, SOUND_TYPE_FLAGS) & 2 != 0 {
        com(e, this, BUFFER, 0, &[IID_3D_BUFFER, base + BUFFER_3D]);
        let distance = quiet(e, FAR_DISTANCE);
        com(e, this, BUFFER_3D, SET_MIN_DISTANCE, &[distance, 1]);
        let coordinate = quiet(e, START_COORDINATE);
        e.vcall(base, 0x50, &[coordinate, coordinate, coordinate]);
        let far = quiet(e, FLT_MAX);
        set_field(e, this, DISTANCE_TO_LISTENER, far);
        com(e, this, CREATED_BUFFER, SET_VOLUME, &[SILENT as u32]);
    }
    let locked = e.with_stack(8, |e, locals| {
        let region = locals.addr();
        let region_bytes = region + 4;
        let bytes = field(e, this, DATA_BYTES);
        let result = com(
            e,
            this,
            BUFFER,
            LOCK,
            &[0, bytes, region, region_bytes, 0, 0, 0],
        );
        if (result as i32) < 0 {
            return false;
        }
        let target = e.mem.u32(region);
        let stream = field(e, this, STREAM);
        let intro_block = if stream != 0 {
            e.mem.u32(stream + 0x18)
        } else {
            0
        };
        if is_streaming(e, this) && stream != 0 && intro_block != 0 {
            let intro = e.mem.u32(stream + 8);
            if intro > bytes {
                e.call(MEMCPY, &args![target, intro_block, bytes]);
                e.mem.set_u32(stream + 4, bytes);
                e.mem.set_u32(stream, 1);
            } else {
                e.call(MEMCPY, &args![target, intro_block, intro]);
                e.mem.set_u32(stream + 4, 0);
                e.mem.set_u32(stream + 0x14, intro);
                e.mem.set_u32(stream, 2);
            }
        } else {
            let data = field(e, this, SAMPLE_DATA);
            e.call(MEMCPY, &args![target, data, bytes]);
        }
        let pointer = e.mem.u32(region);
        let length = e.mem.u32(region_bytes);
        com(e, this, BUFFER, UNLOCK, &[pointer, length, 0, 0]);
        true
    });
    if !locked {
        return false;
    }
    free_samples(e, this);
    apply_volume(e, this);
    true
}

/// The streaming split: a 0x24-byte state with the intro (`loop start * bps` bytes), the loop
/// (the rest) and the tail (`size - loop end * bps`, then 0x400 zero bytes) copied out of the
/// sample data into their own blocks; the buffer becomes half a second.
fn prepare_stream(e: &mut Engine, this: Ptr, bytes_per_sample: u32) {
    const EXTRA: u32 = 0x400;
    let stream = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x24u32]).u32();
    set_field(e, this, STREAM, stream);
    let size = field(e, this, DATA_BYTES);
    let intro = field(e, this, LOOP_START).wrapping_mul(bytes_per_sample);
    let tail = size.wrapping_sub(field(e, this, LOOP_END).wrapping_mul(bytes_per_sample));
    let middle = size.wrapping_sub(intro.wrapping_add(tail));
    let sizes = [intro, middle, tail];
    for (word, value) in [8, 0xc, 0x10].into_iter().zip(sizes) {
        e.mem.set_u32(stream + word, value);
    }
    let half_second = e.mem.u32(field(e, this, WAVE_FORMAT) + 8) >> 1;
    set_field(e, this, DATA_BYTES, half_second);
    set_field(e, this, BUFFER_BYTES, half_second);
    for word in [0x14, 0, 4] {
        e.mem.set_u32(stream + word, 0);
    }
    let blocks = [0x18, 0x1c, 0x20];
    for (block, bytes) in blocks
        .into_iter()
        .zip([intro, middle, tail.wrapping_add(EXTRA)])
    {
        let memory = e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
        e.mem.set_u32(stream + block, memory);
    }
    let mut source = field(e, this, SAMPLE_DATA);
    for (block, bytes) in blocks.into_iter().zip(sizes) {
        let target = e.mem.u32(stream + block);
        e.call(MEMCPY, &args![target, source, bytes]);
        source = source.wrapping_add(bytes);
    }
    let tail_end = e.mem.u32(stream + 0x20).wrapping_add(tail);
    e.call(MEMSET, &args![tail_end, 0u32, EXTRA]);
    e.mem.set_u32(stream + 0x10, tail.wrapping_add(EXTRA));
}

/// The effect: `SetFX` with one effect, then its parameters object (`+0x208`) gets the five
/// `float`s (the one at `011f7158`, 0, and those at `01030020`, `010a3dc4`, `01030020`).
fn prepare_effect(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x28, |e, locals| {
        let description = locals.addr();
        for (word, value) in [(0, 0x20), (4, 0), (0x18, 0), (0x1c, 0)] {
            e.mem.set_u32(description + word, value);
        }
        copy_guid(e, description + 8, EFFECT_GUID);
        com(e, this, BUFFER, 0x54, &[1, description, description + 0x20]);
    });
    let found = com(
        e,
        this,
        BUFFER,
        0x5c,
        &[EFFECT_GUID, 0, IID_EFFECT_PARAMETERS, base + EFFECT],
    );
    if (found as i32) < 0 {
        return;
    }
    let parameters = [
        quiet(e, EFFECT_FIRST),
        0,
        quiet(e, EFFECT_WIDE),
        quiet(e, EFFECT_MIDDLE),
        quiet(e, EFFECT_WIDE),
    ];
    for (word, value) in [0, 4, 8, 0xc, 0x10].into_iter().zip(parameters) {
        set_field(e, this, EFFECT_PARAMETERS + word, value);
    }
    com(e, this, EFFECT, 0xc, &[base + EFFECT_PARAMETERS]);
}

/// A product at the thread's precision (rounded to 24 bits on main).
fn multiply(a: f64, b: f64) -> f64 {
    let p = a * b;
    if float_precision() {
        round_to_24_bits(p)
    } else {
        p
    }
}

// Typed from 00aee580
/// `Update` (slot `0x44`; its word is not read; answer in `AL`). With a buffer and a device, the
/// buffer's status sets or clears state bit 0x20; a playing streaming sound feeds its buffer
/// ([`update_stream`], which can answer 0 at once), any other is kept in step with the manager
/// ([`update_synchronised`]). `UpdateEmitterPosition` (slot `0x40`) runs last; the answer is 1.
pub fn update(e: &mut Engine, this: Ptr, _unused: u32) -> u8 {
    if field(e, this, BUFFER) != 0 && field(e, this, DIRECT_SOUND) != 0 {
        let status = e.with_stack(4, |e, status| {
            com(e, this, BUFFER, GET_STATUS, &[status.addr()]);
            e.mem.u32(status.addr())
        });
        update_state(e, this, |flags| {
            if status & 1 != 0 {
                flags | 0x20
            } else {
                flags & !0x20
            }
        });
        let streaming = e.vcall(this.addr(), 4, &[]).bool()
            && is_streaming(e, this)
            && field(e, this, STREAM) != 0;
        if streaming {
            if !update_stream(e, this) {
                return 0;
            }
        } else {
            update_synchronised(e, this);
        }
    }
    e.vcall(this.addr(), 0x40, &[]);
    1
}

/// [`fill_sound_buffer`] at the stream's written count (`+4`) and cursor (`+0x14`).
fn stream_fill(e: &mut Engine, this: Ptr, length: u32, block: u32) {
    let stream = field(e, this, STREAM);
    let written = e.mem.u32(stream + 4);
    let at = e.mem.u32(stream + 0x14);
    typed_call!(
        FAMILY,
        0x00af_1c00,
        fill_sound_buffer(e, this, written, at, length, block)
    );
}

/// The streaming feed: from the stream's cursor to the play cursor (to the buffer's end when the
/// play cursor wrapped; nothing when it did not move: false). State 1 copies the intro until it
/// is done (then state 2), state 2 the loop (wrapping round it). State 4 restarts from the tail
/// for type bit 0x2000000 (state 6, or 5 when the tail fills the buffer; false) or stops into
/// state 3 for 0x4000000. State 5 copies the tail until it is done, then stops into state 6
/// and clears state bits 0x20 and 0x40. The stream's cursor becomes the play cursor (0 after a
/// wrap).
fn update_stream(e: &mut Engine, this: Ptr) -> bool {
    let cursor = e.with_stack(8, |e, cursors| {
        let play = cursors.addr();
        com(e, this, BUFFER, GET_CURRENT_POSITION, &[play, play + 4]);
        e.mem.u32(play)
    });
    let stream = field(e, this, STREAM);
    let at = e.mem.u32(stream + 0x14);
    let wrapped = at > cursor;
    let mut count = if wrapped {
        field(e, this, DATA_BYTES).wrapping_sub(at)
    } else if at < cursor {
        cursor - at
    } else {
        return false;
    };
    let left = |e: &Engine, size: u32| e.mem.u32(stream + size).wrapping_sub(e.mem.u32(stream + 4));
    match e.mem.u32(stream) {
        1 => {
            let block = e.mem.u32(stream + 0x18);
            if count < left(e, 8) {
                stream_fill(e, this, count, block);
                let written = e.mem.u32(stream + 4).wrapping_add(count);
                e.mem.set_u32(stream + 4, written);
            } else {
                stream_fill(e, this, left(e, 8), block);
                e.mem.set_u32(stream + 4, 0);
                e.mem.set_u32(stream, 2);
            }
        }
        2 if e.mem.u32(stream + 0xc) != 0 => {
            let mut rest = 0u32;
            let overflow = count > left(e, 0xc);
            if overflow {
                rest = count.wrapping_sub(left(e, 0xc));
                count = left(e, 0xc);
            }
            let block = e.mem.u32(stream + 0x1c);
            stream_fill(e, this, count, block);
            let written = e.mem.u32(stream + 4).wrapping_add(count) % e.mem.u32(stream + 0xc);
            e.mem.set_u32(stream + 4, written);
            if overflow {
                let at = e.mem.u32(stream + 0x14).wrapping_add(count);
                e.mem.set_u32(stream + 0x14, at);
                let block = e.mem.u32(stream + 0x1c);
                stream_fill(e, this, rest, block);
                e.mem.set_u32(stream + 4, rest);
            }
        }
        4 => {
            let kind = field(e, this, SOUND_TYPE_FLAGS);
            if kind & 0x0200_0000 != 0 {
                e.mem.set_u32(stream + 4, 0);
                let tail = e.mem.u32(stream + 0x10);
                let tail_block = e.mem.u32(stream + 0x20);
                let bytes = field(e, this, DATA_BYTES);
                com(e, this, BUFFER, STOP, &[]);
                com(e, this, BUFFER, SET_CURRENT_POSITION, &[0]);
                if bytes > tail {
                    typed_call!(
                        FAMILY,
                        0x00af_1c00,
                        fill_sound_buffer(e, this, 0, 0, tail, tail_block)
                    );
                    let rest = field(e, this, DATA_BYTES).wrapping_sub(tail);
                    typed_call!(
                        FAMILY,
                        0x00af_1c00,
                        fill_sound_buffer(e, this, 0, tail, rest, 0)
                    );
                    e.mem.set_u32(field(e, this, STREAM), 6);
                    com(e, this, BUFFER, PLAY, &[0, 0, 0]);
                } else {
                    typed_call!(
                        FAMILY,
                        0x00af_1c00,
                        fill_sound_buffer(e, this, 0, 0, bytes, tail_block)
                    );
                    com(e, this, BUFFER, PLAY, &[0, 0, 1]);
                    let stream = field(e, this, STREAM);
                    e.mem.set_u32(stream, 5);
                    let written = e.mem.u32(stream + 4).wrapping_add(bytes);
                    e.mem.set_u32(stream + 4, written);
                }
                let stream = field(e, this, STREAM);
                e.mem.set_u32(stream + 0x14, 0);
                return false;
            }
            if kind & 0x0400_0000 != 0 {
                e.mem.set_u32(stream, 3);
                com(e, this, BUFFER, STOP, &[]);
                com(e, this, BUFFER, PLAY, &[0, 0, 0]);
            }
        }
        5 => {
            let block = e.mem.u32(stream + 0x20);
            if count < left(e, 0x10) {
                stream_fill(e, this, count, block);
                let written = e.mem.u32(stream + 4).wrapping_add(count);
                e.mem.set_u32(stream + 4, written);
            } else {
                com(e, this, BUFFER, STOP, &[]);
                stream_fill(e, this, left(e, 0x10), block);
                com(e, this, BUFFER, PLAY, &[0, 0, 0]);
                e.mem.set_u32(stream, 6);
                update_state(e, this, |flags| flags & !0x60);
            }
        }
        _ => {}
    }
    e.mem
        .set_u32(stream + 0x14, if wrapped { 0 } else { cursor });
    true
}

/// For a playing sound with type bit 0x1000000: pauses (slot `0x34`, state bit 0x100000) or
/// resumes (slot `0x30`) with the manager's pause flag (`+0x1c` bit 0). Unpaused, its play
/// position in milliseconds (`cursor / (nAvgBytesPerSec / 1000)`, truncated) is compared with
/// the manager's clock (`+0x14`) since `iSynchStartTime`; past 50 ms of drift the cursor moves by
/// the drift (clamped to the sound), unless that lands past 1.1 times the duration: then the
/// sound stops (slot `0x38`) with a 100 ms clean-up delay, no start time and the bit dropped.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn update_synchronised(e: &mut Engine, this: Ptr) {
    if !e.vcall(this.addr(), 4, &[]).bool() || field(e, this, SOUND_TYPE_FLAGS) & 0x0100_0000 == 0 {
        return;
    }
    let manager = e.mem.u32(AUDIO_MANAGER);
    let paused = e.mem.u32(manager.wrapping_add(0x1c)) & 1 != 0;
    let held = state(e, this) & 0x10_0000 != 0;
    if !held && paused {
        update_state(e, this, |flags| flags | 0x10_0000);
        e.vcall(this.addr(), 0x34, &[]);
    } else if held && !paused {
        update_state(e, this, |flags| flags & !0x10_0000);
        e.vcall(this.addr(), 0x30, &[0]);
    }
    if state(e, this) & 0x10_0000 != 0 {
        return;
    }
    let (cursor, average) = e.with_stack(0x18, |e, locals| {
        let format = locals.addr();
        let cursor = format + 0x14;
        e.call(MEMSET, &args![format, 0u32, 0x12u32]);
        e.mem.set_u32(cursor, 0);
        com(e, this, BUFFER, GET_CURRENT_POSITION, &[cursor, 0]);
        com(e, this, BUFFER, GET_FORMAT, &[format, 0x12, 0]);
        (e.mem.u32(cursor), e.mem.u32(format + 8))
    });
    let rate = divide(f64::from(average), double_at(e, THOUSAND));
    let answer: u32 = e.call(FTOL2, &args![rate]).u32();
    let per_millisecond = answer as i32;
    let chopped: i64 = fistp_chop64(divide(f64::from(cursor), rate));
    let played = chopped as u32;
    let manager = e.mem.u32(AUDIO_MANAGER);
    let now = e.mem.u32(manager.wrapping_add(0x14));
    let elapsed = now.wrapping_sub(field(e, this, SYNCH_START_TIME));
    let drift = elapsed.wrapping_sub(played) as i32;
    if drift <= 0x32 && drift.wrapping_neg() <= 0x32 {
        return;
    }
    let target = drift
        .wrapping_mul(per_millisecond)
        .wrapping_add(cursor as i32);
    let length = (field(e, this, DURATION) as i32).wrapping_mul(per_millisecond);
    let limit = multiply(f64::from(length), double_at(e, NEAR_ONLY_LIMIT));
    if limit < f64::from(target) {
        set_field(e, this, CLEANUP_DELAY, 100);
        set_field(e, this, SYNCH_START_TIME, 0);
        update_kind(e, this, |kind| kind & !0x0100_0000);
        e.vcall(this.addr(), 0x38, &[]);
        return;
    }
    let target = if target > length {
        length
    } else if target < 0 {
        0
    } else {
        target
    };
    com(e, this, BUFFER, SET_CURRENT_POSITION, &[target as u32]);
}

/// The message `Copy` prints for a failed `CreateSoundBuffer`.
fn create_buffer_message(result: u32) -> u32 {
    match result {
        0x8878_000a => 0x010a_4168, // DSERR_ALLOCATED
        0x8878_001e => 0x010a_40b0, // DSERR_CONTROLUNAVAIL
        0x8007_000e => 0x010a_3f84, // E_OUTOFMEMORY
        0x8000_4001 => 0x010a_3f0c, // E_NOTIMPL (DSERR_UNSUPPORTED)
        0x8004_0110 => 0x010a_3fc0, // CLASS_E_NOAGGREGATION
        0x8007_0057 => 0x010a_3ffc, // E_INVALIDARG
        0x8878_0032 => 0x010a_4038, // DSERR_INVALIDCALL
        0x8878_0064 => 0x010a_4130, // DSERR_BADFORMAT
        0x8878_00aa => 0x010a_3f48, // DSERR_UNINITIALIZED
        0x8878_00b4 => 0x010a_40f0, // DSERR_BUFFERTOOSMALL
        0x8878_00be => 0x010a_4074, // DSERR_DS8_REQUIRED
        _ => 0x010a_3ed0,           // "- unknown warning"
    }
}

/// `nMod * nRate / nOldRate`: the modified rate keeps its ratio to the rate (the ratio stored as
/// a `float`, the product truncated), at the thread's precision.
#[allow(clippy::cast_possible_truncation)] // the exe keeps the low word (a 16-bit store, FISTP's low half)
fn keep_ratio<R: Real>(modified: u16, old_rate: u16, rate: u16) -> u16 {
    let ratio = (R::narrow(f64::from(modified)) / R::narrow(f64::from(old_rate))).store();
    let chopped: i32 = fistp_chop((R::narrow(f64::from(rate)) * R::load(ratio)).wide());
    chopped as u16
}

// Typed from 00af0630
/// `Copy` (slot `0x2c`: the source sound and a byte). A source with sample data is prepared
/// first (its slot `0x28`), then `BSGameSound::Copy` runs. The buffers are cleared; the sizes,
/// rates and device come from the source. With a source buffer, a new one is made like it (see
/// [`copy_buffer`]).
pub fn copy(e: &mut Engine, this: Ptr, source: Ptr, load: u32) {
    if field(e, source, SAMPLE_DATA) != 0 {
        e.vcall(source.addr(), 0x28, &[]);
    }
    e.call(GAME_SOUND_COPY, &args![this, source, 1u32]);
    for offset in [SECOND_BUFFER, BUFFER_1D0, BUFFER_1D8] {
        set_field(e, this, offset, 0);
    }
    let audio = field(e, source, AUDIO_DATA_SIZE);
    set_field(e, this, AUDIO_DATA_SIZE, audio);
    let bytes = field(e, source, DATA_BYTES);
    set_field(e, this, DATA_BYTES, bytes);
    set_field(e, this, SOUND_SIZE, bytes);
    for offset in [SAMPLES_PER_SECOND, MOD_SAMPLES_PER_SECOND] {
        let rate = e.mem.u16(source.addr() + offset);
        e.mem.set_u16(this.addr() + offset, rate);
    }
    set_field(e, this, BUFFER, 0);
    set_field(e, this, BUFFER_3D, 0);
    let device = field(e, source, DIRECT_SOUND);
    set_field(e, this, DIRECT_SOUND, device);
    if source.addr() == 0 || field(e, source, BUFFER) == 0 {
        return;
    }
    if field(e, this, SOUND_TYPE_FLAGS) & 3 == 0 {
        update_kind(e, this, |kind| kind | 1);
    }
    e.with_stack(0x24, |e, locals| {
        copy_buffer(e, this, source, load, locals.addr())
    });
}

/// The new buffer: the description gets the source's size and format and flags 0x40 (2D, or more
/// than one channel) or 0x30010 (3D), with 0x2a0; a sound of at most 150 ms drops flag 0x200 and,
/// unless it loops or streams, is padded to 250 ms. The duration, the 3D algorithm and the
/// rates follow. A failed `CreateSoundBuffer` prints its message. Both buffers are locked whole,
/// the source's bytes copied and both unlocked (the new one even when the source's lock fails; a
/// failed lock of the new one ends it), the buffer and its 3D buffer asked for (the far distance
/// set), a streaming source's stream copied, the state cleared, the sound opened and, with the
/// byte, prepared (slot `0x28`).
fn copy_buffer(e: &mut Engine, this: Ptr, source: Ptr, load: u32, locals: u32) {
    let new = [locals, locals + 4, locals + 8, locals + 0xc];
    let old = [locals + 0x10, locals + 0x14, locals + 0x18, locals + 0x1c];
    let written = locals + 0x20;
    set_field(e, this, BUFFER_DESC, 0x24);
    let bytes = field(e, source, BUFFER_BYTES);
    set_field(e, this, BUFFER_BYTES, bytes);
    let format = field(e, this, WAVE_FORMAT);
    com(e, source, BUFFER, GET_FORMAT, &[format, 0x12, written]);
    let kind = field(e, this, SOUND_TYPE_FLAGS);
    if kind & 1 != 0 || (format != 0 && e.mem.u16(format + 2) > 1) {
        set_field(e, this, BUFFER_FLAGS, 0x40);
    } else if kind & 2 != 0 {
        set_field(e, this, BUFFER_FLAGS, 0x30010);
    }
    let flags = field(e, this, BUFFER_FLAGS) | 0x2a0;
    set_field(e, this, BUFFER_FLAGS, flags);
    let sample_bytes = u32::from(e.mem.u16(format + 0xe)) >> 3;
    let per_millisecond = u32::from(e.mem.u16(this.addr() + SAMPLES_PER_SECOND)) / 1000;
    let mut padding = 0u32;
    let duration = field(e, this, DURATION);
    if duration as i32 <= 0x96 {
        let flags = field(e, this, BUFFER_FLAGS) & !0x200;
        set_field(e, this, BUFFER_FLAGS, flags);
        if !loops_or_streams(e, this) {
            padding = 0xfa_u32
                .wrapping_sub(duration)
                .wrapping_mul(sample_bytes)
                .wrapping_mul(per_millisecond);
        }
    }
    let total = padding.wrapping_add(field(e, this, DATA_BYTES));
    for offset in [DATA_BYTES, BUFFER_BYTES, SOUND_SIZE] {
        set_field(e, this, offset, total);
    }
    set_field(e, this, DURATION, total / sample_bytes / per_millisecond);
    let hrtf = {
        let manager = e.mem.u32(AUDIO_MANAGER);
        e.mem.u32(manager.wrapping_add(0x60)) != 0
    };
    let two_d = field(e, this, SOUND_TYPE_FLAGS) & 1 != 0;
    set_algorithm(e, this, if !two_d && hrtf { HRTF_GUID } else { GUID_NULL });
    let modified = e.mem.u16(this.addr() + MOD_SAMPLES_PER_SECOND);
    let old_rate = e.mem.u16(this.addr() + SAMPLES_PER_SECOND);
    let rate = e.mem.u16(format + 4);
    e.mem.set_u16(this.addr() + SAMPLES_PER_SECOND, rate);
    let kept = if float_precision() {
        keep_ratio::<f32>(modified, old_rate, rate)
    } else {
        keep_ratio::<f64>(modified, old_rate, rate)
    };
    e.mem.set_u16(this.addr() + MOD_SAMPLES_PER_SECOND, kept);
    let sample_bytes = u32::from(e.mem.u16(format + 0xe)) >> 3;
    let per_millisecond = u32::from(rate) / 1000;
    set_field(e, this, DURATION, total / sample_bytes / per_millisecond);
    let base = this.addr();
    let result = com(
        e,
        this,
        DIRECT_SOUND,
        0xc,
        &[base + BUFFER_DESC, base + CREATED_BUFFER, 0],
    );
    if (result as i32) < 0 {
        e.with_stack(0x100, |e, message| {
            let text = create_buffer_message(result);
            e.call(STRCPY_S, &args![message.addr(), 0xffu32, text]);
            e.call(PRINT, &args![message.addr()]);
        });
        return;
    }
    let locked = com(
        e,
        this,
        CREATED_BUFFER,
        LOCK,
        &[0, 0, new[0], new[1], new[2], new[3], 2],
    );
    if (locked as i32) < 0 {
        return;
    }
    let source_locked = com(
        e,
        source,
        BUFFER,
        LOCK,
        &[0, 0, old[0], old[1], old[2], old[3], 2],
    );
    if source_locked as i32 >= 0 {
        let count = field(e, this, BUFFER_BYTES);
        let from = e.mem.u32(old[0]);
        let to = e.mem.u32(new[0]);
        e.call(MEMCPY, &args![to, from, count]);
        let words = old.map(|local| e.mem.u32(local));
        com(e, source, BUFFER, UNLOCK, &words);
    }
    let words = new.map(|local| e.mem.u32(local));
    com(e, this, CREATED_BUFFER, UNLOCK, &words);
    com(e, this, CREATED_BUFFER, 0, &[IID_BUFFER_8, base + BUFFER]);
    if field(e, this, BUFFER) != 0 && field(e, this, SOUND_TYPE_FLAGS) & 2 != 0 {
        com(e, this, BUFFER, 0, &[IID_3D_BUFFER, base + BUFFER_3D]);
        if field(e, this, BUFFER_3D) != 0 {
            let distance = quiet(e, FAR_DISTANCE);
            com(e, this, BUFFER_3D, SET_MIN_DISTANCE, &[distance, 1]);
        }
    }
    if is_streaming(e, source) && field(e, source, STREAM) != 0 {
        copy_stream(e, this, source);
    }
    set_field(e, this, STATE_FLAGS, 0);
    opened(e, this, 1);
    if load & 0xff != 0 {
        e.vcall(this.addr(), 0x28, &[]);
    }
}

/// A new 0x24-byte stream with the source's intro, loop and tail lengths, cleared state and
/// cursors, and copies of its three blocks.
fn copy_stream(e: &mut Engine, this: Ptr, source: Ptr) {
    let stream = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x24u32]).u32();
    set_field(e, this, STREAM, stream);
    let from = field(e, source, STREAM);
    for offset in [8, 0x10, 0xc] {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(stream + offset, value);
    }
    for offset in [0x14, 0, 4] {
        e.mem.set_u32(stream + offset, 0);
    }
    let blocks = [(8, 0x18), (0xc, 0x1c), (0x10, 0x20)];
    for (length, block) in blocks {
        let size = e.mem.u32(stream + length);
        let memory = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.mem.set_u32(stream + block, memory);
    }
    for (length, block) in blocks {
        let size = e.mem.u32(stream + length);
        let source_block = e.mem.u32(from + block);
        let target = e.mem.u32(stream + block);
        e.call(MEMCPY, &args![target, source_block, size]);
    }
}

/// The functions typed so far, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_1ba0, ensure_device(Ptr) -> u8),
        entry!(0x00af_13f0, set_inaudible(Ptr, u32)),
        entry!(0x00ae_fcf0, set_emitter_position(Ptr, f32, f32, f32)),
        entry!(0x00ae_fd20, emitter_position(Ptr, Ptr) -> Ptr),
        entry!(0x00af_1c00, fill_sound_buffer(Ptr, u32, u32, u32, u32) -> u8),
        entry!(0x00ae_d420, pause(Ptr) -> u32),
        entry!(0x00ae_d4c0, stop(Ptr) -> u32),
        entry!(0x00ae_d080, play(Ptr, u32) -> u32),
        entry!(0x00ae_d660, set_volume(Ptr, f32) -> u8),
        entry!(0x00ae_fda0, set_min_max(Ptr, f32, f32)),
        entry!(0x00ae_ff60, set_attenuation_curve(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00af_0320, seek(Ptr, u32)),
        entry!(0x00ae_afb0, destroy(Ptr)),
        entry!(0x00af_1cc0, delete(Ptr, u32) -> Ptr),
        entry!(0x00af_1af0, release_second_buffers(Ptr)),
        entry!(0x00ae_fd90, ignore_three(Ptr, u32, u32, u32)),
        entry!(0x00ae_abf0, seek_callback(u32, u32, u32, u32) -> i32),
        entry!(0x00af_1cf0, seek_callback_2(u32, u32, u32, u32) -> i32),
        entry!(0x00af_1d20, construct_reader(Ptr) -> Ptr),
        entry!(0x00af_1d80, destroy_reader(Ptr)),
        entry!(0x00af_2100, decode(Ptr, u32, u32) -> u32),
        entry!(0x00af_2180, read_callback(u32, u32, u32, u32) -> u32),
        entry!(0x00af_2200, seek_reader_file(u32, u32, u32, u32) -> u32),
        entry!(0x00af_2290, tell_callback(u32) -> u32),
        entry!(0x00ae_ac20, construct_named(Ptr, u32) -> Ptr),
        entry!(0x00ae_ae10, construct(Ptr) -> Ptr),
        entry!(0x00af_0400, io_procedure(u32, u32, u32, u32) -> u32),
        entry!(0x00af_1e00, open_reader(Ptr, u32) -> u8),
        entry!(0x00ae_f090, place(Ptr, f32, f32, f32)),
        entry!(0x00ae_d990, update_position(Ptr)),
        entry!(0x00ae_bff0, open_ogg(Ptr) -> u32),
        entry!(0x00af_2230, close_callback(u32) -> i32),
        entry!(0x00af_1430, add_second_buffer(Ptr) -> u8),
        entry!(0x00ae_b270, open(Ptr) -> u32),
        entry!(0x00ae_c530, prepare(Ptr) -> bool),
        entry!(0x00ae_e580, update(Ptr, u32) -> u8),
        entry!(0x00af_0630, copy(Ptr, Ptr, u32)),
    ]
}
