//! The extra data classes of the extra data objects unit's first part (`0040ed00` to `0040f5f0`):
//! the constructors, destructor bodies and scalar deleting destructors of
//! the cell's 3D, Havok world, region list, music type, acoustic space, climate, image space,
//! impact swap, water type, process middle low, canopy shadow mask and seen data, with the
//! `Compare`s that the one-field classes share and the smart pointers the constructors and
//! destructors build and release.
//!
//! The `BSExtraData` base constructor and destructor ([`crate::cell_refs::extra_list`]), the
//! `NiPointer` assignment ([`crate::scene::helpers`]), the smart pointer's constructor
//! ([`crate::animation::queued`]) and its release ([`crate::dispatch::refs`]) are typed calls into
//! their families; `__RTDynamicCast`, `ImpactSwap::Compare` and the impact swap's destructor body
//! are called by address. The exception-unwinding frames the exe has around the allocations are
//! not part of the behaviour and are not translated (as the translations say).

use super::FAMILY;

use crate::cell_refs;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `operator delete` (`00401030`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `BSExtraData`'s base vtable (`01014210`).
const EXTRA_DATA_BASE_VTABLE: u32 = 0x0101_4210;
/// `__RTDynamicCast(object, vfDelta, sourceType, targetType, isReference)` (cdecl, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `ImpactSwap::Compare` (`0058f5c0`) and the impact swap's destructor body (`0058f010`).
const IMPACT_SWAP_COMPARE: u32 = 0x0058_f5c0;
const IMPACT_SWAP_DESTRUCT: u32 = 0x0058_f010;
/// The `BSExtraData` base vtable's RTTI type descriptor and the target types of the `Compare`s.
const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
const EXTRA_CELL_MUSIC_TYPE_TYPE: u32 = 0x0118_3b84;
const EXTRA_CELL_ACOUSTIC_SPACE_TYPE: u32 = 0x0118_3ba8;
const EXTRA_CELL_CLIMATE_TYPE: u32 = 0x0118_3bd0;
const EXTRA_CELL_IMAGE_SPACE_TYPE: u32 = 0x0118_3bf0;
const EXTRA_CELL_IMPACT_SWAP_TYPE: u32 = 0x0118_3c14;
const EXTRA_CELL_WATER_TYPE_TYPE: u32 = 0x0118_3c38;
/// The vtables the constructors and destructor bodies store.
const EXTRA_HAVOK_VTABLE: u32 = 0x0101_421c;
const EXTRA_REGION_LIST_VTABLE: u32 = 0x0101_4228;
const EXTRA_CELL_MUSIC_TYPE_VTABLE: u32 = 0x0101_4234;
const EXTRA_CELL_ACOUSTIC_SPACE_VTABLE: u32 = 0x0101_4240;
const EXTRA_CELL_CLIMATE_VTABLE: u32 = 0x0101_424c;
const EXTRA_CELL_IMAGE_SPACE_VTABLE: u32 = 0x0101_4258;
const EXTRA_CELL_WATER_TYPE_VTABLE: u32 = 0x0101_4270;
const EXTRA_PROCESS_MIDDLE_LOW_VTABLE: u32 = 0x0101_427c;
const EXTRA_SEEN_DATA_VTABLE: u32 = 0x0101_4294;
const EXTRA_CELL_3D_VTABLE: u32 = 0x0101_4204;
const EXTRA_CELL_IMPACT_SWAP_VTABLE: u32 = 0x0101_4264;
const EXTRA_CELL_CANOPY_SHADOW_MASK_VTABLE: u32 = 0x0101_4288;

/// `BSExtraData`'s base constructor (`0040ec80`), done in place as the family does it: the base
/// vtable, the type byte and a null next.
fn base_construct(e: &mut Engine, this: u32, kind: u8) {
    e.mem.set_u32(this, EXTRA_DATA_BASE_VTABLE);
    e.mem.set_u8(this.wrapping_add(4), kind);
    e.mem.set_u32(this.wrapping_add(8), 0);
}

/// `BSExtraData`'s base destructor (`0040ecb0`): the base vtable back.
fn base_destruct(e: &mut Engine, this: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0040_ecb0,
        cell_refs::extra_list::extra_data_drop(e, this)
    );
}

/// A `NiPointer` slot made from null (`00633c90` with 0), done in place: the slot is zero.
fn pointer_init(e: &mut Engine, slot: u32) {
    e.mem.set_u32(slot, 0);
}

/// A `NiPointer` slot assigned null (`0066b0d0` with 0), done in place: what it held is
/// released, then it is zero.
fn pointer_clear(e: &mut Engine, slot: u32) {
    if e.mem.u32(slot) != 0 {
        pointer_release(e, slot);
    }
    e.mem.set_u32(slot, 0);
}

/// The release of a `NiPointer` slot (`0045cec0`), done in place as the family does it: the held
/// object's reference count down (`004019a0`), and at zero its delete through slot 4.
fn pointer_release(e: &mut Engine, slot: u32) {
    let held = e.mem.u32(slot);
    if held != 0 {
        let count = e.mem.u32(held.wrapping_add(4)).wrapping_sub(1);
        e.mem.set_u32(held.wrapping_add(4), count);
        if count == 0 {
            e.vcall(held, 4, &args![]);
        }
    }
}

/// The shape every one-field extra data constructor here has: the base constructor with the type,
/// the class vtable, then the field at +0xc. Returns `this`.
fn construct_one_field(e: &mut Engine, this: u32, kind: u8, vtable: u32, field: u32) -> u32 {
    base_construct(e, this, kind);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this.wrapping_add(0xc), field);
    this
}

/// The cast of `other` from `BSExtraData` to the type at `target`.
fn cast_extra_data(e: &mut Engine, other: u32, target: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![other, 0u32, BS_EXTRA_DATA_TYPE, target, 0u32],
    )
    .u32()
}

/// The `Compare` shape of the one-field cell extra data: true (they differ) when `other` is not
/// of the class, when the base parts differ, or when the words at +0xc differ.
fn compare_one_field(e: &mut Engine, this: u32, other: u32, target: u32) -> bool {
    let cast = cast_extra_data(e, other, target);
    if cast == 0 {
        return true;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0040_f700,
        cell_refs::extra_list::extra_compare(e, this, other)
    ) {
        return true;
    }
    e.mem.u32(cast.wrapping_add(0xc)) != e.mem.u32(this.wrapping_add(0xc))
}

// Typed from 0040ed00
/// `ExtraCell3D` scalar deleting destructor: the destructor body, then `operator delete` when bit
/// 0 of `flags` is set. Returns `this`.
pub fn extra_cell3d_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0040_ed30, fn_0040ed30(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040ee40
/// `ExtraHavok` scalar deleting destructor: the destructor body, then `operator delete` when bit
/// 0 of `flags` is set. Returns `this`.
pub fn extra_havok_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0040_ee70, fn_0040ee70(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040f1e0
/// `ExtraCellImpactSwap` scalar deleting destructor: the destructor body, then `operator delete`
/// when bit 0 of `flags` is set. Returns `this`.
pub fn extra_cell_impact_swap_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0040_f210, fn_0040f210(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040f4d0
/// `ExtraCellCanopyShadowMask` scalar deleting destructor: the destructor body, then
/// `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn extra_cell_canopy_shadow_mask_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0040_f500, fn_0040f500(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040f5c0
/// `ExtraSeenData` scalar deleting destructor: the destructor body, then `operator delete` when
/// bit 0 of `flags` is set. Returns `this`.
pub fn extra_seen_data_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0040_f5f0, fn_0040f5f0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040eda0
/// Constructs an `ExtraHavok` (vtable `0101421c`, type 1): the base constructor, the vtable, the
/// two smart pointer slots +0xc and +0x10 constructed empty, then +0xc assigned the world and
/// +0x10 assigned 0. Returns `this`.
pub fn fn_0040eda0(e: &mut Engine, this: u32, world: u32) -> u32 {
    base_construct(e, this, 1);
    e.mem.set_u32(this, EXTRA_HAVOK_VTABLE);
    pointer_init(e, this.wrapping_add(0xc));
    pointer_init(e, this.wrapping_add(0x10));
    e.call(
        0x0066_b0d0,
        &args![
            Ptr::<u32>::new(this.wrapping_add(0xc)),
            Ptr::<u32>::new(world)
        ],
    );
    e.call(
        0x0066_b0d0,
        &args![Ptr::<u32>::new(this.wrapping_add(0x10)), Ptr::<u32>::NULL],
    );
    this
}

// Typed from 0040ee70
/// `ExtraHavok`'s destructor body: puts back the vtable, assigns 0 to +0x10 and then +0xc,
/// releases the two slots (+0x10 first), then the `BSExtraData` base.
pub fn fn_0040ee70(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, EXTRA_HAVOK_VTABLE);
    pointer_clear(e, this.wrapping_add(0x10));
    pointer_clear(e, this.wrapping_add(0xc));
    pointer_release(e, this.wrapping_add(0x10));
    pointer_release(e, this.wrapping_add(0xc));
    base_destruct(e, this);
}

// Typed from 0040ef00
/// Constructs an `ExtraRegionList` (vtable `01014228`, type 4) holding the list given (+0xc).
pub fn fn_0040ef00(e: &mut Engine, this: u32, list: u32) -> u32 {
    construct_one_field(e, this, 4, EXTRA_REGION_LIST_VTABLE, list)
}

// Typed from 0040ef30
/// Constructs an `ExtraCellMusicType` (vtable `01014234`, type 7) holding the music type given.
pub fn fn_0040ef30(e: &mut Engine, this: u32, music_type: u32) -> u32 {
    construct_one_field(e, this, 7, EXTRA_CELL_MUSIC_TYPE_VTABLE, music_type)
}

// Typed from 0040efd0
/// Constructs an `ExtraCellAcousticSpace` (vtable `01014240`, type 0x81) holding the space given.
pub fn fn_0040efd0(e: &mut Engine, this: u32, space: u32) -> u32 {
    construct_one_field(e, this, 0x81, EXTRA_CELL_ACOUSTIC_SPACE_VTABLE, space)
}

// Typed from 0040f070
/// Constructs an `ExtraCellClimate` (vtable `0101424c`, type 8) holding the climate given.
pub fn fn_0040f070(e: &mut Engine, this: u32, climate: u32) -> u32 {
    construct_one_field(e, this, 8, EXTRA_CELL_CLIMATE_VTABLE, climate)
}

// Typed from 0040f110
/// Constructs an `ExtraCellImageSpace` (vtable `01014258`, type 0x59) holding the image space
/// given.
pub fn fn_0040f110(e: &mut Engine, this: u32, image_space: u32) -> u32 {
    construct_one_field(e, this, 0x59, EXTRA_CELL_IMAGE_SPACE_VTABLE, image_space)
}

// Typed from 0040f370
/// Constructs an `ExtraCellWaterType` (vtable `01014270`, type 3) with no water (+0xc zero).
pub fn fn_0040f370(e: &mut Engine, this: u32) -> u32 {
    construct_one_field(e, this, 3, EXTRA_CELL_WATER_TYPE_VTABLE, 0)
}

// Typed from 0040f410
/// Constructs an `ExtraProcessMiddleLow` (vtable `0101427c`, type 9) with `iRefCount` (+0xc)
/// zero.
pub fn fn_0040f410(e: &mut Engine, this: u32) -> u32 {
    construct_one_field(e, this, 9, EXTRA_PROCESS_MIDDLE_LOW_VTABLE, 0)
}

// Typed from 0040f590
/// Constructs an `ExtraSeenData` (vtable `01014294`, type 5) with no seen data (+0xc zero).
pub fn fn_0040f590(e: &mut Engine, this: u32) -> u32 {
    construct_one_field(e, this, 5, EXTRA_SEEN_DATA_VTABLE, 0)
}

// Typed from 0040f5f0
/// `ExtraSeenData`'s destructor body: puts back the vtable, deletes the seen data (+0xc) when
/// there is one through its virtual slot 0 with 1, then the `BSExtraData` base.
pub fn fn_0040f5f0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, EXTRA_SEEN_DATA_VTABLE);
    let seen = e.mem.u32(this.wrapping_add(0xc));
    if seen != 0 {
        e.vcall(seen, 0, &args![1u32]);
    }
    base_destruct(e, this);
}

// Typed from 0040ed30
/// `ExtraCell3D`'s destructor body: puts back the vtable `01014204`, assigns 0 to +0xc, releases
/// it, then the `BSExtraData` base.
pub fn fn_0040ed30(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, EXTRA_CELL_3D_VTABLE);
    pointer_clear(e, this.wrapping_add(0xc));
    pointer_release(e, this.wrapping_add(0xc));
    base_destruct(e, this);
}

// Typed from 0040ef60
/// `ExtraCellMusicType::Compare`: true when `other` is not one, its base part differs, or its
/// music type (+0xc) differs.
pub fn extra_cell_music_type_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    compare_one_field(e, this, other, EXTRA_CELL_MUSIC_TYPE_TYPE)
}

// Typed from 0040f000
/// `ExtraCellAcousticSpace::Compare`: true when `other` is not one, its base part differs, or its
/// space (+0xc) differs.
pub fn extra_cell_acoustic_space_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    compare_one_field(e, this, other, EXTRA_CELL_ACOUSTIC_SPACE_TYPE)
}

// Typed from 0040f0a0
/// `ExtraCellClimate::Compare`: true when `other` is not one, its base part differs, or its
/// climate (+0xc) differs.
pub fn extra_cell_climate_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    compare_one_field(e, this, other, EXTRA_CELL_CLIMATE_TYPE)
}

// Typed from 0040f140
/// `ExtraCellImageSpace::Compare`: true when `other` is not one, its base part differs, or its
/// image space (+0xc) differs.
pub fn extra_cell_image_space_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    compare_one_field(e, this, other, EXTRA_CELL_IMAGE_SPACE_TYPE)
}

// Typed from 0040f1b0
/// Constructs an `ExtraCellImpactSwap` (vtable `01014264`, type 0x8c) with no swap (+0xc zero).
pub fn fn_0040f1b0(e: &mut Engine, this: u32) -> u32 {
    construct_one_field(e, this, 0x8c, EXTRA_CELL_IMPACT_SWAP_VTABLE, 0)
}

// Typed from 0040f210
/// `ExtraCellImpactSwap`'s destructor body: puts back the vtable, deletes the impact swap at
/// +0xc when there is one (the scalar deleting destructor with 1), then the `BSExtraData` base.
pub fn fn_0040f210(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, EXTRA_CELL_IMPACT_SWAP_VTABLE);
    let swap = e.mem.u32(this.wrapping_add(0xc));
    if swap != 0 {
        typed_call!(FAMILY, 0x0040_f2a0, fn_0040f2a0(e, swap, 1));
    }
    base_destruct(e, this);
}

// Typed from 0040f2a0
/// The impact swap's scalar deleting destructor: its destructor body `0058f010`, then
/// `operator delete` on `this` for bit 0 of `flags`. Returns `this`.
pub fn fn_0040f2a0(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(IMPACT_SWAP_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0040f2d0
/// `ExtraCellImpactSwap::Compare`: true when `other` is not one or its base part differs; with
/// both swaps (+0xc) set, whether `ImpactSwap::Compare` (`0058f5c0`, on `other`'s swap with this
/// one's) says they differ; otherwise true when exactly one is set.
pub fn extra_cell_impact_swap_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_extra_data(e, other, EXTRA_CELL_IMPACT_SWAP_TYPE);
    if cast == 0 {
        return true;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0040_f700,
        cell_refs::extra_list::extra_compare(e, this, other)
    ) {
        return true;
    }
    let theirs = e.mem.u32(cast.wrapping_add(0xc));
    let mine = e.mem.u32(this.wrapping_add(0xc));
    if theirs != 0 && mine != 0 {
        e.call(IMPACT_SWAP_COMPARE, &args![theirs, mine]).bool()
    } else {
        theirs != 0 || mine != 0
    }
}

// Typed from 0040f3a0
/// `ExtraCellWaterType::Compare`: true when `other` is not one, its base part differs, or its
/// water (+0xc) differs.
pub fn extra_cell_water_type_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    compare_one_field(e, this, other, EXTRA_CELL_WATER_TYPE_TYPE)
}

// Typed from 0040f440
/// Constructs an `ExtraCellCanopyShadowMask` (vtable `01014288`, type 0xa): the base
/// constructor, the vtable, the smart pointer slot +0x10 constructed empty, `first` at +0xc, the
/// slot assigned `second`, and +0x18 cleared. Returns `this`.
pub fn fn_0040f440(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    base_construct(e, this, 0xa);
    e.mem.set_u32(this, EXTRA_CELL_CANOPY_SHADOW_MASK_VTABLE);
    pointer_init(e, this.wrapping_add(0x10));
    e.mem.set_u32(this.wrapping_add(0xc), first);
    e.call(
        0x0066_b0d0,
        &args![
            Ptr::<u32>::new(this.wrapping_add(0x10)),
            Ptr::<u32>::new(second)
        ],
    );
    e.mem.set_u32(this.wrapping_add(0x18), 0);
    this
}

// Typed from 0040f500
/// `ExtraCellCanopyShadowMask`'s destructor body: puts back the vtable, clears +0xc, assigns 0
/// to +0x10, clears +0x18, releases +0x10, then the `BSExtraData` base.
pub fn fn_0040f500(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, EXTRA_CELL_CANOPY_SHADOW_MASK_VTABLE);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    pointer_clear(e, this.wrapping_add(0x10));
    e.mem.set_u32(this.wrapping_add(0x18), 0);
    pointer_release(e, this.wrapping_add(0x10));
    base_destruct(e, this);
}
