//! `BSRotAccumTransfInterpolator`: a transform interpolator whose rotation accumulates.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `BSRotAccumTransfInterpolator`'s vtable and size, the allocator and sized delete, the
/// `NiTransformInterpolator` constructor and member copy, the `NiKeyBasedInterpolator`
/// destructor, the base link and the identity quaternion (4 words, `011a9ea4`).
const VTABLE: u32 = 0x0109_7af4;
const SIZE: u32 = 0x58;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const TRANSFORM_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a3_fa30;
const TRANSFORM_INTERPOLATOR_COPY_MEMBERS: u32 = 0x00a4_0360;
const KEY_BASED_DESTRUCTOR: u32 = 0x00a3_ca30;
const BASE_LINK_OBJECT: u32 = 0x00a4_3330;
const IDENTITY_ROTATE: u32 = 0x011a_9ea4;
/// `InterlockedDecrement` (import slot, one word: the address).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiTransformInterpolator` fields (Xbox PDB, PC offsets): `m_spData` +0x2C and this class's
/// `PrevKeyRot` +0x48 (`NiQuaternion`).
const DATA: u32 = 0x2c;
const PREV_KEY_ROT: u32 = 0x48;

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), value);
    }
}

/// The interpolator's new-object fields: the class's vtable and the identity quaternion in
/// `PrevKeyRot`.
fn init_rot_accum(e: &mut Engine, object: u32) {
    e.mem.set_u32(object, VTABLE);
    copy_words(e, IDENTITY_ROTATE, object.wrapping_add(PREV_KEY_ROT), 4);
}

// Typed from 00a43e40
/// The class factory: `operator new(0x58)`, the `NiTransformInterpolator` constructor (with 0),
/// the class's vtable and the identity rotation in `PrevKeyRot`. Null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![SIZE]).u32();
    if object == 0 {
        return Ptr::new(0);
    }
    e.call(TRANSFORM_INTERPOLATOR_CONSTRUCTOR, &args![object, 0u32]);
    init_rot_accum(e, object);
    Ptr::new(object)
}

// Typed from 00a43ac0
/// `BSRotAccumTransfInterpolator::LinkObject`: the base `LinkObject` (`00a43330`), then, when
/// there is transform data with rotation keys (`u16` count at data +8, keys at data +0x20),
/// `PrevKeyRot` takes the first key's quaternion (the 4 words after its time).
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    let data = e.mem.u32(this.addr() + DATA);
    if data == 0 {
        return;
    }
    let count = e.mem.u16(data.wrapping_add(8));
    let keys = e.mem.u32(data.wrapping_add(0x20));
    if count != 0 {
        copy_words(e, keys.wrapping_add(4), this.addr() + PREV_KEY_ROT, 4);
    }
}

// Typed from 00a43df0
/// `BSRotAccumTransfInterpolator::scalar deleting destructor`: the class's vtable written and
/// the `NiTransformInterpolator` destructor inlined (the transform data released:
/// `InterlockedDecrement` of its count and `DeleteThis`, vtable +4, at zero), the
/// `NiKeyBasedInterpolator` destructor, then the sized delete of 0x58 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    let data = e.mem.u32(object + DATA);
    if data != 0
        && e.call(INTERLOCKED_DECREMENT, &args![data.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(data, 4, &args![]);
    }
    e.call(KEY_BASED_DESTRUCTOR, &args![object]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![object, SIZE]);
    }
    this
}

// Typed from 00a43e90
/// `BSRotAccumTransfInterpolator::CreateClone`: a new object as the factory builds it (null
/// when the allocation fails), then the `NiTransformInterpolator` members copied into it
/// (`00a40360`) and its `PrevKeyRot` set to this one's (into address 0 when the allocation
/// failed, as the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![SIZE]).u32();
    if object != 0 {
        e.call(TRANSFORM_INTERPOLATOR_CONSTRUCTOR, &args![object, 0u32]);
        init_rot_accum(e, object);
    }
    e.call(
        TRANSFORM_INTERPOLATOR_COPY_MEMBERS,
        &args![this, object, cloning],
    );
    copy_words(
        e,
        this.addr() + PREV_KEY_ROT,
        object.wrapping_add(PREV_KEY_ROT),
        4,
    );
    Ptr::new(object)
}
