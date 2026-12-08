//! `BSGrabIKNote`: a note that starts and stops an arm's IK grab.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, typed_call, Engine};

/// `BSGrabIKNote` (Xbox PDB, 0x1C bytes; same offsets on PC): the `BSAnimNote` part (`eType`
/// +8, `fTime` +0xC), then `eArm` +0x10 (1 for the right arm), `fGain` +0x14 and `eState` +0x18
/// (1 start, 2 stop).
const NOTE_TYPE: u32 = 0x8;
const NOTE_TIME: u32 = 0xc;
const ARM: u32 = 0x10;
const GAIN: u32 = 0x14;
const STATE: u32 = 0x18;
const OBJECT_SIZE: u32 = 0x1c;
/// The class's vtable, the `NiObject` constructor, the Ni allocator and the sized delete.
const VTABLE: u32 = 0x0109_7d34;
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;

/// The factory's body: 0x1C bytes from the Ni allocator, the `NiObject` constructor, the time
/// and gain 0.0 (one `FLDZ`), the type 1, the vtable and the state 0 (the arm is left as
/// allocated). Null when the allocation fails.
fn new_note(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return 0;
    }
    e.call(NI_OBJECT_CONSTRUCTOR, &args![object]);
    e.mem.set_u32(object + NOTE_TIME, 0);
    e.mem.set_u32(object + NOTE_TYPE, 1);
    e.mem.set_u32(object + GAIN, 0);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + STATE, 0);
    object
}

// Typed from 00a43f10
/// `BSGrabIKNote::RegisterStreamables`: `BSAnimNote`'s, as a bool (`SETNZ`).
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00a8_4c70,
        super::notes::register_note(e, this, stream)
    )
}

// Typed from 00a44310
/// `BSGrabIKNote::IsEqual`: `BSAnimNote::IsEqual`, then the same arm, gain (x87 compare: a NaN
/// is never equal) and state.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00a4_4880, super::notes::is_equal(e, this, other)) {
        return false;
    }
    let (this, other) = (this.addr(), other.addr());
    e.mem.u32(this + ARM) == e.mem.u32(other + ARM)
        && x87_load32(e.mem.u32(this + GAIN)) == x87_load32(e.mem.u32(other + GAIN))
        && e.mem.u32(this + STATE) == e.mem.u32(other + STATE)
}

// Typed from 00a44360
/// `BSGrabIKNote::_scalar_deleting_destructor_`: the `BSAnimNote` destructor body, then the
/// sized delete of 0x1C bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a4_4830, super::notes::destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a44380
/// The class factory: a new note ([`new_note`]).
pub fn create(e: &mut Engine) -> Ptr {
    Ptr::new(new_note(e))
}

// Typed from 00a443c0
/// `BSGrabIKNote::CreateClone`: a new note as the factory makes it (null when the allocation
/// fails), `BSAnimNote`'s member copy into it, then the arm, the gain (`FLD`/`FSTP`) and the
/// state; the exe stores them through the clone pointer even when it is null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_note(e);
    typed_call!(
        FAMILY,
        0x00a4_4850,
        super::notes::copy_members(e, this, Ptr::new(clone), cloning)
    );
    let arm = e.mem.u32(this.addr() + ARM);
    e.mem.set_u32(clone.wrapping_add(ARM), arm);
    let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + GAIN));
    e.mem.set_u32(clone.wrapping_add(GAIN), gain);
    let state = e.mem.u32(this.addr() + STATE);
    e.mem.set_u32(clone.wrapping_add(STATE), state);
    Ptr::new(clone)
}

/// `BSAnimNote::ParseTextKey` (the family's [`super::notes::parse_text_key`]), the CRT's
/// `strncmp` (`00ec8a19`) and `strncpy` (`00ecc7b0`), and `NiString`'s constructor from a C
/// string, `ToFloat` and destructor.
const STRNCMP: u32 = 0x00ec_8a19;
const STRNCPY: u32 = 0x00ec_c7b0;
const NI_STRING_CONSTRUCTOR: u32 = 0x00a8_8b80;
const NI_STRING_TO_FLOAT: u32 = 0x00a8_8c00;
const NI_STRING_DESTRUCTOR: u32 = 0x00a8_8bc0;
/// The strings the text key is matched with: `"GrabIK"`, `"Start"`, `"Stop"`.
const GRAB_IK_TEXT: u32 = 0x0109_7dc4;
const START_TEXT: u32 = 0x0104_77f4;
const STOP_TEXT: u32 = 0x0106_39ec;

// Typed from 00a44430
/// `BSGrabIKNote::ParseTextKey`: `BSAnimNote::ParseTextKey` gives the first answer. The key's
/// text (+4) must start with `"GrabIK"` (else that answer stands); `" R"` or `" L"` next sets the
/// arm (1 for R) and makes the answer true. Then, with the answer true and a space at offset 8,
/// the four characters from offset 9 (`strncpy` into the exe's local) become an `NiString` (in
/// the key argument's stack word) whose `ToFloat` sets the gain (false clears the answer); with
/// the answer still true and a space at offset 13, `"Start"` at offset 14 sets the state to 1
/// and `"Stop"` to 2. False when the arm part or the gain's space is missing. The four copied
/// characters have no terminator of their own: the `NiString` constructor reads on into the next
/// stack word (the return address, which the engine's stack does not hold: it reads zeros there).
pub fn parse_text_key(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let object = this.addr();
    e.with_stack(0xc, |e, frame| {
        // The exe's local (which held `this`), the return address word, the key argument's word.
        let local = frame.addr();
        let argument = local + 8;
        e.mem.set_u32(local, object);
        e.mem.set_u32(argument, key.addr());
        let mut answer = typed_call!(
            FAMILY,
            0x00a4_4930,
            super::notes::parse_text_key(e, this, key)
        );
        let text = e.mem.u32(key.addr() + 4);
        if e.call(STRNCMP, &args![text, GRAB_IK_TEXT, 6u32]).u32() != 0 {
            return answer;
        }
        if e.mem.u8(text.wrapping_add(6)) == b' ' {
            let side = e.mem.u8(text.wrapping_add(7));
            if side == b'R' || side == b'L' {
                answer = true;
                e.mem.set_u32(object + ARM, u32::from(side == b'R'));
            }
        }
        if !answer || e.mem.u8(text.wrapping_add(8)) != b' ' {
            return false;
        }
        e.call(STRNCPY, &args![local, text.wrapping_add(9), 4u32]);
        e.call(NI_STRING_CONSTRUCTOR, &args![argument, local]);
        if !e
            .call(NI_STRING_TO_FLOAT, &args![argument, object + GAIN])
            .bool()
        {
            answer = false;
        }
        e.call(NI_STRING_DESTRUCTOR, &args![argument]);
        if !answer || e.mem.u8(text.wrapping_add(0xd)) != b' ' {
            return answer;
        }
        let state = text.wrapping_add(0xe);
        if e.call(STRNCMP, &args![state, START_TEXT, 5u32]).u32() == 0 {
            e.mem.set_u32(object + STATE, 1);
        }
        if e.call(STRNCMP, &args![state, STOP_TEXT, 4u32]).u32() == 0 {
            e.mem.set_u32(object + STATE, 2);
        }
        answer
    })
}

// Typed from 00a44530
/// `BSGrabIKNote::LoadBinary`: `BSAnimNote::LoadBinary`, then the arm, gain and state (4 bytes
/// each; the component size in the stream argument's stack word).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4a30,
        super::notes::load_note(e, this, stream)
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        for field in [ARM, GAIN, STATE] {
            crate::geometry::lifecycle::read(
                e,
                stream.cast(),
                this.addr().wrapping_add(field),
                4,
                argument,
            );
        }
    });
}

// Typed from 00a445c0
/// `BSGrabIKNote::SaveBinary`: `BSAnimNote::SaveBinary`, then the arm, gain and state (4 bytes
/// each; the component size in the stream argument's stack word).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4a90,
        super::notes::save_note(e, this, stream)
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        for field in [ARM, GAIN, STATE] {
            crate::geometry::lifecycle::write(
                e,
                stream.cast(),
                this.addr().wrapping_add(field),
                4,
                argument,
            );
        }
    });
}

/// The viewer-string makers (`cdecl`): the float form (`00a7d550`) and the string form
/// (`00a7d5e0`); the names `"Arm"`, `"Gain"` and `"State"`, the values `"Left"`, `"Right"`,
/// the empty string, `"Start"`, `"Stop"` and `"None"`.
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const ARM_NAME: u32 = 0x0109_7dcc;
const GAIN_NAME: u32 = 0x0109_7d24;
const STATE_NAME: u32 = 0x0104_4a7c;
const LEFT_TEXT: u32 = 0x0104_8444;
const RIGHT_TEXT: u32 = 0x0104_843c;
const EMPTY_TEXT: u32 = 0x0101_1584;
const NONE_TEXT: u32 = 0x0102_909c;
/// `NiTArray`'s size slot and element setter.
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity
/// +0x8, growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached
/// the capacity the array is resized to the step plus the size; then the string is stored at the
/// old size.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a44650
/// `BSGrabIKNote::GetViewerStrings`: `BSAnimNote`'s strings, then the arm as the compiled
/// `switch` falls through: arm 0 gives `"Arm"` `"Left"`, `"Right"` and `""`, arm 1 `"Right"`
/// and `""`, any other only `""`; then `"Gain"` with the gain; then the state the same way: 1
/// gives `"State"` `"Start"`, `"Stop"` and `"None"`, 2 `"Stop"` and `"None"`, any other only
/// `"None"` (all through the argument's stack word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4bf0,
        super::notes::note_viewer_strings(e, this, strings)
    );
    let object = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let text = |e: &mut Engine, name: u32, value: u32| {
            let made = e.call(VIEWER_STRING_TEXT, &args![name, value]).u32();
            append_viewer_string(e, strings, slot, made);
        };
        let arm = e.mem.u32(object + ARM);
        if arm == 0 {
            text(e, ARM_NAME, LEFT_TEXT);
        }
        if arm == 0 || arm == 1 {
            text(e, ARM_NAME, RIGHT_TEXT);
        }
        text(e, ARM_NAME, EMPTY_TEXT);
        let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(object + GAIN));
        let made = e.call(VIEWER_STRING_FLOAT, &args![GAIN_NAME, gain]).u32();
        append_viewer_string(e, strings, slot, made);
        let state = e.mem.u32(object + STATE);
        if state == 1 {
            text(e, STATE_NAME, START_TEXT);
        }
        if state == 1 || state == 2 {
            text(e, STATE_NAME, STOP_TEXT);
        }
        text(e, STATE_NAME, NONE_TEXT);
    });
}
