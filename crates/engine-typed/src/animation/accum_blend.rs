//! `NiBlendAccumTransformInterpolator`'s own members: the accumulation root's default constructor,
//! factory, destructor and clone, its equality test, its binary save and load, its array
//! reallocation, the accumulated value it keeps and the viewer strings it adds. The update, the
//! single store, each item's step and the blend of several are in [`super::accum`].
//!
//! The one float compare is `NiQuatTransform::operator==`, which the exe makes through the x87:
//! each pair of float words is loaded and compared, so a NaN is never equal and `+0` equals `-0`
//! ([`engine_core::x87::x87_load32`]). The rest copies words or calls; the transform algebra
//! (`NiQuatTransform::HierApply`) is this family's ([`super::transform`]) and is called directly.

use super::transform::{self, all_unset_at, copy_words, unset_word, ROTATE, SCALE};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The fields (`NiBlendInterpolator` and this class, Xbox PDB; the PC offsets): the array size
/// +0xD, the interpolator count +0xE, the single index +0xF, the item array +0x14 (0x18-byte
/// items), the accumulated transform +0x30, the accumulation array +0x50 and the reset mark +0x54.
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const SINGLE_INDEX: u32 = 0xf;
const INTERP_ARRAY: u32 = 0x14;
const ITEM_SIZE: u32 = 0x18;
const ACCUMULATED: u32 = 0x30;
const ACCUM_ARRAY: u32 = 0x50;
const RESET: u32 = 0x54;
/// `AccumArrayItem` (0x68 bytes): the last value +4, the delta value +0x24 and the reference frame
/// +0x44.
const ACCUM_ITEM_SIZE: u32 = 0x68;
const LAST_VALUE: u32 = 0x4;
const DELTA_VALUE: u32 = 0x24;
const REF_FRAME: u32 = 0x44;
/// `NiBlendInterpolator::INVALID_INDEX` (the byte at `01096968`).
const INVALID_INDEX: u32 = 0x0109_6968;
/// The float `-FLT_MAX` written into invalid transform parts (`01015f5c`) and the identity matrix
/// (`011a9448`, nine words).
const INVALID_TRANSFORM_PART: u32 = 0x0101_5f5c;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The class's vtable (`01096784`), its size and the Ni allocator (`00aa13e0`).
const VTABLE: u32 = 0x0109_6784;
const OBJECT_SIZE: u32 = 0x58;
/// The memory manager (`011f6238`) with its allocate (`00aa3e40`) and free (`00aa4060`), both
/// `thiscall`, one word, and the compiler's vector constructor iterator (`00401050`, `stdcall
/// (array, element size, count, constructor)`) with the accumulation item's constructor
/// (`00a362f0`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const ACCUM_ITEM_CONSTRUCTOR: u32 = 0x00a3_62f0;
/// `NiBlendInterpolator`'s members this class builds on: the default constructor (`00a36890`),
/// `IsEqual` (`00a36fd0`), `SaveBinary` (`00a37ec0`), `LoadBinary` (`00a37980`), the member copy
/// (`00a37510`, `(this, clone, cloning)`), `GetViewerStrings` (`00a38080`), the destructor
/// (`00a37170`), `AddInterpInfo` (`00a36970`), `RemoveInterpInfo` (`00a36a90`) and
/// `ReallocateArrays` (`00a37690`).
const BASE_CONSTRUCT_DEFAULT: u32 = 0x00a3_6890;
const BASE_IS_EQUAL: u32 = 0x00a3_6fd0;
const BASE_SAVE_BINARY: u32 = 0x00a3_7ec0;
const BASE_LOAD_BINARY: u32 = 0x00a3_7980;
const BASE_COPY_MEMBERS: u32 = 0x00a3_7510;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a3_8080;
const BASE_DESTRUCTOR: u32 = 0x00a3_7170;
const BASE_ADD_INTERP_INFO: u32 = 0x00a3_6970;
const BASE_REMOVE_INTERP_INFO: u32 = 0x00a3_6a90;
const BASE_REALLOCATE_ARRAYS: u32 = 0x00a3_7690;
/// `NiQuaternion`'s equality (`00a92660`, `thiscall (this, &other)`; the same body as
/// `NiBound`'s).
const QUATERNION_EQUAL: u32 = 0x00a9_2660;
/// `NiQuatTransform::SaveBinary` (`00a38b60`), `LoadBinary` (`00a38bb0`) and `GetViewerStrings`
/// (`00a38cb0`), and `NiMatrix3::SaveBinary` (`00a59a90`) and `LoadBinary` (`00a59a30`).
const QUAT_TRANSFORM_SAVE_BINARY: u32 = 0x00a3_8b60;
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
const QUAT_TRANSFORM_GET_VIEWER_STRINGS: u32 = 0x00a3_8cb0;
const MATRIX_SAVE_BINARY: u32 = 0x00a5_9a90;
const MATRIX_LOAD_BINARY: u32 = 0x00a5_9a30;
/// `NiBlendAccumTransformInterpolator::ms_RTTI` (`011f371c`, its first word the class name), the
/// text maker (`00a7d330`, one word: the name) and `NiTArray`'s size slot and element setter
/// (`0096ad30`, `0096ae90`).
const RTTI: u32 = 0x011f_371c;
const VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn byte(e: &Engine, this: u32, offset: u32) -> u8 {
    e.mem.u8(this.wrapping_add(offset))
}

/// The accumulation item of base item `index`.
fn accum_item(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(ACCUM_ARRAY))
        .wrapping_add(index.wrapping_mul(ACCUM_ITEM_SIZE))
}

/// The base item `index`'s interpolator.
fn interpolator(e: &Engine, this: u32, index: u32) -> u32 {
    let array = e.mem.u32(this.wrapping_add(INTERP_ARRAY));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(ITEM_SIZE)))
}

/// Marks an accumulation item unset: the invalid marker in its last time, last value (the
/// translation, the rotation's +4 float and the scale) and delta value (the same parts), and the
/// identity matrix as its reference frame.
fn reset_accum_item(e: &mut Engine, at: u32) {
    let invalid = x87_quiet_bits(e.mem.u32(INVALID_TRANSFORM_PART));
    for offset in [0u32, 0x4, 0x14, 0x20, 0x24, 0x34, 0x40] {
        e.mem.set_u32(at.wrapping_add(offset), invalid);
    }
    copy_words(e, IDENTITY_MATRIX, at.wrapping_add(REF_FRAME), 9);
}

/// `this` transform combined with `other` by `HierApply` into a local, its eight words copied to
/// `to`.
fn hier_apply_into(e: &mut Engine, this: u32, other: u32, to: u32) {
    e.with_stack(0x20, |e, result| {
        let answer = typed_call!(
            FAMILY,
            0x00a3_8830,
            transform::hier_apply(e, Ptr::new(this), result, Ptr::new(other))
        );
        copy_words(e, answer.addr(), to, 8);
    });
}

/// A new accumulation array of `size` items (`size * 0x68` bytes from the memory manager, all ones
/// on overflow; each item constructed by `00a362f0`), or 0 when the allocation fails.
fn new_accum_array(e: &mut Engine, size: u32) -> u32 {
    let bytes = size.saturating_mul(ACCUM_ITEM_SIZE);
    let array = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    if array == 0 {
        return 0;
    }
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![array, ACCUM_ITEM_SIZE, size, ACCUM_ITEM_CONSTRUCTOR],
    );
    array
}

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity
/// +0x8, growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached
/// the capacity the array is resized to the step plus the size; then the string is stored at the
/// old size.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a391c0
/// `NiQuatTransform::operator==` (Xbox PDB name from the engine map; `thiscall(this, &other)`):
/// the three translation floats equal (x87 compares: a NaN is never equal), the rotations equal
/// (`NiQuaternion`'s) and the scales equal.
pub fn quat_transform_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (this, other) = (this.addr(), other.addr());
    let equal = |e: &Engine, offset: u32| {
        x87_load32(e.mem.u32(this.wrapping_add(offset)))
            == x87_load32(e.mem.u32(other.wrapping_add(offset)))
    };
    if !equal(e, 0) || !equal(e, 4) || !equal(e, 8) {
        return false;
    }
    if !e
        .call(
            QUATERNION_EQUAL,
            &args![this.wrapping_add(ROTATE), other.wrapping_add(ROTATE)],
        )
        .bool()
    {
        return false;
    }
    equal(e, SCALE)
}

// Typed from 00a39230
/// The `NiBlendAccumTransformInterpolator` default constructor (unnamed in the engine map; the
/// factory's tail jump): `NiBlendInterpolator`'s default constructor, the class's vtable, a fresh
/// accumulated transform (translation and rotation copied, the scale through the x87), no
/// accumulation array and the reset mark clear. Answers `this`.
pub fn default_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCT_DEFAULT, &args![this]);
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    copy_words(
        e,
        transform::FRESH_TRANSLATE,
        object.wrapping_add(ACCUMULATED),
        3,
    );
    copy_words(
        e,
        transform::FRESH_ROTATE,
        object.wrapping_add(ACCUMULATED + ROTATE),
        4,
    );
    let scale = unset_word(e);
    e.mem
        .set_u32(object.wrapping_add(ACCUMULATED + SCALE), scale);
    e.mem.set_u32(object.wrapping_add(ACCUM_ARRAY), 0);
    e.mem.set_u8(object.wrapping_add(RESET), 0);
    this
}

// Typed from 00a39290
/// `NiBlendAccumTransformInterpolator::~NiBlendAccumTransformInterpolator` (Xbox PDB): the class's
/// vtable, the accumulation array freed through the memory manager, then `NiBlendInterpolator`'s
/// destructor.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let array = e.mem.u32(this.addr().wrapping_add(ACCUM_ARRAY));
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, array]);
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 00a392b0
/// `NiBlendAccumTransformInterpolator::AddInterpInfo` (Xbox PDB): the base `AddInterpInfo`;
/// unless it answers `INVALID_INDEX`, the new item's accumulation item is reset; with the
/// interpolator now the only one the interpolator is marked for reset; with two, the old single
/// item's last value is first applied onto the accumulated transform (`HierApply`, when both are
/// set) and that item reset too. Answers the index.
pub fn add_interp_info(
    e: &mut Engine,
    this: Ptr,
    interpolator: Ptr,
    weight: f32,
    priority: u32,
    ease_spinner: f32,
) -> u8 {
    let old_single = byte(e, this.addr(), SINGLE_INDEX);
    let index = e
        .call(
            BASE_ADD_INTERP_INFO,
            &args![
                this,
                interpolator,
                x87_quiet_bits(weight.to_bits()),
                priority,
                x87_quiet_bits(ease_spinner.to_bits())
            ],
        )
        .u8();
    if index == e.mem.u8(INVALID_INDEX) {
        return index;
    }
    let item = accum_item(e, this.addr(), u32::from(index));
    reset_accum_item(e, item);
    match byte(e, this.addr(), INTERP_COUNT) {
        1 => e.mem.set_u8(this.addr().wrapping_add(RESET), 1),
        2 => {
            let accumulated = this.addr().wrapping_add(ACCUMULATED);
            if !all_unset_at(e, accumulated) {
                let last =
                    accum_item(e, this.addr(), u32::from(old_single)).wrapping_add(LAST_VALUE);
                if !all_unset_at(e, last) {
                    hier_apply_into(e, accumulated, last, accumulated);
                }
            }
            let old = accum_item(e, this.addr(), u32::from(old_single));
            reset_accum_item(e, old);
        }
        _ => {}
    }
    index
}

// Typed from 00a393c0
/// `NiBlendAccumTransformInterpolator::RemoveInterpInfo` (Xbox PDB): when the single interpolator
/// itself is removed and the accumulated transform is set, the single item's last value (when
/// set) is applied onto it first (`HierApply`); then the base `RemoveInterpInfo`; when one
/// interpolator is left and the removed item had one, the new single item is reset and the
/// interpolator marked for reset. The "had one" flag is the removed item's interpolator, read
/// before the base call.
pub fn remove_interp_info(e: &mut Engine, this: Ptr, index: u32) {
    let t = this.addr();
    let accumulated = t.wrapping_add(ACCUMULATED);
    if byte(e, t, INTERP_COUNT) == 1
        && index & 0xff == u32::from(byte(e, t, SINGLE_INDEX))
        && !all_unset_at(e, accumulated)
    {
        let last = accum_item(e, t, u32::from(byte(e, t, SINGLE_INDEX))).wrapping_add(LAST_VALUE);
        if !all_unset_at(e, last) {
            hier_apply_into(e, accumulated, last, accumulated);
        }
    }
    let had = interpolator(e, t, index & 0xff) != 0;
    e.call(BASE_REMOVE_INTERP_INFO, &args![this, index]);
    if byte(e, t, INTERP_COUNT) == 1 && had {
        let single = accum_item(e, t, u32::from(byte(e, t, SINGLE_INDEX)));
        e.mem.set_u8(t.wrapping_add(RESET), 1);
        reset_accum_item(e, single);
    }
}

// Typed from 00a394b0
/// `NiBlendAccumTransformInterpolator::GetValue` (Xbox PDB): false when the accumulated transform
/// is all unset (scale, rotation float +0x10 and translation x at `-FLT_MAX`). Otherwise its eight
/// words copied to `value`, or with exactly one interpolator those of the accumulated transform
/// applied onto the single accumulation item's last value (`HierApply` into a local); true.
pub fn get_value(e: &mut Engine, this: Ptr, value: Ptr) -> bool {
    let accumulated = this.addr().wrapping_add(ACCUMULATED);
    if all_unset_at(e, accumulated) {
        return false;
    }
    if byte(e, this.addr(), INTERP_COUNT) == 1 {
        let last = accum_item(
            e,
            this.addr(),
            u32::from(byte(e, this.addr(), SINGLE_INDEX)),
        )
        .wrapping_add(LAST_VALUE);
        hier_apply_into(e, accumulated, last, value.addr());
    } else {
        copy_words(e, accumulated, value.addr(), 8);
    }
    true
}

// Typed from 00a39700
/// The class factory (registered through `NiStream::RegisterLoader`; Ghidra made no function of
/// it): 0x58 bytes from the Ni allocator and, when that succeeds, the default constructor (a tail
/// jump). Null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    default_constructor(e, Ptr::new(object))
}

// Typed from 00a39720
/// `NiBlendAccumTransformInterpolator::SaveBinary` (Xbox PDB): the base `SaveBinary`, then each
/// accumulation item's last value and delta value (`NiQuatTransform::SaveBinary`) and reference
/// frame (`NiMatrix3::SaveBinary`), then the accumulated transform.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let mut i = 0u8;
    while i < byte(e, this.addr(), ARRAY_SIZE) {
        let item = accum_item(e, this.addr(), u32::from(i));
        e.call(
            QUAT_TRANSFORM_SAVE_BINARY,
            &args![item.wrapping_add(LAST_VALUE), stream],
        );
        e.call(
            QUAT_TRANSFORM_SAVE_BINARY,
            &args![item.wrapping_add(DELTA_VALUE), stream],
        );
        e.call(
            MATRIX_SAVE_BINARY,
            &args![item.wrapping_add(REF_FRAME), stream],
        );
        i = i.wrapping_add(1);
    }
    e.call(
        QUAT_TRANSFORM_SAVE_BINARY,
        &args![this.addr().wrapping_add(ACCUMULATED), stream],
    );
}

// Typed from 00a39780
/// `NiBlendAccumTransformInterpolator::IsEqual` (Xbox PDB): the base `IsEqual`, then the
/// accumulated transforms equal (`NiQuatTransform::operator==`).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    quat_transform_equal(
        e,
        Ptr::new(this.addr().wrapping_add(ACCUMULATED)),
        Ptr::new(other.addr().wrapping_add(ACCUMULATED)),
    )
}

// Typed from 00a39ec0
/// `NiBlendAccumTransformInterpolator::ReallocateArrays` (Xbox PDB): the base
/// `ReallocateArrays`; when it grew the arrays, a new accumulation array of the new size
/// (`size * 0x68` bytes, all ones on overflow, each item constructed by `00a362f0`), the old items
/// copied over (0x68 bytes each, the old size of them), the old array freed and the new one kept.
/// Answers the base's answer.
pub fn reallocate_arrays(e: &mut Engine, this: Ptr) -> bool {
    let old_size = byte(e, this.addr(), ARRAY_SIZE);
    let grew = e.call(BASE_REALLOCATE_ARRAYS, &args![this]).bool();
    if !grew {
        return false;
    }
    let size = u32::from(byte(e, this.addr(), ARRAY_SIZE));
    let bytes = size.saturating_mul(ACCUM_ITEM_SIZE);
    let array = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    if array != 0 {
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![array, ACCUM_ITEM_SIZE, size, ACCUM_ITEM_CONSTRUCTOR],
        );
    }
    let old = e.mem.u32(this.addr().wrapping_add(ACCUM_ARRAY));
    for i in 0..u32::from(old_size) {
        let offset = i.wrapping_mul(ACCUM_ITEM_SIZE);
        copy_words(
            e,
            old.wrapping_add(offset),
            array.wrapping_add(offset),
            0x1a,
        );
    }
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(this.addr().wrapping_add(ACCUM_ARRAY), array);
    true
}

// Typed from 00a3a450
/// Unnamed in the engine map (`NiBlendAccumTransformInterpolator`'s member copy, `thiscall (this,
/// clone, cloning)`): the `NiBlendInterpolator` member copy, a new accumulation array for the
/// clone (of this one's array size) with every item copied word for word, then the accumulated
/// transform copied.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let size = u32::from(byte(e, this.addr(), ARRAY_SIZE));
    let array = new_accum_array(e, size);
    e.mem.set_u32(clone.addr().wrapping_add(ACCUM_ARRAY), array);
    let mut i = 0u8;
    while i < byte(e, this.addr(), ARRAY_SIZE) {
        let from = accum_item(e, this.addr(), u32::from(i));
        let to = accum_item(e, clone.addr(), u32::from(i));
        copy_words(e, from, to, 0x1a);
        i = i.wrapping_add(1);
    }
    copy_words(
        e,
        this.addr().wrapping_add(ACCUMULATED),
        clone.addr().wrapping_add(ACCUMULATED),
        8,
    );
}

// Typed from 00a3a4f0
/// `NiBlendAccumTransformInterpolator::LoadBinary` (Xbox PDB): the base `LoadBinary`, a new
/// accumulation array of the loaded array size, each item's last value and delta value
/// (`NiQuatTransform::LoadBinary`) and reference frame (`NiMatrix3::LoadBinary`), then the
/// accumulated transform.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let size = u32::from(byte(e, this.addr(), ARRAY_SIZE));
    let array = new_accum_array(e, size);
    e.mem.set_u32(this.addr().wrapping_add(ACCUM_ARRAY), array);
    let mut i = 0u8;
    while i < byte(e, this.addr(), ARRAY_SIZE) {
        let item = accum_item(e, this.addr(), u32::from(i));
        e.call(
            QUAT_TRANSFORM_LOAD_BINARY,
            &args![item.wrapping_add(LAST_VALUE), stream],
        );
        e.call(
            QUAT_TRANSFORM_LOAD_BINARY,
            &args![item.wrapping_add(DELTA_VALUE), stream],
        );
        e.call(
            MATRIX_LOAD_BINARY,
            &args![item.wrapping_add(REF_FRAME), stream],
        );
        i = i.wrapping_add(1);
    }
    e.call(
        QUAT_TRANSFORM_LOAD_BINARY,
        &args![this.addr().wrapping_add(ACCUMULATED), stream],
    );
}

// Typed from 00a3a660
/// `NiBlendAccumTransformInterpolator::CreateClone` (Xbox PDB): 0x58 bytes from the Ni allocator,
/// the default constructor and the member copy into it; when the allocation fails the copy still
/// runs, into address 0, and 0 is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        copy_members(e, this, Ptr::NULL, cloning);
        return Ptr::NULL;
    }
    let clone = default_constructor(e, Ptr::new(object));
    copy_members(e, this, clone, cloning);
    clone
}

// Typed from 00a3a6b0
/// `NiBlendAccumTransformInterpolator::GetViewerStrings` (Xbox PDB): the base strings, the class
/// name (through the argument's stack word), then the accumulated transform's strings
/// (`NiQuatTransform::GetViewerStrings`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        append_viewer_string(e, strings, slot.addr(), text);
    });
    e.call(
        QUAT_TRANSFORM_GET_VIEWER_STRINGS,
        &args![this.addr().wrapping_add(ACCUMULATED), strings],
    );
}
