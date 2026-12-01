//! The particle data's bookkeeping the emission and the modifier walk run every frame: a new
//! particle's slot (`NiPSysData::AddParticle`), the added particles made live
//! (`ResolveAddedParticles`), a particle removed by moving the last one into its place
//! (`NiParticlesData::RemoveParticle`), the geometry data's change mark (`MarkAsChanged`), a strip
//! triangle's corners (`NiTriStripsData::GetTriangleIndices`, which the mesh emitter asks for), and
//! the getters the walks answer in place (`NiPSysData::GetRTTI`, and the "not kept for last" answer
//! `00ee8990` every modifier's slot +0xa0 holds).

use super::{NiPSysData, FAMILY};
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysData::INVALID_PARTICLE`: what `AddParticle` answers when the data is full.
const INVALID_PARTICLE: u16 = 0xffff;
/// The data's `RemoveParticle` (vtable +0xa4, `thiscall`, the index word), `ResolveAddedParticles`
/// (+0xac) and `GetRTTI` (+0x08); a modifier's "keep for last" (+0xa0).
const SLOT_REMOVE_PARTICLE: u32 = 0xa4;
const SLOT_RESOLVE_ADDED: u32 = 0xac;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_KEEP_FOR_LAST: u32 = 0xa0;
/// `NiPSysData`'s `NiRTTI` record.
const DATA_RTTI: u32 = 0x0120_2558;
/// `NiGeometryData::m_usDirtyFlags` (+0x0e) and `m_spAdditionalGeomData` (+0x30), whose slot +0x8c
/// (`GetVBReady`) answers whether its buffers are ready.
const DIRTY_FLAGS: u32 = 0x0e;
const ADDITIONAL_DATA: u32 = 0x30;
const SLOT_VB_READY: u32 = 0x8c;
/// `NiTriStripsData::m_pusStripLengths` (+0x48) and `m_pusStripLists` (+0x4c).
const STRIP_LENGTHS: u32 = 0x48;
const STRIP_LISTS: u32 = 0x4c;
/// `NiParticlesData`'s arrays `RemoveParticle` moves (Xbox PDB names): the vertices (+0x20), normals
/// (+0x24), colours (+0x28), radii (+0x4c), sizes (+0x54), rotations (+0x58), rotation angles
/// (+0x5c), rotation axes (+0x60) and texture indices (+0x64).
const VERTICES: u32 = 0x20;
const NORMALS: u32 = 0x24;
const COLORS: u32 = 0x28;
const RADII: u32 = 0x4c;
const SIZES: u32 = 0x54;
const ROTATIONS: u32 = 0x58;
const ROTATION_ANGLES: u32 = 0x5c;
const ROTATION_AXES: u32 = 0x60;
const TEXTURE_INDICES: u32 = 0x64;

/// A float's bits as the x87 leaves them after `FLD dword` and `FSTP dword`: a signalling NaN gets
/// its quiet bit.
pub(super) fn quiet(bits: u32) -> u32 {
    if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
        bits | 0x0040_0000
    } else {
        bits
    }
}

/// The low half of a word (a 16-bit register of the exe).
#[allow(clippy::cast_possible_truncation)]
pub(super) fn low16(word: u32) -> u16 {
    word as u16
}

/// `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for k in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), word);
    }
}

// Typed from 00c24ea0
/// `NiPSysData::AddParticle` (`thiscall`, no words): with no particles added yet the base becomes
/// the active count, and below the capacity (`m_usVertices`) the added count becomes 1 and the new
/// particle is the base; with some added, while base + added is below the capacity the new particle
/// is base + added and the added count grows. `INVALID_PARTICLE` (0xffff) when there is no room.
pub fn add_particle(e: &mut Engine, this: Ptr<NiPSysData>) -> u16 {
    let added = e.get(this, NiPSysData::m_usNumAddedParticles);
    let capacity = e.get(this, NiPSysData::m_usVertices);
    if added == 0 {
        let active = e.get(this, NiPSysData::m_usActive);
        e.set(this, NiPSysData::m_usAddedParticlesBase, active);
        if active < capacity {
            e.set(this, NiPSysData::m_usNumAddedParticles, 1);
            return active;
        }
        return INVALID_PARTICLE;
    }
    let base = e.get(this, NiPSysData::m_usAddedParticlesBase);
    // `ADD ESI,EDI; CMP ESI,EDI(capacity); JGE`: the sum of the two zero-extended counts, signed.
    if u32::from(base) + u32::from(added) < u32::from(capacity) {
        e.set(
            this,
            NiPSysData::m_usNumAddedParticles,
            added.wrapping_add(1),
        );
        return base.wrapping_add(added);
    }
    INVALID_PARTICLE
}

// Typed from 00c24d20
/// `NiPSysData::ResolveAddedParticles` (`thiscall`, no words). When the active count is below the
/// added particles' base, the active count becomes base + added and the particles from the old
/// active count on are removed (slot +0xa4) while the active count stays above the base and the index
/// below it; stopped before the base, the active count and the base become that index and nothing is
/// added. Otherwise the active count grows by the added count. Then the added count is 0 and the base
/// is the active count.
pub fn resolve_added(e: &mut Engine, this: Ptr<NiPSysData>) {
    let data = this.addr();
    let active = e.get(this, NiPSysData::m_usActive);
    let base = e.get(this, NiPSysData::m_usAddedParticlesBase);
    if active < base {
        let added = e.get(this, NiPSysData::m_usNumAddedParticles);
        e.set(this, NiPSysData::m_usActive, added.wrapping_add(base));
        // `EDI`: the index, compared by its low half; the slot gets the whole register.
        let mut index = u32::from(active);
        while e.get(this, NiPSysData::m_usActive) > e.get(this, NiPSysData::m_usAddedParticlesBase)
        {
            if slot_target(e, data, SLOT_REMOVE_PARTICLE) == 0x00c2_4cc0 {
                typed_call!(
                    FAMILY,
                    0x00c2_4cc0,
                    super::modifiers::remove_particle(e, this, index)
                );
            } else {
                e.vcall(data, SLOT_REMOVE_PARTICLE, &args![index]);
            }
            index = index.wrapping_add(1);
            if low16(index) >= e.get(this, NiPSysData::m_usAddedParticlesBase) {
                break;
            }
        }
        if low16(index) < e.get(this, NiPSysData::m_usAddedParticlesBase) {
            e.set(this, NiPSysData::m_usActive, low16(index));
            e.set(this, NiPSysData::m_usNumAddedParticles, 0);
            e.set(this, NiPSysData::m_usAddedParticlesBase, low16(index));
            return;
        }
    } else {
        let added = e.get(this, NiPSysData::m_usNumAddedParticles);
        e.set(this, NiPSysData::m_usActive, added.wrapping_add(active));
    }
    let active = e.get(this, NiPSysData::m_usActive);
    e.set(this, NiPSysData::m_usNumAddedParticles, 0);
    e.set(this, NiPSysData::m_usAddedParticlesBase, active);
}

// Typed from 00c24e90
/// `NiPSysData::GetRTTI`: the class's `NiRTTI` record.
pub fn data_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(DATA_RTTI)
}

// Typed from 00a964c0
/// `NiParticlesData::RemoveParticle` (`thiscall`, the index word, compared by its low half): unless
/// it is the last active particle, the last one moves into its place in every array the data has
/// (the vertices always; colours, normals, radii, sizes, rotations, rotation angles and axes, and
/// texture indices when present; the radii, sizes and angles through the x87, the rest as words).
/// Then the active count goes down by one.
pub fn particles_remove_particle(e: &mut Engine, this: Ptr<NiPSysData>, index: u32) {
    let data = this.addr();
    let index = low16(index);
    let last = e.get(this, NiPSysData::m_usActive).wrapping_sub(1);
    if index != last {
        let (from, to) = (u32::from(last), u32::from(index));
        let array = |e: &Engine, field: u32| e.mem.u32(data.wrapping_add(field));
        let vertices = array(e, VERTICES);
        copy_words(
            e,
            vertices.wrapping_add(from * 12),
            vertices.wrapping_add(to * 12),
            3,
        );
        // Each array is read when its turn comes, as the exe does.
        for (field, size) in [(COLORS, 16u32), (NORMALS, 12)] {
            let base = array(e, field);
            if base != 0 {
                copy_words(
                    e,
                    base.wrapping_add(from * size),
                    base.wrapping_add(to * size),
                    size / 4,
                );
            }
        }
        for field in [RADII, SIZES] {
            let base = array(e, field);
            if base != 0 {
                let value = quiet(e.mem.u32(base.wrapping_add(4 * from)));
                e.mem.set_u32(base.wrapping_add(4 * to), value);
            }
        }
        let rotations = array(e, ROTATIONS);
        if rotations != 0 {
            copy_words(
                e,
                rotations.wrapping_add(from * 16),
                rotations.wrapping_add(to * 16),
                4,
            );
        }
        let angles = array(e, ROTATION_ANGLES);
        if angles != 0 {
            let value = quiet(e.mem.u32(angles.wrapping_add(4 * from)));
            e.mem.set_u32(angles.wrapping_add(4 * to), value);
        }
        let axes = array(e, ROTATION_AXES);
        if axes != 0 {
            copy_words(
                e,
                axes.wrapping_add(from * 12),
                axes.wrapping_add(to * 12),
                3,
            );
        }
        let indices = array(e, TEXTURE_INDICES);
        if indices != 0 {
            let byte = e.mem.u8(indices.wrapping_add(from));
            e.mem.set_u8(indices.wrapping_add(to), byte);
        }
    }
    // `ADD word [ECX+0x50],0xffff`: the count read again.
    let active = e.get(this, NiPSysData::m_usActive);
    e.set(this, NiPSysData::m_usActive, active.wrapping_sub(1));
}

// Typed from 00a67090
/// `NiGeometryData::MarkAsChanged` (`thiscall`, the flags word): unless the additional data's
/// buffers are ready (its slot +0x8c), the low 12 bits of the flags are or-ed into the dirty flags.
pub fn mark_as_changed(e: &mut Engine, this: Ptr, flags: u32) {
    let data = this.addr();
    let additional = e.mem.u32(data.wrapping_add(ADDITIONAL_DATA));
    if additional != 0 && e.vcall(additional, SLOT_VB_READY, &args![]).bool() {
        return;
    }
    let dirty = e.mem.u16(data.wrapping_add(DIRTY_FLAGS));
    let low = low16(flags & 0xfff);
    e.mem.set_u16(data.wrapping_add(DIRTY_FLAGS), dirty | low);
}

// Typed from 00a75e40
/// `NiTriStripsData::GetTriangleIndices` (`thiscall`, `RET 0x10`: the triangle word and the three
/// corners' `u16` addresses): the strips are walked (a strip of length `L` holds `L - 2` triangles,
/// all counts compared as 16 bits) to the one holding the triangle; its corners are the strip's
/// entries `i`, `i + 1` and `i + 2` from the triangle's place `i` in it, the first two swapped when
/// `i` is odd. No bounds checks, as in the exe.
pub fn strips_triangle_indices(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    let data = this.addr();
    let mut list = e.mem.u32(data.wrapping_add(STRIP_LISTS));
    let lengths = e.mem.u32(data.wrapping_add(STRIP_LENGTHS));
    // `ECX` the triangle (its low half compared, the whole register lowered), `EDX` the strip's
    // entries, `EDI` the strip.
    let mut index = triangle;
    let mut length = u32::from(e.mem.u16(lengths));
    let mut triangles = length.wrapping_sub(2) & 0xffff;
    let mut strip = 0u32;
    while index & 0xffff >= triangles {
        index = index.wrapping_sub(triangles);
        list = list.wrapping_add(length.wrapping_mul(2));
        strip = strip.wrapping_add(1);
        length = u32::from(e.mem.u16(lengths.wrapping_add((strip & 0xffff) * 2)));
        triangles = length.wrapping_sub(2) & 0xffff;
    }
    let at = list.wrapping_add((index & 0xffff) * 2);
    // Read, store, read, store, in the exe's order (`00a75e87`..`00a75ea5`): an odd triangle takes its
    // first two corners the other way round. A `first` inside the strip list shows the order.
    let (to_first, to_second) = if index & 1 != 0 {
        (at.wrapping_add(2), at)
    } else {
        (at, at.wrapping_add(2))
    };
    let a = e.mem.u16(to_first);
    e.mem.set_u16(first.addr(), a);
    let b = e.mem.u16(to_second);
    e.mem.set_u16(second.addr(), b);
    let c = e.mem.u16(at.wrapping_add(4));
    e.mem.set_u16(third.addr(), c);
}

/// The data's `ResolveAddedParticles` (slot +0xac): [`resolve_added`] directly when the slot holds it.
pub(super) fn resolve_added_slot(e: &mut Engine, data: u32) {
    if slot_target(e, data, SLOT_RESOLVE_ADDED) == 0x00c2_4d20 {
        typed_call!(FAMILY, 0x00c2_4d20, resolve_added(e, Ptr::new(data)));
    } else {
        e.vcall(data, SLOT_RESOLVE_ADDED, &args![]);
    }
}

/// A modifier's "keep for last" (slot +0xa0): [`answer_false`] directly when the slot holds it.
pub(super) fn keep_for_last(e: &mut Engine, modifier: u32) -> bool {
    if slot_target(e, modifier, SLOT_KEEP_FOR_LAST) == 0x00ee_8990 {
        typed_call!(FAMILY, 0x00ee_8990, answer_false(e, Ptr::new(modifier)))
    } else {
        e.vcall(modifier, SLOT_KEEP_FOR_LAST, &args![]).bool()
    }
}

/// The data's `GetRTTI` (slot +0x08): [`data_rtti`] directly when the slot holds it.
pub(super) fn data_rtti_slot(e: &mut Engine, data: u32) -> u32 {
    if slot_target(e, data, SLOT_GET_RTTI) == 0x00c2_4e90 {
        typed_call!(FAMILY, 0x00c2_4e90, data_rtti(e, Ptr::new(data))).addr()
    } else {
        e.vcall(data, SLOT_GET_RTTI, &args![]).u32()
    }
}

/// `NiGeometryData::MarkAsChanged` of the data with `flags`, a typed call.
pub(super) fn mark_changed(e: &mut Engine, data: u32, flags: u32) {
    typed_call!(
        FAMILY,
        0x00a6_7090,
        mark_as_changed(e, Ptr::new(data), flags)
    );
}

// Typed from 00ee8990
/// The shared "no" slot body (`XOR AL,AL; RET`, `this` not read): what a particle modifier's slot
/// +0xa0 ("keep this one for last") holds unless the modifier is one the walk keeps for last.
pub fn answer_false(_e: &mut Engine, _this: Ptr) -> bool {
    false
}
