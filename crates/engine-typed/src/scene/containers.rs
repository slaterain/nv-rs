//! The engine's small container templates the forms, the menus and the scene graph share: the
//! chained list of 8-byte nodes (`0046ffb0`, `00470470`, `004702f0`, `00470440`), the array of
//! words whose empty slots are reused (`00470140`, `00486b80`), the `NiTArray` constructors and
//! destructors of four instances (`004704e0`, `00470550`, `00470040`, `004700a0`, `00470070`,
//! `00470110`, `0046ffd0`, `004b0260`) with `NiTArray<NiPointer<NiAVObject>>`'s `SetAtGrow` and
//! `SetAt` (`004b02d0`, `004b0310`), the scalar deleting destructors of `004702f0` to `00470410`,
//! the list's head insert (`004700d0`, `004705c0`), the `BSSimpleArray<NiPoint3>` constructor and
//! destructor (`0049f1c0`, `0049f1f0`), the `NiPointer` compare (`004b0460`) and the character
//! proxy's word (`004ae6a0`, `004ae6c0`, `004ae700`).
//!
//! Every thread that builds or frees forms runs them. No floats.

use super::FAMILY;
use crate::geometry::low_half;
use crate::{ai, animation, crt, dispatch, draw_f, save};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_core::{args, typed_call, Engine};

/// The chained list's node: its value (+0) and the next node (+4); the list's first node is at its
/// own +4.
const NEXT: u32 = 4;
/// `NiTPrimitiveArray<TESObjectCELL*>`, `NiTArray<TESObjectCELL*,NiTMallocInterface>`,
/// `NiTArray<BGSAddonNode*,NiTMallocInterface>`, `NiTPrimitiveArray<BGSAddonNode*>`,
/// `NiTLargeArray<TESForm*,NiTMallocInterface>` and `NiTArray<NiPointer<NiAVObject>,NiTNewInterface>`'s
/// vtables (RTTI).
const CELL_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0101_9a1c;
const CELL_ARRAY_VTABLE: u32 = 0x0101_9a14;
const ADDON_NODE_ARRAY_VTABLE: u32 = 0x0101_9a24;
const ADDON_NODE_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0101_9a2c;
const FORM_LARGE_ARRAY_VTABLE: u32 = 0x0101_9a34;
const OBJECT_ARRAY_VTABLE: u32 = 0x0101_fbcc;
/// `BSSimpleArray<NiPoint3,1024>`'s vtable (RTTI).
const POINT_ARRAY_VTABLE: u32 = 0x0101_e114;
/// `NiTMallocInterface`'s and `NiTNewInterface<NiPointer<NiAVObject>>`'s allocation of a count of
/// elements (`cdecl`), and `NiTMallocInterface`'s release (`cdecl(block)`).
const MALLOC_ALLOCATE: u32 = 0x0096_afc0;
const NEW_ALLOCATE: u32 = 0x005e_0ba0;
const MALLOC_DEALLOCATE: u32 = 0x004e_de70;
/// `NiTLargeArray::SetAtGrow` (`thiscall(index, item address)`).
const LARGE_ARRAY_SET_AT_GROW: u32 = 0x0086_4240;
/// The large array of words: its block (+4), its size (+0xc) and its count of non-null words
/// (+0x10).
const WORDS_BLOCK: u32 = 0x4;
const WORDS_SIZE: u32 = 0xc;
const WORDS_COUNT: u32 = 0x10;
/// The list's head insert (`thiscall(node)`).
const ADD_NODE_HEAD: u32 = 0x0049_fa20;
/// The list's node allocator, at +8 of the list.
const NODE_ALLOCATOR: u32 = 8;
/// The node's value.
const NODE_VALUE: u32 = 8;
/// The destructor bodies `00470350`, `004703b0` and `00470410` run: the data handler's interior
/// cell array (over `0046ffd0`), its addon node array (over `00470070`) and the form array over
/// `00470110`.
const CELL_PRIMITIVE_ARRAY_DESTRUCT: u32 = 0x0045_d930;
const ADDON_NODE_PRIMITIVE_ARRAY_DESTRUCT: u32 = 0x0045_d950;
const FORM_LARGE_PRIMITIVE_ARRAY_DESTRUCT: u32 = 0x0046_4f40;
/// `BSSimpleArray`'s set-up (`thiscall(this, 0, 0)`).
const SIMPLE_ARRAY_SET_UP: u32 = 0x0049_f990;
/// The character proxy's lock, an empty body in this build (`thiscall(this)`).
const PROXY_LOCK: u32 = 0x00a2_9680;
/// A list's item count, 0 for a null list (`cdecl(list)`).
const LIST_COUNT_OR_ZERO: u32 = 0x004a_3a40;
/// `NiTArray::SetSize` by its use (`thiscall(size)`).
const SET_SIZE: u32 = 0x0060_bef0;
/// `SetAt`'s function-local empty `NiPointer`, its guard word (bit 0: made) and the empty
/// pointer's destructor that `_atexit` gets.
const EMPTY_ELEMENT: u32 = 0x011c_5f38;
const EMPTY_ELEMENT_GUARD: u32 = 0x011c_5f3c;
const EMPTY_ELEMENT_DESTRUCTOR: u32 = 0x00fc_90c0;
/// Whether the `NiPointer` at `this` differs from the one at its argument (`thiscall`, true in `AL`).
const ELEMENT_DIFFERS: u32 = 0x0063_1820;

/// `operator delete` of `this` when bit 0 of `flags` is set; `this`.
fn delete_if_flagged(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

/// An `NiTArray` constructor (`thiscall(max size, grow by)`, `RET 8`): the vtable, the two sizes,
/// the counts cleared, and `m_pBase` from `allocate` for a nonzero maximum (null for 0).
fn construct_array(
    e: &mut Engine,
    this: Ptr,
    vtable: u32,
    allocate: u32,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    let array: Ptr<NiTArray> = this.cast();
    e.mem.set_u32(this.addr(), vtable);
    e.set(array, NiTArray::m_usMaxSize, max_size);
    e.set(array, NiTArray::m_usGrowBy, grow_by);
    e.set(array, NiTArray::m_usSize, 0);
    e.set(array, NiTArray::m_usESize, 0);
    let max = e.get(array, NiTArray::m_usMaxSize);
    let base = if max != 0 {
        e.call(allocate, &args![u32::from(max)]).u32()
    } else {
        0
    };
    e.set(array, NiTArray::m_pBase, base);
    this
}

/// A destructor body that stores its vtable and releases the block at +4 (`004ede70`).
fn release_block(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    let block = e.mem.u32(this.addr() + 4);
    e.call(MALLOC_DEALLOCATE, &args![block]);
}

// Typed from 0046ffb0
/// The chained list's destructor body (`thiscall`): empties it (`00470470`).
pub fn list_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0047_0470, list_clear(e, this));
}

// Typed from 00470470
/// Empties the chained list (`thiscall`): each node detached from the rest, then destroyed and
/// deleted (`004702f0`); the head value at +0 zeroed.
pub fn list_clear(e: &mut Engine, this: Ptr) {
    let head = this.addr() + NEXT;
    while e.mem.u32(head) != 0 {
        let first = e.mem.u32(head);
        let rest = e.mem.u32(first + NEXT);
        e.mem.set_u32(first + NEXT, 0);
        let node = e.mem.u32(head);
        if node != 0 {
            typed_call!(FAMILY, 0x0047_02f0, list_delete(e, Ptr::new(node), 1));
        }
        e.mem.set_u32(head, rest);
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 004702f0
/// The chained list's scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `0046ffb0`.
pub fn list_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0046_ffb0, list_destruct(e, this));
    delete_if_flagged(e, this, flags)
}

// Typed from 00470440
/// A list node made from the value at `source` (`thiscall(source)`, `RET 4`), its next cleared.
pub fn node_new(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let value = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr(), value);
    e.mem.set_u32(this.addr() + NEXT, 0);
    this
}

// Typed from 0046ffd0
/// `NiTArray<TESObjectCELL*,NiTMallocInterface>`'s destructor body (`thiscall`).
pub fn cell_array_destruct(e: &mut Engine, this: Ptr) {
    release_block(e, this, CELL_ARRAY_VTABLE);
}

// Typed from 00470070
/// `NiTArray<BGSAddonNode*,NiTMallocInterface>`'s destructor body (`thiscall`).
pub fn addon_node_array_destruct(e: &mut Engine, this: Ptr) {
    release_block(e, this, ADDON_NODE_ARRAY_VTABLE);
}

// Typed from 00470110
/// `NiTLargeArray<TESForm*,NiTMallocInterface>`'s destructor body (`thiscall`).
pub fn form_large_array_destruct(e: &mut Engine, this: Ptr) {
    release_block(e, this, FORM_LARGE_ARRAY_VTABLE);
}

// Typed from 00470320
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `0046ffd0`.
pub fn cell_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0046_ffd0, cell_array_destruct(e, this));
    delete_if_flagged(e, this, flags)
}

// Typed from 00470350
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `0045d930`.
pub fn cell_primitive_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(CELL_PRIMITIVE_ARRAY_DESTRUCT, &args![this]);
    delete_if_flagged(e, this, flags)
}

// Typed from 00470380
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `00470070`.
pub fn addon_node_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0047_0070, addon_node_array_destruct(e, this));
    delete_if_flagged(e, this, flags)
}

// Typed from 004703b0
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `0045d950`.
pub fn addon_node_primitive_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(ADDON_NODE_PRIMITIVE_ARRAY_DESTRUCT, &args![this]);
    delete_if_flagged(e, this, flags)
}

// Typed from 004703e0
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `00470110`.
pub fn form_large_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0047_0110, form_large_array_destruct(e, this));
    delete_if_flagged(e, this, flags)
}

// Typed from 00470410
/// Scalar deleting destructor (`thiscall(flags)`, `RET 4`) over `00464f40`.
pub fn form_large_primitive_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(FORM_LARGE_PRIMITIVE_ARRAY_DESTRUCT, &args![this]);
    delete_if_flagged(e, this, flags)
}

// Typed from 004704e0
/// `NiTArray<TESObjectCELL*,NiTMallocInterface>`'s constructor.
pub fn cell_array_new(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    construct_array(
        e,
        this,
        CELL_ARRAY_VTABLE,
        MALLOC_ALLOCATE,
        max_size,
        grow_by,
    )
}

// Typed from 00470550
/// `NiTArray<BGSAddonNode*,NiTMallocInterface>`'s constructor.
pub fn addon_node_array_new(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    construct_array(
        e,
        this,
        ADDON_NODE_ARRAY_VTABLE,
        MALLOC_ALLOCATE,
        max_size,
        grow_by,
    )
}

// Typed from 004b0260
/// `NiTArray<NiPointer<NiAVObject>,NiTNewInterface>`'s constructor.
pub fn object_array_new(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    construct_array(
        e,
        this,
        OBJECT_ARRAY_VTABLE,
        NEW_ALLOCATE,
        max_size,
        grow_by,
    )
}

// Typed from 00470040
/// `NiTPrimitiveArray<TESObjectCELL*>`'s constructor (`thiscall(max size, grow by)`, `RET 8`):
/// the `NiTArray` one (`004704e0`), then its own vtable.
pub fn cell_primitive_array_new(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    typed_call!(
        FAMILY,
        0x0047_04e0,
        cell_array_new(e, this, max_size, grow_by)
    );
    e.mem.set_u32(this.addr(), CELL_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 004700a0
/// `NiTPrimitiveArray<BGSAddonNode*>`'s constructor (`thiscall(max size, grow by)`, `RET 8`):
/// the `NiTArray` one (`00470550`), then its own vtable.
pub fn addon_node_primitive_array_new(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x0047_0550,
        addon_node_array_new(e, this, max_size, grow_by)
    );
    e.mem
        .set_u32(this.addr(), ADDON_NODE_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 00470140
/// Puts the word at `item` in the large array's first empty slot (`thiscall(item)`, `RET 4`) and
/// answers its index; -1 for a null word; with no empty slot, `SetAtGrow(size, item)`'s answer.
pub fn words_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let at = this.addr();
    if e.mem.u32(item.addr()) == 0 {
        return u32::MAX;
    }
    let mut index = 0u32;
    while index < e.mem.u32(at + WORDS_SIZE) {
        let slot = e
            .mem
            .u32(at + WORDS_BLOCK)
            .wrapping_add(index.wrapping_mul(4));
        if e.mem.u32(slot) == 0 {
            let value = e.mem.u32(item.addr());
            e.mem.set_u32(slot, value);
            let count = e.mem.u32(at + WORDS_COUNT).wrapping_add(1);
            e.mem.set_u32(at + WORDS_COUNT, count);
            return index;
        }
        index += 1;
    }
    let size = e.mem.u32(at + WORDS_SIZE);
    e.call(LARGE_ARRAY_SET_AT_GROW, &args![this, size, item])
        .u32()
}

// Typed from 00486b80
/// Takes the word at `index` out of the large array (`thiscall(index)`, `RET 4`) and answers it;
/// 0 at or past the size. The size shrinks by one when the index was the last.
pub fn words_remove_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let at = this.addr();
    if index >= e.mem.u32(at + WORDS_SIZE) {
        return 0;
    }
    let slot = e
        .mem
        .u32(at + WORDS_BLOCK)
        .wrapping_add(index.wrapping_mul(4));
    let word = e.mem.u32(slot);
    e.mem.set_u32(slot, 0);
    if word != 0 {
        let count = e.mem.u32(at + WORDS_COUNT).wrapping_sub(1);
        e.mem.set_u32(at + WORDS_COUNT, count);
    }
    let size = e.mem.u32(at + WORDS_SIZE);
    if index == size.wrapping_sub(1) {
        e.mem.set_u32(at + WORDS_SIZE, size.wrapping_sub(1));
    }
    word
}

// Typed from 004705c0
/// A new node from the list's allocator at +8 (`thiscall`, `006f99e0`).
pub fn list_new_node(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        save::FAMILY,
        0x006f_99e0,
        save::refs::allocate_item(e, this.byte_add(NODE_ALLOCATOR))
    )
    .addr()
}

// Typed from 004700d0
/// Puts the word at `item` in a new node at the list's head (`thiscall(item)`, `RET 4`; `0049fa20`).
pub fn list_add_head(e: &mut Engine, this: Ptr, item: Ptr) {
    let node = typed_call!(FAMILY, 0x0047_05c0, list_new_node(e, this));
    let value = e.mem.u32(item.addr());
    e.mem.set_u32(node.wrapping_add(NODE_VALUE), value);
    e.call(ADD_NODE_HEAD, &args![this, node]);
}

// Typed from 0049f1c0
/// `BSSimpleArray<NiPoint3,1024>`'s constructor (`thiscall`): its vtable, then its set-up with no
/// buffer (`0049f990`).
pub fn point_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), POINT_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_SET_UP, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0049f1f0
/// `BSSimpleArray<NiPoint3,1024>`'s destructor (`thiscall`): its vtable, then cleared and freed
/// (`008454f0`).
pub fn point_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), POINT_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 004ae700
/// The address of the character proxy's field at +0x10 (`thiscall`, `00460140`), read between
/// two calls of the empty lock (`00a29680`); 0 without a proxy (`004ae750`).
pub fn proxy_field(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, this)
    );
    if proxy == 0 {
        return 0;
    }
    e.call(PROXY_LOCK, &args![this]);
    let field = typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(proxy))
    );
    e.call(PROXY_LOCK, &args![this]);
    field.addr()
}

// Typed from 004ae6c0
/// The word at the character proxy's field (`thiscall`, `00559450`), 0 without a proxy.
pub fn proxy_word(e: &mut Engine, this: Ptr) -> u32 {
    let field = typed_call!(FAMILY, 0x004a_e700, proxy_field(e, this));
    if field == 0 {
        return 0;
    }
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, field))
}

// Typed from 004ae6a0
/// The item count of the list the character proxy's word holds (`thiscall`, `004a3a40`), 0 for none.
pub fn proxy_list_count(e: &mut Engine, this: Ptr) -> u32 {
    let word = typed_call!(FAMILY, 0x004a_e6c0, proxy_word(e, this));
    e.call(LIST_COUNT_OR_ZERO, &args![word]).u32()
}

// Typed from 004b0460
/// Whether the `NiPointer` at `this` holds the same object as the one at `other` (`thiscall`,
/// `RET 4`).
pub fn pointer_equals(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.mem.u32(this.addr()) == e.mem.u32(other.addr())
}

// Typed from 004b02d0
/// `NiTArray<NiPointer<NiAVObject>>::SetAtGrow` (`thiscall(index, element)`, `RET 8`): an index at
/// or past `m_usMaxSize` first grows the array to `index + m_usGrowBy` (`0060bef0`); then `SetAt`.
/// Answers the index.
pub fn object_array_set_at_grow(e: &mut Engine, this: Ptr, index: u32, element: Ptr) -> u32 {
    let array: Ptr<NiTArray> = this.cast();
    if index >= u32::from(e.get(array, NiTArray::m_usMaxSize)) {
        let grow_by = u32::from(e.get(array, NiTArray::m_usGrowBy));
        e.call(SET_SIZE, &args![this, grow_by.wrapping_add(index)]);
    }
    typed_call!(
        FAMILY,
        0x004b_0310,
        object_array_set_at(e, this, index, element)
    );
    index
}

/// Whether the `NiPointer` at `element` is not the empty one (`00631820`).
fn not_empty(e: &mut Engine, element: u32) -> bool {
    e.call(ELEMENT_DIFFERS, &args![element, EMPTY_ELEMENT])
        .bool()
}

// Typed from 004b0310
/// `NiTArray<NiPointer<NiAVObject>>::SetAt` (`thiscall(index, element)`, `RET 8`; `element` the
/// address of the new `NiPointer`). The first call makes the function-local empty pointer
/// (`00633c90`, its destructor given to `_atexit`). `m_usSize` grows past the index; `m_usESize`
/// counts a non-empty element put past the size or over an empty slot, and uncounts an empty one
/// put over a non-empty slot. The slot is then assigned (`006e5cc0`).
pub fn object_array_set_at(e: &mut Engine, this: Ptr, index: u32, element: Ptr) {
    let array: Ptr<NiTArray> = this.cast();
    if e.mem.u32(EMPTY_ELEMENT_GUARD) & 1 == 0 {
        let guard = e.mem.u32(EMPTY_ELEMENT_GUARD);
        e.mem.set_u32(EMPTY_ELEMENT_GUARD, guard | 1);
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(EMPTY_ELEMENT), Ptr::new(0))
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(EMPTY_ELEMENT_DESTRUCTOR))
        );
    }
    let slot = |e: &Engine| {
        e.get(array, NiTArray::m_pBase)
            .wrapping_add(index.wrapping_mul(4))
    };
    if index >= u32::from(e.get(array, NiTArray::m_usSize)) {
        e.set(array, NiTArray::m_usSize, low_half(index.wrapping_add(1)));
        if not_empty(e, element.addr()) {
            let count = e.get(array, NiTArray::m_usESize);
            e.set(array, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if not_empty(e, element.addr()) {
        let old = slot(e);
        if typed_call!(
            FAMILY,
            0x004b_0460,
            pointer_equals(e, Ptr::new(old), Ptr::new(EMPTY_ELEMENT))
        ) {
            let count = e.get(array, NiTArray::m_usESize);
            e.set(array, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else {
        let old = slot(e);
        if not_empty(e, old) {
            let count = e.get(array, NiTArray::m_usESize);
            e.set(array, NiTArray::m_usESize, count.wrapping_sub(1));
        }
    }
    let target = slot(e);
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(target), element)
    );
}
