//! `BSWin32GameSound` (RTTI `.?AVBSWin32GameSound@@`, vtable `010a3bf4`): the PC class over
//! `BSGameSound` (Xbox PDB; its first 0x198 bytes), with the `IDirectSound8`, its buffers and the
//! streaming state after them. Translated from
//! `crates/engine-fallout-unplaced-b/src/units/unplaced/run_00aeabf0.rs`, whose comments say
//! where each PC-only field was read.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, AbiFn, Engine};

/// The audio manager (`BSAudioManager *`) whose `+0x38` is the `IDirectSound8`.
const AUDIO_MANAGER: u32 = 0x011f_6d98;
/// `memset` / `memcpy` (CRT, `cdecl`).
const MEMSET: u32 = 0x00ec_61c0;
const MEMCPY: u32 = 0x00ec_44d0;
/// `BSGameSound`'s 3D tests (`bsgamesound.cpp`).
const IS_3D: u32 = 0x00ae_9cf0;
const IS_3D_OTHER: u32 = 0x00ae_9d10;
/// `E_FAIL`.
const E_FAIL: u32 = 0x8000_4005;

// `BSGameSound` fields (Xbox PDB names, PC offsets).
const SOUND_TYPE_FLAGS: u32 = 0x08;
const STATE_FLAGS: u32 = 0x10;

// `BSWin32GameSound`'s own fields.
/// The `IDirectSound8` the sound was made with.
const DIRECT_SOUND: u32 = 0x198;
/// The sound's `IDirectSoundBuffer8`.
const BUFFER: u32 = 0x19c;
/// A second `IDirectSoundBuffer` played and stopped along with the first.
const SECOND_BUFFER: u32 = 0x1a0;
/// The emitter position (`NiPoint3`).
const POSITION: u32 = 0x218;
/// The streaming state; its first word is the stream's state number.
const STREAM: u32 = 0x228;

// `IDirectSoundBuffer` slots.
const LOCK: u32 = 0x2c;
const SET_CURRENT_POSITION: u32 = 0x34;
const STOP: u32 = 0x48;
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
    ]
}
