//! `BSMultiTargetTreadTransfController`: a controller driving several blend tread
//! interpolators, one per target.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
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
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const BASE_CONSTRUCTOR: u32 = 0x00a2_f8c0;
const BASE_COPY_MEMBERS: u32 = 0x00a2_f8a0;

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
    let object = e.call(NI_ALLOCATE, &args![MULTI_TARGET_SIZE]).u32();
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
    let object = e.call(NI_ALLOCATE, &args![MULTI_TARGET_SIZE]).u32();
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
