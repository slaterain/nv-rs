//! `BGSIdleCollection`'s functions (the Xbox PDB's `bgsidlecollection` source unit), each as the
//! exe does it.
//!
//! The collection is 0x10 bytes: the flags (+4), the count (+5), the array of idle form pointers
//! (+8) and the timer (+0xc, a float). The one-line bodies the exe calls are done in place (the
//! byte getters, the word at +0xc, the big-endian and form-id-fixup tests); the allocator
//! (`00401000`), the memcpy/memset/memcmp wrappers (`00401460`, `00403d30`, `00ec4835`), the
//! `__RTDynamicCast` and the form leaves are typed calls, and `TESForm`'s save and load helpers
//! are this family's.
//!
//! Floats: the timer is only moved, through the exe's `FLD`/`FSTP` (which quiets a signalling
//! NaN), and compared as the exe compares it (`FUCOMPP`: unordered differs).

use super::{tesform, FAMILY};
use crate::crt;
use crate::draw_f;
use engine_core::typed::leaf;
use engine_core::x87::{x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

/// The `BGSIdleCollection` fields.
const C_IDLE_FLAGS: u32 = 4;
const C_IDLE_COUNT: u32 = 5;
const P_IDLE_ARRAY: u32 = 8;
const F_TIMER: u32 = 0xc;
/// The `BaseFormComponent` and `BGSIdleCollection` type descriptors (`01183040`, `011869f8`).
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_IDLE_COLLECTION: u32 = 0x0118_69f8;
/// `004726b0` (`TESFile::GetTESChunk`), `004727f0` (`GetChunkData`, `RET 4`) and `00472890`
/// (`GetChunkData` with a size, `RET 8`).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GET_CHUNK_DATA: u32 = 0x0047_27f0;
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// `00401660` (the current chunk's size) and `00401680` (whether form ids read need fixing up),
/// both on the file.
const CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_FIXES_IDS: u32 = 0x0040_1680;
/// `__RTDynamicCast`'s type descriptors for the cast to a `BGSIdleCollection` (`01183028`,
/// `01186a18`).
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_6a18;
/// `005ff280`: whether an idle has an animation file.
const CHECK_IDLE_FILE: u32 = 0x005f_f280;
/// The forms' name slot (byte offset) and the warning printer (`005b5e40`).
const NAME_SLOT: u32 = 0x130;
const PRINT_WARNING: u32 = 0x005b_5e40;
/// The warnings' strings and the chunk tags.
const MISSING_IDLE_FORMAT: u32 = 0x0101_aaa8;
const IDLE_WITHOUT_FILE_FORMAT: u32 = 0x0101_aae8;
const CHUNK_IDLF: u32 = 0x464c_4449;
const CHUNK_IDLA: u32 = 0x414c_4449;
const CHUNK_IDLB: u32 = 0x424c_4449;
const CHUNK_IDLC: u32 = 0x434c_4449;
const CHUNK_IDLN: u32 = 0x4e4c_4449;
const CHUNK_IDLT: u32 = 0x544c_4449;
/// `008b2010` (`Actor::CanUseIdle`) and `005ff430` (the idle's conditions, with 1).
const ACTOR_CAN_USE_IDLE: u32 = 0x008b_2010;
const IDLE_CONDITIONS_PASS: u32 = 0x005f_f430;
/// `0047a110` (the array's set-at) and `007cb2e0` (its add).
const ARRAY_SET_AT: u32 = 0x0047_a110;
const ARRAY_ADD: u32 = 0x007c_b2e0;

/// The address of idle `index` in the array.
fn idle_slot(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this + P_IDLE_ARRAY)
        .wrapping_add(index.wrapping_mul(4))
}

/// `count * 4` as the exe's `MUL`/`SETO`/`NEG`/`OR` computes an allocation size: all ones when
/// the product overflows.
fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}

/// `other` cast from `BaseFormComponent` to `BGSIdleCollection`, 0 when it is not one.
fn cast_to_idle_collection(e: &mut Engine, other: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            other,
            0,
            TYPE_BASE_FORM_COMPONENT,
            TYPE_BGS_IDLE_COLLECTION,
            0
        )
    )
}

/// Whether the actor can use the idle and its conditions pass for the target.
fn idle_usable(e: &mut Engine, idle: u32, actor: u32, target: u32) -> bool {
    e.call(ACTOR_CAN_USE_IDLE, &args![actor, idle]).bool()
        && e.call(IDLE_CONDITIONS_PASS, &args![idle, actor, target, 1u32])
            .bool()
}

// Typed from 004797e0
/// `BGSIdleCollection::InitializeDataComponent`: the flags, count and array pointer cleared and
/// the timer set to 0.0.
pub fn initialize_data_component(e: &mut Engine, this: u32) {
    e.mem.set_u8(this + C_IDLE_FLAGS, 0);
    e.mem.set_u8(this + C_IDLE_COUNT, 0);
    e.mem.set_u32(this + P_IDLE_ARRAY, 0);
    e.mem.set_u32(this + F_TIMER, x87_store32(0.0));
}

// Typed from 00479810
/// `BGSIdleCollection::ClearDataComponent`: the array freed and the count and pointer cleared.
pub fn clear_data_component(e: &mut Engine, this: u32) {
    let array = e.mem.u32(this + P_IDLE_ARRAY);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(array))
    );
    e.mem.set_u8(this + C_IDLE_COUNT, 0);
    e.mem.set_u32(this + P_IDLE_ARRAY, 0);
}

// Typed from 00479850
/// `BGSIdleCollection::CopyComponent` (`RET 4`): when `other` is a collection, its flags copied,
/// this array freed and cleared, and when it has idles a new array of `count * 4` bytes made and
/// filled with its idles; then its timer copied (as the exe's `FLD`/`FSTP` moves it).
pub fn copy_component(e: &mut Engine, this: u32, other: u32) {
    let cast = cast_to_idle_collection(e, other);
    if cast == 0 {
        return;
    }
    let flags = e.mem.u8(cast + C_IDLE_FLAGS);
    e.mem.set_u8(this + C_IDLE_FLAGS, flags);
    let old = e.mem.u32(this + P_IDLE_ARRAY);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(old))
    );
    e.mem.set_u32(this + P_IDLE_ARRAY, 0);
    e.mem.set_u8(this + C_IDLE_COUNT, 0);
    if e.mem.u8(cast + C_IDLE_COUNT) != 0 {
        let count = u32::from(e.mem.u8(cast + C_IDLE_COUNT));
        let array = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, array_bytes(count))
        )
        .addr();
        e.mem.set_u32(this + P_IDLE_ARRAY, array);
        let bytes = u32::from(e.mem.u8(cast + C_IDLE_COUNT)) << 2;
        let from = e.mem.u32(cast + P_IDLE_ARRAY);
        let to = e.mem.u32(this + P_IDLE_ARRAY);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), bytes)
        );
        let count = e.mem.u8(cast + C_IDLE_COUNT);
        e.mem.set_u8(this + C_IDLE_COUNT, count);
    }
    let timer = e.mem.u32(cast + F_TIMER);
    e.mem.set_u32(this + F_TIMER, x87_quiet_bits(timer));
}

// Typed from 00479930
/// `BGSIdleCollection::CompareComponent` (`RET 4`, the answer in `AL`): true ("differs") when
/// `other` is not a collection, or the flags, the count or the timer differ (unordered differs),
/// or both arrays are set and their `count * 4` bytes differ.
pub fn compare_component(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_to_idle_collection(e, other);
    if cast == 0 {
        return true;
    }
    if e.mem.u8(this + C_IDLE_FLAGS) != e.mem.u8(cast + C_IDLE_FLAGS) {
        return true;
    }
    if e.mem.u8(this + C_IDLE_COUNT) != e.mem.u8(cast + C_IDLE_COUNT) {
        return true;
    }
    let ours = x87_m32(e.mem.u32(this + F_TIMER));
    let theirs = x87_m32(e.mem.u32(cast + F_TIMER));
    if theirs != ours {
        return true;
    }
    let our_array = e.mem.u32(this + P_IDLE_ARRAY);
    if our_array == 0 {
        return false;
    }
    let their_array = e.mem.u32(cast + P_IDLE_ARRAY);
    if their_array == 0 {
        return false;
    }
    let bytes = u32::from(e.mem.u8(this + C_IDLE_COUNT)) << 2;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, our_array, their_array, bytes)
    ) != 0
}

// Typed from 004799f0
/// `BGSIdleCollection::Save`: with idles, saves the flags (`IDLF`) and the count (`IDLC`) as byte
/// chunks, the timer's bits (`IDLT`) as a word, then the idles' form ids in an `IDLA` array chunk.
pub fn save(e: &mut Engine, this: u32) {
    if e.mem.u8(this + C_IDLE_COUNT) == 0 {
        return;
    }
    let flags = u32::from(e.mem.u8(this + C_IDLE_FLAGS));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, CHUNK_IDLF, flags)
    );
    let count = u32::from(e.mem.u8(this + C_IDLE_COUNT));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, CHUNK_IDLC, count)
    );
    let timer = x87_quiet_bits(e.mem.u32(this + F_TIMER));
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, CHUNK_IDLT, timer)
    );
    let bytes = u32::from(e.mem.u8(this + C_IDLE_COUNT)) << 2;
    let block = (bytes + 15) & !15;
    e.with_stack(block, |e, ids| {
        let mut index: u32 = 0;
        while index < u32::from(e.mem.u8(this + C_IDLE_COUNT)) {
            let idle = e.mem.u32(idle_slot(e, this, index));
            let id = if idle != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle))
            } else {
                0
            };
            e.mem.set_u32(ids.addr() + index * 4, id);
            index += 1;
        }
        let count = u32::from(e.mem.u8(this + C_IDLE_COUNT));
        typed_call!(
            FAMILY,
            0x0048_5710,
            tesform::add_chunk_array_words(e, CHUNK_IDLA, ids.addr(), count)
        );
    });
}

// Typed from 00479b00
/// `BGSIdleCollection::InitItem` (`RET 4`: the owning form): each form id of the array gets the
/// owner's file's compile index, is looked up and cast to an idle; a found idle with an animation
/// file replaces the id; one without, or a missing one, warns and is removed, the index stepping
/// back.
pub fn init_item(e: &mut Engine, this: u32, owner: u32) {
    let mut index: u32 = 0;
    while index < u32::from(e.mem.u8(this + C_IDLE_COUNT)) {
        e.with_stack(4, |e, id| {
            let slot = idle_slot(e, this, index);
            let value = e.mem.u32(slot);
            e.mem.set_u32(id.addr(), value);
            let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner, -1));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, id.addr(), file)
            );
            let form_id = e.mem.u32(id.addr());
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, form_id));
            let idle = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, form, 0, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0)
            );
            if idle != 0 {
                if e.call(CHECK_IDLE_FILE, &args![idle]).bool() {
                    let slot = idle_slot(e, this, index);
                    e.mem.set_u32(slot, idle);
                } else {
                    let owner_id =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                    let owner_name = e.vcall(owner, NAME_SLOT, &args![]).u32();
                    let idle_name = e.vcall(idle, NAME_SLOT, &args![]).u32();
                    e.call(
                        PRINT_WARNING,
                        &args![IDLE_WITHOUT_FILE_FORMAT, idle_name, owner_name, owner_id],
                    );
                    typed_call!(FAMILY, 0x0047_9ea0, remove_at(e, this, index));
                    index = index.wrapping_sub(1);
                }
            } else {
                let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                let owner_name = e.vcall(owner, NAME_SLOT, &args![]).u32();
                let form_id = e.mem.u32(id.addr());
                e.call(
                    PRINT_WARNING,
                    &args![MISSING_IDLE_FORMAT, form_id, owner_name, owner_id],
                );
                typed_call!(FAMILY, 0x0047_9ea0, remove_at(e, this, index));
                index = index.wrapping_sub(1);
            }
        });
        index = index.wrapping_add(1);
    }
}

// Typed from 00479c40
/// `BGSIdleCollection::Load` (`RET 4`: the file): only its own chunks are read (`00479e20`):
/// `IDLF` the flags byte; `IDLC` the count (a byte, or the low byte of a word) and, when not zero,
/// a cleared array of `count * 4` bytes; `IDLA` the form ids when the array is set and the chunk
/// is exactly `count * 4` bytes, each fixed up when the file says so; `IDLT` the timer.
pub fn load(e: &mut Engine, this: u32, file: u32) {
    let tag = e.call(GET_TES_CHUNK, &args![file]).u32();
    if !typed_call!(FAMILY, 0x0047_9e20, is_own_chunk(e, tag)) {
        return;
    }
    match tag {
        CHUNK_IDLF => {
            e.call(
                GET_CHUNK_DATA_SIZED,
                &args![file, this + C_IDLE_FLAGS, 1u32],
            );
        }
        CHUNK_IDLC => {
            if e.call(CHUNK_SIZE, &args![file]).u32() == 1 {
                e.call(
                    GET_CHUNK_DATA_SIZED,
                    &args![file, this + C_IDLE_COUNT, 1u32],
                );
            } else {
                e.with_stack(4, |e, word| {
                    e.mem.set_u32(word.addr(), 0);
                    e.call(GET_CHUNK_DATA, &args![file, word]);
                    let count = e.mem.u8(word.addr());
                    e.mem.set_u8(this + C_IDLE_COUNT, count);
                });
            }
            if e.mem.u8(this + C_IDLE_COUNT) != 0 {
                let old = e.mem.u32(this + P_IDLE_ARRAY);
                if old != 0 {
                    typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_1030,
                        draw_f::memory::operator_delete(e, Ptr::new(old))
                    );
                }
                let count = u32::from(e.mem.u8(this + C_IDLE_COUNT));
                let size = count.saturating_mul(4);
                let array = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crt::crt_a::operator_new(e, size)
                )
                .addr();
                e.mem.set_u32(this + P_IDLE_ARRAY, array);
                let bytes = u32::from(e.mem.u8(this + C_IDLE_COUNT)) << 2;
                let array = e.mem.u32(this + P_IDLE_ARRAY);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crt::mem::memset_wrapper(e, Ptr::new(array), 0, bytes)
                );
            }
        }
        CHUNK_IDLA => {
            if e.mem.u32(this + P_IDLE_ARRAY) != 0 {
                let bytes = u32::from(e.mem.u8(this + C_IDLE_COUNT)) << 2;
                if e.call(CHUNK_SIZE, &args![file]).u32() == bytes {
                    let array = e.mem.u32(this + P_IDLE_ARRAY);
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, array, bytes]);
                    if e.call(FILE_FIXES_IDS, &args![file]).bool() {
                        let mut index: i32 = 0;
                        while index < i32::from(e.mem.u8(this + C_IDLE_COUNT)) {
                            let slot = idle_slot(e, this, index as u32);
                            let word = e.mem.u32(slot);
                            e.mem.set_u32(slot, word.swap_bytes());
                            index = index.wrapping_add(1);
                        }
                    }
                }
            }
        }
        CHUNK_IDLT => {
            e.call(GET_CHUNK_DATA, &args![file, this + F_TIMER]);
        }
        _ => {}
    }
}

// Typed from 00479e20
/// Whether the chunk tag is one of the idle collection's: `IDLF`, `IDLA`, `IDLB`, `IDLC`, `IDLN`
/// or `IDLT`.
pub fn is_own_chunk(_e: &mut Engine, tag: u32) -> bool {
    matches!(
        tag,
        CHUNK_IDLF | CHUNK_IDLA | CHUNK_IDLB | CHUNK_IDLC | CHUNK_IDLN | CHUNK_IDLT
    )
}

// Typed from 00479e80
/// 1 when bit 0 of the flags is set, else 0.
pub fn flags_bit_0(e: &mut Engine, this: u32) -> u32 {
    u32::from(e.mem.u8(this + C_IDLE_FLAGS) & 1 != 0)
}

// Typed from 00479ea0
/// Removes the idle at `index` (`RET 4`, unsigned compare with the count): the last idle frees the
/// array and clears the count and pointer; otherwise the count drops by one, a new array is
/// allocated, the idles before and after the index copied into it, and the old array freed.
pub fn remove_at(e: &mut Engine, this: u32, index: u32) {
    if index >= u32::from(e.mem.u8(this + C_IDLE_COUNT)) {
        return;
    }
    if e.mem.u8(this + C_IDLE_COUNT) == 1 {
        e.mem.set_u8(this + C_IDLE_COUNT, 0);
        let old = e.mem.u32(this + P_IDLE_ARRAY);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(old))
        );
        e.mem.set_u32(this + P_IDLE_ARRAY, 0);
        return;
    }
    let count = e.mem.u8(this + C_IDLE_COUNT).wrapping_sub(1);
    e.mem.set_u8(this + C_IDLE_COUNT, count);
    let array = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, array_bytes(u32::from(count)))
    )
    .addr();
    if (index as i32) > 0 {
        let old = e.mem.u32(this + P_IDLE_ARRAY);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crt::mem::memcpy_wrapper(e, Ptr::new(array), Ptr::new(old), index << 2)
        );
    }
    let after = u32::from(e.mem.u8(this + C_IDLE_COUNT)).wrapping_sub(index) as i32;
    if after > 0 {
        let old = e.mem.u32(this + P_IDLE_ARRAY);
        let from = old.wrapping_add(index.wrapping_mul(4)).wrapping_add(4);
        let to = array.wrapping_add(index.wrapping_mul(4));
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), (after as u32) << 2)
        );
    }
    let old = e.mem.u32(this + P_IDLE_ARRAY);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(old))
    );
    e.mem.set_u32(this + P_IDLE_ARRAY, array);
}

// Typed from 00479fb0
/// Whether any idle of the collection is usable by the actor for the target; false without an
/// actor.
pub fn any_idle_usable(e: &mut Engine, this: u32, actor: u32, target: u32) -> bool {
    if actor == 0 {
        return false;
    }
    let mut index: i32 = 0;
    while index < i32::from(e.mem.u8(this + C_IDLE_COUNT)) {
        let idle = e.mem.u32(idle_slot(e, this, index as u32));
        if idle != 0 && idle_usable(e, idle, actor, target) {
            return true;
        }
        index = index.wrapping_add(1);
    }
    false
}

// Typed from 0047a030
/// `BGSIdleCollection::GetIdlesForActor` (`RET 0xc`: actor, target, an output array that may be
/// null): counts the usable idles; with an array each is stored at the count while below the
/// array's capacity (+0xc) or else added, from a stack copy. 0 without an actor.
pub fn get_idles_for_actor(e: &mut Engine, this: u32, actor: u32, target: u32, array: u32) -> u32 {
    let mut found: u32 = 0;
    if actor == 0 {
        return found;
    }
    let mut capacity = 0;
    if array != 0 {
        capacity = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    }
    e.with_stack(4, |e, element| {
        let mut index: i32 = 0;
        while index < i32::from(e.mem.u8(this + C_IDLE_COUNT)) {
            let idle = e.mem.u32(idle_slot(e, this, index as u32));
            e.mem.set_u32(element.addr(), idle);
            if idle != 0 && idle_usable(e, idle, actor, target) {
                if array != 0 {
                    if found < capacity {
                        e.call(ARRAY_SET_AT, &args![array, found, element]);
                    } else {
                        e.call(ARRAY_ADD, &args![array, element]);
                    }
                }
                found = found.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
    });
    found
}
