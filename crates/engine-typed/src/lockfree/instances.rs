//! The model loader's map classes and their iterators, as far as `modelloader.cpp` makes and drops
//! them: three maps' constructors (their base's, then their own vtable), the iterators' destructors
//! (each stores its base's vtable), and the scalar deleting destructors of the maps and iterators.
//!
//! **Native.** Each stores the exe's vtable after its base's constructor or before the free, in the
//! exe's order. The destructors with a native body (this module's) are `typed_call!`s; the bases'
//! constructors and the other destructors (`00449c30`, `00449d40`, `00449ea0`, `004431d0`,
//! `00443220`) have none yet and are called by address. The free is the family's `operator delete`.

use super::store::{free, store};
use super::FAMILY;
use engine_core::{args, typed_call, Engine};

/// The three maps' base constructors (`thiscall(max threads, buckets, delete batch)`; they call
/// `0044c040`, `0044c270` and `0044c920`) and vtables.
const MODEL_MAP_BASE: u32 = 0x0044_9f50;
const MODEL_MAP_VTABLE: u32 = 0x0101_7154;
const KF_MODEL_MAP_BASE: u32 = 0x0044_9fa0;
const KF_MODEL_MAP_VTABLE: u32 = 0x0101_71ec;
const LOADED_FILE_MAP_BASE: u32 = 0x0044_a100;
const LOADED_FILE_MAP_VTABLE: u32 = 0x0101_723c;
/// The iterators' base vtables, which their destructors store.
const MODEL_ITERATOR_VTABLE: u32 = 0x0101_7294;
const KF_ITERATOR_VTABLE: u32 = 0x0101_72ac;
const REFERENCE_ITERATOR_VTABLE: u32 = 0x0101_72b8;
const ANIM_IDLE_ITERATOR_VTABLE: u32 = 0x0101_72c4;
const MAP_18_ITERATOR_VTABLE: u32 = 0x0101_72d0;
/// The destructors with no native body yet: the three maps' and the model and KF model key
/// iterators'.
const MODEL_MAP_DROP: u32 = 0x0044_9c30;
const KF_MODEL_MAP_DROP: u32 = 0x0044_9d40;
const LOADED_FILE_MAP_DROP: u32 = 0x0044_9ea0;
const MODEL_ITERATOR_DROP: u32 = 0x0044_31d0;
const KF_ITERATOR_DROP: u32 = 0x0044_3220;

/// A map's constructor: its base's with the three words, then its vtable. Answers `this`.
fn map_new(e: &mut Engine, this: u32, base: u32, vtable: u32, words: [u32; 3]) -> u32 {
    let [threads, buckets, batch] = words;
    e.call(base, &args![this, threads, buckets, batch]);
    e.mem.set_u32(this, vtable);
    this
}

/// The scalar deleting destructors' end: the block freed when bit 0 of `flags` is set. Answers
/// `this`.
fn free_when(e: &mut Engine, this: u32, flags: u32) -> u32 {
    if flags & 1 != 0 {
        let s = store(e);
        free(e, s, this);
    }
    this
}

// Typed from 004492c0
/// The model map's constructor (`thiscall(max threads, buckets, delete batch)`, `RET 0xc`).
pub fn model_map_new(e: &mut Engine, this: u32, threads: u32, buckets: u32, batch: u32) -> u32 {
    let words = [threads, buckets, batch];
    map_new(e, this, MODEL_MAP_BASE, MODEL_MAP_VTABLE, words)
}

// Typed from 004496a0
/// The KF model map's constructor (`thiscall(max threads, buckets, delete batch)`, `RET 0xc`).
pub fn kf_model_map_new(e: &mut Engine, this: u32, threads: u32, buckets: u32, batch: u32) -> u32 {
    let words = [threads, buckets, batch];
    map_new(e, this, KF_MODEL_MAP_BASE, KF_MODEL_MAP_VTABLE, words)
}

// Typed from 004497c0
/// The loaded file map's constructor (`thiscall(max threads, buckets, delete batch)`, `RET 0xc`).
pub fn loaded_file_map_new(
    e: &mut Engine,
    this: u32,
    threads: u32,
    buckets: u32,
    batch: u32,
) -> u32 {
    let words = [threads, buckets, batch];
    map_new(e, this, LOADED_FILE_MAP_BASE, LOADED_FILE_MAP_VTABLE, words)
}

// Typed from 00449940
/// The model map iterator's destructor (`thiscall`): its base's vtable.
pub fn model_iterator_drop(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, MODEL_ITERATOR_VTABLE);
}

// Typed from 004499a0
/// The KF model map iterator's destructor (`thiscall`): its base's vtable.
pub fn kf_iterator_drop(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, KF_ITERATOR_VTABLE);
}

// Typed from 004499c0
/// The queued reference map iterator's destructor (`thiscall`): its base's vtable.
pub fn reference_iterator_drop(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, REFERENCE_ITERATOR_VTABLE);
}

// Typed from 004499e0
/// The anim idle map iterator's destructor (`thiscall`): its base's vtable.
pub fn anim_idle_iterator_drop(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ANIM_IDLE_ITERATOR_VTABLE);
}

// Typed from 00449a00
/// The destructor of the iterator over the model loader's map at +0x18 (`thiscall`): its base's
/// vtable.
pub fn map_18_iterator_drop(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, MAP_18_ITERATOR_VTABLE);
}

// Typed from 00449a50
/// The model map's scalar deleting destructor (`thiscall(flags)`, `RET 4`): `00449c30`, then the
/// free.
pub fn model_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(MODEL_MAP_DROP, &args![this]);
    free_when(e, this, flags)
}

// Typed from 00449a80
/// The KF model map's scalar deleting destructor (`thiscall(flags)`, `RET 4`): `00449d40`, then
/// the free.
pub fn kf_model_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(KF_MODEL_MAP_DROP, &args![this]);
    free_when(e, this, flags)
}

// Typed from 00449ab0
/// The loaded file map's scalar deleting destructor (`thiscall(flags)`, `RET 4`): `00449ea0`, then
/// the free.
pub fn loaded_file_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(LOADED_FILE_MAP_DROP, &args![this]);
    free_when(e, this, flags)
}

// Typed from 00449ae0
/// The model map's key iterator's scalar deleting destructor (`thiscall(flags)`, `RET 4`):
/// `004431d0`, then the free.
pub fn model_key_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(MODEL_ITERATOR_DROP, &args![this]);
    free_when(e, this, flags)
}

// Typed from 00449b10
/// The model map iterator's scalar deleting destructor (`thiscall(flags)`, `RET 4`):
/// [`model_iterator_drop`], then the free.
pub fn model_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_9940, model_iterator_drop(e, this));
    free_when(e, this, flags)
}

// Typed from 00449b40
/// The KF model map's key iterator's scalar deleting destructor (`thiscall(flags)`, `RET 4`):
/// `00443220`, then the free.
pub fn kf_key_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(KF_ITERATOR_DROP, &args![this]);
    free_when(e, this, flags)
}

// Typed from 00449b70
/// The KF model map iterator's scalar deleting destructor (`thiscall(flags)`, `RET 4`):
/// [`kf_iterator_drop`], then the free.
pub fn kf_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_99a0, kf_iterator_drop(e, this));
    free_when(e, this, flags)
}

// Typed from 00449ba0
/// `LockFreeMap<TESObjectREFR*, NiPointer<QueuedReference>>::LockFreeMapIterator`'s scalar deleting
/// destructor (Xbox PDB; `thiscall(flags)`, `RET 4`): [`reference_iterator_drop`], then the free.
pub fn reference_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_99c0, reference_iterator_drop(e, this));
    free_when(e, this, flags)
}

// Typed from 00449bd0
/// `LockFreeMap<AnimIdle*, NiPointer<QueuedAnimIdle>>::LockFreeMapIterator`'s scalar deleting
/// destructor (Xbox PDB; `thiscall(flags)`, `RET 4`): [`anim_idle_iterator_drop`], then the free.
pub fn anim_idle_iterator_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_99e0, anim_idle_iterator_drop(e, this));
    free_when(e, this, flags)
}
