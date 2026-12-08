//! `BSRotAccumTransfInterpolator`: a transform interpolator whose rotation accumulates.

use super::{blend, interp, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `BSRotAccumTransfInterpolator`'s vtable and size, the allocator and sized delete, the
/// `NiTransformInterpolator` constructor and member copy, the `NiKeyBasedInterpolator`
/// destructor, the base link and the identity quaternion (4 words, `011a9ea4`).
const VTABLE: u32 = 0x0109_7af4;
const SIZE: u32 = 0x58;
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
/// Its other fields: the last time +8, the transform value +0xC (`NiQuatTransform`: translate +0,
/// rotate +0xC, scale +0x1C), the last translation, rotation and scale key indices +0x30, +0x32,
/// +0x34 and `bPose` +0x44.
const LAST_TIME: u32 = 0x8;
const TRANSFORM_VALUE: u32 = 0xc;
const LAST_TRANS_INDEX: u32 = 0x30;
const LAST_ROT_INDEX: u32 = 0x32;
const LAST_SCALE_INDEX: u32 = 0x34;
const POSE: u32 = 0x44;
/// `-FLT_MAX` (`double`, `010241b0`): the invalid marker of transform parts.
const LOWEST: u32 = 0x0102_41b0;
/// `Update`'s callees called by address: the key interpolations (`NiPosKey::GenInterp`
/// `00a27490`, `NiRotKey::GenInterp` `00a28740`, `NiFloatKey::GenInterp` `00a26b40`) and the
/// quaternion functions (`UnitInverse` `00a6dc00`, `operator*` `00a2bcf0`, `FromRotation`
/// `00a6df40`). The key-data getters (`00a3f990`, `0058cb00`, `00a3f9e0`) and `Normalize`
/// (`00a38560`) are this family's, called as typed functions.
const POS_KEY_GEN_INTERP: u32 = 0x00a2_7490;
const ROT_KEY_GEN_INTERP: u32 = 0x00a2_8740;
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
const QUATERNION_UNIT_INVERSE: u32 = 0x00a6_dc00;
const QUATERNION_PRODUCT: u32 = 0x00a2_bcf0;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;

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
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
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

// Typed from 00a43b00
/// `BSRotAccumTransfInterpolator::Update` (Xbox PDB; `thiscall(time, target, &value)`,
/// `RET 0xC`): with `bPose` the last time is set and the current transform copied to `value`
/// (true). At the last time the current transform is copied and answered valid unless it is
/// wholly invalid. Otherwise the translation and scale keys are interpolated into the transform
/// (each key's last index kept), and the rotation keys too: with a target, the rotation becomes
/// the target's local rotation (as a quaternion) times the key rotation times the inverse of
/// `PrevKeyRot`, normalized; without one, the key rotation itself; either way `PrevKeyRot` takes
/// the key rotation. The transform is copied to `value`; unless it is wholly invalid the last
/// time is set and true answered.
///
/// The key-data getters write a byte into the size local; its other three bytes, which the exe
/// leaves as whatever its stack held, are zero here (the interpolations read only the byte). The
/// scale type goes into the stack slot of `target`, as in the exe, after `target` was last read.
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: Ptr, value: Ptr) -> bool {
    let object = this.addr();
    let time_bits = x87_quiet_bits(time.to_bits());
    if e.mem.u8(object.wrapping_add(POSE)) != 0 {
        e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
        copy_words(e, object.wrapping_add(TRANSFORM_VALUE), value.addr(), 8);
        return true;
    }
    if time == e.mem.f32(object.wrapping_add(LAST_TIME)) {
        copy_words(e, object.wrapping_add(TRANSFORM_VALUE), value.addr(), 8);
        return transform_is_valid(e, object.wrapping_add(TRANSFORM_VALUE));
    }
    // The frame mirrors the exe's stack from its `ESP` after the pushes: last index +0xC, count
    // +0x10, size +0x14, type +0x18, a quaternion (or the interpolated point) +0x1C, the key
    // rotation +0x2C, the product with the inverse +0x3C, the inverse +0x4C, products +0x5C, the
    // `target` slot +0x74.
    e.with_stack(0x78, |e, frame| {
        let frame = frame.addr();
        let last_index = frame + 0xc;
        let count = frame + 0x10;
        let size = frame + 0x14;
        let kind = frame + 0x18;
        let rotation = frame + 0x1c;
        let key_rotation = frame + 0x2c;
        let delta = frame + 0x3c;
        let inverse = frame + 0x4c;
        let product = frame + 0x5c;
        let target_slot = frame + 0x74;
        e.mem.set_u32(target_slot, target.addr());

        let keys = typed_call!(
            FAMILY,
            0x00a3_f990,
            interp::translate_keys(e, this, Ptr::new(count), Ptr::new(kind), Ptr::new(size))
        );
        let key_count = e.mem.u32(count);
        if key_count != 0 {
            let index = u32::from(e.mem.u16(object.wrapping_add(LAST_TRANS_INDEX)));
            e.mem.set_u32(last_index, index);
            let point = e
                .call(
                    POS_KEY_GEN_INTERP,
                    &args![
                        rotation,
                        time_bits,
                        keys,
                        e.mem.u32(kind),
                        key_count,
                        last_index,
                        e.mem.u32(size)
                    ],
                )
                .u32();
            copy_words(e, point, object.wrapping_add(TRANSFORM_VALUE), 3);
            let index = e.mem.u16(last_index);
            e.mem.set_u16(object.wrapping_add(LAST_TRANS_INDEX), index);
        }

        let keys = typed_call!(
            FAMILY,
            0x0058_cb00,
            interp::rotate_keys(e, this, Ptr::new(count), Ptr::new(kind), Ptr::new(size))
        );
        let key_count = e.mem.u32(count);
        if key_count != 0 {
            let index = u32::from(e.mem.u16(object.wrapping_add(LAST_ROT_INDEX)));
            e.mem.set_u32(last_index, index);
            let result = e
                .call(
                    ROT_KEY_GEN_INTERP,
                    &args![
                        delta,
                        time_bits,
                        keys,
                        e.mem.u32(kind),
                        key_count,
                        last_index,
                        e.mem.u32(size)
                    ],
                )
                .u32();
            copy_words(e, result, key_rotation, 4);
            if e.mem.u32(target_slot) != 0 {
                let unit_inverse = e
                    .call(
                        QUATERNION_UNIT_INVERSE,
                        &args![inverse, object.wrapping_add(PREV_KEY_ROT)],
                    )
                    .u32();
                let result = e
                    .call(
                        QUATERNION_PRODUCT,
                        &args![key_rotation, product, unit_inverse],
                    )
                    .u32();
                copy_words(e, result, delta, 4);
                let matrix = e.mem.u32(target_slot).wrapping_add(0x34);
                e.call(QUATERNION_FROM_ROTATION, &args![rotation, matrix]);
                let result = e
                    .call(QUATERNION_PRODUCT, &args![rotation, product, delta])
                    .u32();
                copy_words(e, result, rotation, 4);
                typed_call!(FAMILY, 0x00a3_8560, blend::normalize(e, Ptr::new(rotation)));
                copy_words(e, rotation, object.wrapping_add(TRANSFORM_VALUE + 0xc), 4);
            } else {
                copy_words(
                    e,
                    key_rotation,
                    object.wrapping_add(TRANSFORM_VALUE + 0xc),
                    4,
                );
            }
            copy_words(e, key_rotation, object.wrapping_add(PREV_KEY_ROT), 4);
            let index = e.mem.u16(last_index);
            e.mem.set_u16(object.wrapping_add(LAST_ROT_INDEX), index);
        }

        let keys = typed_call!(
            FAMILY,
            0x00a3_f9e0,
            interp::scale_keys(
                e,
                this,
                Ptr::new(count),
                Ptr::new(target_slot),
                Ptr::new(size)
            )
        );
        let key_count = e.mem.u32(count);
        if key_count != 0 {
            let index = u32::from(e.mem.u16(object.wrapping_add(LAST_SCALE_INDEX)));
            e.mem.set_u32(last_index, index);
            let scale = e
                .call(
                    FLOAT_KEY_GEN_INTERP,
                    &args![
                        time_bits,
                        keys,
                        e.mem.u32(target_slot),
                        key_count,
                        last_index,
                        e.mem.u32(size)
                    ],
                )
                .f64();
            e.mem.set_u32(
                object.wrapping_add(TRANSFORM_VALUE + 0x1c),
                x87_store32(scale),
            );
            let index = e.mem.u16(last_index);
            e.mem.set_u16(object.wrapping_add(LAST_SCALE_INDEX), index);
        }
    });
    copy_words(e, object.wrapping_add(TRANSFORM_VALUE), value.addr(), 8);
    if !transform_is_valid(e, object.wrapping_add(TRANSFORM_VALUE)) {
        return false;
    }
    e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
    true
}

/// Whether the transform at `transform` is not wholly invalid: its scale, its rotation's second
/// float or its translation's first float differs from `-FLT_MAX` (x87 equality: a NaN differs).
fn transform_is_valid(e: &Engine, transform: u32) -> bool {
    let lowest = f64::from_bits(e.global::<u64>(LOWEST));
    let scale = f64::from(e.mem.f32(transform.wrapping_add(0x1c)));
    if scale != lowest {
        return true;
    }
    let rotate = f64::from(e.mem.f32(transform.wrapping_add(0x10)));
    if rotate != lowest {
        return true;
    }
    let translate = f64::from(e.mem.f32(transform));
    translate != lowest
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, object, SIZE)
        );
    }
    this
}

// Typed from 00a43e90
/// `BSRotAccumTransfInterpolator::CreateClone`: a new object as the factory builds it (null
/// when the allocation fails), then the `NiTransformInterpolator` members copied into it
/// (`00a40360`) and its `PrevKeyRot` set to this one's (into address 0 when the allocation
/// failed, as the exe does). Answers the new object.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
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
