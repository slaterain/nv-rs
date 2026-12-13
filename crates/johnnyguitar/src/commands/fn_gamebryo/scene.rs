//! What JohnnyGuitar's scene-graph commands share (5.28: `JG/functions/fn_gamebryo.cpp`'s
//! helpers, and the Gamebryo classes of `JG/internal/netimmerse.h` and `JG/internal/Game/Gamebryo`):
//! a reference's root (`GetRoot`), an object found by name under it
//! (`BSUtilities::GetObjectByName` with a temporary `NiFixedString`), an object's property
//! (`NiAVObject::GetProperty`), Gamebryo's class checks (`NiRTTI`), reference counts, and the
//! render passes invalidated or the collision synchronised, at once or through the task queue
//! ([`crate::systems::task_queue`]), the object held (its count up) until its task runs.

use crate::systems::task_queue::{self, QueuedTask};
use engine_core::prelude::*;
use std::sync::atomic::Ordering;

/// `PlayerCharacter::GetSingleton` (`*011DEA3C`) and its `playerNode` (+0x694, the first-person
/// root); a reference's `renderState` (+0x64) and its `rootNode` (+0x14); `TESObjectREFR::Get3D`
/// (vtable +0x1D0).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_NODE: u32 = 0x694;
const REFR_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
const GET_3D: u32 = 0x1d0;

/// `NiGlobalStringTable::AddString` (`00A5B690`, `cdecl`: the text; the handle, its reference
/// count 8 bytes before it) and `BSUtilities::GetObjectByName` (`00C4B470`, `cdecl`: the scene,
/// the `NiFixedString`'s address, whether to search the scene graph).
pub(crate) const ADD_STRING: u32 = 0x00a5_b690;
pub(crate) const STRING_COUNT: u32 = 8;
pub(crate) const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;

/// `NiObject::GetRTTI` (vtable +8) and `NiRTTI::m_pkBaseRTTI` (+4).
const GET_RTTI: u32 = 8;
const RTTI_BASE: u32 = 4;
/// `NiObject::IsNode` (vtable +0xC: the node, or 0).
const IS_NODE: u32 = 0xc;
/// `NiRefObject::m_uiRefCount` (+4) and `DeleteThis` (vtable +4).
const REF_COUNT: u32 = 4;
const DELETE_THIS: u32 = 4;
/// `NiNode::m_kChildren` (`NiTObjectArray` at +0x9C): its `m_pBase` (+0xA0) and `m_usSize`
/// (+0xA6, `GetArrayCount`).
const CHILDREN: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// `NiAVObject::GetProperty` (`00A59D30`, `thiscall`: the type) and the type of a shade property
/// (`NiProperty::SHADE`, 3).
const GET_PROPERTY: u32 = 0x00a5_9d30;
const SHADE: u32 = 3;
/// `BSShaderProperty::iLastRenderPassState` (+0x38).
const LAST_RENDER_PASS_STATE: u32 = 0x38;
/// `bhkNiCollisionObject::Synchronize` (`00C6C3D0`, `cdecl`: the object, the mode).
const SYNCHRONIZE: u32 = 0x00c6_c3d0;
/// `NiObjectNET::GetController` (`00A5C570`, `thiscall`: an `NiRTTI`).
pub(crate) const GET_CONTROLLER: u32 = 0x00a5_c570;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp: GetRoot, with
// nvse/nvse/GameObjects.cpp: PlayerCharacter::Get3D.
/// The reference's root: the player's first-person node when `first_person` or its render
/// state's root (none without one); any other reference's `Get3D`. No reference (JG would not be
/// called without one): none.
pub(crate) fn root(e: &mut Engine, reference: u32, first_person: bool) -> u32 {
    if reference == 0 {
        return 0;
    }
    if reference != e.mem.u32(PLAYER) {
        return e.vcall(reference, GET_3D, &args![]).u32();
    }
    if first_person {
        return e.mem.u32(reference + PLAYER_NODE);
    }
    let state = e.mem.u32(reference + REFR_RENDER_STATE);
    if state != 0 {
        e.mem.u32(state + RENDER_STATE_ROOT)
    } else {
        0
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), nvse/nvse/GameObjects.cpp:
// TESObjectREFR::GetNiBlock.
/// The object named `text` under the reference's `Get3D` (the player's too); none without a
/// reference.
pub(crate) fn ni_block(e: &mut Engine, reference: u32, text: &[u8]) -> u32 {
    if reference == 0 {
        return 0;
    }
    let root = e.vcall(reference, GET_3D, &args![]).u32();
    object_by_name(e, root, text)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiFixedString.cpp:
// NiFixedString::NiFixedString(const char*), ~NiFixedString and
// JG/internal/Game/Gamebryo/NiGlobalStringTable.cpp: DecRefCount.
/// `f` given the address of a temporary `NiFixedString` of `text` (`AddString`); then the
/// handle's count taken down (`InterlockedDecrement` at the handle's -8; nothing for a null
/// handle).
pub(crate) fn with_fixed_string<R>(
    e: &mut Engine,
    text: &[u8],
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    let size = 4 + (text.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(size, |e, block| {
        let slot = block.addr();
        let at = slot + 4;
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
        let handle = e.call(ADD_STRING, &args![at]).u32();
        e.mem.set_u32(slot, handle);
        let r = f(e, slot);
        let handle = e.mem.u32(slot);
        if handle != 0 {
            if let Some(count) = e.mem.atomic_u32(handle.wrapping_sub(STRING_COUNT)) {
                count.fetch_sub(1, Ordering::SeqCst);
            }
        }
        r
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Bethesda/BSUtilities.cpp:
// BSUtilities::GetObjectByName.
/// The object named `text` in `scene` (the scene graph searched too), through a temporary
/// `NiFixedString` ([`with_fixed_string`]).
pub(crate) fn object_by_name(e: &mut Engine, scene: u32, text: &[u8]) -> u32 {
    with_fixed_string(e, text, |e, name| {
        e.call(GET_OBJECT_BY_NAME, &args![scene, name, 1u32]).u32()
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/netimmerse.cpp:
// NiAVObject::GetProperty.
/// The object's property of type `kind`, or 0.
pub(crate) fn property(e: &mut Engine, object: u32, kind: u32) -> u32 {
    e.call(GET_PROPERTY, &args![object, kind]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// GetPropertyByName.
/// The object named `text` under `root` and its property of type `kind`: (0, 0) when no object
/// has the name, (0, the object) when it has no such property.
pub(crate) fn property_by_name(e: &mut Engine, root: u32, text: &[u8], kind: u32) -> (u32, u32) {
    let object = object_by_name(e, root, text);
    if object == 0 {
        return (0, 0);
    }
    (property(e, object, kind), object)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/netimmerse.h:
// NiAVObject::GetController.
/// The object's first controller of class `class`, or 0.
pub(crate) fn controller(e: &mut Engine, object: u32, class: u32) -> u32 {
    e.call(GET_CONTROLLER, &args![object, class]).u32()
}

/// The object's class (`GetRTTI`).
fn rtti(e: &mut Engine, object: u32) -> u32 {
    e.vcall(object, GET_RTTI, &args![]).u32()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiObject.cpp:
// NiObject::IsExactKindOf, and NiRTTI.hpp: NiRTTI::IsExactKindOf.
/// Whether the object's class is `class` itself.
pub(crate) fn is_exact_kind_of(e: &mut Engine, object: u32, class: u32) -> bool {
    rtti(e, object) == class
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiObject.hpp:
// NiObject::NiDynamicCast, with NiObject.cpp: NiObject::IsKindOf and NiRTTI.hpp:
// NiRTTI::IsKindOf.
/// Whether the object's class is `class` or derives from it (its class's bases walked up to the
/// root).
pub(crate) fn is_kind_of(e: &mut Engine, object: u32, class: u32) -> bool {
    let mut at = rtti(e, object);
    while at != 0 {
        if at == class {
            return true;
        }
        at = e.mem.u32(at + RTTI_BASE);
    }
    false
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiRefObject.hpp:
// NiRefObject::IncRefCount.
fn inc_ref(e: &Engine, object: u32) {
    if let Some(count) = e.mem.atomic_u32(object + REF_COUNT) {
        count.fetch_add(1, Ordering::SeqCst);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/Game/Gamebryo/NiRefObject.hpp:
// NiRefObject::DecRefCount.
/// The count taken down; the object deleted (`DeleteThis`) when it reaches 0.
fn dec_ref(e: &mut Engine, object: u32) {
    let left = e
        .mem
        .atomic_u32(object + REF_COUNT)
        .map(|count| count.fetch_sub(1, Ordering::SeqCst).wrapping_sub(1));
    if left == Some(0) {
        e.vcall(object, DELETE_THIS, &args![]);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// InvalidateRenderPassesRecurse.
/// The object's shade property, when it has one, told its render passes are out of date
/// (`InvalidateState`: the last render pass state -1); then, for a node, each child that is
/// there, depth first in the children's order.
fn invalidate_render_passes_now(e: &mut Engine, object: u32) {
    let mut pending = vec![object];
    while let Some(object) = pending.pop() {
        let shade = property(e, object, SHADE);
        if shade != 0 {
            e.mem.set_i32(shade + LAST_RENDER_PASS_STATE, -1);
        }
        if e.vcall(object, IS_NODE, &args![]).u32() == 0 {
            continue;
        }
        let base = e.mem.u32(object + CHILDREN);
        let count = u32::from(e.mem.u16(object + CHILDREN_SIZE));
        for i in (0..count).rev() {
            let child = e.mem.u32(base + 4 * i);
            if child != 0 {
                pending.push(child);
            }
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// InvalidateRenderPasses.
/// The object's render passes invalidated ([`invalidate_render_passes_now`]): at once, or with
/// `queue` held (its count up) until the main loop's tasks, then let go.
pub(crate) fn invalidate_render_passes(e: &mut Engine, object: u32, queue: bool) {
    if !queue {
        invalidate_render_passes_now(e, object);
        return;
    }
    let mut task = QueuedTask::new(queued_invalidation);
    task.items[0] = object;
    inc_ref(e, object);
    task_queue::queue_task(e, task);
}

/// [`invalidate_render_passes`]' task: the held object's render passes invalidated, then the
/// object let go.
fn queued_invalidation(e: &mut Engine, task: &QueuedTask) {
    let object = task.items[0];
    invalidate_render_passes_now(e, object);
    dec_ref(e, object);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gamebryo.cpp:
// SynchronizeHavok.
/// The object's collision synchronised with Havok in `mode` (`bhkNiCollisionObject::Synchronize`):
/// at once, or with `queue` held until the main loop's tasks, then let go.
pub(crate) fn synchronize_havok(e: &mut Engine, object: u32, mode: u32, queue: bool) {
    if !queue {
        e.call(SYNCHRONIZE, &args![object, mode]);
        return;
    }
    let mut task = QueuedTask::new(queued_synchronisation);
    task.items[0] = object;
    task.items[1] = mode;
    inc_ref(e, object);
    task_queue::queue_task(e, task);
}

/// [`synchronize_havok`]'s task: the held object's collision synchronised in the task's mode,
/// then the object let go.
fn queued_synchronisation(e: &mut Engine, task: &QueuedTask) {
    let object = task.items[0];
    e.call(SYNCHRONIZE, &args![object, task.items[1]]);
    dec_ref(e, object);
}
