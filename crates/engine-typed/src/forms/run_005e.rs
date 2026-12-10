//! The anonymous `run_` units of `fallout_shared` from `005e0830` to `005e9590` (batch forms-033):
//! the array and script-variable helpers, the body-part and idle-marker classes, the note reader
//! and writer, the `BSSimpleArray` resize helpers and the IK entry movers.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Called with `typed_call!`: the
//! leaves (the list walkers, the word getters, the flag tests), this family's own members where a
//! function calls another of the batch, and the C runtime's allocator. Called by address: every
//! function outside the typed families (the form's load and save helpers, the string members, the
//! vtable slots the game overrides) and [`super::FAMILY`]'s overridable `005e3630`, which JIP LN
//! NVSE wraps.
//!
//! **Which thread.** Main and the loaders' threads. Floats: a double goes through the x87's load
//! and store (`x87_load64`; a signalling NaN comes out quiet), and there is no float arithmetic.

use super::FAMILY;
use engine_core::abi::RetVal;
use engine_core::typed::leaf;
use engine_core::x87::x87_load64;
use engine_core::{args, typed_call, Engine, Ptr};

/// `NiTArray<const char*>`'s vtable and the allocator of its data (`0096afc0`, cdecl).
const ARRAY_VTABLE: u32 = 0x0103_d418;
const ALLOCATE_DATA: u32 = 0x0096_afc0;
/// The string constructor at +0x18 of a `ScriptVariable` (`004037b0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;

// Typed from 005e0830
/// Sets the name (`004f8ac0` with `name`), then calls the object's vtable +0x18 with `flag` and
/// answers what it answers (the call is the last instruction before the return).
pub fn set_name_then_slot(e: &mut Engine, this: Ptr, name: u32, flag: u8) -> u32 {
    e.call(0x004f_8ac0, &args![this, name]);
    e.vcall(this.addr(), 0x18, &args![u32::from(flag)]).u32()
}

// Typed from 005e0860
/// Finds the item of the `BSSimpleList` at `+0x10C` whose name (the word at the item's `+8`)
/// equals `name`: stores it in `*found` and returns true. False for a null `name`, or when the
/// walk reaches an empty node or the end.
pub fn find_item_by_name(e: &mut Engine, this: Ptr, name: u32, found: Ptr) -> bool {
    if name == 0 {
        return false;
    }
    let mut node = this.addr().wrapping_add(0x10c);
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            .into_ret()
            .u8()
            != 0
        {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_slot);
        let item_name = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if e.call(0x0040_4dc0, &args![item_name, name]).u32() == 0 {
            e.mem.set_u32(found.addr(), item);
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 005e0a30
/// The `NiTArray<const char*>` constructor: capacity `max_size` (+8), grow-by `grow_by` (+0xE),
/// size and used count 0 (+0xA, +0xC), and data from `0096afc0` for a non-zero capacity, else
/// null (+4). Returns `this`.
pub fn construct_array(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, ARRAY_VTABLE);
    e.mem.set_u16(t + 8, max_size);
    e.mem.set_u16(t + 0xe, grow_by);
    e.mem.set_u16(t + 0xa, 0);
    e.mem.set_u16(t + 0xc, 0);
    if e.mem.u16(t + 8) as i32 > 0 {
        let count = u32::from(e.mem.u16(t + 8));
        let data = e.call(ALLOCATE_DATA, &args![count]).u32();
        e.mem.set_u32(t + 4, data);
    } else {
        e.mem.set_u32(t + 4, 0);
    }
    this
}

/// `00537e90` (`thiscall`, `this` plus one stack word): stores the word at `this+0`.
const STORE_MEMBER: u32 = 0x0053_7e90;
/// `00458b50` (`thiscall`; a word): the value of a member.
const MEMBER_VALUE: u32 = 0x0045_8b50;
const SECOND_MEMBER: u32 = 0x08;
/// `00c85750`: the thread's Havok memory router.
const THREAD_ROUTER: u32 = 0x00c8_5750;

// Typed from 005e0b80
/// Forwards `this` and one word to `00537e90`, which stores the word at `this+0` and leaves
/// `this` in `EAX`; answers that.
pub fn forward_to_store(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    e.call(STORE_MEMBER, &args![this, data]).ptr()
}

// Typed from 005e0ad0
/// Runs `005e0b10`, takes the member value (`00458b50`), stores that value plus `size` (`005e0b50`)
/// through `00537e90`, and returns the value. The second argument word is not read.
pub fn store_value_plus_size(e: &mut Engine, this: Ptr, size: u32, _unused_2: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_0b10, member_difference(e, this));
    let value = e.call(MEMBER_VALUE, &args![this]).u32();
    let end = typed_call!(FAMILY, 0x005e_0b50, add(e, value, size));
    e.call(STORE_MEMBER, &args![this, end]);
    value
}

// Typed from 005e0b10
/// The difference of the member values at +0x08 and +0x00 (`005e0b40`); returned.
pub fn member_difference(e: &mut Engine, this: Ptr) -> u32 {
    let second = e
        .call(
            MEMBER_VALUE,
            &args![this.addr().wrapping_add(SECOND_MEMBER)],
        )
        .u32();
    let first = e.call(MEMBER_VALUE, &args![this]).u32();
    typed_call!(FAMILY, 0x005e_0b40, subtract(e, first, second))
}

// Typed from 005e0b40
/// `b - a`.
pub fn subtract(_e: &mut Engine, a: u32, b: u32) -> u32 {
    b.wrapping_sub(a)
}

// Typed from 005e0b50
/// `a + b`.
pub fn add(_e: &mut Engine, a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

// Typed from 005e0b60
/// Hands `block` to the object of the thread's Havok memory router (`00c85750`, `006815c0`)
/// through `005e0b80`. Returns what `005e0b80` returns.
pub fn hand_block_to_router(e: &mut Engine, block: Ptr) -> Ptr {
    let router = e.call(THREAD_ROUTER, &args![]).u32();
    let object = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, router));
    typed_call!(
        FAMILY,
        0x005e_0b80,
        forward_to_store(e, Ptr::new(object), block)
    )
}

// Typed from 005e28b0
/// Constructs a `ScriptVariable` layout object: zeroes the data (`005e28e0`) and constructs the
/// string at +0x18 (`004037b0`). Returns `this`.
pub fn construct_script_variable(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x005e_28e0, zero_script_variable(e, this));
    e.call(STRING_CONSTRUCT, &args![this.addr() + 0x18]);
    this
}

// Typed from 005e28e0
/// Zeroes a `SCRIPT_LOCAL`: `uiID` (+0), the double `fValue` (+8, all bits zero) and
/// `bIsInteger` (+0x10). Returns `this`.
pub fn zero_script_variable(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u8(base + 0x10, 0);
    this
}

// Typed from 005e2910
/// The `ScriptVariable` copy constructor (`RET 4`: the source): zeroes the data, constructs the
/// name at +0x18, copies `uiID` (+0), the `double` `fValue` (+8, through the x87) and
/// `bIsInteger` (+0x10), then the name from the source's (`00501c10`). Returns `this`.
pub fn copy_script_variable(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x005e_28e0, zero_script_variable(e, this));
    e.call(STRING_CONSTRUCT, &args![base + 0x18]);
    let id = e.mem.u32(source);
    e.mem.set_u32(base, id);
    let value = x87_load64(e.mem.u64(source + 8));
    e.mem.set_f64(base + 8, value);
    let flag = e.mem.u8(source + 0x10);
    e.mem.set_u8(base + 0x10, flag);
    e.call(0x0050_1c10, &args![base + 0x18, source + 0x18]);
    this
}

// Typed from 005e29a0
/// Whether a `ScriptVariable` differs from another (`RET 4`: the other): true without one, when
/// `bIsInteger` (+0x10), `uiID` (+0) or the `double` `fValue` (+8, unordered counts as different)
/// differ, or when the names differ (`00501c30` on +0x18).
pub fn script_variable_differs(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let base = this.addr();
    if other == 0 {
        return true;
    }
    if e.mem.u8(base + 0x10) != e.mem.u8(other + 0x10) {
        return true;
    }
    if e.mem.u32(base) != e.mem.u32(other) {
        return true;
    }
    let theirs = x87_load64(e.mem.u64(other + 8));
    let mine = f64::from_bits(e.mem.u64(base + 8));
    if theirs != mine {
        return true;
    }
    e.call(0x0050_1c30, &args![base + 0x18, other + 0x18])
        .bool()
}
