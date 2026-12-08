//! `NiInterpController`: the base of the controllers that drive interpolators. Its time extrema
//! reset, its binary load (which reads one byte through the input stream for middle file
//! versions), its viewer strings and its link object (a jump to the time controller's).
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (`u16` +8), low and high
//! key times (+0x14, +0x18); `NiStream`'s file version (+0xd8) and input stream (+0x24c);
//! `NiBinaryStream`'s absolute position (+4) and read function (+8).
//!
//! **Floats.** The only float words are the two key times, stored as zero: no arithmetic, so no
//! thread's precision matters.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiTimeController`'s fields read here.
const FLAGS: u32 = 0x8;
const LOW_KEY_TIME: u32 = 0x14;
const HIGH_KEY_TIME: u32 = 0x18;
/// `NiStream`'s NIF file version and input stream.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
/// `NiBinaryStream`'s absolute position and read function.
const INPUT_POSITION: u32 = 0x4;
const INPUT_READ: u32 = 0x8;
/// The viewer-string array's capacity (+8), size (+0xa) and grow-by (+0xe).
const STRINGS_CAPACITY: u32 = 0x8;
const STRINGS_SIZE: u32 = 0xa;
const STRINGS_STEP: u32 = 0xe;
/// The class's `NiRTTI` record and the `"IsManagerControlled"` label.
const RTTI: u32 = 0x011f_36b4;
const TEXT_IS_MANAGER_CONTROLLED: u32 = 0x0109_6414;
/// The functions this file calls by address.
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a2f8f0
/// `NiInterpController::ResetTimeExtrema` (Xbox PDB): unless flag bit 5 of the controller's flags
/// byte (+8) is set (the controller is managed), both key times (+0x14, +0x18) become 0.0.
pub fn reset_time_extrema(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if (e.mem.u8(at.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        return;
    }
    e.mem.set_u32(at.wrapping_add(LOW_KEY_TIME), 0);
    e.mem.set_u32(at.wrapping_add(HIGH_KEY_TIME), 0);
}

// Typed from 00a2f910
/// `NiInterpController::LoadBinary` (Xbox PDB; the stream): `NiTimeController::LoadBinary`; for a
/// file of versions 10.1.0.104 up to (not including) 10.1.0.109, one byte read through the input
/// stream (its read function, with a stack word for the byte and one for its count of 1) sets flag
/// bit 5 of the controller's flags when non-zero and clears it otherwise; the stream's position
/// advances by what the read answered.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
    if !(0x0a01_0068..0x0a01_006d).contains(&version) {
        return;
    }
    let set = e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let count = slots.addr().wrapping_add(4);
        let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
        let function = e.mem.u32(input.wrapping_add(INPUT_READ));
        e.mem.set_u32(count, 1);
        let done = e
            .call(function, &args![input, argument, 1u32, count, 1u32])
            .u32();
        let position = e.mem.u32(input.wrapping_add(INPUT_POSITION));
        e.mem.set_u32(
            input.wrapping_add(INPUT_POSITION),
            position.wrapping_add(done),
        );
        e.mem.u8(argument) != 0
    });
    let flags = e.mem.u16(this.addr().wrapping_add(FLAGS));
    let flags = if set { flags | 0x20 } else { flags & 0xffdf };
    e.mem.set_u16(this.addr().wrapping_add(FLAGS), flags);
}

// Typed from 00a2f980
/// `NiInterpController::GetViewerStrings` (Xbox PDB; the viewer-string array):
/// `NiTimeController::GetViewerStrings`, then the class name (the first word of the `NiRTTI`
/// record, through `NiGetViewerString`) and `"IsManagerControlled"` (flag bit 5 of the flags byte,
/// stored into the low byte of the word that held the class-name string, so that word's upper
/// bytes go to the bool form), each appended to the array.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.mem.u32(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let managed = (e.mem.u8(this.addr().wrapping_add(FLAGS)) >> 5) & 1;
        e.mem.set_u8(slot, managed);
        let word = e.mem.u32(slot);
        let text = e
            .call(
                NI_GET_VIEWER_STRING_BOOL,
                &args![TEXT_IS_MANAGER_CONTROLLED, word],
            )
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
    });
}

/// Appends the string in the stack word `slot` to the viewer-string array `strings`: grown by its
/// step plus the size when full, then stored at the old size.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(STRINGS_SIZE)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(STRINGS_CAPACITY))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(STRINGS_STEP)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00c9a6b0
/// `NiInterpController::LinkObject` (Xbox PDB): a jump to `NiTimeController::LinkObject`
/// (`00a6d500`), passing on `this` and the stream.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
}
