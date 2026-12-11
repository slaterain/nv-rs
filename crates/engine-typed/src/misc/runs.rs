//! The small `run_*` units of `engine-fallout-misc`: each one or two functions of a source unit
//! named after its first address, from `run_00840f70.rs` to `run_00867510.rs`.

use super::FAMILY;
use crate::image;
use crate::misc::calendar::Calendar;
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `BSSimpleArray<T,1024>` as the functions here read it: the vtable, the buffer, the size and
    /// the reserved size.
    pub struct SimpleArray / SimpleArrayImage: 0x10 {
        0x00 vtable: u32,
        0x04 pBuffer: u32,
        0x08 iSize: u32,
        0x0c iReservedSize: u32,
    }
    /// The 0x48-byte record `00867510` initializes. Only the offsets the code uses are named; the
    /// game's field names are unknown.
    pub struct Block48 / Block48Image: 0x48 {
        0x00 float_00: f32,
        0x04 float_04: f32,
        0x08 float_08: f32,
        0x0c float_0c: f32,
        0x10 float_10: f32,
        0x14 float_14: f32,
        0x18 float_18: f32,
        0x1c float_1c: f32,
        0x20 float_20: f32,
        0x24 float_24: f32,
        0x28 float_28: f32,
        0x2c float_2c: f32,
        0x30 word_30: u32,
        0x34 word_34: u32,
        0x38 float_38: f32,
        0x3c float_3c: f32,
        0x40 byte_40: u8,
        0x41 byte_41: u8,
        0x42 byte_42: u8,
        0x43 byte_43: u8,
        0x44 word_44: u32,
    }
}

/// `006a7ad0` (`thiscall`, `RET 4`): the address of an element.
const ELEMENT_ADDRESS: u32 = 0x006a_7ad0;
/// `0044dee0` (`thiscall` on a word: stores 0).
const WORD_CLEAR: u32 = 0x0044_dee0;

// Typed from 00846de0
/// Unnamed in the engine map (`thiscall`, `RET 4`: a byte): the byte at
/// `this + 0x44 + index`.
pub fn fn_00846de0(e: &mut Engine, this: Ptr, index: u8) -> u8 {
    e.mem.u8(this
        .addr()
        .wrapping_add(0x44)
        .wrapping_add(u32::from(index)))
}

// The flag word `fn_00847d00` changes (+0x244 of `this`) and the bit it sets or clears.
const FLAGS: u32 = 0x244;
const FLAG_BIT: u32 = 4;

// Typed from 00847d00
/// Sets (when `on` is non-zero) or clears bit 2 (value 4) of the flag word at +0x244 of `this`
/// (`thiscall`, `RET 4`; unnamed in the engine map).
pub fn fn_00847d00(e: &mut Engine, this: Ptr, on: u8) {
    let address = this.addr().wrapping_add(FLAGS);
    let flags = e.mem.u32(address);
    if on != 0 {
        e.mem.set_u32(address, flags | FLAG_BIT);
    } else {
        e.mem.set_u32(address, flags & !FLAG_BIT);
    }
}

// The two words `fn_00847db0` clears (+0x0c and +0x10; in a `BGSSaveGameBuffer`, its buffer
// position and debug overhead).
const POSITION: u32 = 0x0c;
const OVERHEAD: u32 = 0x10;

// Typed from 00847db0
/// Clears the words at +0x0c and +0x10 of `this` (unnamed in the engine map).
pub fn fn_00847db0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(POSITION), 0);
    e.mem.set_u32(this.addr().wrapping_add(OVERHEAD), 0);
}

// Typed from 0084e320
/// Unnamed in the engine map (`thiscall`, `RET 4`): the word at the address
/// `006a7ad0` answers for `index`.
pub fn fn_0084e320(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let address = e.call(ELEMENT_ADDRESS, &args![this, index]).u32();
    e.mem.u32(address)
}

// Typed from 00865980
/// Unnamed in the engine map (`ECX` only): the map item's constructor (`008659a0`); answers
/// `this`.
pub fn fn_00865980(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0086_59a0, fn_008659a0(e, this));
    this
}

// Typed from 008659a0
/// Unnamed in the engine map (`ECX` only): constructs the sub-buffer value at +8
/// (`0044dee0`); answers `this`.
pub fn fn_008659a0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(WORD_CLEAR, &args![this.addr().wrapping_add(8)]);
    this
}

// Typed from 008661e0
/// Forwards all four cdecl arguments to the executable's checked move routine (`00ec7ce3`).
pub fn move_bytes(e: &mut Engine, destination: Ptr, capacity: u32, source: Ptr, size: u32) {
    e.call(0x00ec7ce3, &args![destination, capacity, source, size]);
}

// ---- run_00840f70 ----

/// `00401170` (`thiscall` on a form): its type byte (+4), zero-extended.
const FORM_TYPE: u32 = 0x0040_1170;
/// `00841100` (the flag word's OR-in), `004280f0` (whether any of the bits is set) and
/// `00559450` (the word at `this`).
const WORD_SET_BITS: u32 = 0x0084_1100;
const ANY_BITS: u32 = 0x0042_80f0;
const WORD_AT: u32 = 0x0055_9450;
/// `0084e3a0` (the word at +0xC, a form's id), the data handler (`011c3f2c`) and `00469860`
/// (whether the id is above `0xFEFFFFFF`).
const FORM_ID: u32 = 0x0084_e3a0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const IS_HIGH_FORM_ID: u32 = 0x0046_9860;
/// `0057b790` (on the form: whether the cell at its +0x40 is loaded).
const REFERENCE_CELL_LOADED: u32 = 0x0057_b790;

/// `004280f0` on `this`, then `00841100` with the same bits on the stack word when set.
fn copy_bits(e: &mut Engine, this: Ptr, word: Ptr, bits: u32) {
    if e.call(ANY_BITS, &args![this, bits]).bool() {
        e.call(WORD_SET_BITS, &args![word, bits]);
    }
}

// Typed from 00840f70
/// Unnamed in the engine map (`thiscall` on a flag word, one word: a form; `RET 4`): builds a
/// flag word on its stack from the form's type and stores it at `this`, answering whether it is
/// not 0 or the form's id was above `0xFEFFFFFF`.
pub fn fn_00840f70(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    let form_type = e.call(FORM_TYPE, &args![form]).u32();
    e.with_stack(4, |e, word| {
        e.call(WORD_CLEAR, &args![word]);
        let mut high_id = false;
        match form_type.wrapping_sub(0x3a) {
            0..=6 | 0x2f => {
                let id = e.call(FORM_ID, &args![form]).u32();
                let handler: u32 = e.global(DATA_HANDLER);
                if e.call(IS_HIGH_FORM_ID, &args![handler, id]).bool() {
                    high_id = true;
                }
                if e.call(REFERENCE_CELL_LOADED, &args![form]).bool() {
                    copy_bits(e, this, word, 0x1000_0000);
                    copy_bits(e, this, word, 0x0800_0000);
                }
                if (0x3b..=0x3c).contains(&(form_type as i32)) {
                    copy_bits(e, this, word, 0x0004_0000);
                }
            }
            0xd => copy_bits(e, this, word, 0x4000_0000),
            _ => {}
        }
        let value = e.call(WORD_AT, &args![word]).u32();
        e.mem.set_u32(this.addr(), value);
        e.mem.u32(this.addr()) != 0 || high_id
    })
}

// ---- run_00841120 ----

/// `00562210` (`thiscall` on a flag word, one word: clears those bits; `RET 4`).
const CLEAR_BITS: u32 = 0x0056_2210;

// Typed from 00841120
/// Unnamed in the engine map (`cdecl`, five words: the result's address, a flag word and a word
/// passed by value, a form type and a byte flag; answers the result's address). In its own
/// argument slot the flag word loses the bits of the second word, then the upper 16 bits, and,
/// with `flag` set and a type of 0x3B or 0x3C (signed compare), bit `0x400`; the final word is
/// stored at `result`.
pub fn fn_00841120(
    e: &mut Engine,
    result: Ptr,
    flags: u32,
    mask: u32,
    form_type: i32,
    flag: u8,
) -> Ptr {
    e.with_stack(8, |e, slots| {
        let flags_slot = slots.addr();
        let mask_slot = flags_slot + 4;
        e.mem.set_u32(flags_slot, flags);
        e.mem.set_u32(mask_slot, mask);
        let bits = e.call(WORD_AT, &args![mask_slot]).u32();
        e.call(CLEAR_BITS, &args![flags_slot, bits]);
        e.call(CLEAR_BITS, &args![flags_slot, 0xffff_0000u32]);
        if flag != 0 && (0x3b..=0x3c).contains(&form_type) {
            e.call(CLEAR_BITS, &args![flags_slot, 0x400u32]);
        }
        let value = e.mem.u32(flags_slot);
        e.mem.set_u32(result.addr(), value);
    });
    result
}

// ---- run_00845230 ----

/// `00845b30(this, word)`: the base constructor `00845550` runs.
const BASE_CONSTRUCTOR: u32 = 0x0084_5b30;
/// The vtable `00845550` stores.
const CHANGES_MAP_VTABLE: u32 = 0x0107_ed68;
/// `006e6da0(size, address)` (cdecl): placement allocation, answers `address`.
const PLACEMENT: u32 = 0x006e_6da0;
/// `0096a2d0(this)`: zeroes the two words of an 8-byte element.
const ELEMENT_INITIALIZER: u32 = 0x0096_a2d0;
/// `BSSimpleArray<OffsetData,1024>`'s vtable, stored by `00845430`.
const SIMPLE_ARRAY_VTABLE: u32 = 0x0107_ed50;
/// `operator new` / `operator delete` (cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00844ff0`: the destructor the scalar deleting destructor `00845230` runs.
const SCRAP_ARRAY_DESTRUCTOR: u32 = 0x0084_4ff0;
/// `007f6900`: runs `0096a2d0` on `this + 8`, answers `this`.
const PAIR_INITIALIZER: u32 = 0x007f_6900;
/// `00438b90`: whether the array is full.
const IS_FULL: u32 = 0x0043_8b90;
/// `009a3910`: the grown capacity.
const GROWN_CAPACITY: u32 = 0x009a_3910;
/// `006a2770`: the array's resize.
const RESIZE: u32 = 0x006a_2770;

// Typed from 00845230
/// Unnamed in the engine map: the scalar deleting destructor in slot 0 of the
/// `BSScrapArray<OffsetData,1024>` vtable. Runs the destructor `00844ff0` and frees the object
/// if bit 0 of `flags` is set. Returns `this`.
pub fn fn_00845230(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SCRAP_ARRAY_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00845260
/// Unnamed in the engine map: allocates a 0x10-byte object and constructs it with `008452e0`;
/// returns it, or 0 if the allocation failed.
pub fn fn_00845260(e: &mut Engine, _this: Ptr) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x0084_52e0, fn_008452e0(e, Ptr::new(block)))
}

// Typed from 008452e0
/// Unnamed in the engine map: runs `007f6900` on `this`; returns `this`.
pub fn fn_008452e0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PAIR_INITIALIZER, &args![this]);
    this
}

// Typed from 00845300
/// Unnamed in the engine map: initializes `count` 8-byte elements starting at `array`
/// (`006e6da0(8, element)`, then `0096a2d0` unless that returned 0). `thiscall` with `RET 8`:
/// `this` (ECX) is never read.
pub fn fn_00845300(e: &mut Engine, _this: Ptr, array: Ptr, count: u32) {
    for index in 0..count {
        let element = e
            .call(
                PLACEMENT,
                &args![8u32, array.addr().wrapping_add(index.wrapping_mul(8))],
            )
            .u32();
        if element != 0 {
            e.call(ELEMENT_INITIALIZER, &args![element]);
        }
    }
}

// Typed from 00845430
/// Unnamed in the engine map: the `BSSimpleArray<OffsetData,1024>` constructor: stores its
/// vtable and runs `008453a0(this, 0, 0)`. Returns `this`.
pub fn fn_00845430(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x0084_53a0, fn_008453a0(e, this, 0, 0));
    this
}

// Typed from 00845460
/// Unnamed in the engine map: reserves one more element of a `BSSimpleArray` and returns its
/// index. When the array is full (`00438b90`): an array without capacity gets 4 elements
/// through vtable slot +4, otherwise it is resized (`006a2770`) to the grown capacity
/// (`009a3910`). Then `iSize` is incremented and its old value returned.
pub fn fn_00845460(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    let t = this.addr();
    if e.call(IS_FULL, &args![this]).u8() != 0 {
        if e.get(this, SimpleArray::iReservedSize) == 0 {
            let capacity = 4u32;
            let block = e.vcall(t, 4, &args![capacity]).u32();
            e.set(this, SimpleArray::pBuffer, block);
            e.set(this, SimpleArray::iReservedSize, capacity);
        } else {
            let capacity = e.call(GROWN_CAPACITY, &args![this]).u32();
            let count = e.get(this, SimpleArray::iSize);
            e.call(RESIZE, &args![this, capacity, count]);
            e.set(this, SimpleArray::iReservedSize, capacity);
        }
    }
    let count = e.get(this, SimpleArray::iSize).wrapping_add(1);
    e.set(this, SimpleArray::iSize, count);
    count.wrapping_sub(1)
}

// Typed from 008453a0
/// Unnamed in the engine map: clears the pointer (+4), count (+8) and capacity (+0xc), then
/// reserves `max(capacity, count)` elements through vtable slot +4 (the result stored at +4,
/// the capacity at +0xc) and, if `count` is not zero, initializes the first `count` elements
/// with `00845300` and stores `count` at +8. `RET 8`.
pub fn fn_008453a0(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    let t = this.addr();
    e.mem.set_u32(t + 4, 0);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0);
    let capacity = capacity.max(count);
    if capacity != 0 {
        let block = e.vcall(t, 4, &args![capacity]).u32();
        e.mem.set_u32(t + 4, block);
        e.mem.set_u32(t + 0xc, capacity);
    }
    if count != 0 {
        let array = e.mem.u32(t + 4);
        typed_call!(
            FAMILY,
            0x0084_5300,
            fn_00845300(e, this, Ptr::new(array), count)
        );
        e.mem.set_u32(t + 8, count);
    }
}

/// The bucket count `00845550` passes (`push 0x13AF`): JIP LN NVSE's G45 patch makes it `0x7D63`
/// when its fixes are on and the seam answers; else the exe's `0x13AF`.
#[inline]
fn bucket_count(e: &mut Engine) -> u32 {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        if let Some(count) = e.site(0x0084_5558, &[]) {
            return count;
        }
    }
    0x13af
}

// Typed from 00845550
/// Unnamed in the engine map: runs `00845b30(this, 0x13af)` and stores the vtable `0107ed68`
/// over the one it set. Returns `this`.
pub fn fn_00845550(e: &mut Engine, this: Ptr) -> Ptr {
    let buckets = bucket_count(e);
    e.call(BASE_CONSTRUCTOR, &args![this, buckets]);
    e.mem.set_u32(this.addr(), CHANGES_MAP_VTABLE);
    this
}

// ---- run_008467b0 ----

/// The save/load manager pointer (`011de134`).
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
/// `00850760` (`thiscall`, `RET 0x10`).
const MANAGER_SUB_BUFFER: u32 = 0x0085_0760;

// Typed from 008467b0
/// Unnamed in the engine map (`ECX` only): `00850760` on the save/load manager (`011de134`)
/// with this object's words at +0 and +0x34, then 0 and 0. Answers that call's `EAX`.
pub fn fn_008467b0(e: &mut Engine, this: Ptr) -> u32 {
    let first = e.mem.u32(this.addr());
    let second = e.mem.u32(this.addr() + 0x34);
    let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
    e.call(
        MANAGER_SUB_BUFFER,
        &args![manager, first, second, 0u32, 0u32],
    )
    .u32()
}

// ---- run_00846b60 ----

/// `BGSSaveLoadFormIDMap`'s next index (+0x20).
const FORM_ID_MAP_CURRENT_INDEX: u32 = 0x20;
/// `00846c90`: the form id map's get-or-add (`00846c90`).
const GET_OR_ADD_INDEX: u32 = 0x0084_6c90;
/// `00438af0` (empties a map) and `006e2150` (a map's destructor).
const EMPTY_MAP: u32 = 0x0043_8af0;
const MAP_DESTRUCTOR: u32 = 0x006e_2150;

// Typed from 00846b60
/// `BGSSaveLoadFormIDMap`'s constructor: constructs both maps and reserves the index for the
/// null form id.
pub fn construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    e.call(0x006e2080, &args![this, buckets]);
    e.call(0x006e2080, &args![this.addr().wrapping_add(0x10), buckets]);
    e.mem.set_u32(this.addr() + FORM_ID_MAP_CURRENT_INDEX, 0);
    e.call(GET_OR_ADD_INDEX, &args![this, 0u32]);
    this
}

// Typed from 00846be0
/// Unnamed in the engine map (`thiscall`, no stack word): the destructor of the two-map
/// registry `construct` builds. Empties the maps at +0 and +0x10, then destroys the one at
/// +0x10 and the one at +0.
pub fn fn_00846be0(e: &mut Engine, this: Ptr) {
    e.call(EMPTY_MAP, &args![this]);
    e.call(EMPTY_MAP, &args![this.addr() + 0x10]);
    e.call(MAP_DESTRUCTOR, &args![this.addr() + 0x10]);
    e.call(MAP_DESTRUCTOR, &args![this]);
}

// ---- run_0084bb50 ----

/// `BGSSaveGameBuffer`'s constructor, destructor and `Save`.
const SAVE_GAME_BUFFER_CONSTRUCT: u32 = 0x0086_5bd0;
const SAVE_GAME_BUFFER_DESTRUCT: u32 = 0x0086_5c10;
const SAVE_GAME_BUFFER_SAVE: u32 = 0x0086_5c40;
/// `BGSSaveLoadGlobalData::SaveGlobalData` (cdecl: the index and the buffer; a bool in AL).
const SAVE_GLOBAL_DATA: u32 = 0x0084_bcd0;
/// `SaveGameDataToFileFunction` (cdecl: file, source, size).
const SAVE_DATA_TO_FILE: u32 = 0x0084_5d00;
/// Size of a `BGSSaveGameBuffer` (0x14).
const SAVE_GAME_BUFFER_SIZE: u32 = 0x14;

// Typed from 0084bb50
/// Saves the global data blocks `first..end` to `file` (cdecl; unnamed in the engine map): a
/// `BGSSaveGameBuffer` on the stack, then for each index whose `SaveGlobalData` fills the
/// buffer, the index (4 bytes), the buffer (`BGSSaveGameBuffer::Save`) and the buffer's
/// position reset (`00847db0`). The buffer is destroyed at the end. Returns how many blocks
/// were saved.
pub fn fn_0084bb50(e: &mut Engine, file: Ptr, first: u32, end: u32) -> u32 {
    e.with_stack(8 + SAVE_GAME_BUFFER_SIZE, |e, frame| {
        let index = frame.addr();
        let buffer = frame.addr() + 8;
        let mut saved = 0u32;
        e.call(SAVE_GAME_BUFFER_CONSTRUCT, &args![buffer]);
        e.mem.set_u32(index, first);
        while e.mem.u32(index) < end {
            let current = e.mem.u32(index);
            if e.call(SAVE_GLOBAL_DATA, &args![current, buffer]).u32() & 0xff != 0 {
                e.call(SAVE_DATA_TO_FILE, &args![file, index, 4u32]);
                e.call(SAVE_GAME_BUFFER_SAVE, &args![buffer, file]);
                typed_call!(FAMILY, 0x0084_7db0, fn_00847db0(e, Ptr::new(buffer)));
                saved = saved.wrapping_add(1);
            }
            let next = e.mem.u32(index).wrapping_add(1);
            e.mem.set_u32(index, next);
        }
        e.call(SAVE_GAME_BUFFER_DESTRUCT, &args![buffer]);
        saved
    })
}

// ---- run_008660b0 ----

// Typed from 008660b0
/// Grows a save buffer by 0x10000 bytes. The mode byte at global `011de134`'s receiver +0xc
/// suppresses allocation and copying when set: the old pointer and size are captured before
/// the callback, the new size reloaded after it, the old capacity copied and the old block
/// deleted.
pub fn grow_save_buffer(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let old_buffer = e.mem.u32(base.wrapping_add(4));
    let old_size = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(base.wrapping_add(8), old_size.wrapping_add(0x10000));
    let state = e.mem.u32(0x011d_e134);
    if e.call(0x0042_4940, &args![state]).u8() == 0 {
        let size = e.mem.u32(base.wrapping_add(8));
        let buffer = e.call(OPERATOR_NEW, &args![size]).u32();
        e.mem.set_u32(base.wrapping_add(4), buffer);
        if old_buffer != 0 {
            let destination = e.mem.u32(base.wrapping_add(4));
            e.call(0x0040_1460, &args![destination, old_buffer, old_size]);
        }
        e.call(OPERATOR_DELETE, &args![old_buffer]);
    }
}

// ---- run_00866690 ----

/// The 4-byte object's constructor (`thiscall`, no arguments).
const INNER_CONSTRUCT: u32 = 0x00aa_2230;
/// The 8-byte holder's constructor (`thiscall(holder, inner)`).
const HOLDER_CONSTRUCT: u32 = 0x00aa_21d0;
/// The global the holder is stored in.
const HOLDER_GLOBAL: u32 = 0x011f_6118;
/// The next start-up step (no arguments).
const NEXT_STEP: u32 = 0x00aa_2020;
/// `BSSystemUtility::QInstance`: the singleton whose vtable slot +4 is called with three zeros.
const SYSTEM_UTILITY_INSTANCE: u32 = 0x00af_2640;

// Typed from 00866690
/// The allocator start-up `MemoryManager::MemoryManager` runs (`thiscall`; `this` is saved but
/// not read): makes an 8-byte holder around a new 4-byte object (or null when an allocation
/// fails), stores it (or null) at `011f6118`, runs `00aa2020`, then calls vtable slot +4 of
/// `BSSystemUtility::QInstance()` with `(0, 0, 0)`.
pub fn fn_00866690(e: &mut Engine, _unused_this: Ptr) {
    let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
    let holder = if block == 0 {
        0
    } else {
        let inner_block = e.call(OPERATOR_NEW, &args![4u32]).u32();
        let inner = if inner_block == 0 {
            0
        } else {
            e.call(INNER_CONSTRUCT, &args![inner_block]).u32()
        };
        e.call(HOLDER_CONSTRUCT, &args![block, inner]).u32()
    };
    e.set_global(HOLDER_GLOBAL, holder);
    e.call(NEXT_STEP, &[]);
    let utility = e.call(SYSTEM_UTILITY_INSTANCE, &[]).u32();
    e.vcall(utility, 4, &args![0u32, 0u32, 0u32]);
}

// ---- run_00867510 ----

/// `-1.0f` (a float in the exe's constant data): the initial value of most floats.
const MINUS_ONE: u32 = 0x0101_2054;
/// `24.0` (double): hours per day.
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// `TESGlobal` value getter and setter.
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
const TES_GLOBAL_SET_VALUE: u32 = 0x0046_dce0;
/// `004839c0`: the form lookup by form number (cdecl, one word).
const FORM_LOOKUP: u32 = 0x0048_39c0;
/// The form numbers of the six calendar globals (year, month, day, hour, days passed, time
/// scale).
const CALENDAR_GLOBAL_FORMS: [u32; 6] = [0x35, 0x36, 0x37, 0x38, 0x39, 0x3a];
/// The virtual slots `008676d0` calls, in order.
const CACHED_VALUE_SLOTS: [u32; 16] = [
    0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
];

// Typed from 00867510
/// Constructor of the 0x48-byte record: eleven floats are set to -1.0, the two words at +0x30
/// and +0x34 to -1, the floats at +0x38 and +0x3c to 0, the byte at +0x40 and the word at +0x44
/// to 0 (the word at +0x18 and the bytes +0x41 to +0x43 are not written). Returns `this`.
pub fn fn_00867510(e: &mut Engine, this: Ptr<Block48>) -> Ptr<Block48> {
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    for offset in [
        0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c,
    ] {
        e.mem.set_u32(this.addr().wrapping_add(offset), minus_one);
    }
    e.set(this, Block48::word_30, 0xffff_ffff);
    e.set(this, Block48::word_34, 0xffff_ffff);
    e.set(this, Block48::byte_40, 0);
    e.set(this, Block48::float_38, 0.0);
    e.set(this, Block48::float_3c, 0.0);
    e.set(this, Block48::word_44, 0);
    this
}

// Typed from 008675e0
/// Copies the record `source` into `this` (nothing happens when `source` is null): the floats
/// go through the x87 stack (a signalling NaN is stored quiet), the two words at +0x30/+0x34,
/// the byte at +0x40 and the word at +0x44 are copied as they are.
pub fn fn_008675e0(e: &mut Engine, this: Ptr<Block48>, source: Ptr<Block48>) {
    if source.is_null() {
        return;
    }
    for offset in [
        0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c,
    ] {
        let bits = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), bits);
    }
    let word = e.get(source, Block48::word_30);
    e.set(this, Block48::word_30, word);
    let word = e.get(source, Block48::word_34);
    e.set(this, Block48::word_34, word);
    for offset in [0x38, 0x3c] {
        let bits = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), bits);
    }
    let byte = e.get(source, Block48::byte_40);
    e.set(this, Block48::byte_40, byte);
    let word = e.get(source, Block48::word_44);
    e.set(this, Block48::word_44, word);
}

// Typed from 008676d0
/// Calls the sixteen virtual slots of `this` in turn, ignoring what they return.
pub fn fn_008676d0(e: &mut Engine, this: Ptr) {
    for slot in CACHED_VALUE_SLOTS {
        e.vcall(this.addr(), slot, &[]);
    }
}

// Typed from 008677d0
/// Constructor of the `Calendar`: zeroes the six global pointers and `iMidnightsPassed`, marks
/// the days-passed global stale (`00867a20`) and clears the six pointers again (`00867840`).
/// Returns `this`.
pub fn fn_008677d0(e: &mut Engine, this: Ptr<Calendar>) -> Ptr<Calendar> {
    crate::misc::calendar::clear_globals(e, this);
    e.mem.set_u32(this.addr() + 0x18, 0);
    typed_call!(
        FAMILY,
        0x0086_7a20,
        crate::misc::calendar::fn_00867a20(e, this)
    );
    typed_call!(FAMILY, 0x0086_7840, fn_00867840(e, this));
    this
}

// Typed from 00867840
/// Sets the six `TESGlobal` pointers of the `Calendar` to null.
pub fn fn_00867840(e: &mut Engine, this: Ptr<Calendar>) {
    crate::misc::calendar::clear_globals(e, this);
}

// Typed from 00867890
/// A `Calendar` method: looks the six globals (form numbers 0x35 to 0x3a) up through
/// `004839c0` into the pointer fields, then adds the hour global divided by 24 to the
/// days-passed global (rounded to a float), clears `iMidnightsPassed` and marks the days-passed
/// global stale.
pub fn fn_00867890(e: &mut Engine, this: Ptr<Calendar>) {
    let year = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[0]]).u32();
    e.mem.set_u32(this.addr(), year);
    let month = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[1]]).u32();
    e.mem.set_u32(this.addr() + 4, month);
    let day = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[2]]).u32();
    e.mem.set_u32(this.addr() + 8, day);
    let hour = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[3]]).u32();
    e.mem.set_u32(this.addr() + 0xc, hour);
    let days_passed = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[4]]).u32();
    e.mem.set_u32(this.addr() + 0x10, days_passed);
    let time_scale = e.call(FORM_LOOKUP, &args![CALENDAR_GLOBAL_FORMS[5]]).u32();
    e.mem.set_u32(this.addr() + 0x14, time_scale);

    let hour_value = e.call(TES_GLOBAL_GET_VALUE, &args![hour]).f32();
    let days_value = e.call(TES_GLOBAL_GET_VALUE, &args![days_passed]).f32();
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let total_days = crate::native::to_float(hour_value as f64 / hours_per_day + days_value as f64);
    e.call(TES_GLOBAL_SET_VALUE, &args![days_passed, total_days]);
    e.mem.set_u32(this.addr() + 0x18, 0);
    typed_call!(
        FAMILY,
        0x0086_7a20,
        crate::misc::calendar::fn_00867a20(e, this)
    );
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0084_0f70, fn_00840f70(Ptr, Ptr) -> bool),
        entry!(0x0084_1120, fn_00841120(Ptr, u32, u32, i32, u8) -> Ptr),
        entry!(0x0084_5230, fn_00845230(Ptr, u32) -> Ptr),
        entry!(0x0084_5260, fn_00845260(Ptr) -> Ptr),
        entry!(0x0084_52e0, fn_008452e0(Ptr) -> Ptr),
        entry!(0x0084_5300, fn_00845300(Ptr, Ptr, u32)),
        entry!(0x0084_5430, fn_00845430(Ptr) -> Ptr),
        entry!(0x0084_5460, fn_00845460(Ptr<SimpleArray>) -> u32),
        entry!(0x0084_53a0, fn_008453a0(Ptr, u32, u32)),
        entry!(0x0084_5550, fn_00845550(Ptr) -> Ptr),
        entry!(0x0084_67b0, fn_008467b0(Ptr) -> u32),
        entry!(0x0084_6b60, construct(Ptr, u32) -> Ptr),
        entry!(0x0084_6be0, fn_00846be0(Ptr)),
        entry!(0x0084_6de0, fn_00846de0(Ptr, u8) -> u8),
        entry!(0x0084_7d00, fn_00847d00(Ptr, u8)),
        entry!(0x0084_7db0, fn_00847db0(Ptr)),
        entry!(0x0084_bb50, fn_0084bb50(Ptr, u32, u32) -> u32),
        entry!(0x0084_e320, fn_0084e320(Ptr, u32) -> u32),
        entry!(0x0086_5980, fn_00865980(Ptr) -> Ptr),
        entry!(0x0086_59a0, fn_008659a0(Ptr) -> Ptr),
        entry!(0x0086_60b0, grow_save_buffer(Ptr)),
        entry!(0x0086_61e0, move_bytes(Ptr, u32, Ptr, u32)),
        entry!(0x0086_6690, fn_00866690(Ptr)),
        entry!(0x0086_7510, fn_00867510(Ptr<Block48>) -> Ptr<Block48>),
        entry!(0x0086_75e0, fn_008675e0(Ptr<Block48>, Ptr<Block48>)),
        entry!(0x0086_76d0, fn_008676d0(Ptr)),
        entry!(0x0086_77d0, fn_008677d0(Ptr<Calendar>) -> Ptr<Calendar>),
        entry!(0x0086_7840, fn_00867840(Ptr<Calendar>)),
        entry!(0x0086_7890, fn_00867890(Ptr<Calendar>)),
    ]
}
