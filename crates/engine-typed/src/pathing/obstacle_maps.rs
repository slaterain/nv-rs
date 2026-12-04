//! The `NavMeshObstacleManager`'s three `NiTMap` instances: the reference obstacle map
//! (`NiTMap<unsigned int, NiPointer<ReferenceObstacleArray>>`), the rigid body map
//! (`NiTMap<bhkRigidBody *, NiPointer<ObstacleData>>`) and the task map
//! (`NiTMap<unsigned int, ObstacleTaskData *>`): their base constructors, constructors,
//! destructors, deleting destructors, and the reference map's `SetAt`.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Vtables of the map types: the reference obstacle map (`0106c5e0`; its base `0106c654`), the
/// rigid body map (`0106c600`; base `0106c68c`) and the task map (`0106c620`; base `0106c6ac`).
/// The three bases differ only in the vtable.
const REFERENCE_MAP_VTABLE: u32 = 0x0106_c5e0;
const REFERENCE_MAP_BASE_VTABLE: u32 = 0x0106_c654;
const RIGID_BODY_MAP_VTABLE: u32 = 0x0106_c600;
const RIGID_BODY_MAP_BASE_VTABLE: u32 = 0x0106_c68c;
const TASK_MAP_VTABLE: u32 = 0x0106_c620;
const TASK_MAP_BASE_VTABLE: u32 = 0x0106_c6ac;

/// Callees.
const BUCKETS_ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x0040_3d30;
const MAP_CLEAR: u32 = 0x0043_8af0;
const BUCKETS_FREE: u32 = 0x00aa_10f0;
const REFERENCE_MAP_BASE_DTOR: u32 = 0x006c_63b0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const NI_POINTER_COPY: u32 = 0x0055_9a40;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;

/// The `NiTMapBase` field offsets: vtable, `m_uiHashSize`, `m_ppkHashTable`, `m_uiCount`.
const HASH_SIZE: u32 = 0x4;
const HASH_TABLE: u32 = 0x8;
const COUNT: u32 = 0xc;
/// The `NiTMapItem` field offsets: `m_pkNext`, `m_key`, `m_val`.
const ITEM_NEXT: u32 = 0x0;
const ITEM_KEY: u32 = 0x4;
const ITEM_VAL: u32 = 0x8;
/// The map's virtual slots `SetAt` uses: `0x04` hash, `0x08` key compare, `0x0c` set value,
/// `0x14` new item.
const SLOT_HASH: u32 = 0x04;
const SLOT_KEY_EQUALS: u32 = 0x08;
const SLOT_SET_VALUE: u32 = 0x0c;
const SLOT_NEW_ITEM: u32 = 0x14;

/// `operator delete(this)` when bit 0 of `flags` is set; the tail of every deleting destructor.
fn delete_if_requested(e: &mut Engine, this: Ptr, flags: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
}

/// `NiPointer(const NiPointer &)` into a fresh slot.
fn pointer_copy(e: &mut Engine, slot: u32, source: u32) {
    e.call(NI_POINTER_COPY, &args![slot, source]);
}

fn pointer_release(e: &mut Engine, slot: u32) {
    e.call(NI_POINTER_RELEASE, &args![slot]);
}

/// The body shared by the three `NiTMapBase` constructors, which differ only in the vtable they
/// set: the bucket count, no items and a zeroed bucket array of `4 * buckets` bytes.
fn construct_map_base(e: &mut Engine, this: Ptr, buckets: u32, vtable: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.addr() + HASH_SIZE, buckets);
    e.mem.set_u32(this.addr() + COUNT, 0);
    let bytes = buckets << 2;
    let table = e.call(BUCKETS_ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(this.addr() + HASH_TABLE, table);
    let bytes = e.mem.u32(this.addr() + HASH_SIZE) << 2;
    e.call(MEMSET, &args![table, 0u32, bytes]);
    this
}

/// The base destructor body shared by the rigid body and task maps' base destructors: the vtable,
/// the clear and the bucket array freed.
fn destruct_map_base(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    e.call(MAP_CLEAR, &args![this]);
    let table = e.mem.u32(this.addr() + HASH_TABLE);
    e.call(BUCKETS_FREE, &args![table]);
}

// Typed from 006c6260
/// The `NiTMapBase` constructor of the reference obstacle map: vtable `0106c654`, the bucket
/// count, no items, and a zeroed bucket array of `4 * buckets` bytes. Returns `this`.
pub fn reference_map_base_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    construct_map_base(e, this, buckets, REFERENCE_MAP_BASE_VTABLE)
}

// Typed from 006c68b0
/// The `NiTMapBase` constructor of the rigid body map: as [`reference_map_base_new`] with the
/// vtable `0106c68c`. Returns `this`.
pub fn rigid_body_map_base_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    construct_map_base(e, this, buckets, RIGID_BODY_MAP_BASE_VTABLE)
}

// Typed from 006c6b10
/// The `NiTMapBase` constructor of the task map: as [`reference_map_base_new`] with the vtable
/// `0106c6ac`. Returns `this`.
pub fn task_map_base_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    construct_map_base(e, this, buckets, TASK_MAP_BASE_VTABLE)
}

// Typed from 006c5fc0
/// The constructor of the reference obstacle map: the base constructor (`006c6260`), then its own
/// vtable `0106c5e0`. Returns `this`.
pub fn reference_map_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006c_6260,
        reference_map_base_new(e, this, buckets)
    );
    e.mem.set_u32(this.addr(), REFERENCE_MAP_VTABLE);
    this
}

// Typed from 006c6070
/// The constructor of the rigid body map: the base constructor (`006c68b0`), then its own vtable
/// `0106c600`. Returns `this`.
pub fn rigid_body_map_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006c_68b0,
        rigid_body_map_base_new(e, this, buckets)
    );
    e.mem.set_u32(this.addr(), RIGID_BODY_MAP_VTABLE);
    this
}

// Typed from 006c60a0
/// The constructor of the task map: the base constructor (`006c6b10`), then its own vtable
/// `0106c620`. Returns `this`.
pub fn task_map_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6b10, task_map_base_new(e, this, buckets));
    e.mem.set_u32(this.addr(), TASK_MAP_VTABLE);
    this
}

// Typed from 006c6350
/// The destructor of the reference obstacle map: sets the vtable `0106c5e0`, clears the map
/// (`00438af0`) and runs the base destructor `006c63b0`.
pub fn reference_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REFERENCE_MAP_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    e.call(REFERENCE_MAP_BASE_DTOR, &args![this]);
}

// Typed from 006c6a80
/// The destructor of the rigid body map: sets the vtable `0106c600`, clears the map and runs the
/// base destructor (`006c6ae0`).
pub fn rigid_body_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RIGID_BODY_MAP_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    typed_call!(FAMILY, 0x006c_6ae0, rigid_body_map_base_dtor(e, this));
}

// Typed from 006c6ae0
/// The `NiTMapBase` destructor of the rigid body map: the vtable `0106c68c`, the clear and the
/// bucket array freed.
pub fn rigid_body_map_base_dtor(e: &mut Engine, this: Ptr) {
    destruct_map_base(e, this, RIGID_BODY_MAP_BASE_VTABLE);
}

// Typed from 006c6b80
/// The destructor of the task map: sets the vtable `0106c620`, clears the map and runs the base
/// destructor (`006c6be0`).
pub fn task_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TASK_MAP_VTABLE);
    e.call(MAP_CLEAR, &args![this]);
    typed_call!(FAMILY, 0x006c_6be0, task_map_base_dtor(e, this));
}

// Typed from 006c6be0
/// The `NiTMapBase` destructor of the task map: the vtable `0106c6ac`, the clear and the bucket
/// array freed.
pub fn task_map_base_dtor(e: &mut Engine, this: Ptr) {
    destruct_map_base(e, this, TASK_MAP_BASE_VTABLE);
}

// Typed from 006c6920
/// `NiTMapBase<..>::SetAt` of the reference obstacle map. `value` is an `NiPointer` passed by
/// value, which the function destroys. The bucket of `key` is found through virtual slot `0x04`;
/// the chain is searched with virtual slot `0x08` (key comparison). A matching item gets the
/// value assigned (`006e5cc0`) and the function ends. Otherwise a new item is made (slot `0x14`),
/// given the key and a fresh copy of the value (slot `0x0c`, which takes the copy by value), linked
/// at the head of the bucket and counted.
pub fn reference_map_set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let map = this.addr();
    e.with_stack(4, |e, value_slot| {
        let value_slot = value_slot.addr();
        e.mem.set_u32(value_slot, value);
        let bucket = e.vcall(map, SLOT_HASH, &args![key]).u32();
        let table = e.mem.u32(map + HASH_TABLE);
        let bucket_address = table.wrapping_add(bucket.wrapping_mul(4));
        let mut item = e.mem.u32(bucket_address);
        while item != 0 {
            let item_key = e.mem.u32(item + ITEM_KEY);
            if e.vcall(map, SLOT_KEY_EQUALS, &args![key, item_key]).bool() {
                e.call(NI_POINTER_ASSIGN, &args![item + ITEM_VAL, value_slot]);
                pointer_release(e, value_slot);
                return;
            }
            item = e.mem.u32(item + ITEM_NEXT);
        }
        let item = e.vcall(map, SLOT_NEW_ITEM, &args![]).u32();
        e.with_stack(4, |e, copy| {
            let copy = copy.addr();
            pointer_copy(e, copy, value_slot);
            let copied = e.mem.u32(copy);
            e.vcall(map, SLOT_SET_VALUE, &args![item, key, copied]);
        });
        let table = e.mem.u32(map + HASH_TABLE);
        let bucket_address = table.wrapping_add(bucket.wrapping_mul(4));
        let first = e.mem.u32(bucket_address);
        e.mem.set_u32(item, first);
        e.mem.set_u32(bucket_address, item);
        let count = e.mem.u32(map + COUNT);
        e.mem.set_u32(map + COUNT, count.wrapping_add(1));
        pointer_release(e, value_slot);
    });
}

// Typed from 006c60d0
/// `NiTMap<unsigned_int_NiPointer<ReferenceObstacleArray>_>::_scalar_deleting_destructor_`
/// (Xbox PDB): the destructor (`006c6350`), then `operator delete` when bit 0 of `flags` is set.
/// Returns `this`.
pub fn reference_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6350, reference_map_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c6100
/// `NiTMap<bhkRigidBody_P_NiPointer<ObstacleData>_>::_scalar_deleting_destructor_` (Xbox PDB):
/// the destructor (`006c6a80`), then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn rigid_body_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6a80, rigid_body_map_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c6130
/// `NiTMap<unsigned_int_ObstacleTaskData_P>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor (`006c6b80`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn task_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6b80, task_map_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7140
/// `NiTMapBase<DFALL<NiTMapItem<unsigned_int_NiPointer<ReferenceObstacleArray>_>_>_unsigned_int_NiPointer<ReferenceObstacleArray>_>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor `006c63b0`, then `operator delete` when bit 0 of `flags` is
/// set. Returns `this`.
pub fn reference_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(REFERENCE_MAP_BASE_DTOR, &args![this]);
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c71d0
/// `NiTMapBase<DFALL<NiTMapItem<bhkRigidBody_P_NiPointer<ObstacleData>_>_>_bhkRigidBody_P_NiPointer<ObstacleData>_>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor `006c6ae0`, then `operator delete` when bit 0 of `flags` is
/// set. Returns `this`.
pub fn rigid_body_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6ae0, rigid_body_map_base_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7200
/// `NiTMapBase<DFALL<NiTMapItem<unsigned_int_ObstacleTaskData_P>_>_unsigned_int_ObstacleTaskData_P>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor `006c6be0`, then `operator delete` when bit 0 of `flags` is
/// set. Returns `this`.
pub fn task_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6be0, task_map_base_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}
