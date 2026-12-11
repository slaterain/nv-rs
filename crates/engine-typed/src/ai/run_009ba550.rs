//! `fallout/ai/run_009ba550`: the Havok constraint construction info classes and the missile
//! projectile: `hkConstraintCinfo` and `hkHingeConstraintCinfo` constructors, destructors and
//! scalar deleting destructors (`009ba550` to `009ba630`); the missile's impact handling
//! (`009ba660`), its save, load, init-load, finish-load and revert slots (`009baaa0` to
//! `009bab70`), its predicate slot (`009baba0`), the impact dispatch (`009babe0`) and the
//! `MuzzleFlash` constructor (`009bacb0`).
//!
//! **Native.** The classes are declared once with [`crate::image!`] (`HkConstraintCinfo`,
//! `MissileProjectile`, `MuzzleFlash`). Calls between these functions are this family's typed
//! calls; the Havok, save-buffer, node and list helpers are other addresses' calls or the leaf
//! family's typed calls, and virtual slots are called through the slot, as the exe calls them.
//! The JIP seam at `0x9bad76` stays where the translation has it.
//!
//! **Threads and floats.** The stick value is a `FLD` copy of a float (quieting a
//! signalling NaN) cached once in a function-local static; the save/load words and the point
//! copies are moved. Main and the AI threads run it alike.

use super::{run_009b7a20, run_009b88e0, run_009baee0, FAMILY};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// Deallocator (cdecl `(block)`).
const FREE: u32 = 0x0040_1030;
/// The `hkConstraintCinfo::SetData`-named function (map name; `this`, pointer): the destructor
/// calls it with null.
const CONSTRAINT_SET_DATA: u32 = 0x00c8_9ac0;
/// `NiPointer` constructor `(this, pointer)` and assignment `(this, pointer)`.
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_SET: u32 = 0x0066_b0d0;

/// `hkConstraintCinfo` vtable (RTTI name confirmed).
const CONSTRAINT_CINFO_VTABLE: u32 = 0x0108_ffb4;
/// `hkHingeConstraintCinfo` vtable (RTTI name confirmed).
const HINGE_CONSTRAINT_CINFO_VTABLE: u32 = 0x0108_ff98;

/// Function-local static float of `009ba660` and its guard word (bit 0 set once initialized).
const STICK_VALUE: u32 = 0x011f_2020;
const STICK_VALUE_GUARD: u32 = 0x011f_2024;
/// Global object whose `00403e20` accessor supplies the static's value.
const STICK_VALUE_SOURCE: u32 = 0x011c_fc8c;
/// Float global stored in `fStickTime`.
const STICK_TIME: u32 = 0x0101_7b78;
/// A global object whose method `007af430` answers with a reference and whose `009c8c40(0)`
/// the impact code calls when that reference is the projectile itself.
const REFERENCE_HOLDER: u32 = 0x011f_2250;
/// A global (`0x011ddf38`) passed to `0042ce10`.
const IMPACT_QUERY_OBJECT: u32 = 0x011d_df38;
/// The process lists object.
const PROCESS_LISTS: u32 = 0x011e_0e80;

/// The stick depth `impact_handling` reads at `0x9BA8AA`: the copy cached once in
/// [`STICK_VALUE`].
fn stick_depth(e: &mut Engine) -> f32 {
    e.global::<f32>(STICK_VALUE)
}

image! {
    /// `hkConstraintCinfo` (Xbox PDB), 0x14 bytes. `hkHingeConstraintCinfo` derives from it
    /// with the same size and fields.
    pub struct HkConstraintCinfo / HkConstraintCinfoImage: 0x14 {
        /// Virtual function table pointer.
        0x00 vfptr: u32,
        /// `pData` (Xbox PDB): `hkpConstraintData*`.
        0x04 pData: Ptr,
        /// `ePriority` (Xbox PDB).
        0x08 ePriority: u32,
        /// `pEntityA` (Xbox PDB): `hkpEntity*`.
        0x0c pEntityA: Ptr,
        /// `pEntityB` (Xbox PDB): `hkpEntity*`.
        0x10 pEntityB: Ptr,
    }

    /// `MissileProjectile` (Xbox PDB), PC offsets. Only the members the functions of this unit
    /// use; the size covers them.
    pub struct MissileProjectile / MissileProjectileImage: 0x15c {
        /// The bytes before the members read here.
        0x00 padding_00: [u8; 0x88],
        /// `ImpactList` (Xbox PDB `BSSimpleList<Projectile::ImpactData *>`, at +0x88 on the
        /// PC): `m_item`, the first `ImpactData*`.
        0x88 ImpactListItem: Ptr,
        /// The bytes up to the impact result.
        0x8c padding_8c: [u8; 0xc4],
        /// The impact result, 4 bytes at +0x150.
        0x150 eImpactResult: u32,
        /// `bWaitingToInitialize3D`.
        0x154 bWaitingToInitialize3D: bool,
        /// The bytes beside it.
        0x155 padding_155: [u8; 3],
        /// `fStickTime`.
        0x158 fStickTime: f32,
    }

    /// `MuzzleFlash` (Xbox PDB), 0x20 bytes; the PC constructor writes the same offsets.
    pub struct MuzzleFlash / MuzzleFlashImage: 0x20 {
        /// `bEnabled` (Xbox PDB).
        0x00 bEnabled: bool,
        /// `bMPSEnabled` (Xbox PDB).
        0x01 bMPSEnabled: bool,
        /// `bUpdateLight` (Xbox PDB).
        0x02 bUpdateLight: bool,
        /// The byte after the flags.
        0x03 padding_03: u8,
        /// `fEnableTimer` (Xbox PDB).
        0x04 fEnableTimer: f32,
        /// `fDurationTimer` (Xbox PDB).
        0x08 fDurationTimer: f32,
        /// `spAVObject` (Xbox PDB): `NiPointer<NiAVObject>`.
        0x0c spAVObject: Ptr,
        /// `spLight` (Xbox PDB): `NiPointer<NiLight>`.
        0x10 spLight: Ptr,
        /// `pProjectile` (Xbox PDB): `BGSProjectile*`.
        0x14 pProjectile: Ptr,
        /// `pWeaponSource` (Xbox PDB): `TESObjectWEAP*`.
        0x18 pWeaponSource: Ptr,
        /// `pParentReference` (Xbox PDB): `TESObjectREFR*`.
        0x1c pParentReference: Ptr,
    }
}

// Typed from 009ba550
/// `hkHingeConstraintCinfo` constructor: the base constructor, then the hinge vtable. Returns
/// `this`.
pub fn hk_hinge_constraint_cinfo_construct(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
) -> Ptr<HkConstraintCinfo> {
    typed_call!(FAMILY, 0x009b_a570, hk_constraint_cinfo_construct(e, this));
    e.set(
        this,
        HkConstraintCinfo::vfptr,
        HINGE_CONSTRAINT_CINFO_VTABLE,
    );
    this
}

// Typed from 009ba570
/// `hkConstraintCinfo` constructor: constructs the base part at +4 (`006815c0`), sets the
/// vtable, `pData` null, `ePriority` 1 and both entities null. Returns `this`.
pub fn hk_constraint_cinfo_construct(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
) -> Ptr<HkConstraintCinfo> {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.addr().wrapping_add(4))
    );
    e.set(this, HkConstraintCinfo::vfptr, CONSTRAINT_CINFO_VTABLE);
    e.set(this, HkConstraintCinfo::pData, Ptr::new(0));
    e.set(this, HkConstraintCinfo::ePriority, 1);
    e.set(this, HkConstraintCinfo::pEntityA, Ptr::new(0));
    e.set(this, HkConstraintCinfo::pEntityB, Ptr::new(0));
    this
}

// Typed from 009ba5c0
/// `hkConstraintCinfo` scalar deleting destructor (vtable slot 0): runs the destructor and
/// frees the block when bit 0 of `flags` is set. Returns `this`.
pub fn hk_constraint_cinfo_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
    flags: u32,
) -> Ptr<HkConstraintCinfo> {
    typed_call!(FAMILY, 0x009b_a5f0, hk_constraint_cinfo_destruct(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 009ba5f0
/// `hkConstraintCinfo` destructor body: restores the base vtable and clears the constraint
/// data (`00c89ac0(this, 0)`).
pub fn hk_constraint_cinfo_destruct(e: &mut Engine, this: Ptr<HkConstraintCinfo>) {
    e.set(this, HkConstraintCinfo::vfptr, CONSTRAINT_CINFO_VTABLE);
    e.call(CONSTRAINT_SET_DATA, &args![this, 0u32]);
}

// Typed from 009ba610
/// `hkHingeConstraintCinfo` destructor: runs the base destructor body.
pub fn hk_hinge_constraint_cinfo_destruct(e: &mut Engine, this: Ptr<HkConstraintCinfo>) {
    typed_call!(FAMILY, 0x009b_a5f0, hk_constraint_cinfo_destruct(e, this));
}

// Typed from 009ba630
/// `hkHingeConstraintCinfo` scalar deleting destructor (vtable slot 0): runs the destructor and
/// frees the block when bit 0 of `flags` is set. Returns `this`.
pub fn hk_hinge_constraint_cinfo_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
    flags: u32,
) -> Ptr<HkConstraintCinfo> {
    typed_call!(
        FAMILY,
        0x009b_a610,
        hk_hinge_constraint_cinfo_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 009ba660
/// The impact handling of a missile that has hit something. Does nothing when virtual slot
/// +0x1D0 answers null, when the list at +0x88 is empty (`008256d0`), or when the first impact
/// has no world object (+0x1C). Otherwise it first sets `fStickTime` from a float global (and
/// releases `011f2250`'s reference when it is this projectile), then, depending on the
/// impact's target, either calls `009b8c90` (target missing, type 0x13, or a collidee for
/// which virtual slot +0x100 answers true), or places the projectile on the impact: marks
/// flags (`005de0a0(4, 1)`), calls virtual slot +0x2A4, clears a flag word on the colliding
/// object, repositions the reference (unless `0042ce10` is true), syncs the 3D
/// (`009bf470(0, 0)`), updates the 3D object's world position and sets its motion (5 when
/// `00517630` of the target is 5, otherwise 4, with the follow-offset transform at +0x94
/// recomputed), and finally sets the motion of the object returned by virtual slot +0x9C.
pub fn impact_handling(e: &mut Engine, this: Ptr<MissileProjectile>) {
    let this_addr = this.addr();
    if e.global::<u32>(STICK_VALUE_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(STICK_VALUE_GUARD);
        e.set_global(STICK_VALUE_GUARD, guard | 1);
        let source = e.call(0x0040_3e20, &args![STICK_VALUE_SOURCE]).u32();
        let value = x87_quiet(e.mem.f32(source));
        e.set_global(STICK_VALUE, value);
    }
    let query_object = e.global::<u32>(IMPACT_QUERY_OBJECT);
    let skip_reposition = e.call(0x0042_ce10, &args![query_object]).bool();
    if e.vcall(this_addr, 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let list = this_addr.wrapping_add(0x88);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, REFERENCE_HOLDER)
    ) == this_addr
    {
        e.call(0x009c_8c40, &args![REFERENCE_HOLDER, 0u32]);
    }
    let stick_time = x87_quiet(e.global::<f32>(STICK_TIME));
    e.set(this, MissileProjectile::fStickTime, stick_time);

    let list_head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    let impact = e.mem.u32(list_head);
    if impact == 0 || e.mem.u32(impact.wrapping_add(0x1c)) == 0 {
        return;
    }
    let object_3d = e.vcall(this_addr, 0x1d0, &args![]).u32();
    let world_object = e.mem.u32(impact.wrapping_add(0x1c));
    let collidable = e.call(0x0046_0140, &args![world_object]).u32();
    let target_node = e.call(0x004b_5820, &args![collidable]).u32();
    let target = e.call(0x004b_5a80, &args![world_object]).u32();
    let target_type = if target == 0 {
        0
    } else {
        e.with_stack(4, |e, out| {
            let info = e.call(0x0043_b4f0, &args![target, out]).u32();
            e.call(0x0043_b4d0, &args![info]).u32()
        })
    };
    let collidee = e.mem.u32(impact);
    if target == 0
        || target_type == 0x13
        || (collidee != 0 && e.vcall(collidee, 0x100, &args![]).bool())
    {
        typed_call!(FAMILY, 0x009b_8c90, run_009b88e0::bounce(e, this.cast()));
        return;
    }

    e.call(0x005d_e0a0, &args![this, 4u32, 1u32]);
    e.vcall(this_addr, 0x2a4, &args![]);
    let collision_object = e.call(0x004b_5260, &args![object_3d]).u32();
    let body = if collision_object == 0 {
        0
    } else {
        e.call(0x006f_a820, &args![collision_object]).u32()
    };
    if body != 0 {
        e.with_stack(4, |e, filter| {
            e.call(0x0043_b4f0, &args![body, filter]);
            e.call(0x004a_39f0, &args![filter, 0xfu32]);
            let value = e.mem.u32(filter.addr());
            e.call(0x0062_6cb0, &args![body, value]);
        });
    }
    if !skip_reposition {
        let static_value = x87_quiet(stick_depth(e));
        e.with_stack(12, |e, first| {
            e.with_stack(12, |e, second| {
                e.with_stack(12, |e, offset| {
                    let hit = e.call(0x009b_7010, &args![this, first]).u32();
                    let direction = e.call(0x0045_bb20, &args![hit, second, static_value]);
                    let location = e.call(
                        0x0043_9e90,
                        &args![impact.wrapping_add(4), offset, direction.u32()],
                    );
                    e.call(0x0057_5830, &args![this, location.u32()]);
                });
            });
        });
    }
    e.call(0x009b_f470, &args![this, 0u32, 0u32]);
    e.call(0x00c6_9f50, &args![object_3d, 1u32, 1u32]);
    e.with_stack(12, |e, update| {
        e.call(0x0043_d410, &args![update, 0.0f32, 0u32, 0u32]);
        e.call(0x00a5_9c60, &args![object_3d, update]);
    });
    if e.call(0x0051_7630, &args![target]).u32() == 5 {
        e.call(0x00c6_a350, &args![object_3d, 5u32, 1u32, 0u32, 1u32]);
    } else {
        e.call(0x00c6_a350, &args![object_3d, 4u32, 1u32, 0u32, 1u32]);
        if !e.call(0x0044_4d00, &args![this, 0x80u32]).bool() {
            e.call(0x005d_e0a0, &args![this, 0x80u32, 1u32]);
            let holder = e.call(0x0046_10f0, &args![PROCESS_LISTS]).u32();
            if holder != 0 {
                e.with_stack(4, |e, reference| {
                    e.mem.set_u32(reference.addr(), this_addr);
                    e.call(0x005a_e3d0, &args![holder, reference]);
                });
            }
        }
        e.call(0x0062_8f30, &args![target, 0x100u32, 1u32]);
        if !skip_reposition && target_node != 0 {
            follow_offset_transform(e, this_addr, target_node, object_3d);
        }
    }
    let moved = if object_3d == 0 {
        0
    } else {
        let argument = typed_call!(FAMILY, 0x009b_7cb0, run_009b7a20::global_key(e));
        e.vcall(object_3d, 0x9c, &args![argument]).u32()
    };
    if moved != 0 {
        e.call(0x00c6_a350, &args![moved, 1u32, 1u32, 1u32, 1u32]);
    }
}

/// `impact_handling`'s follow-offset step: the inverse of the target node's transform
/// (`00461130`, `004b4880`) multiplied with the 3D object's transform (`0062c250`), copied
/// (13 words) to `kFollowOffset` at +0x94.
fn follow_offset_transform(e: &mut Engine, this: u32, target_node: u32, object_3d: u32) {
    e.with_stack(0x34, |e, inverse| {
        e.call(0x0047_6a80, &args![inverse]);
        let node_transform = e.call(0x0046_1130, &args![target_node]).u32();
        e.call(0x004b_4880, &args![node_transform, inverse]);
        let object_transform = e.call(0x0046_1130, &args![object_3d]).u32();
        e.with_stack(0x34, |e, product| {
            let result = e.call(0x0062_c250, &args![inverse, product, object_transform]);
            let result = result.u32();
            for word in 0..13 {
                let value = e.mem.u32(result.wrapping_add(4 * word));
                e.mem
                    .set_u32(this.wrapping_add(0x94).wrapping_add(4 * word), value);
            }
        });
    });
}

// Typed from 009baaa0
/// `MissileProjectile::SaveGame` (vtable slot +0x54): the base save (`009c4ff0`), then the
/// 4-byte word at +0x150 written to the buffer (`00865e50(buffer, this + 0x150, 4, 0)`).
pub fn missile_projectile_save_game(e: &mut Engine, this: Ptr<MissileProjectile>, buffer: Ptr) {
    e.call(0x009c_4ff0, &args![this, buffer]);
    e.call(
        0x0086_5e50,
        &args![buffer, this.addr().wrapping_add(0x150), 4u32, 0u32],
    );
}

// Typed from 009baad0
/// `MissileProjectile::LoadGame` (vtable slot +0x5C): the base load (`009c52f0`), then 4 bytes
/// read from the buffer into +0x150 (`00864980(buffer, this + 0x150, 4)`).
pub fn missile_projectile_load_game(e: &mut Engine, this: Ptr<MissileProjectile>, buffer: Ptr) {
    e.call(0x009c_52f0, &args![this, buffer]);
    e.call(
        0x0086_4980,
        &args![buffer, this.addr().wrapping_add(0x150), 4u32],
    );
}

// Typed from 009bab00
/// `MissileProjectile::InitLoadGame` (vtable slot +0x64): forwards to the base
/// implementation `009c5740`.
pub fn missile_projectile_init_load_game(
    e: &mut Engine,
    this: Ptr<MissileProjectile>,
    argument: u32,
) {
    e.call(0x009c_5740, &args![this, argument]);
}

// Typed from 009bab20
/// `MissileProjectile::FinishLoadGame` (vtable slot +0x84): the base implementation
/// (`009c5870`), then, when virtual slot +0x1D0 answers nonzero, the impact handling
/// `009babe0`; otherwise `bWaitingToInitialize3D` is set.
pub fn missile_projectile_finish_load_game(
    e: &mut Engine,
    this: Ptr<MissileProjectile>,
    argument: u32,
) {
    e.call(0x009c_5870, &args![this, argument]);
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() == 0 {
        e.set(this, MissileProjectile::bWaitingToInitialize3D, true);
    } else {
        typed_call!(FAMILY, 0x009b_abe0, impact_dispatch(e, this));
    }
}

// Typed from 009bab70
/// `MissileProjectile::Revert` (vtable slot +0x70): the base implementation (`009c58e0`),
/// then the word at +0x150 is cleared.
pub fn missile_projectile_revert(e: &mut Engine, this: Ptr<MissileProjectile>, argument: u32) {
    e.call(0x009c_58e0, &args![this, argument]);
    e.set(this, MissileProjectile::eImpactResult, 0);
}

// Typed from 009baba0
/// True when the word at +0x150 is 4 or `00978f10` answers true (vtable slot +0x324; the
/// Xbox PDB name at that slot is not confirmed on the PC).
pub fn missile_predicate(e: &mut Engine, this: Ptr<MissileProjectile>) -> bool {
    e.get(this, MissileProjectile::eImpactResult) == 4 || e.call(0x0097_8f10, &args![this]).bool()
}

// Typed from 009babe0
/// When the word at +0x150 is 3 or 4: finds the impact item (the first item of the list at
/// +0x88, or for 4 the item of its second node, null when there is none) and, when its
/// collidee answers true to virtual slot +0x100, calls `009b90b0`. Then, when the word is 4,
/// runs the impact handling `009ba660`.
pub fn impact_dispatch(e: &mut Engine, this: Ptr<MissileProjectile>) {
    let state = e.get(this, MissileProjectile::eImpactResult);
    if state == 4 || state == 3 {
        let list = this.addr().wrapping_add(0x88);
        let list_head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let mut impact = e.mem.u32(list_head);
        if e.get(this, MissileProjectile::eImpactResult) == 4 {
            impact = if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
                let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
                let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, next));
                e.mem.u32(node)
            } else {
                0
            };
        }
        if impact != 0 {
            let collidee = e.mem.u32(impact);
            if collidee != 0 && e.vcall(collidee, 0x100, &args![]).bool() {
                typed_call!(FAMILY, 0x009b_90b0, run_009b88e0::cut_limb(e, this.cast()));
            }
        }
    }
    if e.get(this, MissileProjectile::eImpactResult) == 4 {
        typed_call!(FAMILY, 0x009b_a660, impact_handling(e, this));
    }
}

// Typed from 009bacb0
/// `MuzzleFlash` constructor: both `NiPointer`s (+0xC, +0x10) constructed and cleared,
/// `pProjectile` and `pWeaponSource` read from `source` (`004181e0`, `00476c90`) when it is
/// nonzero, `pParentReference`, the three flag bytes and `fEnableTimer` cleared,
/// `fDurationTimer` taken from `00507e10` of `pProjectile`, then `009baf50(parent_reference)`.
/// Returns `this`.
pub fn muzzle_flash_construct(
    e: &mut Engine,
    this: Ptr<MuzzleFlash>,
    source: u32,
    parent_reference: u32,
) -> Ptr<MuzzleFlash> {
    e.call(
        NI_POINTER_CONSTRUCT,
        &args![this.addr().wrapping_add(0xc), 0u32],
    );
    e.call(
        NI_POINTER_CONSTRUCT,
        &args![this.addr().wrapping_add(0x10), 0u32],
    );
    e.call(NI_POINTER_SET, &args![this.addr().wrapping_add(0xc), 0u32]);
    e.call(NI_POINTER_SET, &args![this.addr().wrapping_add(0x10), 0u32]);
    let projectile = if source == 0 {
        0
    } else {
        e.call(0x0041_81e0, &args![source]).u32()
    };
    e.set(this, MuzzleFlash::pProjectile, Ptr::new(projectile));
    let weapon = if source == 0 {
        0
    } else {
        e.call(0x0047_6c90, &args![source]).u32()
    };
    e.set(this, MuzzleFlash::pWeaponSource, Ptr::new(weapon));
    e.set(
        this,
        MuzzleFlash::pParentReference,
        Ptr::new(parent_reference),
    );
    e.set(this, MuzzleFlash::bEnabled, false);
    e.set(this, MuzzleFlash::bMPSEnabled, false);
    e.set(this, MuzzleFlash::bUpdateLight, false);
    // JIP's seam at the third flag byte's clear (`0x9BAD76`; words: `this`): answered, the
    // byte after the three flags (JIP's "fired by `FireWeaponEx`" mark) is cleared too, as
    // JIP's rewrite of that store clears the whole first word.
    if e.site(0x009b_ad76, &[this.addr()]).is_some() {
        e.mem.set_u8(this.addr().wrapping_add(3), 0);
    }
    e.set(this, MuzzleFlash::fEnableTimer, 0.0);
    let projectile = e.get(this, MuzzleFlash::pProjectile);
    let duration = e.call(0x0050_7e10, &args![projectile]).f32();
    e.set(this, MuzzleFlash::fDurationTimer, duration);
    typed_call!(
        FAMILY,
        0x009b_af50,
        run_009baee0::refresh_model(e, this.cast(), parent_reference)
    );
    this
}
