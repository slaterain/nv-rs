//! `BSMultiTargetTreadTransfController`: a controller driving several blend tread
//! interpolators, one per target.

use super::bip;
use super::tread;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// `BSMultiTargetTreadTransfController` fields (Xbox PDB, same offsets on PC):
/// `BlendInterpsA` +0x34 (`BSBlendTreadTransfInterpolator` array, the count in the word
/// before), `usNumInterps` +0x38, `pLinksA` +0x3C (`LinkAVObj*` array), `usNumLinks` +0x40;
/// the class's vtable and size.
const BLEND_INTERPS: u32 = 0x34;
const NUM_INTERPS: u32 = 0x38;
const LINKS: u32 = 0x3c;
const NUM_LINKS: u32 = 0x40;
const MULTI_TARGET_VTABLE: u32 = 0x0109_6694;
const MULTI_TARGET_SIZE: u32 = 0x44;
/// `BSBlendTreadTransfInterpolator`'s size in the array.
const BLEND_INTERPOLATOR_SIZE: u32 = 0x34;
/// `LinkAVObj` (Xbox PDB), 0xC bytes: `usBlendIdx` +0, `pTarget` +4 (`NiAVObject*`), `pLink`
/// +8 (`BSTreadTransfInterpolator::LinkInfo*`).
const LINK_BLEND_INDEX: u32 = 0x0;
const LINK_TARGET: u32 = 0x4;
const LINK_INFO: u32 = 0x8;
/// `NiAVObject` (PC): flags +0x30.
const AV_FLAGS: u32 = 0x30;
/// `NiObjectNET::m_kName` (+8 on PC): the target's name.
const TARGET_NAME: u32 = 0x8;
/// The 16-bit "no link" index (`01096320`).
const INVALID_LINK_INDEX: u32 = 0x0109_6320;
/// `NiInterpolator`'s `IsTransformValueSupported` (vtable +0xB8) and `GuaranteeTimeRange`
/// (+0xC4).
const SLOT_IS_TRANSFORM_VALUE_SUPPORTED: u32 = 0xb8;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
/// The Ni allocator, the base constructor and the base member copy.
const BASE_CONSTRUCTOR: u32 = 0x00a2_f8c0;
const BASE_COPY_MEMBERS: u32 = 0x00a2_f8a0;
/// `NiTimeController`'s flags byte (+8).
const FLAGS: u32 = 0x8;
/// The memory manager (`011f6238`) with its allocate (`00aa3e40`) and free (`00aa4060`); the
/// array/block allocation and free helpers (`00aa1420`, `00aa1070`, `00aa10f0`); the sized
/// deletes (`00aa1460`, `00aa1490`); `memset` (`00ec61c0`); the compiler's vector constructor
/// iterator (`00401050`); `InterlockedIncrement` (`00fdf1c0`); and the `NiTimeController`
/// destructor (`00a6d290`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x00ec_61c0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const TIME_CONTROLLER_DESTRUCTOR: u32 = 0x00a6_d290;
/// `BSBlendTreadTransfInterpolator`'s constructor (`00a42f60`); its destructor is
/// [`tread::destruct`] at `00a42f80`.
const BLEND_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a4_2f60;
/// The interpolator's transform `Update` slot (+0x8c) and its `fCurrLerp` (+0x30), which
/// `Update` reads.
const UPDATE_TRANSFORM_SLOT: u32 = 0x8c;
const BLEND_CURR_LERP: u32 = 0x30;
/// A fresh `NiQuatTransform`: translation (3 words, `011a8400`), rotation (4 words,
/// `011f3704`), scale (`01096b8c`). `NiAVObject`'s local rotation matrix is +0x34 and its
/// translation +0x58.
const FRESH_TRANSLATE: u32 = 0x011a_8400;
const FRESH_ROTATE: u32 = 0x011f_3704;
const FRESH_SCALE: u32 = 0x0109_6b8c;
const AV_LOCAL_ROTATE: u32 = 0x34;
const AV_LOCAL_TRANSLATE: u32 = 0x58;
/// `NiQuaternion::Slerp` (`00a6e330`).
const QUATERNION_SLERP: u32 = 0x00a6_e330;

fn link(e: &Engine, this: u32, index: u32) -> u32 {
    let links = e.mem.u32(this.wrapping_add(LINKS));
    e.mem.u32(links.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a2fac0
/// `BSMultiTargetTreadTransfController::InterpolatorIsCorrectType` (`thiscall`, two stack
/// words, `RET 8`): the interpolator's `IsTransformValueSupported` (vtable +0xB8); `this` and
/// the index are not read.
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _this: Ptr,
    interpolator: Ptr,
    _unused: u32,
) -> bool {
    e.vcall(
        interpolator.addr(),
        SLOT_IS_TRANSFORM_VALUE_SUPPORTED,
        &args![],
    )
    .bool()
}

// Typed from 00a35890
/// `BSMultiTargetTreadTransfController::GetInterpolatorCount`: `usNumInterps`.
pub fn get_interpolator_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(NUM_INTERPS))
}

// Typed from 00a358a0
/// `BSMultiTargetTreadTransfController::GetInterpolator`: the address of blend interpolator
/// `index` (0x34 bytes each).
pub fn get_interpolator(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    let interps = e.mem.u32(this.addr().wrapping_add(BLEND_INTERPS));
    Ptr::new(interps.wrapping_add(u32::from(index) * BLEND_INTERPOLATOR_SIZE))
}

// Typed from 00a358b0
/// `BSMultiTargetTreadTransfController::GuaranteeTimeRange`: both times (each through
/// `FLD`/`FSTP`) passed to `GuaranteeTimeRange` (vtable +0xC4) of every blend interpolator.
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let object = this.addr();
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    let mut index = 0u16;
    while index < e.mem.u16(object.wrapping_add(NUM_INTERPS)) {
        let interps = e.mem.u32(object.wrapping_add(BLEND_INTERPS));
        let interp = interps.wrapping_add(u32::from(index) * BLEND_INTERPOLATOR_SIZE);
        e.vcall(interp, SLOT_GUARANTEE_TIME_RANGE, &args![start, end]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00a35900
/// `BSMultiTargetTreadTransfController::CreateBlendInterpolator` (five stack words, `RET
/// 0x14`): the address of blend interpolator `index`; the other four words are not read.
pub fn create_blend_interpolator(
    e: &mut Engine,
    this: Ptr,
    index: u16,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> Ptr {
    let interps = e.mem.u32(this.addr().wrapping_add(BLEND_INTERPS));
    Ptr::new((u32::from(index) * BLEND_INTERPOLATOR_SIZE).wrapping_add(interps))
}

// Typed from 00a35910
/// The index of the first link whose target is `target`; the 16-bit "no link" value when none
/// is.
pub fn find_link(e: &mut Engine, this: Ptr, target: Ptr) -> u16 {
    let object = this.addr();
    let count = e.mem.u16(object.wrapping_add(NUM_LINKS));
    let mut index = 0u16;
    while index < count {
        let item = link(e, object, u32::from(index));
        if e.mem.u32(item.wrapping_add(LINK_TARGET)) == target.addr() {
            return index;
        }
        index = index.wrapping_add(1);
    }
    e.global::<u16>(INVALID_LINK_INDEX)
}

// Typed from 00a35960
/// `BSMultiTargetTreadTransfController::~BSMultiTargetTreadTransfController` (body): the class's
/// vtable; the blend interpolator array destroyed (its first element's vector deleting
/// destructor, vtable +0, with 3 when it counts any elements, else its block freed); each link
/// freed; the link array freed; then the `NiTimeController` destructor (a tail jump).
pub fn destruct(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, MULTI_TARGET_VTABLE);
    let interps = e.mem.u32(object.wrapping_add(BLEND_INTERPS));
    if interps != 0 {
        if e.mem.u32(interps.wrapping_sub(4)) != 0 {
            e.vcall(interps, 0, &args![3u32]);
        } else {
            e.call(
                MEMORY_MANAGER_FREE,
                &args![MEMORY_MANAGER, interps.wrapping_sub(4)],
            );
        }
    }
    let mut index = 0u16;
    while index < e.mem.u16(object.wrapping_add(NUM_LINKS)) {
        let item = link(e, object, u32::from(index));
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, item]);
        index = index.wrapping_add(1);
    }
    let links = e.mem.u32(object.wrapping_add(LINKS));
    e.call(FREE, &args![links]);
    e.call(TIME_CONTROLLER_DESTRUCTOR, &args![object]);
}

/// The fields a new controller gets after the base constructor: no links, no interpolators.
fn init_controller(e: &mut Engine, object: u32) {
    e.mem.set_u16(object + NUM_INTERPS, 0);
    e.mem.set_u32(object + LINKS, 0);
    e.mem.set_u32(object, MULTI_TARGET_VTABLE);
    e.mem.set_u32(object + BLEND_INTERPS, 0);
    e.mem.set_u16(object + NUM_LINKS, 0);
}

// Typed from 00a359d0
/// The class factory: 0x44 bytes from the Ni allocator, the base constructor (`00a2f8c0`),
/// then no interpolators, no links and the class's vtable. Null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, MULTI_TARGET_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(BASE_CONSTRUCTOR, &args![object]);
    init_controller(e, object);
    Ptr::new(object)
}

// Typed from 00a35a10
/// `BSMultiTargetTreadTransfController::CreateClone`: a new object as the factory makes it,
/// then the base member copy (`00a2f8a0`) into it; when the allocation fails the copy still
/// runs, into address 0, and 0 is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, MULTI_TARGET_SIZE)
    );
    if object == 0 {
        e.call(BASE_COPY_MEMBERS, &args![this, 0u32, cloning]);
        return Ptr::NULL;
    }
    e.call(BASE_CONSTRUCTOR, &args![object]);
    e.mem.set_u16(object + NUM_LINKS, 0);
    e.mem.set_u32(object, MULTI_TARGET_VTABLE);
    e.mem.set_u32(object + BLEND_INTERPS, 0);
    e.mem.set_u16(object + NUM_INTERPS, 0);
    e.mem.set_u32(object + LINKS, 0);
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    Ptr::new(object)
}

/// The byte count of a counted `new[]` of `count` elements of `size` bytes: `count * size` (all
/// ones on overflow) plus the count word (all ones on a carry).
fn array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size).saturating_add(4)
}

// Typed from 00a35a80
/// The controller's array set-up: stores both counts; with no interpolators nothing else.
/// Otherwise a counted array of `interps` blend interpolators (each built by `00a42f60` and
/// counted once), a zeroed array of `links` link pointers, and each link a new zeroed
/// 0xC-byte `LinkAVObj` (null when its allocation fails).
pub fn create_interps_and_links(e: &mut Engine, this: Ptr, interps: u16, links: u16) {
    let object = this.addr();
    e.mem.set_u16(object.wrapping_add(NUM_INTERPS), interps);
    e.mem.set_u16(object.wrapping_add(NUM_LINKS), links);
    if interps == 0 {
        return;
    }
    let count = u32::from(interps);
    // `count` is never 0 here; the compiler's `new[]` still keeps its zero-size branch (a 4-byte
    // block from the memory manager).
    let block = if count == 0 {
        e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 4u32])
            .u32()
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1420,
            crate::crt::ni_file::allocate_kind_2(e, array_bytes(count, BLEND_INTERPOLATOR_SIZE))
        )
    };
    let array = if block != 0 {
        e.mem.set_u32(block, count);
        let array = block.wrapping_add(4);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                array,
                BLEND_INTERPOLATOR_SIZE,
                count,
                BLEND_INTERPOLATOR_CONSTRUCTOR
            ],
        );
        array
    } else {
        0
    };
    e.mem.set_u32(object.wrapping_add(BLEND_INTERPS), array);
    for i in 0..count {
        let interps = e.mem.u32(object.wrapping_add(BLEND_INTERPS));
        let reference_count = interps.wrapping_add(i * BLEND_INTERPOLATOR_SIZE + 4);
        e.call(INTERLOCKED_INCREMENT, &args![reference_count]);
    }
    let link_count = u32::from(links);
    let bytes = link_count * 4;
    let array = e.call(ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(object.wrapping_add(LINKS), array);
    e.call(MEMSET, &args![array, 0u32, bytes]);
    for i in 0..link_count {
        let item = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
            .u32();
        if item != 0 {
            e.mem.set_u32(item, 0);
            e.mem.set_u32(item.wrapping_add(4), 0);
            e.mem.set_u32(item.wrapping_add(8), 0);
        }
        let links = e.mem.u32(object.wrapping_add(LINKS));
        e.mem.set_u32(links.wrapping_add(4 * i), item);
    }
}

// Typed from 00a35b90
/// `BSBlendTreadTransfInterpolator::vector deleting destructor` (emitted in this unit): with bit
/// 1 of `flags`, every element of the counted array at `this` destroyed (last first) and, with
/// bit 0, the block (from its count word) given to the array's sized delete with 0x34,
/// answering the block; otherwise the one object destroyed and, with bit 0, deleted (0x34
/// bytes), answering `this`.
pub fn blend_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    if flags & 2 != 0 {
        let block = object.wrapping_sub(4);
        let count = e.mem.u32(block);
        let mut element = count
            .wrapping_mul(BLEND_INTERPOLATOR_SIZE)
            .wrapping_add(object);
        let mut remaining = count.wrapping_sub(1);
        // The exe's loop takes `remaining` as a signed index: it runs while it is not negative.
        while remaining < 0x8000_0000 {
            element = element.wrapping_sub(BLEND_INTERPOLATOR_SIZE);
            typed_call!(FAMILY, 0x00a4_2f80, tread::destruct(e, Ptr::new(element)));
            remaining = remaining.wrapping_sub(1);
        }
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1490,
                crate::crt::ni_file::free(e, block); words block, BLEND_INTERPOLATOR_SIZE);
        }
        return Ptr::new(block);
    }
    typed_call!(FAMILY, 0x00a4_2f80, tread::destruct(e, Ptr::new(object)));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, object, BLEND_INTERPOLATOR_SIZE)
        );
    }
    this
}

// Typed from 00a35c00
/// `BSMultiTargetTreadTransfController::Update` (`thiscall (NiUpdateData&)`, `RET 4`): only when
/// bit 3 of the flags byte is set. Each blend interpolator is updated (vtable +0x8C with the
/// data's time, no object and one transform local, set fresh once before the loop); for each that
/// answers true, every link with that interpolator's index, a target, and bit 1 of the target's
/// flags set moves its target: the local translation becomes `Start * (1 - lerp) + End * lerp`
/// and the local rotation the matrix of `Slerp(1 - lerp, End, Start)` of the link's two
/// rotations, with `lerp` the interpolator's `fCurrLerp`. Every product, difference and sum is an
/// x87 operation stored as a `float`, in the exe's order.
pub fn update(e: &mut Engine, this: Ptr, data: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(FLAGS)) >> 3) & 1 == 0 {
        return;
    }
    // The frame mirrors the exe's stack: the transform local +0x70, the start rotation +0x50,
    // the end rotation +0x60, the slerped rotation +0x90.
    e.with_stack(0xa0, |e, frame| {
        let frame = frame.addr();
        let transform = frame + 0x70;
        let start_rotate = frame + 0x50;
        let end_rotate = frame + 0x60;
        let slerped = frame + 0x90;
        let scale = x87_quiet_bits(e.mem.u32(FRESH_SCALE));
        e.mem.set_u32(transform + 0x1c, scale);
        for i in 0..3u32 {
            let value = e.mem.u32(FRESH_TRANSLATE + 4 * i);
            e.mem.set_u32(transform + 4 * i, value);
        }
        for i in 0..4u32 {
            let value = e.mem.u32(FRESH_ROTATE + 4 * i);
            e.mem.set_u32(transform + 0xc + 4 * i, value);
        }
        if e.mem.u16(object.wrapping_add(NUM_INTERPS)) == 0 {
            return;
        }
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let interp = e
                .mem
                .u32(object.wrapping_add(BLEND_INTERPS))
                .wrapping_add(offset);
            let time = x87_quiet_bits(e.mem.u32(data.addr()));
            let updated = e
                .vcall(interp, UPDATE_TRANSFORM_SLOT, &args![time, 0u32, transform])
                .bool();
            if updated {
                let interp = e
                    .mem
                    .u32(object.wrapping_add(BLEND_INTERPS))
                    .wrapping_add(offset);
                let lerp_bits = x87_quiet_bits(e.mem.u32(interp.wrapping_add(BLEND_CURR_LERP)));
                let mut link_index = 0u16;
                while link_index < e.mem.u16(object.wrapping_add(NUM_LINKS)) {
                    move_link(
                        e,
                        object,
                        u32::from(link_index),
                        index,
                        lerp_bits,
                        [start_rotate, end_rotate, slerped],
                    );
                    link_index = link_index.wrapping_add(1);
                }
            }
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(BLEND_INTERPOLATOR_SIZE);
            if index >= u32::from(e.mem.u16(object.wrapping_add(NUM_INTERPS))) {
                break;
            }
        }
    });
}

/// One link of [`update`]'s inner loop: `locals` are the start rotation, end rotation and slerp
/// result in the frame.
fn move_link(
    e: &mut Engine,
    object: u32,
    link_index: u32,
    interp_index: u32,
    lerp_bits: u32,
    locals: [u32; 3],
) {
    let [start_rotate, end_rotate, slerped] = locals;
    let item = link(e, object, link_index);
    if interp_index != u32::from(e.mem.u16(item.wrapping_add(LINK_BLEND_INDEX))) {
        return;
    }
    let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
    if target == 0 || (e.mem.u32(target.wrapping_add(AV_FLAGS)) >> 1) & 1 == 0 {
        return;
    }
    let info = e.mem.u32(item.wrapping_add(LINK_INFO));
    let lerp = x87_load32(lerp_bits);
    let start = [0u32, 4, 8].map(|at| e.mem.u32(info.wrapping_add(at)));
    let end = [0u32, 4, 8].map(|at| e.mem.u32(info.wrapping_add(0x20 + at)));
    let end_scaled = end.map(|value| x87_store32(x87_mul(x87_load32(value), lerp)));
    for i in 0..4u32 {
        let value = e.mem.u32(info.wrapping_add(0xc + 4 * i));
        e.mem.set_u32(start_rotate + 4 * i, value);
    }
    let item = link(e, object, link_index);
    let info = e.mem.u32(item.wrapping_add(LINK_INFO));
    for i in 0..4u32 {
        let value = e.mem.u32(info.wrapping_add(0x2c + 4 * i));
        e.mem.set_u32(end_rotate + 4 * i, value);
    }
    let rest_bits = x87_store32(x87_sub(1.0, lerp));
    let rest = x87_load32(rest_bits);
    let start_x = x87_store32(x87_mul(x87_load32(start[0]), rest));
    let start_y = x87_store32(x87_mul(x87_load32(start[1]), rest));
    let start_z = x87_store32(x87_mul(rest, x87_m32(start[2])));
    let sum = [
        x87_store32(x87_add(x87_load32(start_x), x87_m32(end_scaled[0]))),
        x87_store32(x87_add(x87_load32(start_y), x87_m32(end_scaled[1]))),
        x87_store32(x87_add(x87_load32(start_z), x87_m32(end_scaled[2]))),
    ];
    e.call(
        QUATERNION_SLERP,
        &args![slerped, rest_bits, end_rotate, start_rotate],
    );
    let item = link(e, object, link_index);
    let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
    for (i, value) in (0u32..).zip(sum) {
        e.mem.set_u32(
            target.wrapping_add(AV_LOCAL_TRANSLATE).wrapping_add(4 * i),
            value,
        );
    }
    let item = link(e, object, link_index);
    let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
    typed_call!(
        FAMILY,
        0x004f_0180,
        bip::to_rotation(
            e,
            Ptr::new(slerped),
            Ptr::new(target.wrapping_add(AV_LOCAL_ROTATE))
        )
    );
}

// Typed from 00a35e90
/// `BSMultiTargetTreadTransfController::GetInterpolatorID`: the name (`m_kName` +8) of link
/// `index`'s target (the exe reads through a null target).
pub fn get_interpolator_id(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    let item = link(e, this.addr(), u32::from(index));
    let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
    e.mem.u32(target.wrapping_add(TARGET_NAME))
}

/// The inline `strcmp` the exe uses: whether the strings at `a` and `b` are equal (two bytes a
/// step, stopping at the first difference or at the end of `a`).
fn strings_equal(e: &Engine, a: u32, b: u32) -> bool {
    let mut offset = 0u32;
    loop {
        let byte = e.mem.u8(a.wrapping_add(offset));
        if byte != e.mem.u8(b.wrapping_add(offset)) {
            return false;
        }
        if byte == 0 {
            return true;
        }
        let byte = e.mem.u8(a.wrapping_add(offset + 1));
        if byte != e.mem.u8(b.wrapping_add(offset + 1)) {
            return false;
        }
        offset = offset.wrapping_add(2);
        if byte == 0 {
            return true;
        }
    }
}

// Typed from 00a35eb0
/// `BSMultiTargetTreadTransfController::GetInterpolatorIndex` (the name form): the index of the
/// first link whose target's name equals `name` (the link count and array read once); the "no
/// link" value for a null name or when none does.
pub fn get_interpolator_index(e: &mut Engine, this: Ptr, name: Ptr) -> u16 {
    if name.is_null() {
        return e.global::<u16>(INVALID_LINK_INDEX);
    }
    let object = this.addr();
    let count = e.mem.u16(object + NUM_LINKS);
    let mut index = 0u16;
    if index < count {
        let links = e.mem.u32(object + LINKS);
        loop {
            let item = e.mem.u32(links.wrapping_add(u32::from(index) * 4));
            let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
            if target != 0 {
                let target_name = e.mem.u32(target.wrapping_add(TARGET_NAME));
                if strings_equal(e, target_name, name.addr()) {
                    return index;
                }
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    e.global::<u16>(INVALID_LINK_INDEX)
}

// Typed from 00a35f30
/// `BSMultiTargetTreadTransfController::GetInterpolatorIndexFx` (the `NiFixedString` form):
/// the index of the first link whose target's name handle equals `*name`; the loop runs over
/// the interpolator count (`usNumInterps`, read once) though it reads the links. The "no link"
/// value when none does.
pub fn get_interpolator_index_fx(e: &mut Engine, this: Ptr, name: Ptr) -> u16 {
    let object = this.addr();
    let count = e.mem.u16(object + NUM_INTERPS);
    let mut index = 0u16;
    if index < count {
        let links = e.mem.u32(object + LINKS);
        loop {
            let item = e.mem.u32(links.wrapping_add(u32::from(index) * 4));
            let target = e.mem.u32(item.wrapping_add(LINK_TARGET));
            if target != 0 && e.mem.u32(target.wrapping_add(TARGET_NAME)) == e.mem.u32(name.addr())
            {
                return index;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    e.global::<u16>(INVALID_LINK_INDEX)
}

// Typed from 00a35f70
/// Sets link `index`: its target, link info and blend index; a non-null target gets bit 7
/// (0x80) of its flags set.
pub fn set_link(e: &mut Engine, this: Ptr, index: u16, target: Ptr, blend_index: u16, info: Ptr) {
    let object = this.addr();
    let index = u32::from(index);
    let item = link(e, object, index);
    e.mem.set_u32(item + LINK_TARGET, target.addr());
    let item = link(e, object, index);
    e.mem.set_u32(item + LINK_INFO, info.addr());
    let item = link(e, object, index);
    e.mem.set_u16(item + LINK_BLEND_INDEX, blend_index);
    if !target.is_null() {
        let flags = e.mem.u32(target.addr() + AV_FLAGS) | 0x80;
        e.mem.set_u32(target.addr() + AV_FLAGS, flags);
    }
}

// Typed from 00a35fc0
/// Sets link `index`'s target; a non-null target gets bit 7 (0x80) of its flags set.
pub fn set_link_target(e: &mut Engine, this: Ptr, index: u16, target: Ptr) {
    let item = link(e, this.addr(), u32::from(index));
    e.mem.set_u32(item.wrapping_add(LINK_TARGET), target.addr());
    if !target.is_null() {
        let flags = e.mem.u32(target.addr() + AV_FLAGS) | 0x80;
        e.mem.set_u32(target.addr() + AV_FLAGS, flags);
    }
}

// Typed from 00a35fe0
/// Fills the first link without a target (the link count and array read once for the search)
/// with `info`, `blend_index` and `target`, sets bit 7 (0x80) of the target's flags (the exe
/// does not test it for null) and answers the link's index; the "no link" value when every
/// link has a target.
pub fn fill_link(e: &mut Engine, this: Ptr, target: Ptr, blend_index: u16, info: Ptr) -> u16 {
    let object = this.addr();
    let count = e.mem.u16(object.wrapping_add(NUM_LINKS));
    let mut index = 0u16;
    if index < count {
        let links = e.mem.u32(object.wrapping_add(LINKS));
        loop {
            let offset = u32::from(index) * 4;
            let item = e.mem.u32(links.wrapping_add(offset));
            if e.mem.u32(item.wrapping_add(LINK_TARGET)) == 0 {
                e.mem.set_u32(item.wrapping_add(LINK_INFO), info.addr());
                let item = e.mem.u32(e.mem.u32(object + LINKS).wrapping_add(offset));
                e.mem
                    .set_u16(item.wrapping_add(LINK_BLEND_INDEX), blend_index);
                let item = e.mem.u32(e.mem.u32(object + LINKS).wrapping_add(offset));
                e.mem.set_u32(item.wrapping_add(LINK_TARGET), target.addr());
                let flags = e.mem.u32(target.addr().wrapping_add(AV_FLAGS)) | 0x80;
                e.mem.set_u32(target.addr().wrapping_add(AV_FLAGS), flags);
                return index;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    e.global::<u16>(INVALID_LINK_INDEX)
}

// Typed from 00a36050
/// `BSMultiTargetTreadTransfController::scalar deleting destructor`: the destructor
/// ([`destruct`]), then the sized delete of 0x44 bytes when bit 0 of `flags` is set. Answers
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a3_5960, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), MULTI_TARGET_SIZE)
        );
    }
    this
}
