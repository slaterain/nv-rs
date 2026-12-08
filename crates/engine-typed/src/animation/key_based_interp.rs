//! `NiKeyBasedInterpolator`'s own methods: its constructor, destructor and deleting destructor,
//! the address of a channel's key, the active time range and the viewer strings. A channel's
//! count, key count, key array and key size are virtual calls on the object's vtable; the base
//! class's constructor, destructor and viewer-strings method, `NiGetViewerString`, the
//! viewer-string array's grow and store, and the sized delete are called by address.
//!
//! The time range copies floats through the x87 (a signalling NaN quieted) and compares them as
//! the FPU loads them ([`x87_load32`]); the comparisons are exact, so both threads' precision
//! gives the same answer.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, Engine};

/// `NiKeyBasedInterpolator`'s vtable (`01097054`) and size.
const VTABLE: u32 = 0x0109_7054;
const OBJECT_SIZE: u32 = 0x0c;
/// `NiInterpolator`'s constructor (`00a56ff0`) and destructor (`00a57010`).
const NI_INTERPOLATOR_CONSTRUCT: u32 = 0x00a5_6ff0;
const NI_INTERPOLATOR_DESTRUCT: u32 = 0x00a5_7010;

/// Virtual slots of key-based interpolators: the channel count (`0xdc`, no arguments, 16 bits),
/// a channel's key count (`0xe0`), key array (`0xec`) and key size (`0xf0`, a byte), each with
/// the channel.
const SLOT_CHANNEL_COUNT: u32 = 0xdc;
const SLOT_KEY_COUNT: u32 = 0xe0;
const SLOT_KEY_ARRAY: u32 = 0xec;
const SLOT_KEY_SIZE: u32 = 0xf0;

// Typed from 00a3ca10
/// `NiKeyBasedInterpolator::NiKeyBasedInterpolator` (Xbox PDB; `thiscall(this)`, answers `this`):
/// the `NiInterpolator` constructor (`00a56ff0`), then this class's vtable.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_INTERPOLATOR_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00a3ca30
/// `NiKeyBasedInterpolator::~NiKeyBasedInterpolator` (unnamed in the engine map; `thiscall(this)`):
/// stores this class's vtable, then runs the `NiInterpolator` destructor (`00a57010`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(NI_INTERPOLATOR_DESTRUCT, &args![this]);
}

// Typed from 00a3ca50
/// `NiKeyBasedInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall(this, flags)`,
/// answers `this`): stores this class's vtable, runs the `NiInterpolator` destructor (`00a57010`)
/// and, when bit 0 of `flags` is set, the sized delete of 0xC bytes (`00aa1460`).
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(NI_INTERPOLATOR_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a3ca80
/// The address of key `index` of `channel` (Xbox PDB class `NiKeyBasedInterpolator`; `thiscall`,
/// two words; unnamed in the engine map): the channel's key array (slot `0xec`) plus `index`
/// times its key size (slot `0xf0`, asked first, its low byte).
pub fn get_key_at(e: &mut Engine, this: Ptr, index: u32, channel: u32) -> u32 {
    let size = e.vcall(this.addr(), SLOT_KEY_SIZE, &args![channel]).u8();
    let keys = e.vcall(this.addr(), SLOT_KEY_ARRAY, &args![channel]).u32();
    keys.wrapping_add(u32::from(size).wrapping_mul(index))
}

/// The floats the active time range starts from (`0109704c` for the start, `01015f5c` for the
/// end) and the doubles it compares them with at the end (`010231b0`, `010241b0`).
const RANGE_START_FLOAT: u32 = 0x0109_704c;
const RANGE_END_FLOAT: u32 = 0x0101_5f5c;
const RANGE_START_DOUBLE: u32 = 0x0102_31b0;
const RANGE_END_DOUBLE: u32 = 0x0102_41b0;

// Typed from 00a3cac0
/// `NiKeyBasedInterpolator::GetActiveTimeRange` (Xbox PDB; `thiscall(this, &start, &end)`): the
/// range starts from the floats at `0109704c` and `01015f5c` (copied through the x87). For each
/// channel (a 16-bit count from slot `0xdc`, asked again after each), the time of its first key
/// (key array, slot `0xec`) lowers the start and the time of its last key (count - 1 keys of the
/// key size further, slots `0xe0`, `0xf0`, `0xec`) raises the end, when both keys exist (NaN
/// changes nothing). The key size is asked once more first (its answer unused, as the exe does).
/// A range still at both starting values (compared with the doubles at `010231b0` and
/// `010241b0`) becomes 0.0 to 0.0.
pub fn get_active_time_range(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) {
    let object = this.addr();
    let start = start.addr();
    let end = end.addr();
    let value = x87_quiet_bits(e.mem.u32(RANGE_START_FLOAT));
    e.mem.set_u32(start, value);
    let value = x87_quiet_bits(e.mem.u32(RANGE_END_FLOAT));
    e.mem.set_u32(end, value);
    let mut channel = 0u32;
    let count = e.vcall(object, SLOT_CHANNEL_COUNT, &args![]).u16();
    if count != 0 {
        loop {
            let index = channel & 0xffff;
            e.vcall(object, SLOT_KEY_SIZE, &args![index]);
            let first = e.vcall(object, SLOT_KEY_ARRAY, &args![index]).u32();
            let last_index = e
                .vcall(object, SLOT_KEY_COUNT, &args![index])
                .u32()
                .wrapping_sub(1);
            let size = e.vcall(object, SLOT_KEY_SIZE, &args![index]).u8();
            let keys = e.vcall(object, SLOT_KEY_ARRAY, &args![index]).u32();
            let last = keys.wrapping_add(u32::from(size).wrapping_mul(last_index));
            if first != 0 && last != 0 {
                let time = x87_load32(e.mem.u32(first));
                if x87_load32(e.mem.u32(start)) > time {
                    let bits = x87_quiet_bits(e.mem.u32(first));
                    e.mem.set_u32(start, bits);
                }
                let time = x87_load32(e.mem.u32(last));
                if x87_load32(e.mem.u32(end)) < time {
                    let bits = x87_quiet_bits(e.mem.u32(last));
                    e.mem.set_u32(end, bits);
                }
            }
            channel = channel.wrapping_add(1);
            let count = u32::from(e.vcall(object, SLOT_CHANNEL_COUNT, &args![]).u16());
            if channel >= count {
                break;
            }
        }
    }
    let unchanged_start = f64::from_bits(e.mem.u64(RANGE_START_DOUBLE));
    if x87_load32(e.mem.u32(start)) == unchanged_start {
        let unchanged_end = f64::from_bits(e.mem.u64(RANGE_END_DOUBLE));
        if x87_load32(e.mem.u32(end)) == unchanged_end {
            e.mem.set_f32(start, 0.0);
            e.mem.set_f32(end, 0.0);
        }
    }
}

/// `NiInterpolator::GetViewerStrings` (`00a570b0`, thiscall, the array), `NiGetViewerString`
/// (`00a7d330`, cdecl) and the viewer-string array's resize (`0096ad30`) and `SetAt`
/// (`0096ae90`).
const NI_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_70b0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record (`011f3740`).
const RTTI: u32 = 0x011f_3740;

// Typed from 00a3cbf0
/// `NiKeyBasedInterpolator::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`):
/// `NiInterpolator::GetViewerStrings`, then the class name (the first word of the `NiRTTI` record
/// at `011f3740`, through `NiGetViewerString`) appended to the array (grown by its step when
/// full), held in the argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_INTERPOLATOR_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
