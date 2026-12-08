//! `pAnimSequenceMap`'s class, `NiTPointerMap<unsigned short, AnimSequenceBase*>`: its
//! constructor, destructor and deleting destructors, and the `NiTMapBase` operations the
//! animation's group slots and the special idle queue go through — set at, get at, the position
//! walk and the value fill of a map node. The hash and the key comparison are virtuals of the
//! instance, so every read and write runs through the vtable of the object in memory, native or
//! not.

use engine_core::ptr::Ptr;
use engine_core::types::NiTPointerMap;
use engine_core::{args, typed_call, Engine};

/// The map classes' vtables: the derived `NiTPointerMap` instance's (`0049c050` sets it) and the
/// `NiTMapBase` one (`0049c100` and `0049c570` set it).
const VTABLE_ANIM_SEQUENCE_MAP: u32 = 0x0101_ded0;
const VTABLE_MAP_BASE: u32 = 0x0101_def0;
/// The bucket array's allocator and its release (`NiTPointerAllocator`).
const ARRAY_ALLOC: u32 = 0x00aa_1070;
const ARRAY_FREE: u32 = 0x00aa_10f0;
/// `operator delete` (`00401030`, the draw family's).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `NiTMapBase::RemoveAll` (`00438af0`).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// The list helpers `0049c0b0` runs on the map's node lists: `NiTList::Find` (`0049c680`, the
/// dispatch family's) and `NiTList::Remove` (`0049c5d0`, not native).
const LIST_FIND_NODE: u32 = 0x0049_c680;
const LIST_REMOVE_NODE: u32 = 0x0049_c5d0;

// Typed from 0049c050
/// The constructor of `NiTPointerMap<unsigned short, AnimSequenceBase*>` (`pAnimSequenceMap`'s
/// class): the base constructor with the hash size (`0049c100`), then the class's vtable.
/// Returns `this`.
pub fn map_new(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    e.call(0x0049_c100, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), VTABLE_ANIM_SEQUENCE_MAP);
    this
}

// Typed from 0049c080
/// `NiTPointerMap<unsigned short, AnimSequenceBase*>::scalar deleting destructor` (Xbox PDB):
/// the destructor `0049c510`, then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    map_destruct(e, this);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            OPERATOR_DELETE,
            crate::draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}

// Typed from 0049c0b0
/// `NiTList::Remove` by item address: looks the list node holding a value equal to the word at
/// `item` up (`0049c680(item, 0)`) and removes it (`0049c5d0`, which returns the removed value);
/// without such a node the result is the word at `item` itself.
pub fn list_remove_item(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let node = typed_call!(
        crate::dispatch::FAMILY,
        LIST_FIND_NODE,
        crate::dispatch::refs::list_find(e, this, item.cast(), 0u32)
    );
    if node != 0 {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), node);
            e.call(LIST_REMOVE_NODE, &args![this, cell]).u32()
        })
    } else {
        e.mem.u32(item.addr())
    }
}

// Typed from 0049c100
/// The base constructor of the `NiTPointerMap<unsigned short, AnimSequenceBase*>`: the base
/// vtable, the bucket count, an empty item count, and a bucket array of `hash_size` words,
/// zeroed. Returns `this`.
pub fn map_base_construct(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    hash_size: u32,
) -> Ptr<NiTPointerMap> {
    e.mem.set_u32(this.addr(), VTABLE_MAP_BASE);
    e.set(this, NiTPointerMap::m_uiHashSize, hash_size);
    e.set(this, NiTPointerMap::m_uiCount, 0);
    let bytes = hash_size.wrapping_shl(2);
    let table = e.call(ARRAY_ALLOC, &args![bytes]).u32();
    e.set(this, NiTPointerMap::m_ppkHashTable, table);
    e.call(0x0040_3d30, &args![table, 0u32, bytes]);
    this
}

// Typed from 0049c170
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned short, AnimSequenceBase*>::SetAt`:
/// walks the bucket the hash (vtable slot 4) picks; a node whose key the comparison (slot 8)
/// calls equal gets the new value (+8); otherwise a node from the allocator (slot 0x14) is
/// filled (`SetValue`, slot 0xc), linked at the head of the bucket, and counted.
pub fn set_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u16, value: u32) {
    let index = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let bucket = table.wrapping_add(index.wrapping_mul(4));
    let mut node = e.mem.u32(bucket);
    while node != 0 {
        let node_key = e.mem.u16(node + 4);
        if e.vcall(this.addr(), 8, &args![key, node_key]).bool() {
            e.mem.set_u32(node + 8, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let fresh = e.vcall(this.addr(), 0x14, &args![]).u32();
    e.vcall(this.addr(), 0xc, &args![fresh, key, value]);
    // The bucket array is read again, as the code does after the calls.
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let bucket = table.wrapping_add(index.wrapping_mul(4));
    let head = e.mem.u32(bucket);
    e.mem.set_u32(fresh, head);
    e.mem.set_u32(bucket, fresh);
    let count = e.get(this, NiTPointerMap::m_uiCount);
    e.set(this, NiTPointerMap::m_uiCount, count.wrapping_add(1));
}

// Typed from 0049c390
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned short, AnimSequenceBase*>::GetAt`
/// (Xbox PDB): the value (+8) of the node in the key's bucket whose key the comparison (vtable
/// slot 8) accepts is stored at `value_out`; false when there is none.
pub fn get_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u16, value_out: Ptr) -> bool {
    let index = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut node = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u16(node + 4);
        if e.vcall(this.addr(), 8, &args![key, node_key]).bool() {
            let value = e.mem.u32(node + 8);
            e.mem.set_u32(value_out.addr(), value);
            return true;
        }
        node = e.mem.u32(node);
    }
    false
}

// Typed from 0049c410
/// `NiTMapBase<..., unsigned short, AnimSequenceBase*>::GetNext`: gives the key (`u16`) and
/// value of the node at the position `*position`, then moves the position to the next node of
/// its bucket, or to the first node of the next non-empty bucket (the hash of the key plus one
/// onwards), or to null.
pub fn get_next(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    position: Ptr,
    key_out: Ptr,
    value_out: Ptr,
) {
    let node = e.mem.u32(position.addr());
    let key = e.mem.u16(node + 4);
    e.mem.set_u16(key_out.addr(), key);
    let value = e.mem.u32(node + 8);
    e.mem.set_u32(value_out.addr(), value);
    let next = e.mem.u32(node);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let mut index = e.vcall(this.addr(), 4, &args![key]).u32().wrapping_add(1);
    loop {
        if index >= e.get(this, NiTPointerMap::m_uiHashSize) {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let table = e.get(this, NiTPointerMap::m_ppkHashTable);
        let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if head != 0 {
            e.mem.set_u32(position.addr(), head);
            return;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0049c4e0
/// `NiTMapBase<..., unsigned short, AnimSequenceBase*>::SetValue` (Xbox PDB): fills a map node
/// (`node`, the first stack word; `ECX` is not read) with its key (+4, `u16`) and value (+8).
pub fn set_value(e: &mut Engine, _this: Ptr, node: Ptr, key: u16, value: u32) {
    e.mem.set_u16(node.addr() + 4, key);
    e.mem.set_u32(node.addr() + 8, value);
}

// Typed from 0049c510
/// The destructor of `NiTPointerMap<unsigned short, AnimSequenceBase*>`: its vtable,
/// `RemoveAll` (`00438af0`), then the base destructor (`0049c570`). The exception-unwinding
/// frame is not translated.
pub fn map_destruct(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    e.mem.set_u32(this.addr(), VTABLE_ANIM_SEQUENCE_MAP);
    e.call(MAP_REMOVE_ALL, &args![this]);
    map_base_destruct(e, this);
}

// Typed from 0049c570
/// The base destructor of the map (`NiTMapBase`): the base vtable, `RemoveAll` (`00438af0`), and
/// the release of the bucket array.
pub fn map_base_destruct(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    e.mem.set_u32(this.addr(), VTABLE_MAP_BASE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    e.call(ARRAY_FREE, &args![table]);
}

// Typed from 0049c5a0
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned short, AnimSequenceBase*>::scalar
/// deleting destructor` (Xbox PDB): the base destructor `0049c570`, then `operator delete` when
/// bit 0 of `flags` is set. Returns `this`.
pub fn map_base_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    flags: u32,
) -> Ptr<NiTPointerMap> {
    map_base_destruct(e, this);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            OPERATOR_DELETE,
            crate::draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}

// Typed from 0058cb60
/// Getter the map names `NiQuatTransform::SetTranslate` (a folded name): the `u16` at +8
/// (zero-extended) to `out_a`, the word at +0x10 to `out_b`, the byte at +0x1c to `out_c`;
/// returns the word at +0x20.
pub fn transform_get(e: &mut Engine, this: Ptr, out_a: Ptr, out_b: Ptr, out_c: Ptr) -> u32 {
    let a = this.addr();
    let first = e.mem.u16(a + 8) as u32;
    e.mem.set_u32(out_a.addr(), first);
    let second = e.mem.u32(a + 0x10);
    e.mem.set_u32(out_b.addr(), second);
    let third = e.mem.u8(a + 0x1c);
    e.mem.set_u8(out_c.addr(), third);
    e.mem.u32(a + 0x20)
}
