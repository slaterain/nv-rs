//! The color interpolator (the Xbox PDB's `NiColorInterpolator` source unit): a color from color
//! keys, its key getters, its pose color, its collapse and sequence methods, the update, the
//! constructors, factory, clone and destructor, and its binary and viewer-string methods.
//!
//! Fields as the code reads them (Xbox PDB): `NiInterpolator`'s last time (+8), the color value
//! (+0xc, four floats), the color data (+0x1c, `NiColorData`: count +8, keys +0xc, key type +0x10,
//! key size +0x14) and the last key index (+0x20); the object is 0x24 bytes. The data is reference
//! counted (count at +4): assigning it releases the old object and keeps the new one, through the
//! interlocked operations.
//!
//! Floats go through the x87 only where the exe copies them into memory or pushes them: the times
//! are stored or passed quieted, as [`x87_quiet_bits`] does; compares are plain, as the
//! translation's are.

use super::{forwarding, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiColorInterpolator`'s vtable and size.
const VTABLE: u32 = 0x0109_6e14;
const OBJECT_SIZE: u32 = 0x24;
/// The class's fields (Xbox PDB).
const LAST_TIME: u32 = 8;
const COLOR_VALUE: u32 = 0xc;
const COLOR_DATA: u32 = 0x1c;
const LAST_INDEX: u32 = 0x20;
/// `NiColorData`'s fields (Xbox PDB).
const DATA_NUM_KEYS: u32 = 8;
const DATA_KEYS: u32 = 0xc;
const DATA_KEY_TYPE: u32 = 0x10;
const DATA_KEY_SIZE: u32 = 0x14;
/// The color the constructor starts from and the update compares with (`011a9430`, four floats)
/// and the class's `NiRTTI` record (`011f3730`): read where they are.
const INVALID_COLOR: u32 = 0x011a_9430;
const RTTI: u32 = 0x011f_3730;
/// `"m_kColorValue"` and `"m_spColorData"`.
const NAME_COLOR_VALUE: u32 = 0x0109_6f1c;
const NAME_COLOR_DATA: u32 = 0x0109_6f0c;
/// The base-class methods.
const KEY_BASED_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a3_ca10;
const KEY_BASED_INTERPOLATOR_DESTRUCTOR: u32 = 0x00a3_ca30;
const BASE_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const BASE_IS_EQUAL: u32 = 0x00c8_5800;
const BASE_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_cbf0;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The color comparisons: equal (`004a4cc0`) and differs (`004a4c90`).
const COLOR_EQUALS: u32 = 0x004a_4cc0;
const COLOR_DIFFERS: u32 = 0x004a_4c90;
/// `NiColorKey::GenInterp` (`00a296c0`).
const COLOR_KEY_GEN_INTERP: u32 = 0x00a2_96c0;
/// `NiColorA::SaveBinary` (`00a698a0`) and `GetViewerString` (`00a69720`).
const COLOR_SAVE_BINARY: u32 = 0x00a6_98a0;
const COLOR_GET_VIEWER_STRING: u32 = 0x00a6_9720;
/// `NiColorData::GuaranteeKeysAtStartAndEnd` (`00a3d0e0`) and `GetSequenceData` (`00a3d270`).
const COLOR_DATA_GUARANTEE_KEYS: u32 = 0x00a3_d0e0;
const COLOR_DATA_GET_SEQUENCE_DATA: u32 = 0x00a3_d270;
/// `NiGetViewerString` (`00a7d330`) and its pointer overload (`00a7d5a0`); the viewer-string
/// array's grow (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The vtable slots: an object's delete (4), its register streamables (+0x54), its is equal
/// (+0x5c), and the stream's save link id (+0x30).
const SLOT_DELETE: u32 = 4;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// Copies the four words of a color.
fn copy_color(e: &mut Engine, to: u32, from: u32) {
    for offset in [0u32, 4, 8, 12] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

/// Releases a reference-counted object: one off the count at +4, and at zero its vtable's delete
/// slot (4) runs.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE, &args![]);
    }
}

/// Releases the color data (when set) and clears it.
fn clear_color_data(e: &mut Engine, this: u32) {
    let data = e.mem.u32(this.wrapping_add(COLOR_DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(this.wrapping_add(COLOR_DATA), 0);
    }
}

/// `m_spColorData = data` as the `NiPointer` assignment does: when it changes, the old object is
/// released and the new one gains a reference.
fn set_color_data(e: &mut Engine, this: u32, data: u32) {
    let old = e.mem.u32(this.wrapping_add(COLOR_DATA));
    if old == data {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(this.wrapping_add(COLOR_DATA), data);
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
}

/// Appends `text` to the viewer-string array at `strings`: when the 16-bit size (+0xa) has reached
/// the capacity (+0x8) the array grows to the size plus the step (+0xe) first; the string goes in
/// at the old size through a stack word holding it.
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a3bbf0
/// `NiColorInterpolator::GetKeyContent` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// always 3, the key content the exe returns for color keys.
pub fn get_key_content(_e: &mut Engine, _this: Ptr, _channel: u32) -> u32 {
    3
}

// Typed from 00a3bc00
/// `NiColorInterpolator::GetKeyCount` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key count (+8), 0 without data.
pub fn get_key_count(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_NUM_KEYS))
}

// Typed from 00a3bc10
/// `NiColorInterpolator::GetKeyType` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key type (+0x10), 0 without data.
pub fn get_key_type(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_KEY_TYPE))
}

// Typed from 00a3bc20
/// `NiColorInterpolator::GetKeyStride` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's key size byte (+0x14), 0 without data.
pub fn get_key_stride(e: &mut Engine, this: Ptr, _channel: u32) -> u8 {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(DATA_KEY_SIZE))
}

// Typed from 00a487f0
/// `NiColorInterpolator::GetKeyArray` (Xbox PDB; `thiscall`, one word, the channel, not read): the
/// data's keys (+0xc), 0 without data.
pub fn get_key_array(e: &mut Engine, this: Ptr, _channel: u32) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return 0;
    }
    e.mem.u32(data.wrapping_add(DATA_KEYS))
}

// Typed from 00a3bc40
/// `NiColorInterpolator::GetChannelPosed` (Xbox PDB; `thiscall`, one word, the channel, not read):
/// false with color data, otherwise whether the color value differs from `011a9430` (the equal
/// test at `004a4cc0`, inverted).
pub fn get_channel_posed(e: &mut Engine, this: Ptr, _channel: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(COLOR_DATA)) != 0 {
        return false;
    }
    let color = base.wrapping_add(COLOR_VALUE);
    !e.call(COLOR_EQUALS, &args![color, INVALID_COLOR]).bool()
}

// Typed from 00a3bc60
/// The color pose setter (unnamed in the engine map; `thiscall`, four words by value, `RET 0x10`):
/// releases and clears the color data, then stores the four words as the color value.
pub fn set_pose_color(e: &mut Engine, this: Ptr, red: u32, green: u32, blue: u32, alpha: u32) {
    let base = this.addr();
    clear_color_data(e, base);
    for (offset, word) in [(0u32, red), (4, green), (8, blue), (12, alpha)] {
        e.mem.set_u32(base.wrapping_add(COLOR_VALUE + offset), word);
    }
}

// Typed from 00a3bcb0
/// `NiColorInterpolator::GuaranteeTimeRange` (Xbox PDB; `thiscall`, two words: start, end): with
/// data, its `GuaranteeKeysAtStartAndEnd` (`00a3d0e0`) on both times, moved through the x87.
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return;
    }
    e.call(
        COLOR_DATA_GUARANTEE_KEYS,
        &args![
            data,
            x87_quiet_bits(start.to_bits()),
            x87_quiet_bits(end.to_bits())
        ],
    );
}

// Typed from 00a3bce0
/// `NiColorInterpolator::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `SaveBinary` (`00a95ca0`, through its typed function), `NiColorA::SaveBinary` of the color
/// value, then the stream's `SaveLinkID` (vtable +0x30) of the color data.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00a9_5ca0,
        forwarding::bs_grab_ik_note_link_object(e, this, stream)
    );
    e.call(
        COLOR_SAVE_BINARY,
        &args![base.wrapping_add(COLOR_VALUE), stream],
    );
    let data = e.mem.u32(base.wrapping_add(COLOR_DATA));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a3bd10
/// `NiColorInterpolator::NiColorInterpolator(NiColorData*)` (by the vtable it stores; `thiscall`,
/// one word): the base constructor, the vtable, the color value copied (as words) from
/// `011a9430`, the data (a reference added when it is not null) and index 0. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    let base = this.addr();
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(base, VTABLE);
    copy_color(e, base.wrapping_add(COLOR_VALUE), INVALID_COLOR);
    e.mem.set_u32(base.wrapping_add(COLOR_DATA), data.addr());
    if data.addr() != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.addr().wrapping_add(4)]);
    }
    e.mem.set_u32(base.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a3bd80
/// `NiColorInterpolator::NiColorInterpolator(NiColorA)` (Xbox PDB; `thiscall`, four words by
/// value, `RET 0x10`): the base constructor, the color words as the color value, the vtable, no
/// color data and index 0. Answers `this`.
pub fn construct_with_color(
    e: &mut Engine,
    this: Ptr,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
) -> Ptr {
    let base = this.addr();
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    for (offset, word) in [(0u32, red), (4, green), (8, blue), (12, alpha)] {
        e.mem.set_u32(base.wrapping_add(COLOR_VALUE + offset), word);
    }
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(COLOR_DATA), 0);
    e.mem.set_u32(base.wrapping_add(LAST_INDEX), 0);
    this
}

// Typed from 00a3bdc0
/// `NiColorInterpolator::Collapse` (Xbox PDB; `thiscall`, no words): with data, no keys drops it
/// and sets the invalid color; one key, or several of key type 1 or 5 that all hold the first
/// key's color (the color at +4 of each key, the keys the data's key size apart, `004a4c90`
/// saying whether one differs) drops it and keeps that color. Several keys of another type, or a
/// differing color, leave everything as it is.
pub fn collapse(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let data = e.mem.u32(base.wrapping_add(COLOR_DATA));
    if data == 0 {
        return;
    }
    let num_keys = e.mem.u32(data.wrapping_add(DATA_NUM_KEYS));
    let key_size = e.mem.u8(data.wrapping_add(DATA_KEY_SIZE));
    let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
    let key_type = e.mem.u32(data.wrapping_add(DATA_KEY_TYPE));
    if num_keys == 0 {
        release(e, data);
        e.mem.set_u32(base.wrapping_add(COLOR_DATA), 0);
        copy_color(e, base.wrapping_add(COLOR_VALUE), INVALID_COLOR);
        return;
    }
    e.with_stack(16, |e, first| {
        let first = first.addr();
        copy_color(e, first, keys.wrapping_add(4));
        if num_keys != 1 {
            if key_type != 1 && key_type != 5 {
                return;
            }
            let mut index = 1u32;
            while index < num_keys {
                let key = u32::from(key_size)
                    .wrapping_mul(index)
                    .wrapping_add(keys)
                    .wrapping_add(4);
                if e.call(COLOR_DIFFERS, &args![key, first]).bool() {
                    return;
                }
                index = index.wrapping_add(1);
            }
        }
        clear_color_data(e, base);
        copy_color(e, base.wrapping_add(COLOR_VALUE), first);
    });
}

// Typed from 00a3bef0
/// `NiColorInterpolator::GetSequenceInterpolator` (Xbox PDB; `thiscall`, two words: start, end):
/// the base's new interpolator (`00a57050`, both times through the x87). With data, its sequence
/// data for the range (`NiColorData::GetSequenceData`, `00a3d270`, into a stack pointer that
/// starts null) becomes the new interpolator's data (a `NiPointer` assignment), its last index is
/// 0, and the stack pointer is released. Answers the new interpolator.
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> Ptr {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let copy = e
        .call(BASE_GET_SEQUENCE_INTERPOLATOR, &args![this, start, end])
        .u32();
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data == 0 {
        return Ptr::new(copy);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        e.call(COLOR_DATA_GET_SEQUENCE_DATA, &args![data, start, end, slot]);
        let sequence = e.mem.u32(slot.addr());
        set_color_data(e, copy, sequence);
        e.mem.set_u32(copy.wrapping_add(LAST_INDEX), 0);
        let sequence = e.mem.u32(slot.addr());
        if sequence != 0 {
            release(e, sequence);
        }
    });
    Ptr::new(copy)
}

// Typed from 00a3bfb0
/// `NiColorInterpolator::Update` (Xbox PDB; `thiscall(this, time, target, &value)`, `RET 0xc`): at
/// the time of the last update (`time == m_fLastTime`; a NaN is not equal) the color value is
/// copied out and the answer is whether it differs from `011a9430`. Otherwise, with data holding
/// keys, the color at the time (`NiColorKey::GenInterp`, the time pushed through the x87) becomes
/// the color value; then the invalid color answers false, any other is copied out, the time
/// (stored through the x87) kept, and the answer true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _target: Ptr, value: Ptr) -> bool {
    let base = this.addr();
    let color = base.wrapping_add(COLOR_VALUE);
    if time == e.mem.f32(base.wrapping_add(LAST_TIME)) {
        copy_color(e, value.addr(), color);
        return !e.call(COLOR_EQUALS, &args![color, INVALID_COLOR]).bool();
    }
    let data = e.mem.u32(base.wrapping_add(COLOR_DATA));
    if data != 0 {
        let num_keys = e.mem.u32(data.wrapping_add(DATA_NUM_KEYS));
        let key_size = e.mem.u8(data.wrapping_add(DATA_KEY_SIZE));
        let key_type = e.mem.u32(data.wrapping_add(DATA_KEY_TYPE));
        let keys = e.mem.u32(data.wrapping_add(DATA_KEYS));
        if num_keys != 0 {
            e.with_stack(16, |e, result| {
                let interpolated = e
                    .call(
                        COLOR_KEY_GEN_INTERP,
                        &args![
                            result,
                            x87_quiet_bits(time.to_bits()),
                            keys,
                            key_type,
                            num_keys,
                            base.wrapping_add(LAST_INDEX),
                            u32::from(key_size)
                        ],
                    )
                    .u32();
                copy_color(e, color, interpolated);
            });
        }
    }
    if e.call(COLOR_EQUALS, &args![color, INVALID_COLOR]).bool() {
        return false;
    }
    copy_color(e, value.addr(), color);
    e.mem
        .set_u32(base.wrapping_add(LAST_TIME), x87_quiet_bits(time.to_bits()));
    true
}

// Typed from 00a3c0a0
/// `NiColorInterpolator::CopyMembers` (Xbox PDB; `thiscall`, two words: destination, cloning):
/// the base `CopyMembers` (`00aa0ab0`), the color value (as words), the color data (a `NiPointer`
/// assignment) and the last index.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    let source = this.addr();
    let destination = destination.addr();
    e.call(BASE_COPY_MEMBERS, &args![this, destination, cloning]);
    copy_color(
        e,
        destination.wrapping_add(COLOR_VALUE),
        source.wrapping_add(COLOR_VALUE),
    );
    let data = e.mem.u32(source.wrapping_add(COLOR_DATA));
    set_color_data(e, destination, data);
    let last_index = e.mem.u32(source.wrapping_add(LAST_INDEX));
    e.mem
        .set_u32(destination.wrapping_add(LAST_INDEX), last_index);
}

/// The constructor [`create`] and [`create_clone`] inline: the base constructor, the vtable, the
/// color value from `011a9430`, no color data and index 0.
fn construct_inline(e: &mut Engine, object: u32) {
    let this = Ptr::<()>::new(object);
    e.call(KEY_BASED_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(object, VTABLE);
    copy_color(e, object.wrapping_add(COLOR_VALUE), INVALID_COLOR);
    e.mem.set_u32(object.wrapping_add(COLOR_DATA), 0);
    e.mem.set_u32(object.wrapping_add(LAST_INDEX), 0);
}

// Typed from 00a3c130
/// `NiColorInterpolator::CreateObject` (by its body; `cdecl`, no words): a 0x24-byte block from
/// `NiNew` (`00aa13e0`) set up as a default `NiColorInterpolator` (the color at `011a9430`, no
/// color data, index 0), or null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    construct_inline(e, object);
    Ptr::new(object)
}

// Typed from 00a3c190
/// `NiColorInterpolator::IsEqual` (Xbox PDB; `thiscall`, one word: the other object): the base
/// `IsEqual` (`00c85800`), equal colors (`004a4c90` false), and either both without color data or
/// both with color data that the first's `IsEqual` (vtable +0x5c) finds equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let base = this.addr();
    let other = other.addr();
    if e.call(
        COLOR_DIFFERS,
        &args![
            base.wrapping_add(COLOR_VALUE),
            other.wrapping_add(COLOR_VALUE)
        ],
    )
    .bool()
    {
        return false;
    }
    let data = e.mem.u32(base.wrapping_add(COLOR_DATA));
    let other_data = e.mem.u32(other.wrapping_add(COLOR_DATA));
    if data != 0 {
        if other_data == 0 {
            return false;
        }
    } else if other_data != 0 {
        return false;
    }
    if data == 0 {
        return true;
    }
    e.vcall(data, SLOT_IS_EQUAL, &args![other_data]).bool()
}

// Typed from 00a3c1f0
/// `NiColorInterpolator::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process): a new
/// interpolator set up as [`create`] does (the copy still runs, into address 0, when the allocation
/// fails), with this one's members copied in by [`copy_members`]. Answers the clone, or null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        copy_members(e, this, Ptr::NULL, cloning);
        return Ptr::NULL;
    }
    construct_inline(e, object);
    copy_members(e, this, Ptr::new(object), cloning);
    Ptr::new(object)
}

// Typed from 00a3c270
/// `NiColorInterpolator::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array):
/// the base's strings (`00a3cbf0`), then the class name (the `NiRTTI` record's first word through
/// `00a7d330`), `m_kColorValue` (`NiColorA::GetViewerString`) and `m_spColorData`
/// (`NiGetViewerString_ov10`), each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    let strings = strings.addr();
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    let text = e
        .call(
            COLOR_GET_VIEWER_STRING,
            &args![base.wrapping_add(COLOR_VALUE), NAME_COLOR_VALUE],
        )
        .u32();
    add_viewer_string(e, strings, text);
    let data = e.mem.u32(base.wrapping_add(COLOR_DATA));
    let text = e
        .call(NI_GET_VIEWER_STRING_POINTER, &args![NAME_COLOR_DATA, data])
        .u32();
    add_viewer_string(e, strings, text);
}

// Typed from 00a489f0
/// `NiColorInterpolator::RegisterStreamables` (Xbox PDB; `thiscall`, one word: the stream): false
/// when the base registration (`00aa0ad0`) answers false; otherwise the color data registers
/// itself (vtable +0x54, when there is data) and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a48dd0
/// `NiColorInterpolator::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: flags):
/// releases the color data (the pointer is left as it is), runs the base destructor
/// (`00a3ca30`) and, with flag bit 0, frees the 0x24-byte block (`00aa1460`). Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let data = e.mem.u32(this.addr().wrapping_add(COLOR_DATA));
    if data != 0 {
        release(e, data);
    }
    e.call(KEY_BASED_INTERPOLATOR_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}
