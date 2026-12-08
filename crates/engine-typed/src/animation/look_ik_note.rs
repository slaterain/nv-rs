//! `BSLookIKNote`: a note that starts and stops an arm's look IK.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, typed_call, Engine};

/// `BSLookIKNote` (Xbox PDB, 0x18 bytes; same offsets on PC): the `BSAnimNote` part (`eType`
/// +8, `fTime` +0xC), then `fGain` +0x10 and `eState` +0x14 (1 start, 2 stop).
const NOTE_TYPE: u32 = 0x8;
const NOTE_TIME: u32 = 0xc;
const GAIN: u32 = 0x10;
const STATE: u32 = 0x14;
const OBJECT_SIZE: u32 = 0x18;
/// The class's vtable, the `NiObject` constructor, the Ni allocator and the sized delete.
const VTABLE: u32 = 0x0109_7c8c;
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;

/// The factory's body: 0x18 bytes from the Ni allocator, the `NiObject` constructor, the time
/// and gain 0.0 (one `FLDZ`), the type 2, the vtable and the state 0. Null when the allocation
/// fails.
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
    e.mem.set_u32(object + NOTE_TYPE, 2);
    e.mem.set_u32(object + GAIN, 0);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + STATE, 0);
    object
}

// Typed from 00a43f30
/// `BSLookIKNote::IsEqual`: `BSAnimNote::IsEqual`, then the same gain (x87 compare: a NaN is
/// never equal) and state.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00a4_4880, super::notes::is_equal(e, this, other)) {
        return false;
    }
    let (this, other) = (this.addr(), other.addr());
    x87_load32(e.mem.u32(this + GAIN)) == x87_load32(e.mem.u32(other + GAIN))
        && e.mem.u32(this + STATE) == e.mem.u32(other + STATE)
}

// Typed from 00a43f90
/// `BSLookIKNote::_scalar_deleting_destructor_`: runs the destructor body at `00a44830`, then
/// the sized delete of 0x18 bytes when bit 0 of `flags` is set. Answers `this`.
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

// Typed from 00a43fb0
/// The class factory: a new note ([`new_note`]).
pub fn create(e: &mut Engine) -> Ptr {
    Ptr::new(new_note(e))
}

// Typed from 00a43ff0
/// `BSLookIKNote::CreateClone`: a new note as the factory makes it (null when the allocation
/// fails), `BSAnimNote`'s member copy into it, then the gain (`FLD`/`FSTP`) and the state; the
/// exe stores them through the clone pointer even when it is null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_note(e);
    typed_call!(
        FAMILY,
        0x00a4_4850,
        super::notes::copy_members(e, this, Ptr::new(clone), cloning)
    );
    let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + GAIN));
    e.mem.set_u32(clone.wrapping_add(GAIN), gain);
    let state = e.mem.u32(this.addr() + STATE);
    e.mem.set_u32(clone.wrapping_add(STATE), state);
    Ptr::new(clone)
}

/// The CRT's `strncmp` (`00ec8a19`) and `strncpy` (`00ecc7b0`), both `cdecl (a, b, n)`;
/// `NiString`'s constructor from a C string, `ToFloat` and destructor.
const STRNCMP: u32 = 0x00ec_8a19;
const STRNCPY: u32 = 0x00ec_c7b0;
const NI_STRING_CONSTRUCTOR: u32 = 0x00a8_8b80;
const NI_STRING_TO_FLOAT: u32 = 0x00a8_8c00;
const NI_STRING_DESTRUCTOR: u32 = 0x00a8_8bc0;
/// The strings the text key is matched with: `"LookIK"`, `"Start"`, `"Stop"`.
const LOOK_IK_TEXT: u32 = 0x0109_7d1c;
const START_TEXT: u32 = 0x0104_77f4;
const STOP_TEXT: u32 = 0x0106_39ec;

// Typed from 00a44050
/// `BSLookIKNote::ParseTextKey`: `BSAnimNote::ParseTextKey` gives the answer. The key's text
/// (+4) must start with `"LookIK"` (else that answer stands); then, with the answer true and a
/// space at offset 6 (else false), the four characters from offset 7 (`strncpy` into the exe's
/// local) become an `NiString` (in the key argument's stack word) whose `ToFloat` sets the gain
/// (false clears the answer); with the answer still true and a space at offset 11, `"Start"` at
/// offset 12 sets the state to 1 and `"Stop"` to 2.
pub fn parse_text_key(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let object = this.addr();
    e.with_stack(0xc, |e, frame| {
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
        if e.call(STRNCMP, &args![text, LOOK_IK_TEXT, 6u32]).u32() != 0 {
            return answer;
        }
        if !answer || e.mem.u8(text.wrapping_add(6)) != b' ' {
            return false;
        }
        e.call(STRNCPY, &args![local, text.wrapping_add(7), 4u32]);
        e.call(NI_STRING_CONSTRUCTOR, &args![argument, local]);
        if !e
            .call(NI_STRING_TO_FLOAT, &args![argument, object + GAIN])
            .bool()
        {
            answer = false;
        }
        e.call(NI_STRING_DESTRUCTOR, &args![argument]);
        if !answer || e.mem.u8(text.wrapping_add(0xb)) != b' ' {
            return answer;
        }
        let state = text.wrapping_add(0xc);
        if e.call(STRNCMP, &args![state, START_TEXT, 5u32]).u32() == 0 {
            e.mem.set_u32(object + STATE, 1);
        }
        if e.call(STRNCMP, &args![state, STOP_TEXT, 4u32]).u32() == 0 {
            e.mem.set_u32(object + STATE, 2);
        }
        answer
    })
}

// Typed from 00a44130
/// `BSLookIKNote::LoadBinary`: `BSAnimNote::LoadBinary`, then the gain and the state (4 bytes
/// each; the component size in the stream argument's stack word).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4a30,
        super::notes::load_note(e, this, stream)
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        for field in [GAIN, STATE] {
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

// Typed from 00a44190
/// `BSLookIKNote::SaveBinary`: `BSAnimNote::SaveBinary`, then the gain and the state (4 bytes
/// each; the component size in the stream argument's stack word).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4a90,
        super::notes::save_note(e, this, stream)
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        for field in [GAIN, STATE] {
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

/// The viewer-string makers (`cdecl`): the float form and the string form; the names `"Gain"`
/// and `"State"` and the values `"Start"`, `"Stop"` and `"None"`.
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const GAIN_NAME: u32 = 0x0109_7d24;
const STATE_NAME: u32 = 0x0104_4a7c;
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

// Typed from 00a441f0
/// `BSLookIKNote::GetViewerStrings`: `BSAnimNote`'s strings, `"Gain"` with the gain, then the
/// state as the compiled `switch` falls through: 1 gives `"State"` `"Start"`, `"Stop"` and
/// `"None"`, 2 `"Stop"` and `"None"`, any other only `"None"` (all through the argument's stack
/// word).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_4bf0,
        super::notes::note_viewer_strings(e, this, strings)
    );
    let object = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(object + GAIN));
        let made = e.call(VIEWER_STRING_FLOAT, &args![GAIN_NAME, gain]).u32();
        append_viewer_string(e, strings, slot, made);
        let text = |e: &mut Engine, value: u32| {
            let made = e.call(VIEWER_STRING_TEXT, &args![STATE_NAME, value]).u32();
            append_viewer_string(e, strings, slot, made);
        };
        let state = e.mem.u32(object + STATE);
        if state == 1 {
            text(e, START_TEXT);
        }
        if state == 1 || state == 2 {
            text(e, STOP_TEXT);
        }
        text(e, NONE_TEXT);
    });
}
