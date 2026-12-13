//! The Havok actions: `bhkAction` (its destructor, back-pointer accessor, link, add, remove and
//! viewer strings), `bhkBinaryAction` (its destructor, binary load and save, member copy, link,
//! equality, entity accessors, streamable registration, add, remove and viewer strings) and
//! `bhkAngularDashpotAction` (its cinfo size and RTTI, destructor, deleting destructor, cinfo
//! copy, constructor, clone, binary load and save, cinfo constructor, cinfo creation, init and
//! viewer strings).
//!
//! **Threads.** Actions are added, removed and streamed on the thread that owns the world and
//! simulated on the Havok threads: [`Threads::Both`] as the family. **Floats.** The dashpot's
//! cinfo copies go through `FLD`/`FSTP` pairs, quieted as the x87 does; no arithmetic is done
//! on them.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word (`TLS + 0x2b4`) that the allocating functions set to 0x10 around their work.
const SCOPE_WORD: u32 = 0x2b4;

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

// ---- bhkAction ----

/// `bhkSerializable::Kill` (Xbox PDB) and `bhkSerializable::~bhkSerializable` (Xbox PDB).
const KILL: u32 = 0x00c8_76a0;
const SERIALIZABLE_DESTRUCTOR: u32 = 0x00c8_77b0;
/// `bhkRefObject::Link` (Xbox PDB, `(this, link)`).
const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
/// `bhkWorld` functions: `Add_ov3` (Xbox PDB, `(world, action)`) and the unnamed
/// `bhkworld.obj` function `00c69580` (`(world, action)`, answers a byte).
const WORLD_ADD_ACTION: u32 = 0x00c6_b3c0;
const WORLD_REMOVE_ACTION: u32 = 0x00c6_9580;
/// `bhkAction` class vtable and object counter.
const VTABLE_ACTION: u32 = 0x0102_016c;
const COUNT_ACTION: u32 = 0x0126_8154;
/// Offset of the `bhkWorld` pointer in the Havok world object.
const WORLD_BHK_WORLD: u32 = 0x350;

// Typed from 00c87970
/// `bhkAction::~bhkAction` (Xbox PDB): stores the class vtable, runs `Kill` (`00c876a0`),
/// decrements the class counter and runs `bhkSerializable::~bhkSerializable` (`00c877b0`).
pub fn bhk_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_ACTION);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_ACTION);
    e.set_global(COUNT_ACTION, count.wrapping_sub(1));
    e.call(SERIALIZABLE_DESTRUCTOR, &args![this]);
}

// Typed from 00c879e0
/// Unnamed: stores at `out` the word at `+0x10` of the Havok action (`this + 8`) -- the back
/// pointer `Link` (`00c87a10`) stores -- or 0 when `this` or the Havok action is 0.
/// Answers the stored word.
pub fn fn_00c879e0(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let mut value = 0;
    if this.addr() != 0 {
        let action = e.mem.u32(this.addr() + 8);
        if action != 0 {
            value = e.mem.u32(action + 0x10);
        }
    }
    e.mem.set_u32(out.addr(), value);
    value
}

// Typed from 00c87a10
/// `bhkAction::Link` (Xbox PDB): when `this` and its Havok action (`+8`) exist, stores
/// `this` (or 0 when the low byte of `link` is 0) at `+0x10` of the Havok action, then
/// continues in `bhkRefObject::Link` (`00c87c90`, a tail jump with the same words).
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn bhk_action_link(e: &mut Engine, this: Ptr, link: u32) {
    if this.addr() != 0 {
        let action = e.mem.u32(this.addr() + 8);
        if action != 0 {
            let back_pointer = if link as u8 != 0 { this.addr() } else { 0 };
            e.mem.set_u32(action + 0x10, back_pointer);
        }
    }
    e.call(REF_OBJECT_LINK, &args![this, link]);
}

// Typed from 00c87a70
/// `bhkAction::Add` (Xbox PDB), with the allocation scope word set to 0x10: answers false
/// when `this` or its Havok action (`+8`) is 0. With a `world`: false when virtual slot
/// 0x94 (`GethkWorld`) already answers the Havok world at `world + 8`; otherwise runs
/// virtual slot 0xA0 (`Remove`), adds the Havok action to the world (`00c6b3c0`, `this` =
/// the `bhkWorld`) and answers true. Without a `world` it only runs `Remove` and answers
/// false.
pub fn bhk_action_add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let (word, saved) = enter_scope(e);
    let mut added = false;
    let action = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if action != 0 {
        if world.addr() == 0 {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let current = e.vcall(this.addr(), 0x94, &args![]).u32();
            if current != e.mem.u32(world.addr() + 8) {
                e.vcall(this.addr(), 0xa0, &args![]);
                e.call(WORLD_ADD_ACTION, &args![world, action]);
                added = true;
            }
        }
    }
    e.mem.set_u32(word, saved);
    added
}

// Typed from 00c87b40
/// `bhkAction::Remove` (Xbox PDB), with the allocation scope word set to 0x10: takes the Havok
/// world from virtual slot 0x94 (`GethkWorld`); when it exists and the `bhkWorld` at its
/// `+0x350` is not 0, removes the Havok action (`this + 8`) from it (`00c69580`) and answers
/// that call's byte; otherwise answers false.
pub fn bhk_action_remove(e: &mut Engine, this: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let hk_world = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if hk_world == 0 {
        0
    } else {
        e.mem.u32(hk_world + WORLD_BHK_WORLD)
    };
    let removed = if world == 0 {
        0
    } else {
        let action = e.mem.u32(this.addr() + 8);
        e.call(WORLD_REMOVE_ACTION, &args![world, action]).u8()
    };
    e.mem.set_u32(word, saved);
    removed
}

/// `NiGetViewerString` and the two array helpers of the viewer-string array.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The word the `bhkAction` class passes to `NiGetViewerString`.
const ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8158;
/// `bhkAction`'s parent viewer strings (`00c878c0`).
const ACTION_PARENT_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;

// Typed from 00c87be0
/// `bhkAction::GetViewerStrings` (Xbox PDB): runs the parent class's `GetViewerStrings`
/// (`00c878c0`) on `strings`, then appends the class name (the first word of the
/// `NiRTTI` record at `01268158`, passed through `NiGetViewerString`) to the viewer-string
/// array: when the 16-bit size (`+0xA`) has reached the capacity (`+0x8`) the array is
/// grown by the step (`+0xE`) plus the size first, then the string is stored at the old size.
pub fn bhk_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(ACTION_PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(ACTION_CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// ---- bhkBinaryAction ----

/// `bhkSerializable` functions: `LoadBinary`, `LinkObject`, `CopyMembers` (`this, clone,
/// process`) and `SaveBinary`... (Xbox PDB names, `00c87850` unnamed in the engine map).
const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
/// `NiStream` (the nistream unit): `00a645b0` reads a link id (`this` = the stream, no stack
/// word) and `NiStream::GetObjectFromLinkID` (`00a63430`, `this` = the stream) reads one and
/// answers the object.
const STREAM_LOAD_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// Lookup in the cloning process's map (`00a53c30`, `this` = the map, `(key, out)`, answers a
/// byte).
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// The base class's equality test (`00ba87d0`, a jump to `00a5d470`; `(this, other)`).
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
/// `hkpBinaryAction::setEntityA` (`00cf4ce0`, unconfirmed name) and `setEntityB` (Xbox PDB):
/// `(action, body)`.
const HK_SET_ENTITY_A: u32 = 0x00cf_4ce0;
const HK_SET_ENTITY_B: u32 = 0x00cf_4d30;
/// `NiObject::RegisterStreamables` thunk (`00a81fe0`, a jump to `00a5d2f0`; `(this, stream)`).
const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
/// The word the `bhkBinaryAction` class passes to `NiGetViewerString`.
const BINARY_ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8198;
/// `bhkBinaryAction` class vtable and object counter.
const VTABLE_BINARY_ACTION: u32 = 0x010c_5ef4;
const COUNT_BINARY_ACTION: u32 = 0x0126_8194;

/// The cinfo: virtual slot 0xB4 (`CreateCinfo`) given a scratch out-pointer.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32())
}

/// `this ? [this + 8] : 0`: the Havok action.
fn havok_action(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        0
    } else {
        e.mem.u32(this + 8)
    }
}

/// The entity at `offset` (0x18 or 0x1C) of the Havok action of `this`, 0 when there is none.
fn entity_of(e: &Engine, this: u32, offset: u32) -> u32 {
    let action = havok_action(e, this);
    if action == 0 {
        0
    } else {
        e.mem.u32(action + offset)
    }
}

/// `[entity + 0xC]`, 0 for no entity.
fn entity_owner(e: &Engine, entity: u32) -> u32 {
    if entity == 0 {
        0
    } else {
        e.mem.u32(entity + 0xc)
    }
}

// Typed from 00c8a720
/// `bhkBinaryAction::~bhkBinaryAction` (Xbox PDB): stores the class vtable, runs `Kill`
/// (`00c876a0`), decrements the class counter and runs the `bhkAction` destructor (`00c87970`).
pub fn bhk_binary_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_BINARY_ACTION);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_BINARY_ACTION);
    e.set_global(COUNT_BINARY_ACTION, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x00c8_7970, bhk_action_destructor(e, this));
}

// Typed from 00c8a7a0
/// `bhkBinaryAction::LoadBinary` (Xbox PDB): reads two link ids from the stream (`00a645b0`
/// twice), runs `bhkSerializable::LoadBinary` (`00c87650`) and clears the two bodies of the
/// cinfo (virtual slot 0xB4) at `+4` and `+8`.
pub fn bhk_binary_action_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(STREAM_LOAD_LINK_ID, &args![stream]);
    e.call(STREAM_LOAD_LINK_ID, &args![stream]);
    e.call(SERIALIZABLE_LOAD_BINARY, &args![this, stream]);
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 0);
}

// Typed from 00c8a850
/// `bhkBinaryAction::CopyMembers` (Xbox PDB): takes the cinfo (virtual slot 0xB4), the `bhk`
/// owners of its two bodies (`+4`, `+8`, through `+0xC`), clears both, and looks each owner
/// up in the cloning process's map (the map is the first word of `process`; `00a53c30`).
/// A found first owner stores `[found + 8]` at `+4`; the second owner, when found, or else
/// the result of its virtual slot 0x48 (clone, given `process`), stores `[object + 8]` at
/// `+8` (0 for a null object). The lookups' out word starts as `process`. It ends with
/// `bhkSerializable::CopyMembers` (`00c87600`) on `(this, clone, process)`.
pub fn bhk_binary_action_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    let cinfo = cinfo_of(e, this);
    let first = e.mem.u32(cinfo + 4);
    let owner_a = entity_owner(e, first);
    let second = e.mem.u32(cinfo + 8);
    let owner_b = entity_owner(e, second);
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 0);
    let map = e.mem.u32(process.addr());
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), process.addr());
        if e.call(CLONE_MAP_LOOKUP, &args![map, owner_a, slot]).bool() {
            let found = e.mem.u32(slot.addr());
            let body = if found == 0 { 0 } else { e.mem.u32(found + 8) };
            e.mem.set_u32(cinfo + 4, body);
        }
        if owner_b != 0 {
            let object = if e.call(CLONE_MAP_LOOKUP, &args![map, owner_b, slot]).bool() {
                e.mem.u32(slot.addr())
            } else {
                e.vcall(owner_b, 0x48, &args![process]).u32()
            };
            let body = if object == 0 {
                0
            } else {
                e.mem.u32(object + 8)
            };
            e.mem.set_u32(cinfo + 8, body);
        }
    });
    e.call(SERIALIZABLE_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00c8a910
/// `bhkBinaryAction::LinkObject` (Xbox PDB): reads two objects from the stream's link ids
/// (`00a63430`); when the first exists, stores its `+8` at `+4` of the cinfo (virtual slot
/// 0xB4) and the second's `+8` (0 when there is none) at `+8`; then runs
/// `bhkSerializable::LinkObject` (`00c87670`).
pub fn bhk_binary_action_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let first = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let second = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let cinfo = cinfo_of(e, this);
    if first != 0 {
        let body = e.mem.u32(first + 8);
        e.mem.set_u32(cinfo + 4, body);
        let other = if second == 0 {
            0
        } else {
            e.mem.u32(second + 8)
        };
        e.mem.set_u32(cinfo + 8, other);
    }
    e.call(SERIALIZABLE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c8a980
/// `bhkBinaryAction::IsEqual` (Xbox PDB): the base test (`00ba87d0`) and the two entities
/// (`+0x18`, `+0x1C` of the Havok action, 0 when `this` or the action is 0) equal to those
/// of `other`.
pub fn bhk_binary_action_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let same_a = entity_of(e, this.addr(), 0x18) == entity_of(e, other.addr(), 0x18);
    let same_b = entity_of(e, this.addr(), 0x1c) == entity_of(e, other.addr(), 0x1c);
    same_a && same_b
}

// Typed from 00c8aa00
/// Unnamed: the `bhk` owner (`+0xC`) of entity A (`+0x18` of the Havok action) when the low
/// byte of `which` is `'A'` or `'a'`, else of entity B (`+0x1C`); 0 when there is none.
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn fn_00c8aa00(e: &mut Engine, this: Ptr, which: u32) -> u32 {
    let offset = if which as u8 == b'A' || which as u8 == b'a' {
        0x18
    } else {
        0x1c
    };
    let entity = entity_of(e, this.addr(), offset);
    entity_owner(e, entity)
}

// Typed from 00c8aa40
/// `bhkBinaryAction::SetRigidBodyA` (Xbox PDB): when `this` and its Havok action exist, sets
/// entity A of the action to the Havok object (`+8`) of `body` (`00cf4ce0`).
pub fn bhk_binary_action_set_rigid_body_a(e: &mut Engine, this: Ptr, body: Ptr) {
    let action = havok_action(e, this.addr());
    if action != 0 {
        let hk_body = e.mem.u32(body.addr() + 8);
        e.call(HK_SET_ENTITY_A, &args![action, hk_body]);
    }
}

// Typed from 00c8aa60
/// `bhkBinaryAction::SetRigidBodyB` (Xbox PDB): when `this` and its Havok action exist, sets
/// entity B of the action to the Havok object (`+8`) of `body` (`hkpBinaryAction::setEntityB`,
/// `00cf4d30`).
pub fn bhk_binary_action_set_rigid_body_b(e: &mut Engine, this: Ptr, body: Ptr) {
    let action = havok_action(e, this.addr());
    if action != 0 {
        let hk_body = e.mem.u32(body.addr() + 8);
        e.call(HK_SET_ENTITY_B, &args![action, hk_body]);
    }
}

// Typed from 00c8aa80
/// `bhkBinaryAction::RegisterStreamables` (Xbox PDB): when entity B (`+0x1C` of the Havok
/// action) has an owner (`+0xC`), runs that owner's virtual slot 0x54 on the stream; then
/// answers the base class thunk `00a81fe0` on `(this, stream)`.
pub fn bhk_binary_action_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let entity = entity_of(e, this.addr(), 0x1c);
    let owner = entity_owner(e, entity);
    if owner != 0 {
        e.vcall(owner, 0x54, &args![stream]);
    }
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00c8aac0
/// `bhkBinaryAction::SaveBinary` (Xbox PDB): writes the owners (`+0xC`) of entity A and
/// entity B (`+0x18`, `+0x1C` of the Havok action; 0 for a missing one) through the stream's
/// virtual slot 0x30, then runs `00c87850` on `(this, stream)`.
pub fn bhk_binary_action_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    for offset in [0x18u32, 0x1c] {
        let entity = entity_of(e, this.addr(), offset);
        let owner = entity_owner(e, entity);
        e.vcall(stream.addr(), 0x30, &args![owner]);
    }
    e.call(SERIALIZABLE_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00c8ab30
/// `bhkBinaryAction::Add` (Xbox PDB), with the allocation scope word set to 0x10: false
/// when `this` or its Havok action is 0. Without a `world` it runs virtual slot 0xA0
/// (`Remove`) and answers false. With one, entity B's owner (`+0xC`), when there is one,
/// is asked through its virtual slot 0x9C with the world and a false answer ends it;
/// otherwise the answer is that of `bhkAction::Add` (`00c87a70`, `(this, world)`).
pub fn bhk_binary_action_add(e: &mut Engine, this: Ptr, world: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let mut added = 0;
    if havok_action(e, this.addr()) != 0 {
        if world.addr() == 0 {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let entity = entity_of(e, this.addr(), 0x1c);
            let owner = entity_owner(e, entity);
            let accepted = owner == 0 || e.vcall(owner, 0x9c, &args![world]).bool();
            if accepted {
                added = u8::from(typed_call!(
                    FAMILY,
                    0x00c8_7a70,
                    bhk_action_add(e, this, world)
                ));
            }
        }
    }
    e.mem.set_u32(word, saved);
    added
}

// Typed from 00c8ac00
/// `bhkBinaryAction::Remove` (Xbox PDB), with the allocation scope word set to 0x10: takes
/// the `bhkWorld` at `+0x350` of the Havok world from virtual slot 0x94; with none it answers
/// false. Otherwise runs `bhkAction::Remove` (`00c87b40`), and when entity B (`+0x1C` of the
/// Havok action) equals the word at `+0x24` of the object the world's virtual slot 0x94
/// answers (0 for none) and the Havok action exists, sets entity B to 0 (`00cf4d30`).
/// Answers the byte `bhkAction::Remove` answered.
pub fn bhk_binary_action_remove(e: &mut Engine, this: Ptr) -> u8 {
    let (word, saved) = enter_scope(e);
    let hk_world = e.vcall(this.addr(), 0x94, &args![]).u32();
    let world = if hk_world == 0 {
        0
    } else {
        e.mem.u32(hk_world + WORLD_BHK_WORLD)
    };
    let mut removed = 0;
    if world != 0 {
        removed = typed_call!(FAMILY, 0x00c8_7b40, bhk_action_remove(e, this));
        let entity = entity_of(e, this.addr(), 0x1c);
        let fixed_world = e.vcall(world, 0x94, &args![]).u32();
        let fixed_entity = if fixed_world == 0 {
            0
        } else {
            e.mem.u32(fixed_world + 0x24)
        };
        if entity == fixed_entity {
            let action = havok_action(e, this.addr());
            if action != 0 {
                e.call(HK_SET_ENTITY_B, &args![action, 0u32]);
            }
        }
    }
    e.mem.set_u32(word, saved);
    removed
}

// Typed from 00c8ad40
/// `bhkBinaryAction::GetViewerStrings` (Xbox PDB), with the allocation scope word set to
/// 0x10: runs `bhkAction::GetViewerStrings` (`00c87be0`) on `(this, strings)`, then appends
/// the string `NiGetViewerString` makes of the word at `01268198` to the array (grown by the
/// step at `+0xE` plus the size when the 16-bit size at `+0xA` has reached the capacity at
/// `+0x8`).
pub fn bhk_binary_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_7be0,
        bhk_action_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(BINARY_ACTION_CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
    e.mem.set_u32(word, saved);
}

// ---- bhkAngularDashpotAction ----

/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator whose slot `+4`
/// allocates `(bytes)`.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// The game heap's allocator (`00aa13e0`, cdecl `(size)`).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`, `(size)`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `bhkRefObject` constructor (`00c87c30`).
const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkBinaryAction`: the unnamed cinfo copy (`00c8a800`, `(this, cinfo)`) and clone lock.
const BINARY_ACTION_COPY_CINFO: u32 = 0x00c8_a800;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `hkpAngularDashpotAction::hkpAngularDashpotAction` (Xbox PDB):
/// `(this, bodyA, bodyB, 0)`; answers the constructed object.
const HKP_ANGULAR_DASHPOT_CONSTRUCT: u32 = 0x00d4_dbe0;
/// `hkReferencedObject` release (`00c905b0`, `this` only).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The word the `bhkAngularDashpotAction` class passes to `NiGetViewerString`.
const DASHPOT_CLASS_NAME_POINTER: u32 = 0x0126_85d4;

/// Class vtable and the two base-class vtables the inlined constructors store before it, with
/// the object counters of the three constructors (`bhkAction`, `bhkBinaryAction`,
/// `bhkAngularDashpotAction`).
const VTABLE_DASHPOT_CLASS: u32 = 0x010c_97e4;
const VTABLE_DASHPOT_BINARY_ACTION: u32 = 0x010c_5ef4;
const VTABLE_DASHPOT_ACTION: u32 = 0x0102_016c;
const COUNT_DASHPOT_ACTION: u32 = 0x0126_8154;
const COUNT_DASHPOT_BINARY_ACTION: u32 = 0x0126_8194;
const COUNT_DASHPOT_CLASS: u32 = 0x0126_85d0;
/// The default vector (four floats) the cinfo copy uses when there is no Havok action, and the
/// two float constants of the cinfo constructor (`+0x20`, `+0x24`).
const DEFAULT_VECTOR: u32 = 0x0126_83b0;
const DEFAULT_STRENGTH: u32 = 0x0101_e2bc;
const DEFAULT_DAMPING: u32 = 0x0101_3ea4;

/// The byte swap of the six cinfo words `+0x10..+0x24` that `LoadBinary` and `SaveBinary` apply
/// when the stream's flag byte is not 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [0x10u32, 0x14, 0x18, 0x1c, 0x20, 0x24] {
        let word = e.mem.u32(cinfo.wrapping_add(offset));
        e.mem.set_u32(cinfo.wrapping_add(offset), word.swap_bytes());
    }
}

/// The inlined `new bhkAngularDashpotAction`: a 0x10-byte block from the game heap, the base
/// constructors and the three counters; 0 when the allocation fails.
fn construct_dashpot_action(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    e.call(REF_OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE_DASHPOT_ACTION);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_DASHPOT_ACTION);
    e.mem.set_u32(object, VTABLE_DASHPOT_BINARY_ACTION);
    count_up(e, COUNT_DASHPOT_BINARY_ACTION);
    e.mem.set_u32(object, VTABLE_DASHPOT_CLASS);
    count_up(e, COUNT_DASHPOT_CLASS);
    object
}

// Typed from 00cc32f0
/// `bhkAngularDashpotAction::QCinfoSize` (Xbox PDB): takes no stack words and returns 0x30.
pub fn bhk_angular_dashpot_action_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x30
}

// Typed from 00cc4180
/// `bhkAngularDashpotAction::~bhkAngularDashpotAction` (Xbox PDB): stores the class vtable,
/// runs `Kill` (`00c876a0`), decrements the class counter and runs the
/// `bhkBinaryAction` destructor (`00c8a720`).
pub fn bhk_angular_dashpot_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_DASHPOT_CLASS);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_DASHPOT_CLASS);
    e.set_global(COUNT_DASHPOT_CLASS, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x00c8_a720, bhk_binary_action_destructor(e, this));
}

// Typed from 00cc41f0
/// `bhkAngularDashpotAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_85d4.
pub fn bhk_angular_dashpot_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85d4
}

// Typed from 00cc4200
/// `bhkAngularDashpotAction::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// at `00cc4180`, then the sized delete (`00aa1460`, `(this, size)`) of 0x10 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn bhk_angular_dashpot_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_4180,
        bhk_angular_dashpot_action_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00cc4220
/// Unnamed (the cinfo copy of the class, called by `CreateCinfo`): runs the
/// `bhkBinaryAction` copy (`00c8a800`) on `(this, cinfo)`, then fills the dashpot fields from
/// the Havok action (`this + 8`): `cinfo + 0x24` = its `+0x34`, `cinfo + 0x10..+0x1C` = the
/// four floats at its `+0x20` (the default vector at `012683b0` when there is none),
/// `cinfo + 0x20` = its `+0x30`; 0 for the single floats when `this` or the action is 0.
/// Every float goes through an `FLD`/`FSTP` pair ([`x87_quiet_bits`]).
pub fn bhk_angular_dashpot_action_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    e.call(BINARY_ACTION_COPY_CINFO, &args![this, cinfo]);
    let action = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let single = |e: &Engine, offset: u32| {
        if action == 0 {
            0
        } else {
            x87_quiet_bits(e.mem.u32(action + offset))
        }
    };
    let damping = single(e, 0x34);
    e.mem.set_u32(cinfo.addr() + 0x24, damping);
    let vector = if action == 0 {
        DEFAULT_VECTOR
    } else {
        action + 0x20
    };
    for lane in 0..4u32 {
        let word = x87_quiet_bits(e.mem.u32(vector + 4 * lane));
        e.mem.set_u32(cinfo.addr() + 0x10 + 4 * lane, word);
    }
    let strength = single(e, 0x30);
    e.mem.set_u32(cinfo.addr() + 0x20, strength);
}

// Typed from 00cc42a0
/// Unnamed (cdecl, no arguments): `new bhkAngularDashpotAction`, 0 when the heap returns 0.
pub fn fn_00cc42a0(e: &mut Engine) -> u32 {
    construct_dashpot_action(e)
}

// Typed from 00cc4340
/// `bhkAngularDashpotAction::CreateClone` (Xbox PDB): with the clone lock held (`00c876f0`,
/// `00c87700`) builds a new `bhkAngularDashpotAction` and runs virtual slot 0xD0
/// (`CopyMembers`) on `(this, clone, process)`. Answers the clone (0 when the allocation
/// failed; the copy still runs with it).
pub fn bhk_angular_dashpot_action_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    e.call(CLONE_LOCK, &args![]);
    let clone = construct_dashpot_action(e);
    e.vcall(this.addr(), 0xd0, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    clone
}

// Typed from 00cc4400
/// `bhkAngularDashpotAction::LoadBinary` (Xbox PDB): `bhkBinaryAction::LoadBinary`
/// (`00c8a7a0`), then, when the byte at `stream + 0x1E5` is not 1, the cinfo (virtual slot
/// 0xB4, given a scratch out-pointer) has its six words at `+0x10..+0x24` byte swapped.
pub fn bhk_angular_dashpot_action_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_a7a0,
        bhk_binary_action_load_binary(e, this, stream)
    );
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc4460
/// `bhkAngularDashpotAction::SaveBinary` (Xbox PDB): gets the cinfo (virtual slot 0xB4),
/// byte swaps its six words at `+0x10..+0x24` when the byte at `stream + 0x1E4` is not 1, runs
/// `bhkBinaryAction::SaveBinary` (`00c8aac0`) and swaps them back under the same test.
pub fn bhk_angular_dashpot_action_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    typed_call!(
        FAMILY,
        0x00c8_aac0,
        bhk_binary_action_save_binary(e, this, stream)
    );
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc4500
/// Unnamed (the cinfo constructor): clears `+0`, `+4`, `+8` and the four floats at `+0x10`,
/// sets `+0x20` and `+0x24` from the floats at `0101e2bc` and `01013ea4` and the four floats
/// at `+0x10` from `012683b0`; every float goes through an `FLD`/`FSTP` pair
/// ([`x87_quiet_bits`]). Answers `this`.
pub fn fn_00cc4500(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for offset in [0u32, 4, 8, 0x10, 0x14, 0x18, 0x1c] {
        e.mem.set_u32(me + offset, 0);
    }
    let strength = x87_quiet_bits(e.global::<u32>(DEFAULT_STRENGTH));
    e.mem.set_u32(me + 0x20, strength);
    let damping = x87_quiet_bits(e.global::<u32>(DEFAULT_DAMPING));
    e.mem.set_u32(me + 0x24, damping);
    for lane in 0..4u32 {
        let word = x87_quiet_bits(e.global::<u32>(DEFAULT_VECTOR + 4 * lane));
        e.mem.set_u32(me + 0x10 + 4 * lane, word);
    }
    this
}

// Typed from 00cc4560
/// `bhkAngularDashpotAction::CreateCinfo` (Xbox PDB), with the allocation scope word set to
/// 0x10: stores in the byte at `created` whether the cinfo at `+0xC` was missing; then builds
/// it: a 0x30-byte block from the memory manager (`00aa3e40`) constructed by `00cc4500`
/// (0 when the manager answers 0), stored at `+0xC` and, when the Havok action (`+8`)
/// exists, filled by the cinfo copy (`00cc4220`). Answers the cinfo.
pub fn bhk_angular_dashpot_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00cc_4500, fn_00cc4500(e, Ptr::new(block))).addr()
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            typed_call!(
                FAMILY,
                0x00cc_4220,
                bhk_angular_dashpot_action_copy_cinfo(e, this, Ptr::new(cinfo))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc4610
/// `bhkAngularDashpotAction::Init` (Xbox PDB), with the allocation scope word set to 0x10:
/// builds the 0x40-byte `hkpAngularDashpotAction` (memory-size word at `+4` = 0x40) from the
/// bodies at `info + 4` and `info + 8` (`00d4dbe0`, last argument 0), sets its `+0x30` and
/// `+0x34` from the floats at `info + 0x20` and `info + 0x24` (`FLD`/`FSTP` copies) and its
/// vector at `+0x20` from the four floats at `info + 0x10`, hands it to virtual slot 0x8C
/// (`SethkObject`), releases the creation reference (`00c905b0`) and runs virtual slot 0xBC
/// (`PostInit`) with the cinfo.
pub fn bhk_angular_dashpot_action_init(e: &mut Engine, this: Ptr, info: Ptr) {
    let (word, saved) = enter_scope(e);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let body_a = e.mem.u32(info.addr() + 4);
    let body_b = e.mem.u32(info.addr() + 8);
    let action = e
        .call(
            HKP_ANGULAR_DASHPOT_CONSTRUCT,
            &args![block, body_a, body_b, 0u32],
        )
        .u32();
    let strength = x87_quiet_bits(e.mem.u32(info.addr() + 0x20));
    e.mem.set_u32(action + 0x30, strength);
    let damping = x87_quiet_bits(e.mem.u32(info.addr() + 0x24));
    e.mem.set_u32(action + 0x34, damping);
    for lane in 0..4u32 {
        let word = e.mem.u32(info.addr() + 0x10 + 4 * lane);
        e.mem.set_u32(action + 0x20 + 4 * lane, word);
    }
    e.vcall(this.addr(), 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc4740
/// `bhkAngularDashpotAction::GetViewerStrings` (Xbox PDB), with the allocation scope word set
/// to 0x10: runs `bhkBinaryAction::GetViewerStrings` (`00c8ad40`) on `(this, strings)`, then
/// appends the string `NiGetViewerString` makes of the word at `012685d4` to the array
/// (grown by the step at `+0xE` plus the size when the 16-bit size at `+0xA` has reached the
/// capacity at `+0x8`).
pub fn bhk_angular_dashpot_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_ad40,
        bhk_binary_action_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(DASHPOT_CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
    e.mem.set_u32(word, saved);
}
