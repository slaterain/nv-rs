//! The scene graph's property passes: `NiAVObject::UpdateProperties` (`00a5a040`) and its attach
//! form (`00a5a430`), the downward pass of a plain object and of a node (`00a5a140`, `00a5db60`),
//! a node's upward pass (`00a5e3a0`) and the local properties' push (`00a5a170`), with the property
//! state they hand down: `NiPropertyState`'s constructor, `Reset`, assignment, copy and destructor
//! (`00a89ab0`, `00a89960`, `00a89900`, `00a89810`, `00a89890`).
//!
//! A pass runs when a property is added, removed or attached (an equipped item, a decal, a fade);
//! the state is seven counted pointers, one per property type. The lock is the game's property lock
//! at `011f42a0` (`0040fbf0`, the dispatch family's), given back in place as the exe inlines it. The
//! memory manager's allocate and free stay calls by address (`overridable.tsv`). A child's downward
//! pass (slot +0xb0) is a Rust call when the slot holds `NiNode`'s or `NiAVObject`'s body.

use super::FAMILY;
use crate::dispatch::layout::LightLock;
use crate::cell_refs::scenegraph::kind_of_property;
use crate::{dispatch, scene, slot_target};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, typed_call, Engine};

/// The property lock (`011f42a0`: its owner word, then its count).
const PROPERTY_LOCK: u32 = 0x011f_42a0;
const PROPERTY_LOCK_COUNT: u32 = 0x011f_42a4;
/// The memory manager (`011f6238`) and its `Allocate` and `Deallocate` (`overridable.tsv`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// `NiPropertyState`'s size and its seven pointers (`m_aspProps`).
const STATE_SIZE: u32 = 0x1c;
const STATE_SLOTS: u32 = 7;
/// The default properties `Reset` puts in the first six slots (their `_SDMInit`s' globals).
const DEFAULT_PROPERTIES: [u32; 6] = [
    0x011f_4410,
    0x011f_5d28,
    0x011f_4a64,
    0x011f_5ae8,
    0x011f_4a14,
    0x011f_49ac,
];
/// An object's parent (+0x18), property list head (+0x24) and count (+0x2c), flags (+0x30).
const PARENT: u32 = 0x18;
const PROPERTY_HEAD: u32 = 0x24;
const PROPERTY_COUNT: u32 = 0x2c;
const FLAGS: u32 = 0x30;
/// Flag bit 18: a property has a controller.
const FLAG_PROPERTY_CONTROLLER: u32 = 0x0004_0000;
/// A property's controllers (+0xc).
const PROPERTY_CONTROLLERS: u32 = 0xc;
/// A node's child array: the element block (+0xa0) and the used size (+0xa6).
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// Slots: an object's `UpdatePropertiesDownward` (+0xb0).
const SLOT_PROPERTIES_DOWNWARD: u32 = 0xb0;

/// One more reference to `object` (its count at +4).
fn add_ref(e: &mut Engine, object: u32) {
    interlocked_increment(e, object.wrapping_add(4));
}

/// One reference fewer to `object`; at zero its `DeleteThis` (slot +4).
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// The property lock taken (`0040fbf0`).
fn lock(e: &mut Engine) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::<LightLock>::new(PROPERTY_LOCK), 0u32)
    );
}

/// The property lock given back as the exe inlines it: the count down, the owner cleared at zero.
fn unlock(e: &mut Engine) {
    let count = e.mem.u32(PROPERTY_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(PROPERTY_LOCK_COUNT, count);
    if count == 0 {
        e.mem.set_u32(PROPERTY_LOCK, 0);
    }
}

/// A new property state from the memory manager, constructed; 0 when it gives none.
fn new_state(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, STATE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00a8_9ab0, state_new(e, Ptr::new(block))).addr()
}

/// A property state destroyed and given back to the memory manager.
fn free_state(e: &mut Engine, state: u32) {
    typed_call!(FAMILY, 0x00a8_9890, state_drop(e, Ptr::new(state)));
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, state]);
}

/// `object`'s `UpdatePropertiesDownward` (slot +0xb0) with `state`.
fn properties_downward(e: &mut Engine, object: u32, state: u32) {
    match slot_target(e, object, SLOT_PROPERTIES_DOWNWARD) {
        0x00a5_db60 => typed_call!(
            FAMILY,
            0x00a5_db60,
            node_properties_downward(e, Ptr::new(object), state)
        ),
        0x00a5_a140 => typed_call!(
            FAMILY,
            0x00a5_a140,
            object_properties_downward(e, Ptr::new(object), state)
        ),
        _ => {
            e.vcall(object, SLOT_PROPERTIES_DOWNWARD, &args![state]);
        }
    }
}

/// The node's children, each non-null one in order, the used size and the block read again for each
/// (as the exe's loops do).
fn each_child(e: &mut Engine, node: u32, visit: &mut dyn FnMut(&mut Engine, u32)) {
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + CHILDREN_SIZE)) {
        let base = e.mem.u32(node + CHILDREN_BASE);
        let child = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            visit(e, child);
        }
        index += 1;
    }
}

// Typed from 00a5a040
/// `NiAVObject::UpdateProperties` (`thiscall(this)`): under the property lock, a state from the
/// parent's `UpdatePropertiesUpward` (`00a5e3a0`), or a new one without a parent, handed to the
/// object's own downward pass (slot +0xb0), then destroyed and freed.
pub fn update_properties(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        lock(e);
        let parent = e.mem.u32(t + PARENT);
        if parent != 0 {
            typed_call!(
                FAMILY,
                0x00a5_e3a0,
                node_properties_upward(e, Ptr::new(parent), slot)
            );
        } else {
            let state = new_state(e);
            e.mem.set_u32(slot, state);
        }
        let state = e.mem.u32(slot);
        properties_downward(e, t, state);
        let state = e.mem.u32(slot);
        if state != 0 {
            free_state(e, state);
        }
        unlock(e);
    });
}

// Typed from 00a5a430
/// `NiAVObject::PreAttachUpdateProperties` (`thiscall(this, parent)`): the parent set for the
/// duration of `UpdateProperties` (`00a5a040`), then cleared.
pub fn pre_attach_update_properties(e: &mut Engine, this: Ptr, parent: Ptr) {
    e.mem.set_u32(this.addr() + PARENT, parent.addr());
    typed_call!(FAMILY, 0x00a5_a040, update_properties(e, this));
    e.mem.set_u32(this.addr() + PARENT, 0);
}

// Typed from 00a5a140
/// `NiAVObject::UpdatePropertiesDownward` (`thiscall(this, state)`): flag bit 18 set when a
/// property of the list has a controller, cleared otherwise. The state is not read.
pub fn object_properties_downward(e: &mut Engine, this: Ptr, _state: u32) {
    let t = this.addr();
    let flags = e.mem.u32(t + FLAGS);
    let mut item = e.mem.u32(t + PROPERTY_HEAD);
    let mut controlled = false;
    while item != 0 {
        let property = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if property != 0 && e.mem.u32(property + PROPERTY_CONTROLLERS) != 0 {
            controlled = true;
            break;
        }
    }
    let flags = if controlled {
        flags | FLAG_PROPERTY_CONTROLLER
    } else {
        flags & !FLAG_PROPERTY_CONTROLLER
    };
    e.mem.set_u32(t + FLAGS, flags);
}

// Typed from 00a5a170
/// `NiAVObject::PushLocalProperties` (`thiscall(this, parent_state, copy, result)`): without
/// properties the parent's state goes to `result`. Otherwise, under the property lock, a copy of
/// it (`00a89810` on a new block) when `copy` is set, else the parent's state itself, gets each
/// property whose `Type` (slot +0x8c, asked twice) is below 8 in its slot (a counted pointer, the
/// old one released), and goes to `result`. Answers `result`.
pub fn push_local_properties(
    e: &mut Engine,
    this: Ptr,
    parent_state: Ptr,
    copy: bool,
    result: Ptr,
) -> Ptr {
    let t = this.addr();
    if e.mem.u32(t + PROPERTY_COUNT) == 0 {
        e.mem.set_u32(result.addr(), parent_state.addr());
        return result;
    }
    lock(e);
    let state = if copy {
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, STATE_SIZE]).u32();
        if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00a8_9810,
                state_copy(e, Ptr::new(block), parent_state)
            )
            .addr()
        }
    } else {
        parent_state.addr()
    };
    let mut item = e.mem.u32(t + PROPERTY_HEAD);
    while item != 0 {
        let property = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        // The kind (slot +0x8c) asked twice, as the exe does: a property class's constant body is
        // answered in place (`crate::cell_refs::scenegraph::kind_of_property`).
        if property == 0 || kind_of_property(e, property) as i32 > 7 {
            continue;
        }
        let kind = kind_of_property(e, property);
        let slot = state.wrapping_add(kind.wrapping_mul(4));
        let old = e.mem.u32(slot);
        if old != property {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(slot, property);
            add_ref(e, property);
        }
    }
    unlock(e);
    e.mem.set_u32(result.addr(), state);
    result
}

// Typed from 00a5db60
/// `NiNode::UpdatePropertiesDownward` (`thiscall(this, parent_state)`): `NiAVObject`'s pass
/// (`00a5a140`), then the node's own state (`00a5a170` with a copy, into a local cleared first)
/// handed to each child's downward pass (slot +0xb0); a state the node made (not the parent's, not
/// null) is destroyed and freed.
pub fn node_properties_downward(e: &mut Engine, this: Ptr, parent_state: u32) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00a5_a140,
        object_properties_downward(e, this, parent_state)
    );
    let state = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, 0);
        typed_call!(
            FAMILY,
            0x00a5_a170,
            push_local_properties(e, this, Ptr::new(parent_state), true, Ptr::new(slot))
        );
        each_child(e, t, &mut |e, child| {
            let state = e.mem.u32(slot);
            properties_downward(e, child, state);
        });
        e.mem.u32(slot)
    });
    if state != parent_state && state != 0 {
        free_state(e, state);
    }
}

// Typed from 00a5e3a0
/// `NiNode::UpdatePropertiesUpward` (`thiscall(this, out)`): flag bit 18 from
/// `HasPropertyController` (`00a5a110`); the parent's state from the parent's own upward pass
/// (into a local cleared first), or a new one without a parent; `PushLocalProperties` (`00a5a170`,
/// no copy) fills `out` from it, and the parent's state is destroyed and freed when it is not the
/// answer and not null.
pub fn node_properties_upward(e: &mut Engine, this: Ptr, out: u32) {
    let t = this.addr();
    let parent_state = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, 0);
        let controlled = typed_call!(
            FAMILY,
            0x00a5_a110,
            scene::passes::has_property_controller(e, this.cast())
        );
        let flags = e.mem.u32(t + FLAGS);
        let flags = if controlled {
            flags | FLAG_PROPERTY_CONTROLLER
        } else {
            flags & !FLAG_PROPERTY_CONTROLLER
        };
        e.mem.set_u32(t + FLAGS, flags);
        let parent = e.mem.u32(t + PARENT);
        if parent != 0 {
            typed_call!(
                FAMILY,
                0x00a5_e3a0,
                node_properties_upward(e, Ptr::new(parent), slot)
            );
        } else {
            let state = new_state(e);
            e.mem.set_u32(slot, state);
        }
        e.mem.u32(slot)
    });
    typed_call!(
        FAMILY,
        0x00a5_a170,
        push_local_properties(e, this, Ptr::new(parent_state), false, Ptr::new(out))
    );
    let answer = e.mem.u32(out);
    if answer != parent_state && parent_state != 0 {
        free_state(e, parent_state);
    }
}

// Typed from 00a89ab0
/// `NiPropertyState::NiPropertyState` (`thiscall(this)`): the seven pointers cleared, then `Reset`
/// (`00a89960`). Answers `this`.
pub fn state_new(e: &mut Engine, this: Ptr) -> Ptr {
    for slot in 0..STATE_SLOTS {
        e.mem.set_u32(this.addr() + 4 * slot, 0);
    }
    typed_call!(FAMILY, 0x00a8_9960, state_reset(e, this));
    this
}

// Typed from 00a89960
/// `NiPropertyState::Reset` (`thiscall(this)`): each of the first six slots gets the default
/// property its global holds (read before the slot changes), the old one released, the new one
/// counted; nothing when the slot holds it already. The seventh slot stays.
pub fn state_reset(e: &mut Engine, this: Ptr) {
    for (slot, global) in (0u32..).zip(DEFAULT_PROPERTIES) {
        let value = e.mem.u32(global);
        let holder = this.addr() + 4 * slot;
        let old = e.mem.u32(holder);
        if old != value {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(holder, value);
            if value != 0 {
                add_ref(e, value);
            }
        }
    }
}

// Typed from 00a89900
/// `NiPropertyState::operator=` (`thiscall(this, other)`): each slot in turn, when `other`'s
/// pointer differs, the old one released and `other`'s (read again after the release) stored and
/// counted. Answers `this`.
pub fn state_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let delta = other.addr().wrapping_sub(this.addr());
    for slot in 0..STATE_SLOTS {
        let holder = this.addr() + 4 * slot;
        let old = e.mem.u32(holder);
        if old != e.mem.u32(holder.wrapping_add(delta)) {
            if old != 0 {
                release(e, old);
            }
            let value = e.mem.u32(holder.wrapping_add(delta));
            e.mem.set_u32(holder, value);
            if value != 0 {
                add_ref(e, value);
            }
        }
    }
    this
}

// Typed from 00a89810
/// `NiPropertyState`'s copy constructor (`thiscall(this, source)`): the seven words cleared, then
/// each one that differs from `source`'s takes it, counted (the release of the cleared word never
/// runs; the exe keeps it). Answers `this`.
pub fn state_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let t = this.addr();
    for slot in 0..STATE_SLOTS {
        e.mem.set_u32(t.wrapping_add(4 * slot), 0);
    }
    for slot in 0..STATE_SLOTS {
        let holder = t.wrapping_add(4 * slot);
        let from = source.addr().wrapping_add(4 * slot);
        let old = e.mem.u32(holder);
        if old == e.mem.u32(from) {
            continue;
        }
        if old != 0 {
            release(e, old);
        }
        let value = e.mem.u32(from);
        e.mem.set_u32(holder, value);
        if value != 0 {
            add_ref(e, value);
        }
    }
    this
}

// Typed from 00a89890
/// `NiPropertyState::~NiPropertyState` (`thiscall(this)`): each pointer from the first to the last
/// released and cleared, then the member array's own destructor: the slots from the last to the
/// first, each non-null one released (none is, unless a `DeleteThis` stored one).
pub fn state_drop(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    for slot in 0..STATE_SLOTS {
        let holder = t + 4 * slot;
        let object = e.mem.u32(holder);
        if object != 0 {
            release(e, object);
            e.mem.set_u32(holder, 0);
        }
    }
    for slot in (0..STATE_SLOTS).rev() {
        let object = e.mem.u32(t + 4 * slot);
        if object != 0 {
            release(e, object);
        }
    }
}
