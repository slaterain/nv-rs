//! `NiInterpolator`, the base of every interpolator: its constructor and destructor, the default
//! body of its `Update` overloads, its empty active time range, its sequence interpolator (a clone
//! whose dependencies are set up), its deleting destructor and its viewer strings. Its `GetRTTI`
//! (`00a57070`) is [`super::rtti::ni_interpolator_rtti`] and its `LoadBinary` (`00a88a40`)
//! [`super::forwarding::ni_interpolator_load_binary`].
//!
//! Fields as the code reads them (Xbox PDB): `m_fLastTime` (+8). The class's vtable is
//! `0109a924`, its `NiRTTI` record `011f4200`, and the float the constructor starts the last time
//! from is at `01015f5c`.
//!
//! **Floats.** The last time is only copied through the x87 (a load and a store quiet a
//! signalling NaN), so both threads' control words give the same bits.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `NiInterpolator`'s vtable and `m_fLastTime` (+8).
const VTABLE: u32 = 0x0109_a924;
const LAST_TIME: u32 = 0x8;
/// The float the constructor gives `m_fLastTime` (`01015f5c`).
const INITIAL_LAST_TIME: u32 = 0x0101_5f5c;
/// The class's `NiRTTI` record.
const RTTI: u32 = 0x011f_4200;
/// `NiObject`'s constructor (`00a5d3a0`), destructor (`00a5d3d0`), `Clone` (`00a5d680`) and
/// `GetViewerStrings` (`00a5d6e0`); the sized delete (`00aa1460`); `NiGetViewerString`
/// (`00a7d330`) and the viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const NI_OBJECT_CLONE: u32 = 0x00a5_d680;
const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `SetUpDependencies`, the slot the cloned interpolator runs, and the class's size.
const SLOT_SET_UP_DEPENDENCIES: u32 = 0xd0;
const OBJECT_SIZE: u32 = 0x0c;

// Typed from 00a56ff0
/// `NiInterpolator::NiInterpolator` (Xbox PDB; `thiscall(this)`, answers `this`): the `NiObject`
/// constructor, `m_fLastTime` from the float at `01015f5c` (an x87 copy: a signalling NaN is
/// quiet), then this class's vtable.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    let last_time = e.global::<u32>(INITIAL_LAST_TIME);
    e.mem.set_u32(
        this.addr().wrapping_add(LAST_TIME),
        x87_quiet_bits(last_time),
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00a57010
/// `NiInterpolator::~NiInterpolator` (unnamed in the engine map; `thiscall(this)`): stores this
/// class's vtable, then runs the `NiObject` destructor (`00a5d3d0`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00a57020
/// The `NiInterpolator::Update` overloads' default body (unnamed in the engine map; a virtual
/// function of three stack words): reads nothing and answers false.
pub fn update_default(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32) -> bool {
    false
}

// Typed from 00a57030
/// `NiInterpolator::GetActiveTimeRange` (Xbox PDB; `thiscall(this, &start, &end)`; `this` is not
/// read): the range is 0.0 to 0.0.
pub fn get_active_time_range(e: &mut Engine, _this: Ptr, start: Ptr, end: Ptr) {
    e.mem.set_f32(start.addr(), 0.0);
    e.mem.set_f32(end.addr(), 0.0);
}

// Typed from 00a57050
/// `NiInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall(this, start, end)`, the two
/// times unread; answers the clone): `NiObject::Clone` (`00a5d680`) of this, whose
/// `SetUpDependencies` (slot +0xd0) then runs.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, _start: u32, _end: u32) -> u32 {
    let clone = e.call(NI_OBJECT_CLONE, &args![this]).u32();
    e.vcall(clone, SLOT_SET_UP_DEPENDENCIES, &args![]);
    clone
}

// Typed from 00a57080
/// `NiInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall(this, flags)`, answers
/// `this`): stores this class's vtable, runs the `NiObject` destructor (`00a5d3d0`) and, when bit
/// 0 of `flags` is set, the sized delete of 0xC bytes (`00aa1460`).
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a570b0
/// `NiInterpolator::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`):
/// `NiObject::GetViewerStrings`, then the class name (the first word of the `NiRTTI` record at
/// `011f4200`, through `NiGetViewerString`) appended to the array (grown by its step when full),
/// held in the argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
