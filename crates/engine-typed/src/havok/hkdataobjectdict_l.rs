//! The Havok data-object dictionary's remaining pieces: the tuple view's two `setAll`
//! overloads (bytes and floats), the class dictionary's member lookup by name and its declared
//! member index, the object dictionary's `hasMember` and its array assignment, the multi-map's
//! remove-by-value, the struct array object's intern, and the byte and 64-bit arrays' `setSize`.
//!
//! **Threads.** These are the family's ([`super::HAVOK`], [`Threads::Both`]): the dictionary and its
//! arrays are reached from the main thread and from the Havok step.
//!
//! **Floats.** Only the tuple view's float `setAll` touches a float, and only to quiet it as the
//! x87 does when it loads and stores it (`engine_core::x87::x87_quiet_bits`); there is no
//! arithmetic. Everything else is integer and pointer work.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::{hkdataobjectdict_d, hkdataobjectdict_h, FAMILY};

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkArrayUtil::_reserve(allocator, array, count, element size)`.
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// The C runtime's `memset(dst, value, n)`.
const MEM_SET: u32 = 0x00ec_61c0;
/// `hkCachedHashMap<hkStringMapOperations,hkContainerHeapAllocator>`'s lookup, `hkString::strDup`
/// and its insert.
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_DUP: u32 = 0x00cb_1410;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
/// `hkMapBase<unsigned long,unsigned long>::findKey` on the multi-map's index map.
const POINTER_MAP_FIND_KEY: u32 = 0x00cb_18f0;
/// `hkDataObjectDict::_writeAccess`.
const WRITE_ACCESS: u32 = 0x00dc_9710;

/// The tracker's interned-name map (`+0x4c`).
const INTERNED_NAMES: u32 = 0x4c;
/// `hkSerializeMultiMap`'s index map (`+0xc`) and free head (`+0x18`).
const MULTI_MAP_MAP: u32 = 0x0c;
const MULTI_MAP_FREE_HEAD: u32 = 0x18;

/// The allocator of the memory router (`router + 0x10`).
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router.wrapping_add(0x10))
}

/// `hkArray::reserve` growth as the exe inlines it: when the capacity (without its flag bits) is
/// below `wanted`, `hkArrayUtil::_reserve` gets the larger of `wanted` and twice the capacity.
fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        e.call(
            ARRAY_RESERVE,
            &args![allocator, array, new_capacity, element_size],
        );
    }
}

/// The inlined string interning: the copy of `name` kept in `map`, made with `hkString::strDup`
/// and inserted when missing. `name` must not be null.
fn intern_string(e: &mut Engine, map: u32, name: u32) -> u32 {
    let mut interned = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
        .u32();
    if interned == 0 {
        interned = e.call(STRING_DUP, &args![name]).u32();
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    interned
}

/// [`intern_string`] through a tracker, with the null name staying null.
fn intern_name(e: &mut Engine, tracker: u32, name: u32) -> u32 {
    if name == 0 {
        0
    } else {
        intern_string(e, tracker.wrapping_add(INTERNED_NAMES), name)
    }
}

/// The array implementation behind a tuple view (`view.tuples.elements`).
fn view_elements(e: &Engine, this: u32) -> u32 {
    let tuples = e.mem.u32(this.wrapping_add(0xc));
    e.mem.u32(tuples.wrapping_add(0x20))
}

/// The element index of tuple `index`: the view's first index plus the tuple index.
fn view_element_index(e: &Engine, this: u32, index: i32) -> i32 {
    e.mem.i32(this.wrapping_add(0x10)).wrapping_add(index)
}

/// `INC [object+8]`.
fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(object.wrapping_add(8), count);
}

/// The value slot (`record + 8`) of the record `{info, index}` at `access` names:
/// `index * 0x10 + records + 8`.
fn object_dict_value_slot(e: &Engine, this: u32, access: u32) -> u32 {
    let index = e.mem.u32(access.wrapping_add(4));
    let records = e.mem.u32(this.wrapping_add(0x10));
    (index << 4).wrapping_add(records).wrapping_add(8)
}

/// `hkSerializeMultiMap<hkDataClassDict*,hkDataClassDict*>::removeByIndex`: removes the entry
/// `index` of the chain of `key`, moving a successor into its place or, for the chain's last
/// entry, fixing the index map's head and putting a slot on the free list.
fn remove_by_index(e: &mut Engine, this: u32, key: u32, index: i32) -> i32 {
    let entries = e.mem.u32(this);
    let slot = entries.wrapping_add((index as u32).wrapping_mul(8));
    let next = e.mem.i32(slot.wrapping_add(4));
    if next != -1 {
        let successor = entries.wrapping_add((next as u32).wrapping_mul(8));
        let value = e.mem.u32(successor);
        e.mem.set_u32(slot, value);
        let link = e.mem.u32(successor.wrapping_add(4));
        e.mem.set_u32(slot.wrapping_add(4), link);
        let free_head = e.mem.u32(this.wrapping_add(MULTI_MAP_FREE_HEAD));
        let entries = e.mem.u32(this);
        e.mem.set_u32(
            entries.wrapping_add((next as u32).wrapping_mul(8)) + 4,
            free_head,
        );
        e.mem.set_i32(this.wrapping_add(MULTI_MAP_FREE_HEAD), next);
        return index;
    }
    let map = this.wrapping_add(MULTI_MAP_MAP);
    let found = e.call(POINTER_MAP_FIND_KEY, &args![map, key]).u32();
    let table = e.mem.u32(map);
    let head_slot = table.wrapping_add(found.wrapping_mul(8)) + 4;
    let head = e.mem.i32(head_slot);
    let freed = if head == index {
        e.mem.set_i32(head_slot, -1);
        index
    } else {
        let entries = e.mem.u32(this);
        let head_link = entries.wrapping_add((head as u32).wrapping_mul(8)) + 4;
        let following = e.mem.i32(head_link);
        if following == index {
            e.mem.set_i32(head_link, -1);
            index
        } else {
            e.mem.set_i32(head_slot, following);
            let entries = e.mem.u32(this);
            let head_value = e
                .mem
                .u32(entries.wrapping_add((head as u32).wrapping_mul(8)));
            e.mem.set_u32(
                entries.wrapping_add((index as u32).wrapping_mul(8)),
                head_value,
            );
            head
        }
    };
    let free_head = e.mem.u32(this.wrapping_add(MULTI_MAP_FREE_HEAD));
    let entries = e.mem.u32(this);
    e.mem.set_u32(
        entries.wrapping_add((freed as u32).wrapping_mul(8)) + 4,
        free_head,
    );
    e.mem.set_i32(this.wrapping_add(MULTI_MAP_FREE_HEAD), freed);
    next
}

// Typed from 00dc6ff0
/// `ArrayOfTuplesImplementation::View::setAll` (Xbox PDB): stores `count` bytes from `values` one
/// by one through slot `0x44` of the element array (`setInt`), at the tuple's indices.
pub fn array_of_tuples_view_set_all(e: &mut Engine, this: Ptr, values: u32, count: i32) {
    let mut i = 0;
    while i < count {
        let elements = view_elements(e, this.addr());
        let value = u32::from(e.mem.u8(values.wrapping_add(i as u32)));
        let index = view_element_index(e, this.addr(), i);
        e.vcall(elements, 0x44, &args![index, value]);
        i += 1;
    }
}

// Typed from 00dc7030
/// `ArrayOfTuplesImplementation::View::setAll_ov2` (Xbox PDB): stores `count` floats from
/// `values` one by one through slot `0x34` of the element array (`setReal`); each goes through an
/// `FLD`/`FSTP` pair.
pub fn array_of_tuples_view_set_all_ov2(e: &mut Engine, this: Ptr, values: u32, count: i32) {
    let mut i = 0;
    while i < count {
        let elements = view_elements(e, this.addr());
        let bits = x87_quiet_bits(e.mem.u32(values.wrapping_add((i as u32).wrapping_mul(4))));
        let index = view_element_index(e, this.addr(), i);
        e.vcall(elements, 0x34, &args![index, bits]);
        i += 1;
    }
}

// Typed from 00dc8e50
/// `hkDataClassDict::getMemberInfoByName` (Xbox PDB): the address of the first 0x18-byte member
/// record whose name word equals `name` (a pointer compare), searching the class and then its
/// parents; 0 when there is none (also for a null class).
pub fn hk_data_class_dict_get_member_info_by_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut class = this.addr();
    while class != 0 {
        let count = e.mem.i32(class.wrapping_add(0x2c));
        let members = e.mem.u32(class.wrapping_add(0x28));
        let mut index = 0;
        while index < count {
            let record = members.wrapping_add((index as u32).wrapping_mul(0x18));
            if e.mem.u32(record) == name {
                return record;
            }
            index += 1;
        }
        class = e.mem.u32(class.wrapping_add(0x18));
    }
    0
}

// Typed from 00dc8fe0
/// Unnamed method of a multi-map (the map gives it only a range): finds `key`'s chain of entries
/// and walks it for the first entry whose value equals the word at `value`; that entry is removed
/// by index.
pub fn fn_00dc8fe0(e: &mut Engine, this: u32, key: u32, value: u32) {
    let mut index: i32 = typed_call!(
        FAMILY,
        0x00dc_8e30,
        hkdataobjectdict_h::fn_00dc8e30(e, this, key)
    );
    if index == -1 {
        return;
    }
    let wanted = e.mem.u32(value);
    let entries = e.mem.u32(this);
    loop {
        let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
        if e.mem.u32(entry) == wanted {
            remove_by_index(e, this, key, index);
            return;
        }
        index = e.mem.i32(entry.wrapping_add(4));
        if index == -1 {
            return;
        }
    }
}

// Typed from 00dc95d0
/// `hkDataObjectDict::hasMember` (Xbox PDB): interns `name` through the tracker of the class's
/// world (null stays null; the copy is made even when no record matches) and answers whether a
/// value record has exactly that name word.
pub fn hk_data_object_dict_has_member(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let class = e.mem.u32(this.addr().wrapping_add(0xc));
    let world = e.mem.u32(class.wrapping_add(0xc));
    let tracker = e.mem.u32(world.wrapping_add(8));
    let interned = intern_name(e, tracker, name);
    let count = e.mem.i32(this.addr().wrapping_add(0x14));
    if count > 0 {
        let mut record = e.mem.u32(this.addr().wrapping_add(0x10));
        let mut index = 0;
        while index < count {
            if e.mem.u32(record) == interned {
                return true;
            }
            index += 1;
            record = record.wrapping_add(0x10);
        }
    }
    false
}

// Typed from 00dc9830
/// `hkDataObjectDict::assign_ov2` (Xbox PDB): stores the array `array` (one more reference) as
/// the value of the member `name`; the array's type (slot `4`) with bit `0x10` set is the unread
/// third word of `_writeAccess`.
pub fn hk_data_object_dict_assign_ov2(e: &mut Engine, this: Ptr, name: u32, array: u32) {
    add_object_reference(e, array);
    let array_type = e.vcall(array, 4, &args![]).u32();
    e.with_stack(8, |e, access| {
        e.call(
            WRITE_ACCESS,
            &args![this, access.addr(), name, array_type | 0x10],
        );
        let slot = object_dict_value_slot(e, this.addr(), access.addr());
        e.mem.set_u32(slot, array);
    });
}

// Typed from 00dc9d10
/// `BasicArrayImplementation<unsigned char,1>::setSize` (Xbox PDB): sets the byte count of the
/// array at `+0xc` to `size`, growing it; new bytes are zeroed with `memset`.
pub fn basic_array_implementation_u8_set_size(e: &mut Engine, this: u32, size: i32) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, size, 1);
    let old_size = e.mem.i32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    let added = size.wrapping_sub(old_size);
    if added > 0 {
        e.call(
            MEM_SET,
            &args![data.wrapping_add(old_size as u32), 0u32, added],
        );
    }
    e.mem.set_i32(array.wrapping_add(4), size);
}

// Typed from 00dc9db0
/// `BasicArrayImplementation<__int64,2>::setSize` (Xbox PDB): sets the element count of the
/// 8-byte element array at `+0xc` to `size`, growing it. The new elements are zeroed the way the
/// exe does it: the first one is stored, then `(8 * added - 5) >> 2` words are copied forward
/// from it to eight bytes after it (`REP MOVSD`), which spreads the zeros.
pub fn basic_array_implementation_i64_set_size(e: &mut Engine, this: u32, size: i32) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, size, 8);
    let old_size = e.mem.i32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    let added = size.wrapping_sub(old_size);
    let first = data.wrapping_add((old_size as u32).wrapping_mul(8));
    if added > 0 {
        let words = (added.wrapping_mul(8).wrapping_sub(5) as u32) >> 2;
        e.mem.set_u32(first, 0);
        e.mem.set_u32(first.wrapping_add(4), 0);
        let mut source = first;
        let mut destination = first.wrapping_add(8);
        for _ in 0..words {
            let word = e.mem.u32(source);
            e.mem.set_u32(destination, word);
            source = source.wrapping_add(4);
            destination = destination.wrapping_add(4);
        }
    }
    e.mem.set_i32(array.wrapping_add(4), size);
}

// Typed from 00dcad10
/// `hkDataClassDict::getDeclaredMemberIndexByName` (Xbox PDB): interns `name` through the
/// world's tracker (null stays null) and gives the index of the first declared member record with
/// that name word, or `-1`.
pub fn hk_data_class_dict_get_declared_member_index_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> i32 {
    let world = e.mem.u32(this.addr().wrapping_add(0xc));
    let tracker = e.mem.u32(world.wrapping_add(8));
    let interned = intern_name(e, tracker, name);
    let count = e.mem.i32(this.addr().wrapping_add(0x2c));
    let mut index = 0;
    if count > 0 {
        let mut record = e.mem.u32(this.addr().wrapping_add(0x28));
        while index < count {
            if e.mem.u32(record) == interned {
                return index;
            }
            index += 1;
            record = record.wrapping_add(0x18);
        }
    }
    -1
}

// Typed from 00dcb320
/// `StructArrayImplementation::Object::intern` (Xbox PDB): interns `name` through the class of
/// the object's array into `out` and returns `out`.
pub fn struct_array_object_intern(e: &mut Engine, this: u32, out: u32, name: u32) -> u32 {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let class = e.mem.u32(array.wrapping_add(0x18));
    typed_call!(
        FAMILY,
        0x00dc_9570,
        hkdataobjectdict_d::intern(e, Ptr::new(class), out, name)
    );
    out
}
