//! Native functions of the misc-018 batch that belong to the dispatch family: array `Add`s, the
//! calendar's day and weekday getters, the game-setting collection, and a folded identity body.
//!
//! Each function keeps the translation's body; calls of functions typed in this family go through
//! `typed_call!`, the rest by address with `e.call`.
//!
//! **Threads and floats.** These are small getters and setters that any thread can reach, so the
//! family's [`Threads::Both`] holds: float work is done in `f64` or with the x87 helpers, as the
//! translation does, so the result is the exe's at either precision.

use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    fistp_chop64, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};

use crate::native::to_float;

use super::refs::word_108;
use super::FAMILY;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The array's 16-bit element count (`+0x0a`).
const ARRAY_SIZE: u32 = 0x0a;
/// The set-at-grow of one array instance.
const ARRAY_ADD_SET_AT_GROW: u32 = 0x0086_9640;
/// The set-at-grow of another array instance (the same shape).
const ARRAY_ADD_SET_AT_GROW_OV2: u32 = 0x0086_9680;

/// `TESGlobal` value getter (returns the float in ST0).
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
/// `24.0` and `60.0` (`double`s).
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const SIXTY: u32 = 0x0101_2638;
/// A `float` floor (cdecl, returns a `float` in ST0).
const FLOOR_FLOAT: u32 = 0x0040_6cc0;
/// Seven pointers to setting objects, indexed by the day of the week.
const DAY_NAME_SETTINGS: u32 = 0x0118_95b8;
/// The setting's string value: the word at `+4`, or 0 for a null object.
const SETTING_STRING: u32 = 0x0040_3df0;
/// `"Bad Day"`.
const BAD_DAY: u32 = 0x0108_2634;

layout! {
    /// `Calendar` (Xbox PDB), 0x20 bytes on the PC.
    pub struct Calendar: 0x20 {
        0x00 pGameYear: Ptr,
        0x04 pGameMonth: Ptr,
        0x08 pGameDay: Ptr,
        0x0C pGameHour: Ptr,
        0x10 pGameDaysPassed: Ptr,
        0x14 pTimeScale: Ptr,
        0x18 iMidnightsPassed: u32,
        0x1C bDaysPassedStale: bool,
    }
}

/// A `float` as the low 32 bits of its 64-bit truncation (the "integer indefinite" word for a
/// value the integer cannot hold).
fn truncated_word(value: f32) -> u32 {
    let bytes = fistp_chop64(f64::from(value)).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

// Typed from 008693c0
/// An array's `Add`: `00869640(this, size, element)` with the 16-bit count at `+0x0a` as the
/// index; the callee's answer (the index) is the result.
pub fn fn_008693c0(e: &mut Engine, this: Ptr, element: u32) -> u32 {
    let size = u32::from(e.mem.u16(this.addr() + ARRAY_SIZE));
    e.call(ARRAY_ADD_SET_AT_GROW, &args![this, size, element])
        .u32()
}

// Typed from 008693f0
/// The same `Add` for the array instance of `00869680`.
pub fn fn_008693f0(e: &mut Engine, this: Ptr, element: u32) -> u32 {
    let size = u32::from(e.mem.u16(this.addr() + ARRAY_SIZE));
    e.call(ARRAY_ADD_SET_AT_GROW_OV2, &args![this, size, element])
        .u32()
}

// Typed from 00867de0
/// The whole number of days passed: the days-passed global as a `float` (1.0 when there is none),
/// truncated toward zero to 64 bits, low word.
pub fn fn_00867de0(e: &mut Engine, this: Ptr<Calendar>) -> u32 {
    let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
    let days_passed = if days_passed_global.is_null() {
        1.0f32
    } else {
        e.call(TES_GLOBAL_GET_VALUE, &args![days_passed_global])
            .f32()
    };
    truncated_word(days_passed)
}

/// The days-passed global as a `float`: 1.0 when the calendar has none.
fn days_passed_value(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
    if days_passed_global.is_null() {
        1.0f32
    } else {
        e.call(TES_GLOBAL_GET_VALUE, &args![days_passed_global])
            .f32()
    }
}

// Typed from 00867e30
/// The days passed times 24 (`double`), rounded to a `float`, floored, then truncated toward zero
/// to 64 bits, low word. Other translations call it for the game time.
pub fn fn_00867e30(e: &mut Engine, this: Ptr<Calendar>) -> u32 {
    let days_passed = days_passed_value(e, this);
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let hours = to_float(f64::from(days_passed) * hours_per_day);
    let floored = e.call(FLOOR_FLOAT, &args![hours]).f32();
    truncated_word(floored)
}

// Typed from 00867ea0
/// The days passed times 24 times 60 (both `double` constants), rounded to a `float`.
pub fn fn_00867ea0(e: &mut Engine, this: Ptr<Calendar>) -> f32 {
    let days_passed = days_passed_value(e, this);
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let sixty: f64 = e.global(SIXTY);
    to_float(f64::from(days_passed) * hours_per_day * sixty)
}

// Typed from 00867ef0
/// The day of the week: the whole days passed modulo 7, unsigned.
pub fn fn_00867ef0(e: &mut Engine, this: Ptr<Calendar>) -> u32 {
    typed_call!(FAMILY, 0x0086_7de0, fn_00867de0(e, this)) % 7
}

// Typed from 00867f10
/// The string for the weekday: the setting table's string value, or `"Bad Day"` for a weekday
/// outside 0..7.
pub fn fn_00867f10(e: &mut Engine, this: Ptr<Calendar>) -> u32 {
    let weekday = typed_call!(FAMILY, 0x0086_7ef0, fn_00867ef0(e, this)) as i32;
    if weekday != -1 && weekday < 7 {
        let setting = e
            .mem
            .u32(DAY_NAME_SETTINGS.wrapping_add((weekday as u32).wrapping_mul(4)));
        e.call(SETTING_STRING, &args![setting]).u32()
    } else {
        BAD_DAY
    }
}

/// The array's set-size (thiscall, the new size).
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
/// The array's set-at (thiscall, index and element).
const ARRAY_SET_AT: u32 = 0x0096_ae90;

// Typed from 00470000
/// `NiTArray<char *, NiTMallocInterface<char *>>::SetAtGrow`: grows the array when the index is
/// past its 16-bit size (to index plus the 16-bit growth step), then stores the element. Answers
/// the index.
pub fn ni_t_array_set_at_grow(e: &mut Engine, this: Ptr, index: u32, element: u32) -> u32 {
    let size = u32::from(e.mem.u16(this.addr() + 8));
    if index >= size {
        let grow = u32::from(e.mem.u16(this.addr() + 0xe));
        e.call(ARRAY_SET_SIZE, &args![this, grow.wrapping_add(index)]);
    }
    e.call(ARRAY_SET_AT, &args![this, index, element]);
    index
}

/// Called with 0 before the collection keeps a file.
const COLLECTION_RESET: u32 = 0x004f_8ac0;

// Typed from 004f8a60
/// Runs `004f8ac0(this, 0)`, then keeps the file at `+0x108`.
pub fn fn_004f8a60(e: &mut Engine, this: Ptr, file: u32) {
    e.call(COLLECTION_RESET, &args![this, 0u32]);
    e.mem.set_u32(this.addr() + 0x108, file);
}

// Typed from 004f89a0
/// Clears the file at `+0x108` and answers true.
pub fn game_setting_collection_close(e: &mut Engine, this: Ptr) -> bool {
    e.mem.set_u32(this.addr() + 0x108, 0);
    true
}

/// The setting's type from its name word at `+8`.
const SETTING_TYPE_OF_NAME: u32 = 0x00c3_3090;

// Typed from 004f8940
/// The setting's type, `00c33090` of the name word at `+8`.
pub fn fn_004f8940(e: &mut Engine, this: Ptr) -> u32 {
    let name = e.mem.u32(this.addr() + 8);
    e.call(SETTING_TYPE_OF_NAME, &args![name]).u32()
}

/// `TESFile` callees of `ReadSetting`.
const FILE_BEGIN_READ: u32 = 0x0047_26f0;
const FILE_GET_TES_CHUNK: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_DATA_OV3: u32 = 0x0047_2890;
/// Stores a string value in the setting (thiscall, the text).
const SETTING_SET_STRING: u32 = 0x00c3_3170;
/// The chunk type `DATA`.
const CHUNK_DATA: u32 = 0x4154_4144;

// Typed from 004f8860
/// `GameSettingCollection::ReadSetting`: reads the current `DATA` chunk into the setting by its
/// type (3 and 5 into the value at `+4`, 6 into a stack buffer then as text). Answers the read's
/// result, false without a file, for another chunk or type.
pub fn game_setting_collection_read_setting(e: &mut Engine, this: Ptr, setting: Ptr) -> u8 {
    if typed_call!(FAMILY, 0x004f_8960, word_108(e, this)) == 0 {
        return 0;
    }
    let file = typed_call!(FAMILY, 0x004f_8960, word_108(e, this));
    e.call(FILE_BEGIN_READ, &args![file]);
    if e.call(FILE_GET_TES_CHUNK, &args![file]).u32() != CHUNK_DATA {
        return 0;
    }
    match typed_call!(FAMILY, 0x004f_8940, fn_004f8940(e, setting)) {
        3 | 5 => e
            .call(FILE_GET_CHUNK_DATA, &args![file, setting.addr() + 4])
            .u8(),
        6 => {
            let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
            e.with_stack(size, |e, buffer| {
                let read = e
                    .call(FILE_GET_CHUNK_DATA_OV3, &args![file, buffer, 0u32])
                    .u8();
                e.call(SETTING_SET_STRING, &args![setting, buffer]);
                read
            })
        }
        _ => 0,
    }
}

/// The setting lookup of a name.
const SETTING_LOOKUP: u32 = 0x0046_4f30;
/// The collection's setting for a lookup result.
const COLLECTION_FIND_SETTING: u32 = 0x004f_8a30;

// Typed from 004f89c0
/// `GameSettingCollection::ReadSetting_ov2`: keeps the file, looks the setting up and, when
/// found, reads it through the collection's vtable slot `+0x14`; then slot `+0x1c` runs. Answers
/// the read's byte (false when not found).
pub fn game_setting_collection_read_setting_ov2(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    name: u32,
) -> u8 {
    let mut read = 0;
    typed_call!(FAMILY, 0x004f_8a60, fn_004f8a60(e, this, file));
    let key = e.call(SETTING_LOOKUP, &args![name, 0u32]).u32();
    let setting = e.call(COLLECTION_FIND_SETTING, &args![this, key]).u32();
    if setting != 0 {
        read = e.vcall(this.addr(), 0x14, &args![setting]).u8();
    }
    e.vcall(this.addr(), 0x1c, &args![]);
    read
}

/// New viewer strings.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_OV8: u32 = 0x00a7_d510;
/// Adds a string to the viewer string list (thiscall, the address of a string pointer).
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The setting map's own viewer strings.
const SETTING_MAP_GET_VIEWER_STRINGS: u32 = 0x0040_4fd0;
/// `"GameSettings"` and `"Total GameSettings"`.
const TEXT_GAME_SETTINGS: u32 = 0x0102_41d0;
const TEXT_TOTAL_GAME_SETTINGS: u32 = 0x0102_41bc;

// Typed from 004f8800
/// `GameSettingCollection::GetViewerStrings`: adds the title, the map's strings and the total,
/// each through a stack word holding it. Answers the total.
pub fn game_setting_collection_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) -> u32 {
    e.with_stack(8, |e, locals| {
        let title = e
            .call(NI_GET_VIEWER_STRING, &args![TEXT_GAME_SETTINGS])
            .u32();
        e.mem.set_u32(locals.addr(), title);
        e.call(VIEWER_STRINGS_ADD, &args![strings, locals]);
        let total = e
            .call(SETTING_MAP_GET_VIEWER_STRINGS, &args![this, strings])
            .u32();
        let line = e
            .call(
                NI_GET_VIEWER_STRING_OV8,
                &args![TEXT_TOTAL_GAME_SETTINGS, total],
            )
            .u32();
        e.mem.set_u32(locals.addr() + 4, line);
        e.call(VIEWER_STRINGS_ADD, &args![strings, locals.addr() + 4]);
        total
    })
}

// Typed from 004f8980
/// Whether the file at `+0x108` is set (the stack word is not read).
pub fn fn_004f8980(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x108)) != 0
}

// Typed from 00dc1660
/// A folded `operator new` body (`thiscall`, `RET 4`): answers its one stack word.
pub fn fn_00dc1660(_e: &mut Engine, _this: Ptr, word: u32) -> u32 {
    word
}

// ---------------------------------------------------------------------------------------------
// scenegraph.rs: the scene graph's constructor, RTTI, destructors and far distance.
// ---------------------------------------------------------------------------------------------

/// The base class constructor and destructor body.
const BS_SCENE_GRAPH_CONSTRUCT: u32 = 0x00c5_17b0;
const BS_SCENE_GRAPH_DESTRUCT: u32 = 0x00c5_1df0;
/// The `SceneGraph` vtable and RTTI.
const SCENE_GRAPH_VTABLE: u32 = 0x0108_3b5c;
const SCENE_GRAPH_RTTI: u32 = 0x011d_f0c0;
/// `operator delete` with a size (cdecl: pointer, size).
const OPERATOR_DELETE_SIZED: u32 = 0x00aa_1460;
/// The size of a `SceneGraph` on the PC.
const SCENE_GRAPH_SIZE: u32 = 0xc0;
/// A setting's float value address.
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;

layout! {
    /// `SceneGraph` (0xc0 bytes on the PC); only the byte the far distance tests is declared.
    pub struct SceneGraph: 0xc0 {
        0xb8 flag_b8: u8,
    }
}

// Typed from 00878610
/// `SceneGraph::SceneGraph`: runs `BSSceneGraph`'s constructor with the three stack words, then
/// installs the vtable. Returns `this`.
pub fn scene_graph_construct(
    e: &mut Engine,
    this: Ptr<SceneGraph>,
    first: u32,
    flag: u8,
    third: u32,
) -> Ptr<SceneGraph> {
    e.call(BS_SCENE_GRAPH_CONSTRUCT, &args![this, first, flag, third]);
    e.mem.set_u32(this.addr(), SCENE_GRAPH_VTABLE);
    this
}

// Typed from 00878640
/// `SceneGraph::GetRTTI`: the address of the static RTTI.
pub fn scene_graph_get_rtti(_e: &mut Engine, _this: Ptr<SceneGraph>) -> u32 {
    SCENE_GRAPH_RTTI
}

// Typed from 00878650
/// `SceneGraph::_scalar_deleting_destructor_`: runs the destructor body and, when bit 0 of
/// `flags` is set, frees the object (0xc0 bytes). Returns `this`.
pub fn scene_graph_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<SceneGraph>,
    flags: u32,
) -> Ptr<SceneGraph> {
    typed_call!(FAMILY, 0x0087_8690, fn_00878690(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE_SIZED, &args![this, SCENE_GRAPH_SIZE]);
    }
    this
}

// Typed from 00878690
/// The destructor body: installs the vtable and runs the base class destructor body.
pub fn fn_00878690(e: &mut Engine, this: Ptr<SceneGraph>) {
    e.mem.set_u32(this.addr(), SCENE_GRAPH_VTABLE);
    e.call(BS_SCENE_GRAPH_DESTRUCT, &args![this]);
}

// ---------------------------------------------------------------------------------------------
// seendata.rs: the seen-bits data and the interior sections (the save and load I/O stays in the
// save family).
// ---------------------------------------------------------------------------------------------

/// The `SeenData` and `IntSeenData` vtables.
const SEEN_DATA_VTABLE: u32 = 0x0108_3fc4;
const INT_SEEN_DATA_VTABLE: u32 = 0x0108_3fe4;
/// The size of one seen bit's square (a `float`) and the number of seen bits (a word).
const BIT_SQUARE_SIZE: u32 = 0x011a_31e8;
const BIT_COUNT: u32 = 0x011a_31ec;
/// `FLT_MAX`.
const FLOAT_MAX: u32 = 0x0101_6970;
/// The setting whose value is the distance under which a piece counts as seen.
const SEEN_DISTANCE_SETTING: u32 = 0x011c_a094;
/// The setting whose value is the number of seen pieces that makes a section fully seen.
const SEEN_COUNT_SETTING: u32 = 0x011d_f198;
/// `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// A `float` as an integer (cdecl, one `float`; EAX).
const FLOAT_TO_INT: u32 = 0x0040_6d90;
/// `_ftol2_sse`: truncates ST0 (an `f64`).
const FTOL: u32 = 0x00ec_62c0;
/// An integer setting's value address.
const INT_SETTING_VALUE: u32 = 0x0043_d4d0;
/// `point += other`.
const POINT_ADD: u32 = 0x0063_c8a0;
/// `(point, result, other)`: the difference of two points into `result`.
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// A point's length, in ST0.
const POINT_LENGTH: u32 = 0x0045_7990;
/// The colour local's constructor (four floats).
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// `MakeRectangle` (cdecl: size float, colour, 1).
const MAKE_RECTANGLE: u32 = 0x004b_3b90;
/// Places the rectangle (x, y, z).
const PLACE_RECTANGLE: u32 = 0x004b_c1f0;
/// The `double` the square size is halved with.
const TWO_DOUBLE: u32 = 0x0101_1590;

layout! {
    /// `SeenData` (Xbox PDB), 0x24 bytes.
    pub struct SeenData: 0x24 {
        0x04 pSeenBits: u32,
    }

    /// `IntSeenData` (Xbox PDB), 0x2c bytes: a `SeenData` and its section.
    pub struct IntSeenData: 0x2c {
        0x24 cSectionX: u8,
        0x25 cSectionY: u8,
        0x28 pNextSection: u32,
    }
}

/// The word of the seen bits that holds `bit` and the bit's mask in it.
fn bit_word_and_mask(this: Ptr, bit: u32) -> (u32, u32) {
    let word = bit >> 5;
    let shift = bit.wrapping_sub(word << 5);
    (
        this.addr()
            .wrapping_add(word.wrapping_mul(4))
            .wrapping_add(4),
        1u32 << (shift & 0x1f),
    )
}

// Typed from 00879970
/// `SeenData` scalar deleting destructor: runs the destructor body, frees `this` when `flags & 1`,
/// returns `this`.
pub fn seen_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_99a0, fn_008799a0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008799a0
/// The `SeenData` destructor body: stores the vtable.
pub fn fn_008799a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SEEN_DATA_VTABLE);
}

// Typed from 008799f0
/// `SeenData::IsSeenBitTrue_ov2`: whether bit `bit` of the seen bits is set.
pub fn seen_data_is_seen_bit_true_ov2(e: &mut Engine, this: Ptr, bit: u32) -> bool {
    let (address, mask) = bit_word_and_mask(this, bit);
    mask & e.mem.u32(address) != 0
}

// Typed from 00879a40
/// Sets or clears bit `bit` of the seen bits and returns whether it was set before.
pub fn fn_00879a40(e: &mut Engine, this: Ptr, bit: u32, value: u8) -> bool {
    let (address, mask) = bit_word_and_mask(this, bit);
    let was_set = mask & e.mem.u32(address) != 0;
    let word = e.mem.u32(address);
    if value != 0 {
        e.mem.set_u32(address, mask | word);
    } else {
        e.mem.set_u32(address, !mask & word);
    }
    was_set
}

// Typed from 00879ad0
/// Marks every unseen bit whose piece is near enough as seen and answers whether enough bits are
/// seen.
pub fn fn_00879ad0(e: &mut Engine, this: Ptr, position: u32, origin: u32) -> bool {
    e.with_stack(0x18, |e, locals| {
        let point = locals.addr();
        let difference = locals.addr() + 0xc;
        let mut count = 0i32;
        let mut bit = 0u32;
        while bit < e.global::<u32>(BIT_COUNT) {
            if typed_call!(
                FAMILY,
                0x0087_99f0,
                seen_data_is_seen_bit_true_ov2(e, this, bit)
            ) {
                count = count.wrapping_add(1);
            } else {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                typed_call!(FAMILY, 0x0087_9bd0, fn_00879bd0(e, bit, point));
                e.call(POINT_ADD, &args![point, origin]);
                e.call(POINT_SUBTRACT, &args![point, difference, position]);
                let length = e.call(POINT_LENGTH, &args![difference]).f64();
                let seen_distance = f64::from(typed_call!(FAMILY, 0x0087_9bb0, fn_00879bb0(e)));
                if seen_distance > length {
                    typed_call!(FAMILY, 0x0087_9a40, fn_00879a40(e, this, bit, 1));
                    count = count.wrapping_add(1);
                }
            }
            bit = bit.wrapping_add(1);
        }
        let needed = e.call(INT_SETTING_VALUE, &args![SEEN_COUNT_SETTING]).u32();
        count >= e.mem.i32(needed)
    })
}

// Typed from 00879bb0
/// The value of the float setting at `011ca094` (the seen distance), loaded with `FLD`.
pub fn fn_00879bb0(e: &mut Engine) -> f32 {
    let value = e
        .call(SETTING_FLOAT_ADDRESS, &args![SEEN_DISTANCE_SETTING])
        .u32();
    x87_quiet(e.mem.f32(value))
}

// Typed from 00879bd0
/// The point of bit `bit`, written to `out`: `(size * (bit % 16), size * (bit / 16), 0)` below the
/// bit count, `(FLT_MAX, FLT_MAX, FLT_MAX)` otherwise.
pub fn fn_00879bd0(e: &mut Engine, bit: u32, out: u32) {
    e.with_stack(0xc, |e, local| {
        let point = if bit < e.global::<u32>(BIT_COUNT) {
            let column = x87_store32(f64::from(bit % 0x10));
            let row = x87_store32(f64::from(bit >> 4));
            let size = e.global::<u32>(BIT_SQUARE_SIZE);
            let y = x87_store32(x87_mul(x87_load32(size), x87_m32(row)));
            let x = x87_store32(x87_mul(x87_load32(size), x87_m32(column)));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local, x87_quiet_bits(x), x87_quiet_bits(y), 0u32)
            )
        } else {
            let max = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local, max, max, max)
            )
        };
        for i in 0..3 {
            let word = e.mem.u32(point + 4 * i);
            e.mem.set_u32(out + 4 * i, word);
        }
    });
}

// Typed from 00879ca0
/// Snaps `point` to the corner of its seen bit's square: for x and y, the 4096-unit cell origin
/// plus the whole number of squares times the square size; z becomes 0.
pub fn fn_00879ca0(e: &mut Engine, point: u32) {
    let x_bits = e.mem.u32(point);
    let cell_x = e.call(FLOAT_TO_INT, &args![x87_quiet_bits(x_bits)]).i32() >> 12;
    let y_bits = e.mem.u32(point + 4);
    let cell_y = e.call(FLOAT_TO_INT, &args![x87_quiet_bits(y_bits)]).i32() >> 12;

    let size = e.global::<u32>(BIT_SQUARE_SIZE);

    let x_bits = e.mem.u32(point);
    let offset_x = x87_store32(x87_sub(x87_m32(x_bits), f64::from(cell_x.wrapping_shl(12))));
    let whole_x = e.call(FLOAT_TO_INT, &args![x87_quiet_bits(offset_x)]).i32();
    let squares_x = e
        .call(FTOL, &args![x87_div(f64::from(whole_x), x87_m32(size))])
        .i32();

    let y_bits = e.mem.u32(point + 4);
    let offset_y = x87_store32(x87_sub(x87_m32(y_bits), f64::from(cell_y.wrapping_shl(12))));
    let whole_y = e.call(FLOAT_TO_INT, &args![x87_quiet_bits(offset_y)]).i32();
    let squares_y = e
        .call(FTOL, &args![x87_div(f64::from(whole_y), x87_m32(size))])
        .i32();

    let x = x87_add(
        f64::from(cell_x.wrapping_shl(12)),
        x87_mul(f64::from(squares_x), x87_m32(size)),
    );
    e.mem.set_u32(point, x87_store32(x));
    let y = x87_add(
        f64::from(cell_y.wrapping_shl(12)),
        x87_mul(f64::from(squares_y), x87_m32(size)),
    );
    e.mem.set_u32(point + 4, x87_store32(y));
    e.mem.set_u32(point + 8, 0);
}

// Typed from 008799c0
/// `SeenData::IsSeenBitTrue` (thiscall, x and y): bit `y * 16 + x`.
pub fn seen_data_is_seen_bit_true(e: &mut Engine, this: Ptr, x: u32, y: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0087_99f0,
        seen_data_is_seen_bit_true_ov2(e, this, (y << 4).wrapping_add(x))
    )
}

// Typed from 00879d90
/// The square size float at `011a31e8` (`FLD`, in ST0).
pub fn fn_00879d90(e: &mut Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global::<u32>(BIT_SQUARE_SIZE)))
}

/// `00406d90` on a float word (`FLD`/`FSTP` onto the stack).
fn float_word_to_int(e: &mut Engine, bits: u32) -> i32 {
    e.call(FLOAT_TO_INT, &args![x87_quiet_bits(bits)]).i32()
}

// Typed from 00879da0
/// The square of `point` within its section: `(coordinate - section origin) / size`, with the size
/// truncated and the division signed; the sections centred when the byte is set.
pub fn fn_00879da0(e: &mut Engine, point: u32, centred: u8, x_out: u32, y_out: u32) {
    let size = e.global::<u32>(BIT_SQUARE_SIZE);
    let x_bits = e.mem.u32(point);
    let y_bits = e.mem.u32(point.wrapping_add(4));
    let (section_x, section_y) = if centred != 0 {
        let x = float_word_to_int(e, x_bits).wrapping_sub(0x800) >> 12;
        let y_bits = e.mem.u32(point.wrapping_add(4));
        let y = float_word_to_int(e, y_bits).wrapping_sub(0x800) >> 12;
        (x, y)
    } else {
        let x = float_word_to_int(e, x_bits) >> 12;
        let y = float_word_to_int(e, y_bits) >> 12;
        (x, y)
    };
    let origin = |section: i32| {
        let base = section.wrapping_shl(12);
        if centred != 0 {
            base.wrapping_add(0x800)
        } else {
            base
        }
    };
    for (index, (out, section)) in [(x_out, section_x), (y_out, section_y)]
        .into_iter()
        .enumerate()
    {
        let bits = e
            .mem
            .u32(point.wrapping_add(4 * u32::try_from(index).unwrap()));
        let offset = float_word_to_int(e, bits).wrapping_sub(origin(section));
        e.mem.set_i32(out, offset);
        let divisor = e.call(FTOL, &args![x87_load32(size)]).i32();
        let value = e.mem.i32(out) / divisor;
        e.mem.set_i32(out, value);
    }
}

// Typed from 00879f20
/// `SeenData::DrawSeenData`: nothing without a node. With a colour `(1, 0, 0, 0)` and half the
/// square size, each seen bit's square becomes a rectangle attached to the node and placed at the
/// square's centre.
pub fn seen_data_draw_seen_data(e: &mut Engine, this: Ptr, node: u32, origin: u32, _unused_3: u32) {
    if node == 0 {
        return;
    }
    e.with_stack(0x1c, |e, locals| {
        let color = locals.addr();
        let point = color + 0x10;
        let one = x87_store32(1.0);
        let zero = x87_store32(0.0);
        e.call(COLOR_CONSTRUCT, &args![color, one, zero, zero, zero]);
        let size = e.global::<u32>(BIT_SQUARE_SIZE);
        let two: f64 = e.global(TWO_DOUBLE);
        let half = x87_store32(x87_div(x87_load32(size), two));
        let mut bit = 0u32;
        while bit < e.global::<u32>(BIT_COUNT) {
            if typed_call!(
                FAMILY,
                0x0087_99f0,
                seen_data_is_seen_bit_true_ov2(e, this, bit)
            ) {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                typed_call!(FAMILY, 0x0087_9bd0, fn_00879bd0(e, bit, point));
                e.call(POINT_ADD, &args![point, origin]);
                let size = x87_quiet_bits(e.global::<u32>(BIT_SQUARE_SIZE));
                let rectangle = e.call(MAKE_RECTANGLE, &args![size, color, 1u32]).u32();
                e.vcall(node, 0xdc, &args![rectangle, 1u32]);
                let z = x87_quiet_bits(e.mem.u32(point + 8));
                let y = x87_store32(x87_add(x87_load32(e.mem.u32(point + 4)), x87_m32(half)));
                let x = x87_store32(x87_add(x87_load32(e.mem.u32(point)), x87_m32(half)));
                e.call(
                    PLACE_RECTANGLE,
                    &args![rectangle, x87_quiet_bits(x), x87_quiet_bits(y), z],
                );
            }
            bit = bit.wrapping_add(1);
        }
    });
}

// Typed from 0087a030
/// `SeenData::GetSaveSize` (the word not read): 0x20.
pub fn fn_0087a030(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u16 {
    0x20
}

// Typed from 0087a100
/// The `IntSeenData` constructor: the `SeenData` constructor, the vtable, the section's bytes and no
/// next section. Returns `this`.
pub fn fn_0087a100(e: &mut Engine, this: Ptr<IntSeenData>, x: u8, y: u8) -> Ptr<IntSeenData> {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_9940,
        crate::main_unit::misc_018::fn_00879940(e, this.cast())
    );
    e.mem.set_u32(this.addr(), INT_SEEN_DATA_VTABLE);
    e.set(this, IntSeenData::cSectionX, x);
    e.set(this, IntSeenData::cSectionY, y);
    e.set(this, IntSeenData::pNextSection, 0);
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0087_a12a, &[this.addr()]);
    }
    this
}

// Typed from 0087a140
/// `IntSeenData` scalar deleting destructor: runs the destructor body, frees `this` when
/// `flags & 1`, returns `this`.
pub fn int_seen_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<IntSeenData>,
    flags: u32,
) -> Ptr<IntSeenData> {
    typed_call!(FAMILY, 0x0087_a170, fn_0087a170(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0087a170
/// The `IntSeenData` destructor body: stores the vtable, deletes the next section through its
/// virtual slot 0 when there is one, then runs the `SeenData` destructor body.
pub fn fn_0087a170(e: &mut Engine, this: Ptr<IntSeenData>) {
    e.mem.set_u32(this.addr(), INT_SEEN_DATA_VTABLE);
    let next = e.get(this, IntSeenData::pNextSection);
    if next != 0 {
        e.vcall(next, 0, &args![1u32]);
    }
    typed_call!(FAMILY, 0x0087_99a0, fn_008799a0(e, this.cast()));
}

// Typed from 0087a200
/// `IntSeenData::DrawSeenData`: draws this section from its corner and then the next section
/// through its vtable `+4` with the same arguments.
pub fn int_seen_data_draw_seen_data(
    e: &mut Engine,
    this: Ptr<IntSeenData>,
    node: u32,
    point: u32,
    flag: u8,
) {
    let section_x = i32::from(e.get(this, IntSeenData::cSectionX) as i8);
    let section_y = i32::from(e.get(this, IntSeenData::cSectionY) as i8);
    e.with_stack(0xc, |e, corner| {
        let z = x87_quiet_bits(e.mem.u32(point.wrapping_add(8)));
        let y = x87_store32(f64::from(section_y.wrapping_shl(12).wrapping_add(0x800)));
        let x = x87_store32(f64::from(section_x.wrapping_shl(12).wrapping_add(0x800)));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, corner, x, y, z)
        );
        typed_call!(
            FAMILY,
            0x0087_9f20,
            seen_data_draw_seen_data(e, this.cast(), node, corner.addr(), u32::from(flag))
        );
    });
    let next = e.get(this, IntSeenData::pNextSection);
    if next != 0 {
        e.vcall(next, 4, &args![node, point, u32::from(flag)]);
    }
}

/// The functions of this module, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_93c0, fn_008693c0(Ptr, u32) -> u32),
        entry!(0x0086_93f0, fn_008693f0(Ptr, u32) -> u32),
        entry!(0x0086_7de0, fn_00867de0(Ptr<Calendar>) -> u32),
        entry!(0x0086_7e30, fn_00867e30(Ptr<Calendar>) -> u32),
        entry!(0x0086_7ea0, fn_00867ea0(Ptr<Calendar>) -> f32),
        entry!(0x0086_7ef0, fn_00867ef0(Ptr<Calendar>) -> u32),
        entry!(0x0086_7f10, fn_00867f10(Ptr<Calendar>) -> u32),
        entry!(0x0047_0000, ni_t_array_set_at_grow(Ptr, u32, u32) -> u32),
        entry!(0x004f_8a60, fn_004f8a60(Ptr, u32)),
        entry!(0x004f_89a0, game_setting_collection_close(Ptr) -> bool),
        entry!(0x004f_8940, fn_004f8940(Ptr) -> u32),
        entry!(0x004f_8860, game_setting_collection_read_setting(Ptr, Ptr) -> u8),
        entry!(0x004f_89c0, game_setting_collection_read_setting_ov2(Ptr, u32, u32) -> u8),
        entry!(0x004f_8800, game_setting_collection_get_viewer_strings(Ptr, u32) -> u32),
        entry!(0x004f_8980, fn_004f8980(Ptr, u32) -> bool),
        entry!(0x00dc_1660, fn_00dc1660(Ptr, u32) -> u32),
        entry!(0x0087_8610, scene_graph_construct(Ptr<SceneGraph>, u32, u8, u32) -> Ptr<SceneGraph>),
        entry!(0x0087_8640, scene_graph_get_rtti(Ptr<SceneGraph>) -> u32),
        entry!(0x0087_8650, scene_graph_scalar_deleting_destructor(Ptr<SceneGraph>, u32) -> Ptr<SceneGraph>),
        entry!(0x0087_8690, fn_00878690(Ptr<SceneGraph>)),
        entry!(0x0087_9970, seen_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0087_99a0, fn_008799a0(Ptr)),
        entry!(0x0087_99c0, seen_data_is_seen_bit_true(Ptr, u32, u32) -> bool),
        entry!(0x0087_99f0, seen_data_is_seen_bit_true_ov2(Ptr, u32) -> bool),
        entry!(0x0087_9a40, fn_00879a40(Ptr, u32, u8) -> bool),
        entry!(0x0087_9ad0, fn_00879ad0(Ptr, u32, u32) -> bool),
        entry!(0x0087_9bb0, fn_00879bb0() -> f32),
        entry!(0x0087_9bd0, fn_00879bd0(u32, u32)),
        entry!(0x0087_9ca0, fn_00879ca0(u32)),
        entry!(0x0087_9d90, fn_00879d90() -> f32),
        entry!(0x0087_9da0, fn_00879da0(u32, u8, u32, u32)),
        entry!(0x0087_9f20, seen_data_draw_seen_data(Ptr, u32, u32, u32)),
        entry!(0x0087_a030, fn_0087a030(Ptr, u32) -> u16),
        entry!(0x0087_a100, fn_0087a100(Ptr<IntSeenData>, u8, u8) -> Ptr<IntSeenData>),
        entry!(0x0087_a140, int_seen_data_scalar_deleting_destructor(Ptr<IntSeenData>, u32) -> Ptr<IntSeenData>),
        entry!(0x0087_a170, fn_0087a170(Ptr<IntSeenData>)),
        entry!(0x0087_a200, int_seen_data_draw_seen_data(Ptr<IntSeenData>, u32, u32, u8)),
    ]
}
