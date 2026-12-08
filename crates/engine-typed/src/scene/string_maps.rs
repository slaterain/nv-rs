//! The engine's hash maps (`NiTMapBase` and its string map): the `SetAt` of a map with virtual
//! hash, compare and fill slots (`00470200`), the string map's hash (`00486df0`) and new item's
//! fill (`00486ae0`), and the destructor chains of `NiTStringTemplateMap<NiTMap<const
//! char*,TESForm*>>` (`00486c80`, `00486ca0`, `00486d60`, `00486dc0`), `NiTMap<NiTexture*,
//! TEX_USER_DATA*>` (`004a9850`, `004a98b0`) and `NiTMapBase<..., TESObjectCELL*, bool>`
//! (`004a99d0`).
//!
//! A map: vtable, bucket count (+4), bucket array (+8), item count (+0xc) and, in the string map,
//! whether it owns copies of its keys (byte +0x10). An item: next (+0), key (+4), value (+8).
//! Every thread that loads forms runs them. No floats.

use super::FAMILY;
use crate::{crt, save};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The map's fields.
const BUCKET_COUNT: u32 = 4;
const BUCKETS: u32 = 8;
const ITEM_COUNT: u32 = 0xc;
const OWNS_KEYS: u32 = 0x10;
/// The item's fields.
const ITEM_KEY: u32 = 4;
const ITEM_VALUE: u32 = 8;
/// The map's slots: the bucket of a key, whether two keys are equal, and the fill of a new item.
const SLOT_HASH: u32 = 0x4;
const SLOT_EQUAL: u32 = 0x8;
const SLOT_SET_VALUE: u32 = 0xc;
/// The allocator (`cdecl(size)`), `strcpy_s` (`cdecl(dest, size, src)`), one step of the string
/// hash (`thiscall(byte, hash)`), the map's removal of every item (`thiscall`) and the block free
/// (`cdecl(block)`).
const ALLOCATE: u32 = 0x00aa_1070;
const COPY_STRING: u32 = 0x0040_4d80;
const HASH_STEP: u32 = 0x0065_9210;
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE: u32 = 0x00aa_10f0;
/// The vtables (RTTI): `NiTStringTemplateMap<NiTMap<const char*,TESForm*>,TESForm*>`,
/// `NiTMap<const char*,TESForm*>`, its `NiTMapBase`, `NiTMap<NiTexture*,TEX_USER_DATA*>`, its
/// `NiTMapBase`, and `NiTMapBase<DFALL<NiTMapItem<TESObjectCELL*,bool>>,...>`.
const STRING_MAP_VTABLE: u32 = 0x0101_cad8;
const FORM_MAP_VTABLE: u32 = 0x0101_caf8;
const FORM_MAP_BASE_VTABLE: u32 = 0x0101_cb18;
const TEXTURE_MAP_VTABLE: u32 = 0x0101_ecec;
const TEXTURE_MAP_BASE_VTABLE: u32 = 0x0101_ed2c;
const CELL_MAP_BASE_VTABLE: u32 = 0x0101_ed4c;

/// The address of bucket `bucket`'s head.
fn bucket_head(e: &Engine, map: u32, bucket: u32) -> u32 {
    e.mem
        .u32(map + BUCKETS)
        .wrapping_add(bucket.wrapping_mul(4))
}

/// An `NiTMapBase` destructor body: its vtable, every item removed (`00438af0`) and the bucket
/// array freed.
fn map_base_destruct(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    e.call(REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr() + BUCKETS);
    e.call(FREE, &args![buckets]);
}

// Typed from 00470200
/// The map's `SetAt` (`thiscall(key, value)`, `RET 8`): an item of the key's bucket with an equal
/// key gets the value (and the key, when the map doesn't own its keys); otherwise a new item
/// (`00844a70`, filled by slot +0xc) goes at the bucket's head and the count grows.
pub fn set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let map = this.addr();
    let bucket = e.vcall(map, SLOT_HASH, &args![key]).u32();
    let mut item = e.mem.u32(bucket_head(e, map, bucket));
    while item != 0 {
        let stored = e.mem.u32(item + ITEM_KEY);
        if e.vcall(map, SLOT_EQUAL, &args![key, stored]).bool() {
            if e.mem.u8(map + OWNS_KEYS) == 0 {
                e.mem.set_u32(item + ITEM_KEY, key);
            }
            e.mem.set_u32(item + ITEM_VALUE, value);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = typed_call!(save::FAMILY, 0x0084_4a70, save::refs::new_item(e, this)).addr();
    e.vcall(map, SLOT_SET_VALUE, &args![item, key, value]);
    let head = e.mem.u32(bucket_head(e, map, bucket));
    e.mem.set_u32(item, head);
    let at = bucket_head(e, map, bucket);
    e.mem.set_u32(at, item);
    let count = e.mem.u32(map + ITEM_COUNT).wrapping_add(1);
    e.mem.set_u32(map + ITEM_COUNT, count);
}

// Typed from 00486df0
/// `NiTStringTemplateMap::KeyToHashIndex` (`thiscall(key)`, `RET 4`): each byte of the key folded
/// in by `00659210`, modulo the bucket count.
pub fn key_to_hash_index(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut hash = 0u32;
    let mut at = key;
    loop {
        let byte = e.mem.u8(at);
        if byte == 0 {
            break;
        }
        hash = e.call(HASH_STEP, &args![this, u32::from(byte), hash]).u32();
        at = at.wrapping_add(1);
    }
    hash % e.mem.u32(this.addr() + BUCKET_COUNT)
}

// Typed from 00486ae0
/// The string map's fill of a new item (`thiscall(item, key, value)`, `RET 0xC`): the key, or a
/// copy of it (`strlen + 1` bytes from `00aa1070`, `strcpy_s`) when the map owns its keys; the
/// value.
pub fn set_value(e: &mut Engine, this: Ptr, item: u32, key: u32, value: u32) {
    if e.mem.u8(this.addr() + OWNS_KEYS) != 0 {
        let size =
            typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, key)).wrapping_add(1);
        let copy = e.call(ALLOCATE, &args![size]).u32();
        e.mem.set_u32(item + ITEM_KEY, copy);
        let dest = e.mem.u32(item + ITEM_KEY);
        e.call(COPY_STRING, &args![dest, size, key]);
    } else {
        e.mem.set_u32(item + ITEM_KEY, key);
    }
    e.mem.set_u32(item + ITEM_VALUE, value);
}

// Typed from 00486c80
/// Runs the string map's destructor body (`thiscall`, `00486ca0`).
pub fn string_map_destruct_outer(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0048_6ca0, string_map_destruct(e, this));
}

// Typed from 00486ca0
/// `NiTStringTemplateMap`'s destructor body (`thiscall`): when the map owns its keys, every item's
/// key freed, bucket by bucket; then `NiTMap`'s (`00486d60`).
pub fn string_map_destruct(e: &mut Engine, this: Ptr) {
    let map = this.addr();
    e.mem.set_u32(map, STRING_MAP_VTABLE);
    if e.mem.u8(map + OWNS_KEYS) != 0 {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(map + BUCKET_COUNT) {
            let mut item = e.mem.u32(bucket_head(e, map, bucket));
            while item != 0 {
                let next = e.mem.u32(item);
                let key = e.mem.u32(item + ITEM_KEY);
                e.call(FREE, &args![key]);
                item = next;
            }
            bucket += 1;
        }
    }
    typed_call!(FAMILY, 0x0048_6d60, form_map_destruct(e, this));
}

// Typed from 00486d60
/// `NiTMap<const char*,TESForm*>`'s destructor body (`thiscall`): its vtable, every item removed
/// (`00438af0`), then the base's (`00486dc0`).
pub fn form_map_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FORM_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0048_6dc0, form_map_base_destruct(e, this));
}

// Typed from 00486dc0
/// `NiTMapBase<..., const char*, TESForm*>`'s destructor body (`thiscall`).
pub fn form_map_base_destruct(e: &mut Engine, this: Ptr) {
    map_base_destruct(e, this, FORM_MAP_BASE_VTABLE);
}

// Typed from 004a9850
/// `NiTMap<NiTexture*,TEX_USER_DATA*>`'s destructor body (`thiscall`): its vtable, every item
/// removed (`00438af0`), then the base's (`004a98b0`).
pub fn texture_map_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TEXTURE_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x004a_98b0, texture_map_base_destruct(e, this));
}

// Typed from 004a98b0
/// `NiTMapBase<..., NiTexture*, TEX_USER_DATA*>`'s destructor body (`thiscall`).
pub fn texture_map_base_destruct(e: &mut Engine, this: Ptr) {
    map_base_destruct(e, this, TEXTURE_MAP_BASE_VTABLE);
}

// Typed from 004a99d0
/// `NiTMapBase<..., TESObjectCELL*, bool>`'s destructor body (`thiscall`).
pub fn cell_map_base_destruct(e: &mut Engine, this: Ptr) {
    map_base_destruct(e, this, CELL_MAP_BASE_VTABLE);
}
