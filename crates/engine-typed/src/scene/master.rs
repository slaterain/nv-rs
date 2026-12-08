//! `BSMasterParticleSystem`'s update (Xbox PDB): a node that owns the emitter objects of the
//! particle systems below it. Its three downward passes first drop the emitters nobody else holds,
//! then run `NiNode`'s pass with the system's own time only while an emitter is left or a child
//! system still has active particles; and the child list those passes ask, refilled from the
//! subtree.
//!
//! Every pass reaches `NiNode`'s pass as a Rust call (the dispatch family's downward and selected
//! passes, this family's rigid pass), and a child system's active count through the draw family's
//! slot answer (`00a923a0` or `00a669e0` when the slot holds it).

use super::{passes, FAMILY};
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The emitter list (`lEmitterObjList`, +0xac: head, tail +0xb0, count +0xb4), the active emitter
/// count and the most kept (`usActiveEmitterObjCount` +0xb8, `usMaxEmitterObj` +0xba, 16 bits),
/// the cursor (`FirstEmitterObjIter`, +0xc0), the child array (`ChildParticles`, +0xcc: its
/// element block +0xd0, its size +0xd6) and the system's time (`fMasterPSysTime`, +0xdc).
const EMITTERS: u32 = 0xac;
const EMITTER_COUNT: u32 = 0xb4;
const ACTIVE: u32 = 0xb8;
const MAXIMUM: u32 = 0xba;
const CURSOR: u32 = 0xc0;
const CHILDREN: u32 = 0xcc;
const CHILDREN_BASE: u32 = 0xd0;
const CHILDREN_SIZE: u32 = 0xd6;
const TIME: u32 = 0xdc;
/// A child system's data (+0xb8) and its words the counts read: the active particles (+0x50, 16
/// bits), the vertices (+8, 16 bits); the child's own word at +0xd0 and its byte at +0xd8.
const CHILD_DATA: u32 = 0xb8;
/// `00c5bfb0` (`thiscall(list, out, cursor)`): the cursor's node taken out of the list, its item
/// stored counted at `out`, the cursor moved on.
const LIST_REMOVE_AT: u32 = 0x00c5_bfb0;
/// `005e03d0` (`thiscall` on the child array): what the list's refill runs on the array first.
const ARRAY_RESET: u32 = 0x005e_03d0;
/// `00c4c8d0` (`thiscall(array, &element)`): an element added.
const ARRAY_ADD: u32 = 0x00c4_c8d0;
/// The `NiRTTI` record `BSPSysMultiTargetEmitterCtlr::GetRTTI` (`00c5cea0`) answers.
const MULTI_TARGET_EMITTER_RTTI: u32 = 0x0120_3340;
/// Vtable slots: `GetRTTI` (+8), `IsNode` (+0xc), `IsParticlesGeom` (+0x30) and the deleting
/// destructor (+4).
const SLOT_RTTI: u32 = 8;
const SLOT_IS_NODE: u32 = 0xc;
const SLOT_IS_PARTICLES: u32 = 0x30;
const SLOT_DELETE: u32 = 4;

/// The child array's element `index`, its block read for each (as the exe's loops do).
#[inline(always)]
fn child_at(e: &Engine, this: u32, index: u32) -> u32 {
    let base = e.mem.u32(this + CHILDREN_BASE);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

/// The child array's size, read once.
#[inline(always)]
fn child_count(e: &Engine, this: u32) -> u32 {
    u32::from(e.mem.u16(this + CHILDREN_SIZE))
}

// Typed from 00c5eb90
/// `BSMasterParticleSystem::ChildHasActiveParticles` (`thiscall(this)`): whether a non-null child
/// of the array (its size read once) has data whose active count (slot 0x90) is above zero.
pub fn child_has_active_particles(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    for index in 0..child_count(e, t) {
        let child = child_at(e, t, index);
        if child != 0 {
            let data = e.mem.u32(child + CHILD_DATA);
            if crate::draw::shapes::vertex_count(e, data) > 0 {
                return true;
            }
        }
    }
    false
}

// Typed from 00c5e080
/// `BSMasterParticleSystem::ClearUnreferencedEmitters` (`thiscall(this)`): the active count from
/// zero; from the cursor (the head when unset, back to the head at the end), at most the list's
/// count of steps: an emitter held only by the list (count 1) or with bit 0 of its flags (+0x30)
/// is taken out (`00c5bfb0`) and released, any other counted, the cursor kept where the count met
/// the most kept. Then that cursor restored, the count the smaller of the two, and a count of zero
/// clears the cursor.
pub fn clear_unreferenced_emitters(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u16(t + ACTIVE, 0);
    if e.mem.u32(t + CURSOR) == 0 {
        let head = e.mem.u32(t + EMITTERS);
        e.mem.set_u32(t + CURSOR, head);
    }
    let mut saved = 0u32;
    let mut steps = e.mem.u32(t + EMITTER_COUNT);
    e.with_stack(4, |e, removed| {
        while e.mem.u32(t + CURSOR) != 0 && steps != 0 {
            steps -= 1;
            let node = e.mem.u32(t + CURSOR);
            let emitter = e.mem.u32(node + 8);
            if e.mem.u32(emitter + 4) == 1 || e.mem.u32(emitter + 0x30) & 1 != 0 {
                e.call(LIST_REMOVE_AT, &args![t + EMITTERS, removed, t + CURSOR]);
                let object = e.mem.u32(removed.addr());
                if object != 0
                    && engine_core::sync_direct::interlocked_decrement(e, object + 4) == 0
                {
                    e.vcall(object, SLOT_DELETE, &args![]);
                }
            } else {
                let count = e.mem.u16(t + ACTIVE);
                if count == e.mem.u16(t + MAXIMUM) {
                    saved = node;
                }
                e.mem.set_u16(t + ACTIVE, count.wrapping_add(1));
                e.mem.set_u32(t + CURSOR, e.mem.u32(node));
            }
            if e.mem.u32(t + CURSOR) == 0 {
                let head = e.mem.u32(t + EMITTERS);
                e.mem.set_u32(t + CURSOR, head);
            }
        }
    });
    if saved != 0 {
        e.mem.set_u32(t + CURSOR, saved);
    }
    let count = e.mem.u16(t + ACTIVE).min(e.mem.u16(t + MAXIMUM));
    e.mem.set_u16(t + ACTIVE, count);
    if count == 0 {
        e.mem.set_u32(t + CURSOR, 0);
    }
}

/// Which `NiNode` pass a master system's pass runs.
#[derive(Clone, Copy)]
enum Pass {
    Downward,
    Selected,
    Rigid,
}

/// The body the three passes share: the emitters cleared, then, with one left or a child with
/// active particles, the time added to the system's own (one float sum, stored), `*time` the
/// system's time for `NiNode`'s pass and put back after (both through `FLD`/`FSTP`: a signalling
/// NaN arrives quiet).
fn master_pass(e: &mut Engine, this: Ptr, time: Ptr, flags: u32, pass: Pass) {
    let (t, d) = (this.addr(), time.addr());
    typed_call!(FAMILY, 0x00c5_e080, clear_unreferenced_emitters(e, this));
    if e.mem.u16(t + ACTIVE) == 0
        && !typed_call!(FAMILY, 0x00c5_eb90, child_has_active_particles(e, this))
    {
        return;
    }
    let own = f32::from_bits(e.mem.u32(t + TIME)) + f32::from_bits(e.mem.u32(d));
    e.mem.set_u32(t + TIME, own.to_bits());
    let saved = engine_core::x87::x87_quiet_bits(e.mem.u32(d));
    e.mem
        .set_u32(d, engine_core::x87::x87_quiet_bits(own.to_bits()));
    match pass {
        Pass::Downward => typed_call!(
            dispatch::FAMILY,
            0x00a5_dd70,
            dispatch::scene::update_downward(e, this.cast(), d, flags)
        ),
        Pass::Selected => typed_call!(
            dispatch::FAMILY,
            0x00a5_ded0,
            dispatch::scene::update_selected_downward(e, this.cast(), d, flags)
        ),
        Pass::Rigid => typed_call!(
            FAMILY,
            0x00a5_e1f0,
            passes::node_update_rigid(e, this.cast(), d, flags)
        ),
    }
    e.mem.set_u32(d, saved);
}

// Typed from 00c5e350
/// `BSMasterParticleSystem::UpdateDownwardPass` (`thiscall(this, time, flags)`, `time` a float's
/// address): [`master_pass`] with `NiNode::UpdateDownwardPass` (`00a5dd70`).
pub fn update_downward(e: &mut Engine, this: Ptr, time: Ptr, flags: u32) {
    master_pass(e, this, time, flags, Pass::Downward);
}

// Typed from 00c5e3d0
/// `BSMasterParticleSystem::UpdateSelectedDownwardPass`: [`master_pass`] with
/// `NiNode::UpdateSelectedDownwardPass` (`00a5ded0`).
pub fn update_selected(e: &mut Engine, this: Ptr, time: Ptr, flags: u32) {
    master_pass(e, this, time, flags, Pass::Selected);
}

// Typed from 00c5e450
/// `BSMasterParticleSystem::UpdateRigidDownwardPass`: [`master_pass`] with
/// `NiNode::UpdateRigidDownwardPass` (`00a5e1f0`).
pub fn update_rigid(e: &mut Engine, this: Ptr, time: Ptr, flags: u32) {
    master_pass(e, this, time, flags, Pass::Rigid);
}

// Typed from 00c5de70
/// `BSMasterParticleSystem::UpdateParticleSystemList` (`thiscall(this)`): `005e03d0` on the child
/// array, then the array refilled from the system's own subtree ([`collect`]).
pub fn update_particle_system_list(e: &mut Engine, this: Ptr) {
    let array = this.addr() + CHILDREN;
    e.call(ARRAY_RESET, &args![array]);
    typed_call!(FAMILY, 0x00c5_e280, collect(e, this, this, Ptr::new(array)));
}

// Typed from 00c5e280
/// `thiscall(this, node, array)`: nothing for a null node; a particle geometry (slot 0x30 non-zero)
/// is added to the array (`00c4c8d0` with a local holding it); any other node's children (`IsNode`,
/// slot 0xc; the count read once, the block for each) are visited in turn.
pub fn collect(e: &mut Engine, this: Ptr, node: Ptr, array: Ptr) {
    let n = node.addr();
    if n == 0 {
        return;
    }
    if e.vcall(n, SLOT_IS_PARTICLES, &[]).u32() != 0 {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), n);
            e.call(ARRAY_ADD, &args![array, local]);
        });
        return;
    }
    let as_node = e.vcall(n, SLOT_IS_NODE, &[]).u32();
    if as_node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(as_node + 0xa6));
    for index in 0..count {
        let base = e.mem.u32(as_node + 0xa0);
        let child = e.mem.u32(base.wrapping_add(4 * index));
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00c5_e280,
                collect(e, this, Ptr::new(child), array)
            );
        }
    }
}

// Typed from 00c5dea0
/// `thiscall(this)`: the byte +0xd8 of each non-null child set (the size read once).
pub fn mark_children(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    for index in 0..child_count(e, t) {
        let child = child_at(e, t, index);
        if child != 0 {
            e.mem.set_u8(child + 0xd8, 1);
        }
    }
}

// Typed from 00c5df00
/// No caller in the exe (Ghidra has no code or data reference to it): native for completeness only.
///
/// `thiscall(this, out)`: six words: the child array's size (word 0), the non-null children's sums
/// of their data's active count (+0x50, word 1) and vertex count (+8, word 2), the active emitter
/// count (word 3), the emitter list's count (word 4) and the sum of the children's words +0xd0
/// (word 5). The sums wrap; the data is read for each count, as the exe does.
pub fn counts(e: &mut Engine, this: Ptr, out: Ptr) {
    let t = this.addr();
    let size = child_count(e, t);
    let (mut active, mut vertices, mut own) = (0u32, 0u32, 0u32);
    for index in 0..size {
        let child = child_at(e, t, index);
        if child != 0 {
            let data = e.mem.u32(child + CHILD_DATA);
            active = active.wrapping_add(u32::from(e.mem.u16(data + 0x50)));
            let data = e.mem.u32(child + CHILD_DATA);
            vertices = vertices.wrapping_add(u32::from(e.mem.u16(data + 8)));
            own = own.wrapping_add(e.mem.u32(child + 0xd0));
        }
    }
    let o = out.addr();
    e.mem.set_u32(o + 4, active);
    e.mem.set_u32(o + 8, vertices);
    e.mem.set_u32(o + 0x14, own);
    e.mem.set_u32(o + 0xc, u32::from(e.mem.u16(t + ACTIVE)));
    e.mem.set_u32(o + 0x10, e.mem.u32(t + EMITTER_COUNT));
    e.mem.set_u32(o, size);
}

// Typed from 00c5e010
/// No caller in the exe (Ghidra has no code or data reference to it): native for completeness only.
///
/// `cdecl(object)`: whether the controller list of `object` (+0xc, next at +0x30) holds a
/// `BSPSysMultiTargetEmitterCtlr` (its `GetRTTI`, slot 8, answers `01203340`).
pub fn has_multi_target_emitter(e: &mut Engine, object: Ptr) -> bool {
    let mut controller = e.mem.u32(object.addr() + 0xc);
    while controller != 0 {
        if e.vcall(controller, SLOT_RTTI, &[]).u32() == MULTI_TARGET_EMITTER_RTTI {
            return true;
        }
        controller = e.mem.u32(controller + 0x30);
    }
    false
}

/// The child array's class `NiTArray<NiParticles*, NiTMallocInterface<..>>` (vtable `010c30b8`) and
/// the system's (`010c2fb4`); the block allocation and free (`00aa1070`, `00aa10f0`, `cdecl`), the
/// memory manager's free (`00aa4060` on `011f6238`), the sized free (`00aa1460`) and `NiNode`'s
/// destructor body (`00a5e930`).
const ARRAY_VTABLE: u32 = 0x010c_30b8;
const MASTER_VTABLE: u32 = 0x010c_2fb4;
const BLOCK_ALLOCATE: u32 = 0x00aa_1070;
const BLOCK_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_FREE: u32 = 0x00aa_4060;

/// The child array's element block (+4), most (+8), size (+0xa), used count (+0xc), growth (+0xe).
const ARRAY_BASE: u32 = 4;
const ARRAY_MAX: u32 = 8;
const ARRAY_SIZE: u32 = 0xa;
const ARRAY_USED: u32 = 0xc;
const ARRAY_GROW: u32 = 0xe;

// Typed from 00c5ec10
/// The child array's constructor (`thiscall(this, max_size, grow_by)`, 16-bit words): the vtable,
/// the most and the growth, the size and used count cleared, and `max_size` elements allocated
/// (`00aa1070`), or none. Answers `this`.
pub fn array_new(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    let a = this.addr();
    e.mem.set_u32(a, ARRAY_VTABLE);
    e.mem.set_u16(a + ARRAY_MAX, max_size);
    e.mem.set_u16(a + ARRAY_GROW, grow_by);
    e.mem.set_u16(a + ARRAY_SIZE, 0);
    e.mem.set_u16(a + ARRAY_USED, 0);
    let block = if max_size > 0 {
        e.call(BLOCK_ALLOCATE, &args![u32::from(max_size) << 2])
            .u32()
    } else {
        0
    };
    e.mem.set_u32(a + ARRAY_BASE, block);
    this
}

// Typed from 00c5eb60
/// No caller in the exe (no code or data reference; the array's vtable holds the deleting destructor
/// `00c5eca0`): native for completeness only.
///
/// The child array's destructor (`thiscall(this)`): the vtable stored, the elements freed
/// (`00aa10f0`).
pub fn array_drop(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    e.mem.set_u32(a, ARRAY_VTABLE);
    let elements = e.mem.u32(a + ARRAY_BASE);
    e.call(BLOCK_FREE, &args![elements]);
}

// Typed from 00c5eca0
/// The child array's deleting destructor (`thiscall(this, flags)`): its destructor's body, then the
/// array freed (the memory manager) with bit 0 of `flags`. Answers `this`.
pub fn array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let a = this.addr();
    e.mem.set_u32(a, ARRAY_VTABLE);
    let elements = e.mem.u32(a + ARRAY_BASE);
    e.call(BLOCK_FREE, &args![elements]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c5db90
/// `BSMasterParticleSystem`'s destructor (`thiscall(this)`): its vtable stored, the cursor cleared,
/// the emitter list emptied (`RemoveAll`, the scene node family's `00e74d40`), the child array's
/// elements nulled (its size read for each), its size and used count cleared, its vtable stored and
/// its elements freed, the list emptied again as its own destructor does, then `NiNode`'s
/// destructor body (`00a5e930`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, MASTER_VTABLE);
    e.mem.set_u32(t + CURSOR, 0);
    let list = Ptr::new(t + EMITTERS);
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, list)
    );
    let array = t + CHILDREN;
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(array + ARRAY_SIZE)) {
        let elements = e.mem.u32(array + ARRAY_BASE);
        e.mem.set_u32(elements.wrapping_add(4 * index), 0);
        index += 1;
    }
    e.mem.set_u16(array + ARRAY_SIZE, 0);
    e.mem.set_u16(array + ARRAY_USED, 0);
    e.mem.set_u32(array, ARRAY_VTABLE);
    let elements = e.mem.u32(array + ARRAY_BASE);
    e.call(BLOCK_FREE, &args![elements]);
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, list)
    );
    typed_call!(FAMILY, 0x00a5_e930, super::node::node_drop(e, this));
}

// Typed from 00c5eb20
/// `BSMasterParticleSystem`'s deleting destructor (`thiscall(this, flags)`): [`destruct`], then the
/// 0xe0 bytes freed (`00aa1460`) with bit 0 of `flags`. Answers `this`.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c5_db90, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xe0u32)
        );
    }
    this
}
