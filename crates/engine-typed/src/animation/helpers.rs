//! The animation's idles, their save games and the sequence map's pointer-map base: the
//! `Animation` members the idle play and special idle paths read and write (`spAnimIdle`,
//! `spAnimIdleQueued`, the free-when-inactive idles and the sequence map), the `AnimIdle` objects
//! themselves (their constructor and destructor, their KF load, their own save game), the special
//! idle queue on the `Animation` that replaces an actor's action, the save and load of the whole
//! animation into a save game or a stream buffer, the `BSAnimGroupSequence` wrapper's basics and
//! the `NiTPointerMap` base they all share. These run on the main thread between the actor
//! processes (the idle steps), in the AI threads (the special idle test in the frame manager) and
//! while a save or load runs, and they call the scene, dispatch, game update and leaf families
//! directly where those are native.

use super::sequence_map;
use super::FAMILY;
use crate::dispatch;
use crate::image;
use crate::{ai, extra_data, multibound, scene};
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

image! {
    /// `Animation` (Xbox PDB), 0x13c bytes on PC as on the Xbox. The `[[n]]` arrays of the PDB
    /// are `n` bytes: the arrays below are 8 entries of 2 or 4 bytes, declared by their first
    /// entry.
    pub struct Animation / AnimationImage: 0x13c {
        /// `m_uFlags` (Xbox PDB).
        0x00 m_uFlags: u8,
        0x01 padding_01: [u8; 3],
        /// `pActorRef` (Xbox PDB): `TESObjectREFR*`.
        0x04 pActorRef: Ptr,
        /// `pAnimRoot` (Xbox PDB): `NiPointer<NiNode>`.
        0x08 pAnimRoot: Ptr,
        /// `pAccumRoot` (Xbox PDB): `NiNode*`.
        0x0C pAccumRoot: Ptr,
        /// `movementDelta` (Xbox PDB): the first float of three.
        0x10 movementDelta: u32,
        0x14 padding_14: [u8; 8],
        /// `AccumRootTranslate` (Xbox PDB): the first float of three.
        0x1C AccumRootTranslate: u32,
        0x20 padding_20: [u8; 8],
        /// `pSoundPriorityBone` (Xbox PDB): `NiAVObject*[8]`, first entry.
        0x28 pSoundPriorityBone: Ptr,
        0x2C padding_2C: [u8; 0x1C],
        /// `m_fLooking` (Xbox PDB).
        0x48 m_fLooking: f32,
        /// `group` (Xbox PDB): `u16[8]`, first entry.
        0x4C group: u16,
        0x4E padding_4E: [u8; 0xE],
        /// `action` (Xbox PDB): `ANIM_GROUP_ACTION[8]`, first entry.
        0x5C action: i32,
        0x60 padding_60: [u8; 0x1C],
        /// `loopCount` (Xbox PDB): `i32[8]`, first entry.
        0x7C loopCount: i32,
        0x80 padding_80: [u8; 0x1C],
        /// `nextGroup` (Xbox PDB): `u16[8]`, first entry.
        0x9C nextGroup: u16,
        0x9E padding_9E: [u8; 0xE],
        /// `nextLoops` (Xbox PDB): `i32[8]`, first entry.
        0xAC nextLoops: i32,
        0xB0 padding_B0: [u8; 0x1C],
        /// `cSkipUpdate` (Xbox PDB).
        0xCC cSkipUpdate: u8,
        /// `bShutDown` (Xbox PDB).
        0xCD bShutDown: bool,
        0xCE padding_CE: [u8; 2],
        /// `time` (Xbox PDB).
        0xD0 time: f32,
        /// `fLipTime` (Xbox PDB).
        0xD4 fLipTime: f32,
        /// `spManager` (Xbox PDB): `NiPointer<NiControllerManager>`.
        0xD8 spManager: Ptr,
        /// `pAnimSequenceMap` (Xbox PDB):
        /// `NiTPointerMap<unsigned short, AnimSequenceBase*>`.
        0xDC pAnimSequenceMap: Ptr,
        /// `pCurrentSequence` (Xbox PDB): `BSAnimGroupSequence*[8]`, first entry.
        0xE0 pCurrentSequence: Ptr,
        0xE4 padding_E4: [u8; 0x1C],
        /// `pLastMovementSequence` (Xbox PDB).
        0x100 pLastMovementSequence: Ptr,
        /// `kfModelList` (Xbox PDB): `BSSimpleList<KFModel*>`, item then next.
        0x104 kfModelList: u32,
        0x108 padding_108: [u8; 4],
        /// `m_fMoveSpeed` (Xbox PDB).
        0x10C m_fMoveSpeed: f32,
        /// `m_fAttackSpeed` (Xbox PDB).
        0x110 m_fAttackSpeed: f32,
        /// `m_fGlobalTimeMultiplier` (Xbox PDB).
        0x114 m_fGlobalTimeMultiplier: f32,
        /// `m_fReloadModifier` (Xbox PDB).
        0x118 m_fReloadModifier: f32,
        /// `m_fEquipModifier` (Xbox PDB).
        0x11C m_fEquipModifier: f32,
        /// `cSkipNextBlend` (Xbox PDB).
        0x120 cSkipNextBlend: u8,
        0x121 padding_121: u8,
        /// `sQueuedReloadGroup` (Xbox PDB).
        0x122 sQueuedReloadGroup: u16,
        /// `spAnimIdle` (Xbox PDB): `NiPointer<AnimIdle>`.
        0x124 spAnimIdle: Ptr,
        /// `spAnimIdleQueued` (Xbox PDB): `NiPointer<AnimIdle>`.
        0x128 spAnimIdleQueued: Ptr,
        /// `spAnimIdleFreeWhenInactiveA` (Xbox PDB): `NiPointer<AnimIdle>[2]`, first entry.
        0x12C spAnimIdleFreeWhenInactiveA: Ptr,
        0x130 padding_130: [u8; 4],
        /// `replayDelayList` (Xbox PDB): `BSSimpleList<IDLE_REPLAY_DELAY*>`, item then next.
        0x134 replayDelayList: u32,
        0x138 padding_138: [u8; 4],
    }

    /// `AnimIdle` (Xbox PDB), 0x38 bytes on PC as on the Xbox: a `NiRefObject` (vtable and
    /// reference count) and the idle's members. The state (`eFlags`) takes the values 0 (no model
    /// yet), 1 (loaded), 2 (playing) and 3 (done) in the functions below.
    pub struct AnimIdle / AnimIdleImage: 0x38 {
        /// The `NiRefObject` vtable.
        0x00 m_vtable: u32,
        /// `m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `eFlags` (Xbox PDB): `AnimIdle::ANIM_IDLE_ENUM`, the state.
        0x08 eFlags: u32,
        /// `eType` (Xbox PDB): `AnimIdle::PLAY_TYPE_ENUM`.
        0x0C eType: u32,
        /// `spKFModel` (Xbox PDB): `NiPointer<KFModel>`.
        0x10 spKFModel: Ptr,
        /// `eSection` (Xbox PDB): `ANIM_GROUP_SECTION`, the slot (or the combined slot 0x14 or
        /// 0x15) the idle plays in.
        0x14 eSection: u32,
        /// `pSeq` (Xbox PDB): `NiPointer<BSAnimGroupSequence>`.
        0x18 pSeq: Ptr,
        /// `pAnimObj` (Xbox PDB): `TESObjectANIO*[2]`, first entry.
        0x1C pAnimObj: Ptr,
        0x20 padding_20: [u8; 4],
        /// `spAddOnObj` (Xbox PDB): `NiPointer<NiAVObject>[2]`, first entry.
        0x24 spAddOnObj: Ptr,
        0x28 padding_28: [u8; 4],
        /// `pIdleForm` (Xbox PDB): `TESIdleForm*`.
        0x2C pIdleForm: Ptr,
        /// `pAnimation` (Xbox PDB): `Animation*`.
        0x30 pAnimation: Ptr,
        /// `pActor` (Xbox PDB): `Actor*`.
        0x34 pActor: Ptr,
    }

    /// `BSAnimGroupSequence` (Xbox PDB), 0x78 bytes: a `NiControllerSequence` (0x74 bytes) and
    /// the group.
    pub struct BSAnimGroupSequence / BSAnimGroupSequenceImage: 0x78 {
        /// The `NiControllerSequence` base: vtable, reference count and the sequence's members,
        /// only addressed through the sequence pointer.
        0x00 _pad00: [u8; 0x74],
        /// `spAnimGroup` (Xbox PDB): `NiPointer<TESAnimGroup>`.
        0x74 spAnimGroup: Ptr,
    }
}

/// The source file's path the scope guard and the logs name (the `Animation` unit's source).
pub(super) const SOURCE_FILE: u32 = 0x0101_d930;
/// The `NiNode` a scene object exposes as its node (slot 0xc).
pub(super) const SLOT_NODE_AS_NODE: u32 = 0xc;

/// The scope guard (`___EH_TRACE`, `00404eb0` and `00404ee0`): 4 bytes of stack, the tag `0x33`
/// and the source file. Not native; the trace log records them.
const SCOPE_GUARD_SIZE: u32 = 4;
const SCOPE_GUARD_TAG: u32 = 0x33;

/// The virtual slots this batch reads or calls on other objects: the actor's animation (+0x1e4),
/// an `NiObjectNET`'s name (+0x14), a form type's name (+0x130), a process's held object (+0x3e8)
/// and a parent node's detach child (+0xe8).
pub(super) const SLOT_ACTOR_ANIMATION: u32 = 0x1e4;
pub(super) const SLOT_MODEL_NAME: u32 = 0x14;
pub(super) const SLOT_FORM_TYPE_NAME: u32 = 0x130;
pub(super) const SLOT_PROCESS_HELD_OBJECT: u32 = 0x3e8;
pub(super) const SLOT_DETACH_CHILD: u32 = 0xe8;

/// `*(NiPointer*)pointer`: the pointer held by the `NiPointer` at `pointer`.
pub(super) fn pointer_get(e: &mut Engine, pointer: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
}

/// The file name of an `NiObjectNET`: `GetName()` then its `const char*`.
pub(super) fn object_name(e: &mut Engine, object: u32) -> u32 {
    let name = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, object)
    );
    e.call(0x0043_b1b0, &args![name]).u32()
}

/// Runs `body` between the scope guard's constructor (tag `0x33`, source line `line` of the
/// `Animation` unit's source) and its destructor.
pub(super) fn with_scope_guard<R>(
    e: &mut Engine,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, SCOPE_GUARD_TAG, 1u8, SOURCE_FILE, line)
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
        result
    })
}

/// Address of entry `i` of an array field of `Animation`.
fn animation_entry<T>(this: Ptr<Animation>, field: Field<Animation, T>, i: u32, size: u32) -> u32 {
    this.addr().wrapping_add(field.off).wrapping_add(i * size)
}

/// Address of `action[slot]`, `group[slot]`, `loopCount[slot]`, `nextGroup[slot]`,
/// `nextLoops[slot]` and `pCurrentSequence[slot]` (the slot is not range checked, as in the
/// game).
pub(super) fn action_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::action, slot, 4)
}

pub(super) fn group_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::group, slot, 2)
}

pub(super) fn loop_count_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::loopCount, slot, 4)
}

pub(super) fn next_group_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::nextGroup, slot, 2)
}

pub(super) fn next_loops_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::nextLoops, slot, 4)
}

pub(super) fn current_sequence_at(this: Ptr<Animation>, slot: u32) -> u32 {
    animation_entry(this, Animation::pCurrentSequence, slot, 4)
}

/// `pAnimSequenceMap->GetAt(key, &entry)`: the `AnimSequenceBase*` stored for animation group
/// `key`, or `None` when the map has no such key.
pub(super) fn sequence_map_get(e: &mut Engine, this: Ptr<Animation>, key: u16) -> Option<u32> {
    let map = e.get(this, Animation::pAnimSequenceMap).addr();
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        if typed_call!(
            FAMILY,
            0x0049_c390,
            sequence_map::get_at(e, Ptr::new(map), key, cell)
        ) {
            Some(e.mem.u32(cell.addr()))
        } else {
            None
        }
    })
}

/// The `float` at the address a setting-value getter returns for the setting object `setting`
/// (`SETTING_FLOAT_ADDRESS`).
pub(super) fn float_setting(e: &mut Engine, setting: u32) -> f32 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, setting)
    );
    e.mem.f32(address)
}

/// A `double` constant the code loads from `.rdata`.
pub(super) fn double_constant(e: &Engine, address: u32) -> f64 {
    e.global::<f64>(address)
}

/// The `AnimIdle*` at `offset` of `this` (`spAnimIdle` and the queued and free-when-inactive
/// pointers), read through the `NiPointer`.
pub(super) fn idle_in(e: &mut Engine, this: Ptr<Animation>, offset: u32) -> Ptr<AnimIdle> {
    Ptr::new(pointer_get(e, this.addr() + offset))
}

/// The state (`eFlags`) of an idle, read through `0044ddc0` (a leaf).
pub(super) fn idle_state(e: &mut Engine, idle: Ptr<AnimIdle>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, idle))
}

/// A float store of an `f64` local (ADR-0014's float rule): rounded to the nearest float.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn to_float(value: f64) -> f32 {
    value as f32
}

/// The low 16 bits of a word, as the exe's 16-bit stores take them.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn low_16(word: u32) -> u16 {
    word as u16
}

/// The low byte of a word, as the exe's byte stores take them.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn low_8(word: u32) -> u8 {
    word as u8
}

// Typed from 004964d0
/// Sets `AccumRootTranslate` (+0x1c) to the zero vector (`011f426c`; the map has no name for
/// it): three words copied, as the exe's rep movsd loop does.
pub fn reset_accum_root_translate(e: &mut Engine, this: Ptr<Animation>) {
    let target = this.addr() + Animation::AccumRootTranslate.off;
    for i in 0..3u32 {
        let word = e.mem.u32(0x011f_426c + 4 * i);
        e.mem.set_u32(target + 4 * i, word);
    }
}

// Typed from 00496470
/// Marks the rotation of the `NiQuatTransform` at `this` invalid when `valid` is 0: calls
/// `004f5d90` on the rotation (+0xc) with `-FLT_MAX` (the float at `0101d890` negated), which
/// stores it at +4 of the quaternion. The map has no name for it.
pub fn rotation_invalidate(e: &mut Engine, this: Ptr, valid: u8) {
    if valid == 0 {
        let lowest = -e.global::<f32>(0x0101_d890);
        e.call(0x004f_5d90, &args![this.addr() + 0xc, lowest]);
    }
}

// Typed from 004964a0
/// Sets the `NiQuatTransform` scale at +0x1c to `-FLT_MAX` when `valid` is 0.
pub fn scale_invalidate(e: &mut Engine, this: Ptr, valid: u8) {
    if valid == 0 {
        let lowest = -e.global::<f32>(0x0101_d890);
        e.mem.set_f32(this.addr() + 0x1c, lowest);
    }
}

// Typed from 00496500
/// The animation group of the sequence the map entry for `key` offers (virtual slot 0x10),
/// or null when there is no entry for `key`.
pub fn get_tes_anim_group(e: &mut Engine, this: Ptr<Animation>, key: u16) -> Ptr {
    let Some(entry) = sequence_map_get(e, this, key) else {
        return Ptr::NULL;
    };
    let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
    e.call(0x0048_f7f0, &args![sequence]).ptr::<()>()
}

// Typed from 00496550
/// The smallest of 1.0 and the value `00c81b90(object, 0)` gives for `object` and, going up
/// through the parents (`009611e0`), for every object until the one stored at +0xc of `this`
/// (the accumulation root, compared by address). The map has no name for it. Returns the `float`
/// in ST0; the comparisons are plain float compares with no rounding step.
pub fn lowest_parent_value(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    let mut lowest = 1.0f32;
    if !object.is_null() {
        let value = e.call(0x00c8_1b90, &args![object, 0u32]).f32();
        if value < lowest {
            lowest = value;
        }
        if object.addr() != e.mem.u32(this.addr() + Animation::pAccumRoot.off) {
            let parent = Ptr::new(typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, object)
            ));
            let value = typed_call!(FAMILY, 0x0049_6550, lowest_parent_value(e, this, parent));
            if value < lowest {
                lowest = value;
            }
        }
    }
    lowest
}

// Typed from 00496940
/// The controller manager (`spManager`, +0xd8) of an `Animation`.
pub fn manager_of(e: &mut Engine, this: Ptr<Animation>) -> u32 {
    pointer_get(e, this.addr() + Animation::spManager.off)
}

// Typed from 00496960
/// Stores `value` in the byte at +0x14e of `this`.
pub fn actor_add_on_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x14e, value);
}

/// The `NiRefObject` constructor body (`004968b0`, the dispatch family's) and destructor body
/// (`00496910`), as the idles' constructor and destructor build their base and tear it down.
pub(super) fn ref_object_construct(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0049_68b0,
        dispatch::refs::ref_object_new(e, this.cast::<dispatch::layout::RefObject>())
    );
}

pub(super) fn ref_object_drop(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0049_6910,
        dispatch::refs::ref_object_drop(e, this.cast::<dispatch::layout::RefObject>())
    );
}

/// `NiMemObject::operator delete(this, size)` (`00aa1460`, the crt family's) when bit 0 of
/// `flags` is set, as the deleting destructors end.
pub(super) fn delete_when_asked(e: &mut Engine, this: Ptr, flags: u32, size: u32) {
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), size)
        );
    }
}

// Typed from 0049bd90
/// Hands `object` to the animation root (`004f05c0`) when there is one (`005585e0`).
pub fn add_on_removed(e: &mut Engine, this: Ptr<Animation>, object: Ptr) {
    let root = held_at_8(e, this.addr());
    if root != 0 {
        e.call(0x004f_05c0, &args![root, object]);
    }
}

/// The save game (`011de45c`), its writer and reader (`008579b0`, `008579e0`), the skip
/// (`00857bd0`), the block test (`00862110`), the record being written or read (`004fd3e0`,
/// `004fd3c0`), the byte at +0x80 of the save (`008df040`), the form id write and read
/// (`00857a10`, `00857aa0`), the log (`005b5e40`) and the block tag `"KOLB"`.
pub(super) const SAVE_GAME_OBJECT: u32 = 0x011d_e45c;
const SAVE_USES_BLOCKS: u32 = 0x0086_2110;
const SAVE_DIAGNOSTICS_OBJECT: u32 = 0x011d_e4e8;
const LOG: u32 = 0x005b_5e40;
const LOG_SAVE_BLOCK_TOO_BIG: u32 = 0x0101_5318;

/// Logs, when the diagnostics setting is on, how many bytes the save function wrote since
/// `start`: the record being written names its form when there is one.
pub(super) fn log_written_since(
    e: &mut Engine,
    start: u32,
    line: u32,
    form_format: u32,
    plain_format: u32,
) {
    let diagnostics = setting_byte(e, SAVE_DIAGNOSTICS_OBJECT);
    if e.mem.u8(diagnostics) == 0 {
        return;
    }
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    let end = word_at_14(e, save);
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    let record = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(save))
    );
    let written = end.wrapping_sub(start);
    if record != 0 {
        let form_id = e.mem.u32(record);
        let kind = form_by_id(e, form_id);
        let name = e.vcall(kind, SLOT_FORM_TYPE_NAME, &args![]).u32();
        let flags = e.mem.u32(record + 5);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words form_format, written, form_id, name, flags, line, SOURCE_FILE);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words plain_format, written, line, SOURCE_FILE);
    }
}

/// At the end of a save function: when the game saves in blocks, patches the 16-bit length at
/// `block_start` (a block longer than 0xffff is logged) with the bytes written since.
pub(super) fn finish_save_block(e: &mut Engine, block_start: u32, line: u32) {
    let save = e.global::<u32>(SAVE_GAME_OBJECT);
    if e.call(SAVE_USES_BLOCKS, &args![save]).bool() {
        let save = e.global::<u32>(SAVE_GAME_OBJECT);
        let end = word_at_14(e, save);
        if end > block_start.wrapping_add(0xffff) {
            e.call(LOG, &args![LOG_SAVE_BLOCK_TOO_BIG, SOURCE_FILE, line]);
        }
        e.mem
            .set_u16(block_start, low_16(end.wrapping_sub(block_start)));
    }
}

// ---- The native callees the family's functions share, each wrapped once ------------------

/// The dynamic cast (`00653270`).
pub(super) fn cast_if(e: &mut Engine, table: u32, word: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, table, word)
    )
}

/// The first controller of an object (`0043b230`).
pub(super) fn first_controller(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr()
}

/// The next controller of a controller (`004a8a90`).
pub(super) fn next_controller(e: &mut Engine, controller: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, Ptr::new(controller))
    )
}

/// The child count of a node (`0043b480`).
pub(super) fn child_count(e: &mut Engine, node: u32) -> u32 {
    u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(node))
    ))
}

/// The child `index` of a node (`0043b4a0`).
pub(super) fn child_at(e: &mut Engine, node: u32, index: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, Ptr::new(node), index)
    )
    .addr()
}

/// The child `index` of a node's array (`0045bc00`).
pub(super) fn node_child_at(e: &mut Engine, node: u32, index: u32) -> u32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, Ptr::new(node), index)
    )
}

/// The controller of an object for a run-time type (`00a5c570`).
pub(super) fn controller_of_kind(e: &mut Engine, object: u32, rtti: u32) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(e, Ptr::new(object), Ptr::new(rtti))
    )
    .addr()
}

/// A controller's interpolators rebuilt (`00a30160`).
pub(super) fn rebuild_interpolators(e: &mut Engine, controller: u32) {
    typed_call!(
        FAMILY,
        0x00a3_0160,
        super::multi_target_transform::rebuild_interpolators(e, Ptr::new(controller))
    );
}

/// The anim action of an actor (`008a7570`).
pub(super) fn anim_action(e: &mut Engine, actor: u32) -> i32 {
    typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, Ptr::new(actor))
    )
}

/// Whether the data handler is clearing data (`004226e0`).
pub(super) fn clearing_data(e: &mut Engine, handler: u32) -> u8 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, handler)
    )
}

/// The kind byte of an animation group (`005f2420`).
pub(super) fn group_kind(e: &mut Engine, group: u32) -> u32 {
    let word = e.mem.u16(group + 0x10);
    let kind = typed_call!(
        FAMILY,
        0x005f_2420,
        super::anim_group::kind(e, Ptr::new(group))
    );
    // The translated body masks the id word through the cdecl `005f2440`; log the same call.
    let _ = typed_call!(FAMILY, 0x005f_2440, super::anim_group::type_of(e, word));
    kind
}

/// The move bits of an animation group (`005f23a0`).
pub(super) fn group_movement(e: &mut Engine, group: u32) -> u32 {
    let word = e.mem.u16(group + 0x10);
    let movement = typed_call!(
        FAMILY,
        0x005f_23a0,
        super::anim_group::movement(e, Ptr::new(group))
    );
    // The translated body masks the id word through the cdecl `005f23c0`; log the same call.
    let _ = typed_call!(FAMILY, 0x005f_23c0, super::anim_group::movement_of(e, word));
    movement
}

/// Whether an animation group kind is an iron sights kind (`005f2750`).
pub(super) fn iron_sights_type(e: &mut Engine, kind: u32) -> bool {
    typed_call!(
        FAMILY,
        0x005f_2750,
        super::anim_group::is_iron_sights_type(e, kind)
    )
}

/// The address of the byte of the setting `setting` (`00408d60`).
pub(super) fn setting_byte(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, setting)
    )
}

/// The form of an id (`004839c0`).
pub(super) fn form_by_id(e: &mut Engine, id: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, id)
    )
}

/// The word at +0x14 of an object (the save game's position, the time scale's milliseconds;
/// `00825c00`).
pub(super) fn word_at_14(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, Ptr::new(object))
    )
}

/// The word at +0x8 of an object (a model's anim group, an animation's root; `005585e0`).
pub(super) fn held_at_8(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, Ptr::new(object))
    )
}

/// The word at +0x2c of an object (an idle's form; `0055b980`).
pub(super) fn word_at_2c(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, object)
    )
}

/// A controller manager's active flag set or cleared (`0047aa40`).
pub(super) fn manager_set_active(e: &mut Engine, manager: u32, set: u8) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0047_aa40,
        crate::game_update::cell_frame::manager_set_active(e, manager, set)
    );
}

/// `operator new(size)` (`00401000`).
pub(super) fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
    .addr()
}

/// The `NiMemObject` allocation of `size` bytes (`00aa13e0`).
pub(super) fn ni_allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, size)
    )
}

/// `operator delete(object)` (`00401030`).
pub(super) fn operator_delete(e: &mut Engine, object: u32) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(object))
    );
}

/// The run-time cast of `object` to the type `target` (`00ec43fb`).
pub(super) fn rt_dyn_cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, object, 0, source, target, 0)
    )
}

/// A simple list emptied (`00470470`).
pub(super) fn list_clear(e: &mut Engine, list: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, Ptr::new(list))
    );
}

/// A sequence's phase set, its controllers updated (`00a328b0`).
pub(super) fn sequence_set_phase(e: &mut Engine, sequence: u32, phase: f32) {
    typed_call!(
        FAMILY,
        0x00a3_28b0,
        super::sequence_update::set_phase(e, Ptr::new(sequence), phase, 1)
    );
}

/// A sequence updated to `time`, its controllers updated (`00a34ba0`).
pub(super) fn sequence_update_to(e: &mut Engine, sequence: u32, time: f32) {
    e.call(0x00a3_4ba0, &args![sequence, time, 1u32]);
}

/// The bip nodes of a root updated, all but the bip itself (`004f0040`).
pub(super) fn bip_update_all_but_bip(e: &mut Engine, root: u32, time: f32) {
    typed_call!(
        FAMILY,
        0x004f_0040,
        super::bip::update_all_but_bip(e, Ptr::new(root), time)
    );
}

/// A root's scene graph updated without the controllers (`00493bd0`).
pub(super) fn update_scene_graph_no_controller(e: &mut Engine, this: u32) {
    typed_call!(
        FAMILY,
        0x0049_3bd0,
        super::queued::update_scene_graph_no_controller(e, Ptr::new(this))
    );
}
