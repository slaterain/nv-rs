//! Helpers shared by the Havok SDK natives: the monitor (timer) stream's records, the profiling
//! labels and the SSE lane maths the agent functions use.
//!
//! The time stamp of a record is the low word of the CPU's counter, which the engine has no model
//! of; like the translations it is the host clock. Tests leave the stream without room, so no
//! record with a time stamp is written (see the note in `typed_havok.rs`).

// The lane helpers are used as the units that need them are converted.
#![allow(dead_code)]

use engine_core::Engine;

/// `TlsGetValue` import slot and the TLS index of Havok's monitor (timer) stream.
pub(super) const TLS_GET_VALUE: u32 = 0x00fd_f044;
pub(super) const MONITOR_SLOT: u32 = 0x0126_835c;
/// The end label every profiling sequence closes with.
pub(super) const PROFILE_END: u32 = 0x010c_41f8;

/// Low word of the time-stamp counter (`RDTSC`); the engine has no model of it and the host
/// clock stands in.
#[allow(clippy::cast_possible_truncation)] // the exe keeps only the low word of the counter
pub(super) fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// The thread's monitor stream (`TlsGetValue` of the index at `0126835c`).
pub(super) fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &engine_core::args![index]).u32()
}

/// Appends a 12-byte timer record `(label, time stamp)` while the stream's cursor (+4) is below
/// its limit (+0xC).
pub(super) fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}

/// Appends a 16-byte start record: `first` at +0, the time stamp at +4 and `second` at +0xC.
pub(super) fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

/// Four lanes of a vector register.
pub(super) type Lanes = [f32; 4];

/// The four lanes of the vector at `addr`.
pub(super) fn load4(e: &Engine, addr: u32) -> Lanes {
    [0, 4, 8, 12].map(|offset| e.mem.f32(addr + offset))
}

/// Stores the four lanes at `addr`.
pub(super) fn store4(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (offset, value) in (0u32..).zip(lanes) {
        e.mem.set_f32(addr + 4 * offset, value);
    }
}

/// `MINPS dest, src` per lane: `dest` when `dest < src`, otherwise `src`.
pub(super) fn min_lane(dest: f32, src: f32) -> f32 {
    if dest < src {
        dest
    } else {
        src
    }
}

/// `MAXPS dest, src` per lane: `dest` when `dest > src`, otherwise `src`.
pub(super) fn max_lane(dest: f32, src: f32) -> f32 {
    if dest > src {
        dest
    } else {
        src
    }
}

/// `ADDPS` per lane.
pub(super) fn add4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

/// `SUBPS` per lane.
pub(super) fn sub4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

/// `MULPS` per lane.
pub(super) fn mul4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

/// `MAXPS dest, src` in all four lanes.
pub(super) fn max4(dest: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| max_lane(dest[lane], src[lane]))
}

/// `MINPS dest, src` in all four lanes.
pub(super) fn min4(dest: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| min_lane(dest[lane], src[lane]))
}
