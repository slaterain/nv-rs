//! Sound handle operations from FalloutNV.exe 1.4.0.525.
//! The assumed state can differ from the manager's actual playback state.
use crate::image;
use engine_core::{args, entry, AbiFn, Engine, Ptr, Ret};

image! {
 pub struct Handle / HandleImage: 12 {
 0 id: u32,
 4 assume_success: bool,
 5 padding: [u8;3],
 8 state: u32,
 }
}
const NO_SOUND: u32 = u32::MAX;
const STATE_PLAYING: u32 = 1;
const STATE_STOPPED: u32 = 2;
const STATE_PAUSED: u32 = 3;

/// The largest call forwards five words in addition to the manager and id.
/// Read the id before acquiring the manager, as the original call does.
fn dispatch<const N: usize>(e: &mut Engine, h: Ptr<Handle>, method: u32, tail: [u32; N]) -> Ret {
    let id = e.get(h, Handle::id);
    let manager = e.call(0x00ad_9060, &[]).u32();
    let mut words = [0; 7];
    words[0] = manager;
    words[1] = id;
    words[2..2 + N].copy_from_slice(&tail);
    e.call(method, &words[..2 + N])
}

/// Completion can be synchronous even when the handle is empty.
fn callback_gate(e: &mut Engine, callback: u32, arg: u32, status: u32) {
    let audio = e.mem.u32(0x011f_6d98);
    if e.mem.u8(audio + 4) == 0 && callback != 0 {
        e.call(callback, &args![arg, status]);
    }
}
// Typed from 00ad8830
pub fn play(e: &mut Engine, this: Ptr<Handle>, flag: u8) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_PLAYING);
    dispatch(e, this, 0x00ad_b3e0, [u32::from(flag)]).bool()
}

// Typed from 00ad8870
pub fn play_after(e: &mut Engine, this: Ptr<Handle>, first: u32, second: u32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_PLAYING);
    dispatch(e, this, 0x00ad_b4e0, [first, second]).bool()
}

// Typed from 00ad88b0
pub fn pause(e: &mut Engine, this: Ptr<Handle>) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_PAUSED);
    dispatch(e, this, 0x00ad_b590, []).bool()
}

// Typed from 00ad88f0
pub fn stop(e: &mut Engine, this: Ptr<Handle>) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_STOPPED);
    dispatch(e, this, 0x00ad_b610, []).bool()
}

// Typed from 00ad8930
pub fn is_playing(e: &mut Engine, this: Ptr<Handle>) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    if e.get(this, Handle::assume_success) {
        return e.get(this, Handle::state) == STATE_PLAYING;
    }
    dispatch(e, this, 0x00ad_c910, []).bool()
}

// Typed from 00ad8980
pub fn fn_00ad8980(e: &mut Engine, this: Ptr<Handle>) -> u32 {
    if e.get(this, Handle::id) == NO_SOUND {
        return 0;
    }
    dispatch(e, this, 0x00ad_c9a0, []).u32()
}

// Typed from 00ad89b0
pub fn set_static_attenuation(e: &mut Engine, this: Ptr<Handle>, attenuation: u16) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_b720, [u32::from(attenuation)]).bool()
}

// Typed from 00ad89e0
pub fn set_volume(e: &mut Engine, this: Ptr<Handle>, volume: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_c0d0, [volume.to_bits()]).bool()
}

// Typed from 00ad8a20
pub fn get_volume(e: &mut Engine, this: Ptr<Handle>) -> f32 {
    if e.get(this, Handle::id) == NO_SOUND {
        return 0.0;
    }
    dispatch(e, this, 0x00ad_c8b0, []).f32()
}

// Typed from 00ad8a50
pub fn fn_00ad8a50(e: &mut Engine, this: Ptr<Handle>, value: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_b7c0, [value.to_bits()]).bool()
}

// Typed from 00ad8a90
pub fn set_mod_frequency(e: &mut Engine, this: Ptr<Handle>, frequency: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_b850, [frequency.to_bits()]).bool()
}

// Typed from 00ad8ad0
pub fn fn_00ad8ad0(e: &mut Engine, this: Ptr<Handle>, value: u8) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_b8e0, [u32::from(value)]).bool()
}

// Typed from 00ad8b00
pub fn fn_00ad8b00(e: &mut Engine, this: Ptr<Handle>, value: u32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_b960, [value]).bool()
}

// Typed from 00ad8b30
pub fn get_duration(e: &mut Engine, this: Ptr<Handle>) -> u32 {
    if e.get(this, Handle::id) == NO_SOUND {
        return 0;
    }
    dispatch(e, this, 0x00ad_c830, []).u32()
}

// Typed from 00ad8b60
pub fn set_position(e: &mut Engine, this: Ptr<Handle>, x: f32, y: f32, z: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(
        e,
        this,
        0x00ad_b970,
        [x.to_bits(), y.to_bits(), z.to_bits()],
    )
    .bool()
}

// Typed from 00ad8ba0
pub fn fn_00ad8ba0(e: &mut Engine, this: Ptr<Handle>, x: f32, y: f32, z: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(
        e,
        this,
        0x00ad_b9f0,
        [x.to_bits(), y.to_bits(), z.to_bits()],
    )
    .bool()
}

// Typed from 00ad8be0
pub fn set_min_max(e: &mut Engine, this: Ptr<Handle>, min: f32, max: f32) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_ba70, [min.to_bits(), max.to_bits()]);
}

// Typed from 00ad8c20
pub fn fn_00ad8c20(
    e: &mut Engine,
    this: Ptr<Handle>,
    value_1: u16,
    value_2: u16,
    value_3: u16,
    value_4: u16,
    value_5: u16,
) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(
        e,
        this,
        0x00ad_bb30,
        [
            u32::from(value_1),
            u32::from(value_2),
            u32::from(value_3),
            u32::from(value_4),
            u32::from(value_5),
        ],
    );
}

// Typed from 00ad8c70
pub fn fn_00ad8c70(e: &mut Engine, this: Ptr<Handle>, value: u16) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_bec0, [u32::from(value)]);
}

// Typed from 00ad8ca0
pub fn fn_00ad8ca0(e: &mut Engine, this: Ptr<Handle>, x: f32, y: f32, z: f32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(
        e,
        this,
        0x00ad_bf40,
        [x.to_bits(), y.to_bits(), z.to_bits()],
    )
    .bool()
}

// Typed from 00ad8ce0
pub fn is_valid(e: &mut Engine, this: Ptr<Handle>) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_c7d0, []).bool()
}

// Typed from 00ad8d10
pub fn release(e: &mut Engine, this: Ptr<Handle>) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    let released = dispatch(e, this, 0x00ad_bf50, []).bool();
    if released {
        e.set(this, Handle::id, NO_SOUND);
    }
    released
}

// Typed from 00ad8d60
pub fn fn_00ad8d60(e: &mut Engine, this: Ptr<Handle>, value: u32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_PLAYING);
    dispatch(e, this, 0x00ad_c670, [value]);
    true
}

// Typed from 00ad8da0
pub fn fade_out_and_release(e: &mut Engine, this: Ptr<Handle>, fade_time: u32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    dispatch(e, this, 0x00ad_c560, [fade_time, 0x26]);
    e.set(this, Handle::id, NO_SOUND);
    true
}

// Typed from 00ad8de0
pub fn fade_out(e: &mut Engine, this: Ptr<Handle>, fade_time: u32) -> bool {
    if e.get(this, Handle::id) == NO_SOUND {
        return false;
    }
    e.set(this, Handle::state, STATE_STOPPED);
    dispatch(e, this, 0x00ad_c560, [fade_time, 0]);
    true
}

// Typed from 00ad8e20
pub fn fn_00ad8e20(e: &mut Engine, this: Ptr<Handle>, first: u8, second: u8) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c4e0, [u32::from(first), u32::from(second)]);
}

// Typed from 00ad8e60
pub fn set_completion_callback(
    e: &mut Engine,
    this: Ptr<Handle>,
    callback: u32,
    callback_argument: u32,
) {
    callback_gate(e, callback, callback_argument, 0);
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_bfd0, [callback, callback_argument]);
}

// Typed from 00ad8ec0
pub fn fn_00ad8ec0(e: &mut Engine, this: Ptr<Handle>, callback: u32, callback_argument: u32) {
    callback_gate(e, callback, callback_argument, 0x1388);
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c050, [callback, callback_argument]);
}

// Typed from 00ad8f20
pub fn set_object_to_follow(e: &mut Engine, this: Ptr<Handle>, object: u32) {
    if e.get(this, Handle::id) == NO_SOUND || object == 0 {
        return;
    }
    let callback = e.global::<u32>(0x011f_6e08);
    if callback != 0 {
        e.call(callback, &args![object]);
    }
    dispatch(e, this, 0x00ad_c1e0, [object]);
}

// Typed from 00ad8f70
pub fn fn_00ad8f70(e: &mut Engine, this: Ptr<Handle>, value: u32) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c260, [value]);
}

// Typed from 00ad8fa0
pub fn fn_00ad8fa0(e: &mut Engine, this: Ptr<Handle>, value: u8) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c2e0, [u32::from(value)]);
}

// Typed from 00ad8fd0
pub fn set_synch_start_time(e: &mut Engine, this: Ptr<Handle>, start_time: u32) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c360, [start_time]);
}

// Typed from 00ad9000
pub fn fn_00ad9000(e: &mut Engine, this: Ptr<Handle>) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c3e0, []);
}

// Typed from 00ad9030
pub fn set_priority(e: &mut Engine, this: Ptr<Handle>, priority: u32) {
    if e.get(this, Handle::id) == NO_SOUND {
        return;
    }
    dispatch(e, this, 0x00ad_c460, [priority]);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ad_8830, play(Ptr<Handle>, u8) -> bool),
        entry!(0x00ad_8870, play_after(Ptr<Handle>, u32, u32) -> bool),
        entry!(0x00ad_88b0, pause(Ptr<Handle>) -> bool),
        entry!(0x00ad_88f0, stop(Ptr<Handle>) -> bool),
        entry!(0x00ad_8930, is_playing(Ptr<Handle>) -> bool),
        entry!(0x00ad_8980, fn_00ad8980(Ptr<Handle>) -> u32),
        entry!(
            0x00ad_89b0,
            set_static_attenuation(Ptr<Handle>, u16) -> bool
        ),
        entry!(0x00ad_89e0, set_volume(Ptr<Handle>, f32) -> bool),
        entry!(0x00ad_8a20, get_volume(Ptr<Handle>) -> f32),
        entry!(0x00ad_8a50, fn_00ad8a50(Ptr<Handle>, f32) -> bool),
        entry!(0x00ad_8a90, set_mod_frequency(Ptr<Handle>, f32) -> bool),
        entry!(0x00ad_8ad0, fn_00ad8ad0(Ptr<Handle>, u8) -> bool),
        entry!(0x00ad_8b00, fn_00ad8b00(Ptr<Handle>, u32) -> bool),
        entry!(0x00ad_8b30, get_duration(Ptr<Handle>) -> u32),
        entry!(
            0x00ad_8b60,
            set_position(Ptr<Handle>, f32, f32, f32) -> bool
        ),
        entry!(0x00ad_8ba0, fn_00ad8ba0(Ptr<Handle>, f32, f32, f32) -> bool),
        entry!(0x00ad_8be0, set_min_max(Ptr<Handle>, f32, f32)),
        entry!(
            0x00ad_8c20,
            fn_00ad8c20(Ptr<Handle>, u16, u16, u16, u16, u16)
        ),
        entry!(0x00ad_8c70, fn_00ad8c70(Ptr<Handle>, u16)),
        entry!(0x00ad_8ca0, fn_00ad8ca0(Ptr<Handle>, f32, f32, f32) -> bool),
        entry!(0x00ad_8ce0, is_valid(Ptr<Handle>) -> bool),
        entry!(0x00ad_8d10, release(Ptr<Handle>) -> bool),
        entry!(0x00ad_8d60, fn_00ad8d60(Ptr<Handle>, u32) -> bool),
        entry!(0x00ad_8da0, fade_out_and_release(Ptr<Handle>, u32) -> bool),
        entry!(0x00ad_8de0, fade_out(Ptr<Handle>, u32) -> bool),
        entry!(0x00ad_8e20, fn_00ad8e20(Ptr<Handle>, u8, u8)),
        entry!(0x00ad_8e60, set_completion_callback(Ptr<Handle>, u32, u32)),
        entry!(0x00ad_8ec0, fn_00ad8ec0(Ptr<Handle>, u32, u32)),
        entry!(0x00ad_8f20, set_object_to_follow(Ptr<Handle>, u32)),
        entry!(0x00ad_8f70, fn_00ad8f70(Ptr<Handle>, u32)),
        entry!(0x00ad_8fa0, fn_00ad8fa0(Ptr<Handle>, u8)),
        entry!(0x00ad_8fd0, set_synch_start_time(Ptr<Handle>, u32)),
        entry!(0x00ad_9000, fn_00ad9000(Ptr<Handle>)),
        entry!(0x00ad_9030, set_priority(Ptr<Handle>, u32)),
    ]
}
