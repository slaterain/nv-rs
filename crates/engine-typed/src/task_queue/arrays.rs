//! The arrays `TaskQueueInterface` owns (`fallout_misc/taskqueueinterface.rs`): the
//! `BSScrapArray<NiPointer<NiAVObject>,1024>`, the `BSSimpleArray<ActorHavokSyncData,1024>` and
//! the `NiNode` pointer array constructors and destructors around them.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::types::BSSimpleArray;
use engine_core::{args, entry, typed_call, Engine};

// Typed from 0087d1b0
/// `BSScrapArray<NiPointer<NiAVObject>,1024>` constructor (Xbox PDB).
pub fn scrap_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0082_2580, &args![this]);
    e.mem.set_u32(this.addr(), 0x0108_4074);
    let manager = e.call(0x0040_1020, &[]).u32();
    let heap = e.call(0x00aa_42e0, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    e.call(0x0082_2860, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0087d230
/// `BSScrapArray<NiPointer<NiAVObject>,1024>` destructor (Xbox PDB).
pub fn scrap_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_4074);
    e.call(0x006c_6200, &args![this, 1u32]);
    e.call(0x0082_25b0, &args![this]);
}

// Typed from 0087d290
/// `BSScrapArray<NiPointer<NiAVObject>,1024>` scalar deleting destructor (Xbox PDB).
pub fn scrap_array_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_d230, scrap_array_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0087d2c0
/// Initializes the `ActorHavokSyncData` array vtable and empty storage (Xbox PDB).
pub fn fn_0087d2c0(e: &mut Engine, this: Ptr<BSSimpleArray>) -> Ptr<BSSimpleArray> {
    e.mem.set_u32(this.addr(), 0x0108_40d0);
    typed_call!(FAMILY, 0x0087_d340, fn_0087d340(e, this, 0, 0));
    this
}

// Typed from 0087d2f0
/// `BSSimpleArray<ActorHavokSyncData,1024>` scalar deleting destructor (Xbox PDB).
pub fn actor_sync_array_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_d320, fn_0087d320(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0087d320
/// Destructs the `ActorHavokSyncData` array storage (Xbox PDB).
pub fn fn_0087d320(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_40d0);
    e.call(0x0084_54f0, &args![this, 1u32]);
}

// Typed from 0087d340
/// Initializes array storage with unsigned `max(capacity, size)`, then constructs `size` entries.
pub fn fn_0087d340(e: &mut Engine, this: Ptr<BSSimpleArray>, capacity: u32, size: u32) {
    e.set(this, BSSimpleArray::pBuffer, 0);
    e.set(this, BSSimpleArray::iSize, 0);
    e.set(this, BSSimpleArray::iReservedSize, 0);
    let capacity = capacity.max(size);
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
        e.set(this, BSSimpleArray::pBuffer, buffer);
        e.set(this, BSSimpleArray::iReservedSize, capacity);
    }
    if size != 0 {
        let buffer = e.get(this, BSSimpleArray::pBuffer);
        typed_call!(
            FAMILY,
            0x0087_d3d0,
            fn_0087d3d0(e, this.cast(), Ptr::new(buffer), size)
        );
        e.set(this, BSSimpleArray::iSize, size);
    }
}

// Typed from 0087d3d0
/// Passes each eight-byte entry through the placement-allocation helper.
pub fn fn_0087d3d0(e: &mut Engine, _unused_this: Ptr, buffer: Ptr, count: u32) {
    for index in 0..count {
        e.call(
            0x006e_6da0,
            &args![8u32, buffer.addr().wrapping_add(index.wrapping_mul(8))],
        );
    }
}

// Typed from 0087d420
/// Initializes the `NiNode` pointer array vtable and empty storage (Xbox PDB).
pub fn fn_0087d420(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0108_40e4);
    e.call(0x0082_2860, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0087d450
/// `BSSimpleArray<NiPointer<NiNode>,1024>` scalar deleting destructor (Xbox PDB).
pub fn node_array_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0087_d480, &args![this]);
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0087_d1b0, scrap_array_construct(Ptr) -> Ptr),
        entry!(0x0087_d230, scrap_array_destruct(Ptr)),
        entry!(0x0087_d290, scrap_array_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x0087_d2c0,
            fn_0087d2c0(Ptr<BSSimpleArray>) -> Ptr<BSSimpleArray>
        ),
        entry!(0x0087_d2f0, actor_sync_array_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0087_d320, fn_0087d320(Ptr)),
        entry!(0x0087_d340, fn_0087d340(Ptr<BSSimpleArray>, u32, u32)),
        entry!(0x0087_d3d0, fn_0087d3d0(Ptr, Ptr, u32)),
        entry!(0x0087_d420, fn_0087d420(Ptr) -> Ptr),
        entry!(0x0087_d450, node_array_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
