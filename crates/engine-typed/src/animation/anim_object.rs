//! The `Animation` object and the sequence containers around it, from the shared
//! animation code (`0048ee70` to `00496440`): the `AnimSequenceBase` family
//! (`AnimSequenceSingle` holds one sequence, `AnimSequenceMultiple` a list of them), the
//! `Animation` object's constructor and destructor, its group registration and playback, its
//! per-frame `Update` and the movement and scene graph steps around it, and the small transform
//! and text-key helpers it uses.
//!
//! The `as` casts below are the exe's own truncating stores (a byte of a flag word, a float
//! rounded from a wide result, a slot index cut to a `u16`); [`low_byte`], [`low_half`],
//! [`narrow`] and [`word_index`] are where they live, each with the lint allowed.

use super::{queued, FAMILY};
use crate::ai_queries;
use crate::dispatch;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{self, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The low byte of a word, as the exe's 8-bit store takes it.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The low 16 bits of a word, as the exe's 16-bit store takes them.
#[allow(clippy::cast_possible_truncation)]
fn low_half(word: u32) -> u16 {
    word as u16
}

/// An `f64` the exe stores as a float, rounded once.
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// A table index as the exe's 32-bit pointer arithmetic takes it.
#[allow(clippy::cast_possible_truncation)]
fn word_index(index: usize) -> u32 {
    index as u32
}

// ---- The sequence containers -------------------------------------------------------------

/// The fields of the sequence containers (`AnimSequenceSingle` and `AnimSequenceMultiple`, both
/// 8 bytes): the vtable at +0 and the held sequence or list at +4.
const HELD: u32 = 0x4;
/// `BSAnimGroupSequence`'s animation group (`NiPointer<TESAnimGroup>`), 0x78-byte class.
const SEQUENCE_GROUP: u32 = 0x74;
/// The three vtables of the container classes and the base destructor body.
const VTABLE_SINGLE: u32 = 0x0101_d8c8;
const VTABLE_BASE: u32 = 0x0101_d8e8;
const VTABLE_MULTIPLE: u32 = 0x0101_d908;
const BASE_DESTRUCT: u32 = 0x0048_ef40;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const NI_POINTER_INIT: u32 = 0x0063_3c90;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const REF_ADD: u32 = 0x0040_f6e0;
const REF_RELEASE: u32 = 0x0040_1970;
const OBJECT_NAME: u32 = 0x0041_3f40;
const FIXED_STRING_CSTR: u32 = 0x0043_b1b0;
const STRCPY_S: u32 = 0x0040_6d30;
const STRCPY: u32 = 0x0040_46f0;
const STRCAT: u32 = 0x00ec_6380;
const STRCHR: u32 = 0x0043_b9d0;
const STRRCHR: u32 = 0x00ec_6e30;
const STRICMP: u32 = 0x0040_4dc0;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_REMOVE: u32 = 0x0044_5370;
const LIST_NEXT: u32 = 0x007b_52d0;
const LIST_ITEM_ADDRESS: u32 = 0x0063_17a0;
const LIST_ADD_HEAD: u32 = 0x0055_97d0;
const LIST_REMOVE: u32 = 0x0049_c0b0;
const LIST_IS_EMPTY: u32 = 0x0076_b610;
const LIST_DESTRUCT: u32 = 0x0054_da00;
const LIST_CONSTRUCT: u32 = 0x0071_8d90;
const RANDOM: u32 = 0x0048_7f50;
const SUFFIX_KIND_5: u32 = 0x0101_d92c;
const SUFFIX_KIND_6: u32 = 0x0101_d924;

/// `*(NiPointer*)pointer`: the pointer held by the `NiPointer` at `pointer`
/// (`00559450`, the leaf family's word at 0).
pub(super) fn ni_pointer_get(e: &mut Engine, pointer: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
}

/// The `ModelLoader` singleton.
pub(super) fn model_loader(e: &Engine) -> u32 {
    e.global(MODEL_LOADER)
}

/// The file name of an `NiObjectNET`: `GetName()` then its `const char*`.
pub(super) fn object_name(e: &mut Engine, object: u32) -> u32 {
    let name = e.call(OBJECT_NAME, &args![object]).u32();
    e.call(FIXED_STRING_CSTR, &args![name]).u32()
}

// Typed from 0048ee70
/// `AnimSequenceSingle`'s destructor body: sets its vtable, and when a sequence is held, unloads
/// its model by file name from the `ModelLoader` and releases it; then the base destructor. The
/// compiler's exception-unwinding frame is not translated.
pub fn single_destructor(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    e.mem.set_u32(a, VTABLE_SINGLE);
    let sequence = e.mem.u32(a + HELD);
    if sequence != 0 {
        e.with_stack(0x104, |e, buffer| {
            let name = object_name(e, sequence);
            e.call(STRCPY_S, &args![buffer, 0x104u32, name]);
            let sequence = e.mem.u32(a + HELD);
            e.call(REF_RELEASE, &args![sequence]);
            let loader = model_loader(e);
            typed_call!(FAMILY, 0x0048_eff0, unload_model(e, loader, buffer.addr()));
        });
    }
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 0048ef60
/// `AnimSequenceBase::_scalar_deleting_destructor_` (Xbox PDB): the base destructor body, then
/// `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0048ef90
/// `AnimSequenceSingle`'s implementation of two folded virtual functions (`GetSequenceToPlay` at
/// +0x10 and `GetSequence` at +0x14): the held sequence, whatever the argument.
pub fn single_sequence(e: &mut Engine, this: Ptr, _unused_argument: u32) -> Ptr {
    Ptr::new(e.mem.u32(this.addr() + HELD))
}

// Typed from 0048efb0
/// `AnimSequenceSingle::GetSequenceIndex` (slot +0x18): always `0xff` ("no index"), whatever the
/// argument.
pub fn single_sequence_index(_e: &mut Engine, _this: Ptr, _unused_argument: u32) -> u8 {
    0xff
}

// Typed from 0048efc0
/// `AnimSequenceSingle::_scalar_deleting_destructor_` (Xbox PDB): destroys, and frees when bit 0
/// of `flags` is set. Returns `this`.
pub fn single_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0048_ee70, single_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0048eff0
/// Unloads the model named `name` from the `ModelLoader` `loader` (`00445370(name, 1)`).
pub fn unload_model(e: &mut Engine, loader: u32, name: u32) {
    e.call(MODEL_LOADER_REMOVE, &args![loader, name, 1u32]);
}

// Typed from 0048f010
/// `AnimSequenceSingle::SetSequence` (Xbox PDB): replaces the held sequence with `sequence`. The
/// old one is released, and when `free_model` is set its model is first unloaded from the
/// `ModelLoader` by file name; the new one gets a reference.
pub fn single_set_sequence(e: &mut Engine, this: Ptr, sequence: Ptr, free_model: u8) {
    let a = this.addr();
    let old = e.mem.u32(a + HELD);
    if old != 0 {
        if free_model != 0 {
            let name = object_name(e, old);
            let loader = model_loader(e);
            typed_call!(FAMILY, 0x0048_eff0, unload_model(e, loader, name));
        }
        let old = e.mem.u32(a + HELD);
        e.call(REF_RELEASE, &args![old]);
    }
    e.mem.set_u32(a + HELD, sequence.addr());
    let held = e.mem.u32(a + HELD);
    if held != 0 {
        e.call(REF_ADD, &args![held]);
    }
}

// Typed from 0048f080
/// `AnimSequenceSingle::RemoveSequence` (Xbox PDB): when `sequence` is the held one, clears it
/// through `SetSequence(0, free_model)` (virtual call, slot +4) and returns true.
pub fn single_remove_sequence(e: &mut Engine, this: Ptr, sequence: Ptr, free_model: u8) -> bool {
    if e.mem.u32(this.addr() + HELD) == sequence.addr() {
        e.vcall(this.addr(), 4, &args![0u32, free_model]);
        true
    } else {
        false
    }
}

// Typed from 0048f0c0
/// `AnimSequenceMultiple`'s constructor from another sequence container: builds an empty list,
/// moves `other`'s current sequence (`GetSequenceToPlay(-1)`) into it, clears `other`
/// (`SetSequence(0, 0)`) and deletes it. Returns `this`.
///
/// The exe pushes `1, -1` before `GetSequenceToPlay` (+0x10), which pops one word (the -1;
/// `RET 4`); the 1 left on the stack is the second word of `SetSequence` (`RET 8`, which reads
/// only the first), after the sequence pushed at 0048f14f.
pub fn multiple_from_other(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0048_f1b0, base_construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE_MULTIPLE);
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let list = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0048_f200, list_construct(e, Ptr::new(block))).addr()
    };
    e.mem.set_u32(this.addr() + HELD, list);
    let sequence = e
        .vcall(other.addr(), 0x10, &args![0xffff_ffffu32])
        .ptr::<()>();
    typed_call!(
        FAMILY,
        0x0048_f3a0,
        multiple_set_sequence(e, this, sequence, 1)
    );
    e.vcall(other.addr(), 4, &args![0u32, 0u32]);
    if other.addr() != 0 {
        e.vcall(other.addr(), 0, &args![1u32]);
    }
    this
}

// Typed from 0048f1b0
/// `AnimSequenceBase`'s constructor: sets the base vtable. Returns `this`.
pub fn base_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_BASE);
    this
}

// Typed from 0048f1d0
/// `AnimSequenceMultiple::_scalar_deleting_destructor_` (Xbox PDB): destroys, and frees when bit
/// 0 of `flags` is set. Returns `this`.
pub fn multiple_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0048_f220, multiple_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0048f200
/// The empty `NiTList` constructor an `AnimSequenceMultiple` holds (`00718d90`, shared with other
/// lists); returns `this`.
pub fn list_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this]);
    this
}

// Typed from 0048f220
/// `AnimSequenceMultiple`'s destructor body: for every sequence of the list, unloads its model by
/// file name and releases it; then deletes the list and runs the base destructor.
pub fn multiple_destructor(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    e.mem.set_u32(a, VTABLE_MULTIPLE);
    let list = e.mem.u32(a + HELD);
    if list != 0 {
        e.with_stack(0x104, |e, buffer| {
            let mut position = ni_pointer_get(e, list);
            while position != 0 {
                let item = e.call(LIST_ITEM_ADDRESS, &args![list, position]).u32();
                let sequence = e.mem.u32(item);
                let name = object_name(e, sequence);
                e.call(STRCPY_S, &args![buffer, 0x104u32, name]);
                e.call(REF_RELEASE, &args![sequence]);
                let loader = model_loader(e);
                typed_call!(FAMILY, 0x0048_eff0, unload_model(e, loader, buffer.addr()));
                position = e.call(LIST_NEXT, &args![list, position]).u32();
            }
        });
        let list = e.mem.u32(a + HELD);
        if list != 0 {
            typed_call!(
                FAMILY,
                0x0048_f370,
                list_deleting_destructor(e, Ptr::new(list), 1)
            );
        }
    }
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 0048f370
/// Scalar deleting destructor of the `NiTList`: destroys the list, frees it when bit 0 of `flags`
/// is set. Returns `this`.
pub fn list_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(LIST_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0048f3a0
/// `AnimSequenceMultiple::SetSequence` (Xbox PDB): adds a reference to `sequence` and adds it at
/// the head of the list. The second argument the virtual interface passes is not read.
pub fn multiple_set_sequence(e: &mut Engine, this: Ptr, sequence: Ptr, _unused_model: u32) {
    e.call(REF_ADD, &args![sequence]);
    let list = e.mem.u32(this.addr() + HELD);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), sequence.addr());
        e.call(LIST_ADD_HEAD, &args![list, cell]);
    });
}

// Typed from 0048f3d0
/// `AnimSequenceMultiple::RemoveSequence` (Xbox PDB): releases `sequence` and removes it from the
/// list; when that leaves the list empty, deletes the list and returns true, otherwise false. The
/// second argument the virtual interface passes is not read.
pub fn multiple_remove_sequence(
    e: &mut Engine,
    this: Ptr,
    sequence: Ptr,
    _unused_model: u32,
) -> bool {
    e.call(REF_RELEASE, &args![sequence]);
    let list = e.mem.u32(this.addr() + HELD);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), sequence.addr());
        e.call(LIST_REMOVE, &args![list, cell]);
    });
    let list = e.mem.u32(this.addr() + HELD);
    if e.call(LIST_IS_EMPTY, &args![list]).bool() {
        let list = e.mem.u32(this.addr() + HELD);
        if list != 0 {
            typed_call!(
                FAMILY,
                0x0048_f370,
                list_deleting_destructor(e, Ptr::new(list), 1)
            );
        }
        e.mem.set_u32(this.addr() + HELD, 0);
        true
    } else {
        false
    }
}

// Typed from 0048f450
/// `AnimSequenceMultiple::GetSequenceToPlay` (Xbox PDB): the sequence at `index` (a signed byte),
/// or a random one (`random % count`) when `index` is -1 or past the end; 0 when the list runs out
/// first. A random pick from an empty list divides by zero, as in the game.
pub fn multiple_sequence_to_play(e: &mut Engine, this: Ptr, index: i8) -> Ptr {
    let list = e.mem.u32(this.addr() + HELD);
    let use_random = if index == -1 {
        true
    } else {
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
        (index as i32 as u32) >= count
    };
    let mut remaining = if use_random {
        let random = e.call(RANDOM, &args![]).u32();
        let list = e.mem.u32(this.addr() + HELD);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
        random % count
    } else {
        index as i32 as u32
    };
    let list = e.mem.u32(this.addr() + HELD);
    let mut position = ni_pointer_get(e, list);
    while position != 0 {
        let item = e.call(LIST_ITEM_ADDRESS, &args![list, position]).u32();
        let sequence = e.mem.u32(item);
        let before = remaining;
        remaining = remaining.wrapping_sub(1);
        if before == 0 {
            return Ptr::new(sequence);
        }
        position = e.call(LIST_NEXT, &args![list, position]).u32();
    }
    Ptr::NULL
}

// Typed from 0048f500
/// `AnimSequenceMultiple::GetCorrespondingSequence` (Xbox PDB): the sequence in the list whose
/// file name (from the last `\`) equals that of `sequence`, case-insensitively. For `kind` 5 and 6
/// the name is first rewritten: the text from the first `_` of the file name is replaced by a
/// fixed suffix and the rest of the original name after its first `_` is appended. 0 when there
/// is no match (or no `\` in the name).
pub fn multiple_corresponding_sequence(e: &mut Engine, this: Ptr, sequence: Ptr, kind: i32) -> Ptr {
    let list = e.mem.u32(this.addr() + HELD);
    let mut position = ni_pointer_get(e, list);
    let full_name = object_name(e, sequence.addr());
    let file_name = e.call(STRRCHR, &args![full_name, 0x5cu32]).u32();
    if file_name == 0 {
        return Ptr::NULL;
    }
    e.with_stack(0x104, |e, buffer| {
        let mut wanted = file_name;
        let suffix = match kind {
            5 => Some(SUFFIX_KIND_5),
            6 => Some(SUFFIX_KIND_6),
            _ => None,
        };
        if let Some(suffix) = suffix {
            e.call(STRCPY, &args![buffer, file_name]);
            let underscore = e.call(STRCHR, &args![buffer, 0x5fu32]).u32();
            if underscore != 0 {
                e.call(STRCPY, &args![underscore, suffix]);
                let tail = e.call(STRCHR, &args![file_name, 0x5fu32]).u32();
                e.call(STRCAT, &args![buffer, tail]);
            } else {
                e.call(STRCAT, &args![buffer, suffix]);
            }
            wanted = buffer.addr();
        }
        while position != 0 {
            let item = e.call(LIST_ITEM_ADDRESS, &args![list, position]).u32();
            let candidate = e.mem.u32(item);
            let candidate_path = object_name(e, candidate);
            let candidate_name = e.call(STRRCHR, &args![candidate_path, 0x5cu32]).u32();
            if candidate_name != 0 && e.call(STRICMP, &args![candidate_name, wanted]).i32() == 0 {
                return Ptr::new(candidate);
            }
            position = e.call(LIST_NEXT, &args![list, position]).u32();
        }
        Ptr::NULL
    })
}

// Typed from 0048f720
/// `AnimSequenceMultiple::GetSequenceIndex` (Xbox PDB): the position of `sequence` in the list as
/// a byte, `0xff` when it is not there.
pub fn multiple_sequence_index(e: &mut Engine, this: Ptr, sequence: Ptr) -> u8 {
    let list = e.mem.u32(this.addr() + HELD);
    let mut position = ni_pointer_get(e, list);
    let mut index = 0u8;
    while position != 0 {
        let item = e.call(LIST_ITEM_ADDRESS, &args![list, position]).u32();
        if e.mem.u32(item) == sequence.addr() {
            return index;
        }
        index = index.wrapping_add(1);
        position = e.call(LIST_NEXT, &args![list, position]).u32();
    }
    0xff
}

// Typed from 0048f790
/// `AnimSequenceMultiple::GetSequence` (Xbox PDB): the sequence of the list whose animation group
/// is `group`, or 0.
pub fn multiple_get_sequence(e: &mut Engine, this: Ptr, group: Ptr) -> Ptr {
    let list = e.mem.u32(this.addr() + HELD);
    let mut position = ni_pointer_get(e, list);
    while position != 0 {
        let item = e.call(LIST_ITEM_ADDRESS, &args![list, position]).u32();
        let sequence = e.mem.u32(item);
        if typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence))) == group {
            return Ptr::new(sequence);
        }
        position = e.call(LIST_NEXT, &args![list, position]).u32();
    }
    Ptr::NULL
}

// Typed from 0048f7f0
/// Reads `BSAnimGroupSequence::spAnimGroup` (+0x74). The map names this body
/// `Animation::ZeroGlobalTransform`, a name the linker's folding put on it; the body is the group
/// getter.
pub fn sequence_group(e: &mut Engine, this: Ptr) -> Ptr {
    let group = this.addr() + SEQUENCE_GROUP;
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, group)
    ))
}

// ---- The Animation object ------------------------------------------------------------------

image! {
    /// `Animation` (Xbox PDB), 0x13c bytes on PC as on the Xbox, as far as these functions read
    /// it. The arrays are eight entries: `group` and `nextGroup` of 2 bytes, the others of 4;
    /// `kfModelList` and `replayDelayList` are the two words of an embedded `BSSimpleList`.
    pub struct Animation / AnimationImage: 0x13c {
        /// `m_uFlags` (Xbox PDB).
        0x00 m_uFlags: u8,
        0x01 padding: [u8; 3],
        /// `pActorRef` (Xbox PDB): `TESObjectREFR*`.
        0x04 p_actor_ref: Ptr,
        /// `pAnimRoot` (Xbox PDB): `NiPointer<NiNode>`.
        0x08 p_anim_root: Ptr,
        /// `pAccumRoot` (Xbox PDB): `NiNode*`.
        0x0c p_accum_root: Ptr,
        /// `movementDelta` (Xbox PDB).
        0x10 movement_x: f32,
        0x14 movement_y: f32,
        0x18 movement_z: f32,
        /// `AccumRootTranslate` (Xbox PDB).
        0x1c accum_x: f32,
        0x20 accum_y: f32,
        0x24 accum_z: f32,
        /// `pSoundPriorityBone` (Xbox PDB): `NiAVObject*[8]`.
        0x28 sound_priority_bone: [u32; 8],
        /// `m_fLooking`.
        0x48 m_fLooking: f32,
        /// `group` (Xbox PDB): `u16[8]`.
        0x4c group: [u16; 8],
        /// `action` (Xbox PDB): `ANIM_GROUP_ACTION[8]`.
        0x5c action: [i32; 8],
        /// `loopCount` (Xbox PDB): `i32[8]`.
        0x7c loop_count: [i32; 8],
        /// `nextGroup` (Xbox PDB): `u16[8]`.
        0x9c next_group: [u16; 8],
        /// `nextLoops` (Xbox PDB): `i32[8]`.
        0xac next_loops: [i32; 8],
        /// `cSkipUpdate`.
        0xcc c_skip_update: u8,
        /// `bShutDown`.
        0xcd b_shut_down: bool,
        0xce padding_2: [u8; 2],
        /// `time`.
        0xd0 time: f32,
        /// `fLipTime`.
        0xd4 f_lip_time: f32,
        /// `spManager`: `NiPointer<NiControllerManager>`.
        0xd8 sp_manager: Ptr,
        /// `pAnimSequenceMap`: `NiTPointerMap<unsigned short, AnimSequenceBase*>*`.
        0xdc p_anim_sequence_map: Ptr,
        /// `pCurrentSequence`: `BSAnimGroupSequence*[8]`.
        0xe0 p_current_sequence: [Ptr; 8],
        /// `pLastMovementSequence`.
        0x100 p_last_movement_sequence: Ptr,
        /// `kfModelList`: `BSSimpleList<KFModel*>`.
        0x104 kf_model_list: [u32; 2],
        /// `m_fMoveSpeed`.
        0x10c m_f_move_speed: f32,
        /// `m_fAttackSpeed`.
        0x110 m_f_attack_speed: f32,
        /// `m_fGlobalTimeMultiplier`.
        0x114 m_f_global_time_multiplier: f32,
        /// `m_fReloadModifier`.
        0x118 m_f_reload_modifier: f32,
        /// `m_fEquipModifier`.
        0x11c m_f_equip_modifier: f32,
        /// `cSkipNextBlend`.
        0x120 c_skip_next_blend: u8,
        0x121 padding_3: u8,
        /// `sQueuedReloadGroup`.
        0x122 s_queued_reload_group: u16,
        /// `spAnimIdle`: `NiPointer<AnimIdle>`.
        0x124 sp_anim_idle: Ptr,
        /// `spAnimIdleQueued`.
        0x128 sp_anim_idle_queued: Ptr,
        /// `spAnimIdleFreeWhenInactiveA`: `NiPointer<AnimIdle>[2]`.
        0x12c sp_anim_idle_free_when_inactive: [Ptr; 2],
        /// `replayDelayList`: `BSSimpleList<IDLE_REPLAY_DELAY*>`.
        0x134 replay_delay_list: [u32; 2],
    }
}

image! {
    /// `NiControllerManager` (Xbox PDB), as far as these functions read it: the embedded sequence
    /// array and active set are used by address only, so each is its first word.
    pub struct NiControllerManager / NiControllerManagerImage: 0x6c {
        /// The vtable and the `NiTimeController` part of the object (`NiControllerManager` is a
        /// controller), not read here.
        0x00 head: [u32; 0xd],
        /// `m_kSequenceArray`: `NiTObjectArray<NiPointer<NiControllerSequence>>`.
        0x34 sequence_array: u32,
        0x38 padding: [u32; 3],
        /// `m_kActiveSequences`: `NiTPrimitiveSet<NiPointer<NiControllerSequence>>`.
        0x44 active_sequences: u32,
        0x48 padding_2: [u32; 8],
        /// `m_bCumulative`.
        0x68 cumulative: bool,
        0x69 padding_3: [u8; 3],
    }
}

/// The movement-updated bit of the flag byte and the postponed-scene-graph bit.
const FLAG_MOVEMENT_UPDATED: u8 = 1;
const FLAG_SCENE_GRAPH_PENDING: u8 = 2;

const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const NODE_SET_FLAG: u32 = 0x0043_b370;
const NODE_FIND_OBJECT: u32 = 0x00c4_b310;
const SEQUENCE_BEGIN_TIME: u32 = 0x0075_9450;
const SEQUENCE_END_TIME: u32 = 0x0050_8100;
const SETTING_BYTE_ADDRESS: u32 = 0x0040_8d60;
const SETTING_BYTE_OBJECT: u32 = 0x0126_7c30;
const FLOAT_MAX: u32 = 0x0101_d890;
const ZERO_VECTOR: u32 = 0x011f_426c;
const MANAGER_TARGET: u32 = 0x0055_b980;
const SEQUENCE_ARRAY_COUNT: u32 = 0x0065_8930;
const ACCUM_ROOT_OF_SEQUENCE: u32 = 0x005f_5f80;
const GROUP_SPEED: u32 = 0x005f_4c70;
const FTOL: u32 = 0x00ec_62c0;
const DOUBLE_ZERO: u32 = 0x0101_2060;

/// Address of entry `i` of an array field of `Animation`.
fn animation_entry<T>(
    this: Ptr,
    field: engine_core::ptr::Field<Animation, T>,
    i: u32,
    size: u32,
) -> u32 {
    this.addr().wrapping_add(field.off).wrapping_add(i * size)
}

fn action_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::action, slot, 4)
}
fn group_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::group, slot, 2)
}
fn loop_count_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::loop_count, slot, 4)
}
fn next_group_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::next_group, slot, 2)
}
fn next_loops_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::next_loops, slot, 4)
}
fn current_sequence_at(this: Ptr, slot: u32) -> u32 {
    animation_entry(this, Animation::p_current_sequence, slot, 4)
}

/// `pAnimSequenceMap->GetAt(key, &entry)`: the entry stored for animation group `key`, or `None`.
fn sequence_map_get(e: &mut Engine, this: Ptr, key: u16) -> Option<u32> {
    let map = e.mem.u32(this.addr() + Animation::p_anim_sequence_map.off);
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        if e.call(0x0049_c390, &args![map, key, cell]).bool() {
            Some(e.mem.u32(cell.addr()))
        } else {
            None
        }
    })
}

/// The `float` at the address a setting-value getter returns for the setting object `setting`.
fn float_setting(e: &mut Engine, setting: u32) -> f32 {
    let address = e.call(0x0043_d4d0, &args![setting]).u32();
    e.mem.f32(address)
}

/// `TESAnimGroup::GetType(group)`: the low byte of the group id.
fn group_type(e: &mut Engine, group: u16) -> u32 {
    e.call(GROUP_ID_TYPE, &args![group]).u32()
}

/// A `double` constant the code loads from `.rdata`.
fn double_constant(e: &Engine, address: u32) -> f64 {
    e.global::<f64>(address)
}

/// The type-table column `column` of the animation group type `group_type`.
fn type_column(e: &Engine, column: u32, group_type: u32) -> i32 {
    e.mem
        .i32(column.wrapping_add(group_type.wrapping_mul(0x24)))
}

// Typed from 0048fb20
/// Replaces the bits of `m_uFlags` selected by `mask` with `value` shifted left by `shift` (the
/// shift count taken modulo 32): `(flags & !mask) | (value << shift)`, kept to a byte.
pub fn set_flag_bits(e: &mut Engine, this: Ptr, value: u8, mask: u8, shift: u8) {
    let a = this.addr();
    let flags = u32::from(e.mem.u8(a));
    let flags = (flags & !u32::from(mask)) | (u32::from(value) << (shift & 0x1f));
    e.mem.set_u8(a, low_byte(flags));
}

// Typed from 00490e40
/// `AnimIdle::pSeq` (+0x18): the sequence an idle plays.
pub fn idle_sequence(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x18)
    ))
}

// Typed from 00490f80
/// The pointer at `+0x69c` of the player object.
pub fn player_pointer_at_69c(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x69c)
    ))
}

// Typed from 004902f0
/// Calls `0043b370(flag, 2)` on the animation root node.
pub fn node_set_flag(e: &mut Engine, this: Ptr, flag: u8) {
    e.call(NODE_SET_FLAG, &args![this, flag, 2u32]);
}

// Typed from 00490310
/// Finds the object called `name` under `root` (`00c4b310(root, name, 1)`); the reference is not
/// used.
pub fn find_object(e: &mut Engine, _this: Ptr, root: Ptr, name: u32) -> u32 {
    e.call(NODE_FIND_OBJECT, &args![root, name, 1u32]).u32()
}

// Typed from 00491040
/// The current sequence of animation group `group`: `pCurrentSequence` slot 1 for group 0x14,
/// slot 4 for group 0x15, otherwise slot `group` (not range checked).
pub fn current_sequence_of_group(e: &mut Engine, this: Ptr, group: u32) -> Ptr {
    let slot = match group {
        0x14 => 1,
        0x15 => 4,
        other => other,
    };
    let address = animation_entry(this, Animation::p_current_sequence, slot, 4);
    Ptr::new(e.mem.u32(address))
}

// Typed from 00491090
/// The length of a sequence in seconds: 0.0 for a null sequence, otherwise end minus begin (each
/// read as a float, subtracted wide and rounded to a float).
pub fn sequence_length(e: &mut Engine, sequence: Ptr) -> f32 {
    if sequence.is_null() {
        return 0.0;
    }
    let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
    let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f32();
    narrow(f64::from(end) - f64::from(begin))
}

// Typed from 00493750
/// The signed byte at +0x10 of the object (an interpolator's priority).
pub fn interpolator_priority(e: &mut Engine, this: Ptr) -> i32 {
    i32::from(e.mem.i8(this.addr() + 0x10))
}

// Typed from 00493860
/// Sets (`value` not 0) or clears the movement-updated bit of the animation's flag byte.
pub fn set_movement_updated(e: &mut Engine, this: Ptr, value: u8) {
    typed_call!(
        FAMILY,
        0x0049_3880,
        queued::flag_set(e, this, value, FLAG_MOVEMENT_UPDATED)
    );
}

// Typed from 00493990
/// Whether any bit of `mask` is set in the animation's flag byte at +0.
pub fn flag_test(e: &mut Engine, this: Ptr, mask: u8) -> bool {
    e.mem.u8(this.addr()) & mask != 0
}

// Typed from 00493970
/// Whether the postponed-scene-graph bit is set.
pub fn scene_graph_pending(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0049_3990,
        flag_test(e, this, FLAG_SCENE_GRAPH_PENDING)
    )
}

// Typed from 00493b90
/// Whether the movement-updated bit is set.
pub fn movement_updated(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0049_3990,
        flag_test(e, this, FLAG_MOVEMENT_UPDATED)
    )
}

// Typed from 00495480
/// Stores `value` in the sequence weight at +0x1c (stored quiet), raised to 0 when negative.
pub fn set_sequence_weight(e: &mut Engine, this: Ptr, value: f32) {
    let a = this.addr();
    e.mem.set_u32(a + 0x1c, x87_quiet_bits(value.to_bits()));
    if f64::from(e.mem.f32(a + 0x1c)) < double_constant(e, DOUBLE_ZERO) {
        e.mem.set_f32(a + 0x1c, 0.0);
    }
}

// Typed from 004954c0
/// Sets the last scaled time (+0x48) to -FLT_MAX, the "no time yet" marker.
pub fn reset_last_scaled_time(e: &mut Engine, this: Ptr) {
    let lowest = -e.global::<f32>(FLOAT_MAX);
    e.mem.set_f32(this.addr() + 0x48, lowest);
}

// Typed from 004954e0
/// The larger of the bytes at +0x29 and +0x2a of the animation group.
pub fn max_blend_byte_a(e: &mut Engine, this: Ptr) -> u8 {
    let first = e.mem.u8(this.addr() + 0x29);
    let second = e.mem.u8(this.addr() + 0x2a);
    first.max(second)
}

// Typed from 00495520
/// The larger of the bytes at +0x29 and +0x2b of the animation group.
pub fn max_blend_byte_b(e: &mut Engine, this: Ptr) -> u8 {
    let first = e.mem.u8(this.addr() + 0x29);
    let second = e.mem.u8(this.addr() + 0x2b);
    first.max(second)
}

// Typed from 00495560
/// The word at `this + 0x1c4 + index * 4` (an array in the actor's process object).
pub fn process_array_word(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x1c4)
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}

// Typed from 00495580
/// The byte value of the setting object at `01267c30`.
pub fn setting_byte(e: &mut Engine) -> u8 {
    let address = e
        .call(SETTING_BYTE_ADDRESS, &args![SETTING_BYTE_OBJECT])
        .u32();
    e.mem.u8(address)
}

// Typed from 004955a0
/// The byte at +0x222 of `this` (a ragdoll controller, in the callers).
pub fn ragdoll_byte(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x222)
}

// Typed from 00495f30
/// Reads a sequence's text key list: stores the entry count (+0xc) in `count` and returns the
/// entry array (+0x10).
pub fn text_key_entries(e: &mut Engine, this: Ptr, count: Ptr) -> u32 {
    let entries = e.mem.u32(this.addr() + 0x10);
    let total = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(count.addr(), total);
    entries
}

// Typed from 004941c0
/// Multiplies the three floats at `this` by `1.0 / divisor` and returns `this`, each step done as
/// the x87 does it.
pub fn vector_scale_inverse(e: &mut Engine, this: Ptr, divisor: f32) -> Ptr {
    let inverse = x87::x87_store32(x87::x87_div(1.0, x87::x87_load32(divisor.to_bits())));
    for i in 0..3u32 {
        let address = this.addr() + 4 * i;
        let value = x87::x87_load32(e.mem.u32(address));
        e.mem.set_u32(
            address,
            x87::x87_store32(x87::x87_mul(value, x87::x87_m32(inverse))),
        );
    }
    this
}

// Typed from 00494210
/// The target of the object held in entry `index` of the array at +0x14 (a sequence's
/// interpolator array): the word at +0x2c of the pointer in the 16-byte entry's second word, 0
/// when that is null.
pub fn interpolator_target(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let array = e.mem.u32(this.addr() + 0x14);
    let entry = array.wrapping_add(index << 4).wrapping_add(4);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) == 0 {
        return 0;
    }
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
    e.call(MANAGER_TARGET, &args![object]).u32()
}

// Typed from 00494300
/// The `float` that `005f4c70` gives for the animation group of the sequence stored for group
/// `group`, truncated to an integer through `_ftol2`: 0 when the map has no entry, the entry keeps
/// several sequences or holds no sequence.
pub fn group_speed_as_int(e: &mut Engine, this: Ptr, group: u16) -> i32 {
    let Some(entry) = sequence_map_get(e, this, group) else {
        return 0;
    };
    if !e.vcall(entry, 0xc, &args![]).bool() {
        return 0;
    }
    if e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32() == 0 {
        return 0;
    }
    let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
    let group_object = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
    let speed = e.call(GROUP_SPEED, &args![group_object]).f64();
    e.call(FTOL, &args![speed]).i32()
}

// Typed from 00490d90
/// `NiControllerManager::GetAccumRoot` (Xbox PDB): for a cumulative manager, the accumulation
/// root of the first sequence that has an object; 0 for a non-cumulative manager or none.
pub fn manager_accum_root(e: &mut Engine, this: Ptr) -> Ptr {
    if e.get(
        this.cast::<NiControllerManager>(),
        NiControllerManager::cumulative,
    ) {
        let array = this.addr() + NiControllerManager::sequence_array.off;
        let mut i = 0u32;
        while i < e.call(SEQUENCE_ARRAY_COUNT, &args![array]).u32() {
            let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, array, i));
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, array, i));
                let sequence = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                return e.call(ACCUM_ROOT_OF_SEQUENCE, &args![sequence]).ptr();
            }
            i += 1;
        }
    }
    Ptr::NULL
}

// Typed from 00490e10
/// `AnimSequenceSingle` constructor: base constructor, the single vtable, no sequence. Returns
/// `this`.
pub fn single_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0048_f1b0, base_construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE_SINGLE);
    e.mem.set_u32(this.addr() + HELD, 0);
    this
}

// Typed from 00496440
/// Marks the translation of the `NiQuatTransform` at `this` invalid (the first float becomes
/// `-FLT_MAX`) when `valid` is 0.
pub fn invalidate_translate(e: &mut Engine, this: Ptr, valid: u8) {
    if valid == 0 {
        let lowest = -e.global::<f32>(FLOAT_MAX);
        e.mem.set_f32(this.addr(), lowest);
    }
}

// Typed from 004963b0
/// Copies the three-float vector at `translate` into the translation of the `NiQuatTransform` at
/// `this` and marks it valid.
pub fn set_transform_translate(e: &mut Engine, this: Ptr, translate: Ptr) {
    for i in 0..3u32 {
        let word = e.mem.u32(translate.addr() + 4 * i);
        e.mem.set_u32(this.addr() + 4 * i, word);
    }
    typed_call!(FAMILY, 0x0049_6440, invalidate_translate(e, this, 1));
}

// Typed from 004963e0
/// Copies the four-float quaternion at `rotate` into the rotation (+0xc) of the
/// `NiQuatTransform` at `this` and marks it valid (the validity store is `00496470`, which writes
/// only for 0).
pub fn set_transform_rotate(e: &mut Engine, this: Ptr, rotate: Ptr) {
    for i in 0..4u32 {
        let word = e.mem.u32(rotate.addr() + 4 * i);
        e.mem.set_u32(this.addr() + 0xc + 4 * i, word);
    }
}

// Typed from 00496420
/// Stores `scale` in the scale (+0x1c) of the `NiQuatTransform` at `this` and marks it valid (the
/// validity store is `004964a0`, which writes only for 0).
pub fn set_transform_scale(e: &mut Engine, this: Ptr, scale: f32) {
    e.mem.set_f32(this.addr() + 0x1c, scale);
}

// ---- Groups: AddGroup, GroupLoaded, PlayGroup, StartGroup ---------------------------------

const ANIM_GROUP_ID: u32 = 0x0047_d3b0;
const ANIM_GROUP_SEQUENCE_TYPE: u32 = 0x005f_2420;
const GROUP_ID_TYPE: u32 = 0x005f_2440;
const GROUP_ID_WEAPON: u32 = 0x005f_2400;
const GROUP_ID_IS_IRON_SIGHTS: u32 = 0x005f_2720;
const GROUP_ID_IS_AIM: u32 = 0x005f_2630;
const GROUP_ID_IS_ATTACK: u32 = 0x005f_2540;
const GROUP_WEAPON_TYPE: u32 = 0x005f_23e0;
const GROUP_MOVE_TYPE: u32 = 0x005f_23a0;
const GROUP_BYTE_28: u32 = 0x0097_4d90;
const GROUP_SET_MOVEMENT_VECTOR: u32 = 0x005f_4c40;
const SEQUENCE_TYPE_SLOT: u32 = 0x0119_77e0;
const SEQUENCE_TYPE_CATEGORY: u32 = 0x0119_77e4;
const SEQUENCE_TYPE_NAME: u32 = 0x0119_77d8;
const SEQUENCE_STATE: u32 = 0x0080_41a0;
const SEQUENCE_CYCLE_TYPE: u32 = 0x0059_bb30;
const SEQUENCE_MORPH_COMPATIBLE: u32 = 0x00a3_0c80;
const SEQUENCE_INTERPOLATOR_AT: u32 = 0x0049_37a0;
const SPECIAL_IDLE_WORKING: u32 = 0x0049_8ea0;
const PLAYER_NODE: u32 = 0x0095_0bb0;
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
const PIPBOY_QUERY_OBJECT: u32 = 0x011d_e45c;
const PIPBOY_QUERY: u32 = 0x0047_c850;
const IS_IN_PIPBOY_MENU: u32 = 0x0070_5a00;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
const IS_MENU_ID_VISIBLE: u32 = 0x0070_2680;
const MENU_ID_PIPBOY_WAIT: u32 = 0x40c;
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
const MANAGER_MORPH_FADE: u32 = 0x00a2_e1b0;
const MANAGER_CROSS_FADE: u32 = 0x00a2_e280;
const MANAGER_BLEND_IN: u32 = 0x00a2_f800;
const MANAGER_DEACTIVATE: u32 = 0x0047_b220;
const UPDATE_BIP_ONLY: u32 = 0x0049_bca0;
const NODE_ACCEPTS_OBJECT: u32 = 0x0082_2510;
const TES_GLOBAL: u32 = 0x011d_ea10;
const TES_CHECK: u32 = 0x0045_1530;
const RAGDOLL_REFRESH: u32 = 0x00c7_5b40;
const VATS_OBJECT: u32 = 0x011f_2250;
const SETTING_BLEND_TIME: u32 = 0x011c_56fc;
const SETTING_BLEND_TIME_MENU: u32 = 0x011c_5740;
const SETTING_MOVEMENT_SCALE: u32 = 0x011c_5724;
const WEAPON_NAME_TABLE: u32 = 0x0119_77a4;
const MOVE_NAME_TABLE: u32 = 0x0119_7794;
const DOUBLE_HUNDREDTH: u32 = 0x0101_6408;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_THIRTY: u32 = 0x0101_db88;
const FLOAT_HALF: u32 = 0x0101_6248;
const LOG: u32 = 0x005b_5e40;
const LOG_NO_ACCUM_ROOT: u32 = 0x0101_db48;
const LOG_ANIMATE_IN_PLACE: u32 = 0x0101_daf0;
const LOG_MORPH_TAGS: u32 = 0x0101_dc58;
const LOG_MORPH_CONTROLLERS: u32 = 0x0101_dbe8;
const LOG_MORPH_SELF: u32 = 0x0101_db90;
const SEQUENCE_TYPE_TABLE: u32 = 0x0119_77dc;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
const MENU_MODE_TYPE: u32 = 0x0070_2640;
const SEQUENCE_WORD_58: u32 = 0x0062_86d0;

/// In menu mode, whether the animation's root is the player's node 0; the root and the node are
/// only asked for in menu mode.
fn root_is_first_person_in_menu(e: &mut Engine, animation: u32, player: u32) -> bool {
    if !e.call(IS_IN_MENU_MODE, &args![]).bool() {
        return false;
    }
    let root = ni_pointer_get(e, animation + Animation::p_anim_root.off);
    root == e.call(PLAYER_NODE, &args![player, 0u32]).u32()
}

/// `SetPhase(phase, 0)` of `sequence`.
fn set_sequence_phase(e: &mut Engine, sequence: u32, phase: f32) {
    typed_call!(
        FAMILY,
        0x00a3_28b0,
        super::sequence_update::set_phase(e, Ptr::new(sequence), phase, 0)
    );
}

// Typed from 00493d50
/// `Animation::InitGroupSpeed` (Xbox PDB): for animation group `group`, when the animation has a
/// manager and a sequence for the group (and the group is neither type 1 nor 2), finds the
/// sequence's interpolator that targets the accumulation root; for the sequence categories that
/// move, samples the interpolator's transform at the sequence's start and end times and stores
/// `(end - start) / duration` as the group's movement vector. Logs when there is no accumulation
/// root, and when a group of type 3..14 ends up with a zero speed.
pub fn init_group_speed(e: &mut Engine, this: Ptr, group: Ptr) {
    let a = this.addr();
    let group_id = e.call(ANIM_GROUP_ID, &args![group]).u16();
    let kind = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).i32();
    if ni_pointer_get(e, a + Animation::sp_manager.off) == 0 {
        return;
    }
    let Some(entry) = sequence_map_get(e, this, group_id) else {
        return;
    };
    if kind == 1 || kind == 2 {
        return;
    }
    let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
    let accum_root = typed_call!(
        FAMILY,
        0x0049_0d90,
        manager_accum_root(e, Ptr::new(manager))
    );
    if accum_root.is_null() {
        let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
        let name = object_name(e, root);
        e.call(LOG, &args![LOG_NO_ACCUM_ROOT, name]);
        return;
    }
    let measured = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32() != 0
        && e.mem
            .u8(SEQUENCE_TYPE_TABLE.wrapping_add((kind as u32).wrapping_mul(0x24)))
            == 0
        && matches!(
            type_column(e, SEQUENCE_TYPE_CATEGORY, kind as u32),
            0..=2 | 5..=9
        );
    if measured {
        let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
        e.with_stack(4, |e, sequence_ref| {
            typed_call!(
                FAMILY,
                0x0063_3c90,
                queued::pointer_init(e, sequence_ref, Ptr::new(sequence))
            );
            let mut index = 0u32;
            loop {
                let sequence = e.mem.u32(sequence_ref.addr());
                let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
                if index >= count {
                    break;
                }
                let sequence = e.mem.u32(sequence_ref.addr());
                let target = typed_call!(
                    FAMILY,
                    0x0049_4210,
                    interpolator_target(e, Ptr::new(sequence), index)
                );
                let sequence = e.mem.u32(sequence_ref.addr());
                let accum = e.call(ACCUM_ROOT_OF_SEQUENCE, &args![sequence]).u32();
                if target != accum {
                    index += 1;
                    continue;
                }
                let sequence = e.mem.u32(sequence_ref.addr());
                let interpolator = e
                    .call(SEQUENCE_INTERPOLATOR_AT, &args![sequence, index])
                    .u32();
                let sequence = e.mem.u32(sequence_ref.addr());
                let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f32();
                let sequence = e.mem.u32(sequence_ref.addr());
                let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f32();
                e.with_stack(0x80, |e, records| {
                    let (start, finish, difference) =
                        (records.addr(), records.addr() + 0x20, records.addr() + 0x40);
                    typed_call!(
                        FAMILY,
                        0x0049_4260,
                        super::transform::construct(e, Ptr::new(start))
                    );
                    typed_call!(
                        FAMILY,
                        0x0049_4260,
                        super::transform::construct(e, Ptr::new(finish))
                    );
                    e.vcall(interpolator, 0x8c, &args![begin, 0u32, start]);
                    e.vcall(interpolator, 0x8c, &args![end, 0u32, finish]);
                    if typed_call!(
                        FAMILY,
                        0x0049_42c0,
                        super::transform::translate_valid(e, Ptr::new(start))
                    ) && typed_call!(
                        FAMILY,
                        0x0049_42c0,
                        super::transform::translate_valid(e, Ptr::new(finish))
                    ) {
                        let start_translate =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
                        let finish_translate =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, finish));
                        e.call(
                            VECTOR_SUBTRACT,
                            &args![finish_translate, difference, start_translate],
                        );
                        let duration = narrow(f64::from(end) - f64::from(begin));
                        typed_call!(
                            FAMILY,
                            0x0049_41c0,
                            vector_scale_inverse(e, Ptr::new(difference), duration)
                        );
                        e.call(GROUP_SET_MOVEMENT_VECTOR, &args![group, difference]);
                    }
                });
                break;
            }
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, sequence_ref)
            );
        });
    }
    let kind = group_type(e, group_id);
    if (3..=0xe).contains(&kind) {
        let speed = e.call(GROUP_SPEED, &args![group]).f64();
        if speed == double_constant(e, DOUBLE_ZERO) {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            let name = object_name(e, root);
            let type_of_group = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).u32();
            let type_name = e
                .mem
                .u32(SEQUENCE_TYPE_NAME.wrapping_add(type_of_group.wrapping_mul(0x24)));
            let weapon = e.call(GROUP_WEAPON_TYPE, &args![group]).u32();
            let weapon_name = e
                .mem
                .u32(WEAPON_NAME_TABLE.wrapping_add(weapon.wrapping_mul(4)));
            let movement = e.call(GROUP_MOVE_TYPE, &args![group]).u32();
            let movement_name = e
                .mem
                .u32(MOVE_NAME_TABLE.wrapping_add(movement.wrapping_mul(4)));
            e.call(
                LOG,
                &args![
                    LOG_ANIMATE_IN_PLACE,
                    movement_name,
                    weapon_name,
                    type_name,
                    name
                ],
            );
        }
    }
}

// Typed from 004946a0
/// `Animation::AddGroup` (Xbox PDB): registers animation group `group`. When slot 1 has no group
/// and no group is queued for it, and the group's id has a zero low byte (type 0), the id is
/// queued as slot 1's next group. Then the group's speed is initialized. Does nothing for a null
/// group.
pub fn add_group(e: &mut Engine, this: Ptr, group: Ptr) {
    if group.is_null() {
        return;
    }
    if e.mem.u16(group_at(this, 1)) == 0xff && e.mem.u16(next_group_at(this, 1)) == 0xff {
        let id = e.call(ANIM_GROUP_ID, &args![group]).u16();
        if id == 0 {
            let id = e.call(ANIM_GROUP_ID, &args![group]).u16();
            e.mem.set_u16(next_group_at(this, 1), id);
        }
    }
    typed_call!(FAMILY, 0x0049_3d50, init_group_speed(e, this, group));
}

// Typed from 00494710
/// `Animation::GroupLoaded` (Xbox PDB): whether the animation sequence map has an entry for group
/// `group`.
pub fn group_loaded(e: &mut Engine, this: Ptr, group: u16) -> bool {
    sequence_map_get(e, this, group).is_some()
}

// Typed from 00494740
/// `Animation::PlayGroup` (Xbox PDB): plays group `group` in `slot` (-1 = the slot of the group's
/// type; 0x14 and 0x15 stand for 1 and 4). For the categories 0..2, `mode` 0 queues it as the
/// slot's next group with `loops` loops and `mode` 1 starts it now; for the categories 3..10 it
/// always starts now. Starting calls `StartGroup` and `UpdateBipOnly`. Returns the started
/// sequence, 0 when nothing was started.
pub fn play_group(e: &mut Engine, this: Ptr, group: u16, mode: i32, loops: i32, slot: i32) -> u32 {
    let kind = group_type(e, group);
    let wanted = if slot == -1 {
        type_column(e, SEQUENCE_TYPE_SLOT, kind)
    } else {
        slot
    };
    let mut started = 0u32;
    let wanted = match wanted {
        0x14 => 1,
        0x15 => 4,
        other => other,
    };
    if kind == 0xff {
        return started;
    }
    let category = type_column(e, SEQUENCE_TYPE_CATEGORY, kind) as u32;
    if category > 10 {
        return started;
    }
    let slot_index = wanted as u32;
    if category <= 2 {
        if mode == 0 {
            e.mem.set_u16(next_group_at(this, slot_index), group);
            e.mem.set_i32(next_loops_at(this, slot_index), loops);
        } else if mode == 1 {
            e.mem.set_u16(next_group_at(this, slot_index), 0xff);
            e.mem.set_i32(loop_count_at(this, slot_index), loops);
            started = typed_call!(FAMILY, 0x0049_48c0, start_group(e, this, group, slot)).addr();
            let time = e.mem.f32(this.addr() + Animation::time.off);
            e.call(UPDATE_BIP_ONLY, &args![this, time, 0u32, 1u32]);
        }
    } else {
        started = typed_call!(FAMILY, 0x0049_48c0, start_group(e, this, group, slot)).addr();
        let time = e.mem.f32(this.addr() + Animation::time.off);
        e.call(UPDATE_BIP_ONLY, &args![this, time, 0u32, 1u32]);
    }
    started
}

// Typed from 004948c0
/// `Animation::StartGroup` (Xbox PDB): starts group `group` in `slot` (-1 = the slot of the
/// group's type). Takes the sequence the map holds for the group; for slots 5 and 6 of a
/// container that keeps several sequences it asks `GetCorrespondingSequence` for the one matching
/// slot 4's current sequence. Returns what `StartGroup_ov2` returns, 0 for group 0xff or one the
/// map does not know.
pub fn start_group(e: &mut Engine, this: Ptr, group: u16, slot: i32) -> Ptr {
    if group == 0xff {
        return Ptr::NULL;
    }
    let Some(entry) = sequence_map_get(e, this, group) else {
        return Ptr::NULL;
    };
    let wanted = if slot == -1 {
        let kind = group_type(e, group);
        type_column(e, SEQUENCE_TYPE_SLOT, kind)
    } else {
        slot
    };
    let sequence = if (5..=6).contains(&wanted) && !e.vcall(entry, 0xc, &args![]).bool() {
        let current = e.mem.u32(current_sequence_at(this, 4));
        typed_call!(
            FAMILY,
            0x0048_f500,
            multiple_corresponding_sequence(e, Ptr::new(entry), Ptr::new(current), wanted)
        )
    } else {
        e.vcall(entry, 0x10, &args![0xffff_ffffu32]).ptr()
    };
    typed_call!(
        FAMILY,
        0x0049_49a0,
        start_group_ov2(e, this, sequence, group, slot)
    )
}

// Typed from 004949a0
/// `Animation::StartGroup_ov2` (Xbox PDB): puts `sequence` (the sequence of group `group`) into
/// slot `slot_arg` (-1 = the slot of the group's type; 0x14 and 0x15 stand for 1 and 4),
/// replacing the slot's current sequence. Returns `sequence`, or 0 when it is null, the group is
/// 0xff, a special idle is already working on it, or a non-player's first slot is asked to
/// replace an animating sequence.
///
/// In order: sets the sequence weight for the weapon slots (4..6); resolves what happens to the
/// slot's current sequence (cleared, kept for a cross-fade, or cleared together with slots 5 and
/// 6); stores the group and sequence in the slot; checks whether the two sequences can be morphed
/// (same controller count and morph tags, logging when not); picks the blend time (the setting,
/// or the longer of the groups' blend frames over 30, or the menu setting; zero when the previous
/// group was an attack of the player's, when `cSkipNextBlend` is set, or when the slot is
/// replaced right away), divided by the movement scale setting; and activates the sequence
/// through the manager (a morph fade, a cross-fade, an immediate activation or a blend-in). A
/// replaced sequence that is animating is deactivated. `action[slot]` returns to 0.
/// The compiler's exception-unwinding frame is not translated.
pub fn start_group_ov2(e: &mut Engine, this: Ptr, sequence: Ptr, group: u16, slot_arg: i32) -> Ptr {
    let a = this.addr();
    let sequence = sequence.addr();
    if e.call(SPECIAL_IDLE_WORKING, &args![this, sequence]).bool() {
        return Ptr::NULL;
    }
    let kind = group_type(e, group);
    let reference = e.mem.u32(a + Animation::p_actor_ref.off);
    let mut slot = slot_arg;
    if slot == -1 {
        slot = type_column(e, SEQUENCE_TYPE_SLOT, kind);
    }
    let requested = slot;
    if slot == 0x14 {
        slot = 1;
    } else if slot == 0x15 {
        slot = 4;
    }
    let slot_index = slot as u32;
    let mut current = e.mem.u32(current_sequence_at(this, slot_index));
    let previous_group = e.mem.u16(group_at(this, slot_index));
    let previous_type = group_type(e, previous_group);
    let mut morph = false;
    let mut current_state = 0;
    if current != 0 {
        current_state = e.call(SEQUENCE_STATE, &args![current]).i32();
    }
    if sequence == 0 || group == 0xff {
        return Ptr::NULL;
    }

    let player: u32 = e.global(PLAYER_SINGLETON);
    if slot == 4 || slot == 5 || slot == 6 {
        if reference == player
            && this.addr() == e.call(PLAYER_GET_ANIMATION, &args![player, 1u32]).u32()
        {
            let weight = if slot == 4 { 1.0 } else { 0.0 };
            typed_call!(
                FAMILY,
                0x0049_5480,
                set_sequence_weight(e, Ptr::new(sequence), weight)
            );
        } else {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
            let mut weight_unset = true;
            let aims = e.call(GROUP_ID_IS_AIM, &args![low_half(kind)]).bool();
            if (aims || e.call(GROUP_ID_IS_ATTACK, &args![low_half(kind)]).bool())
                && process != 0
                && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32 <= 1
            {
                let held = typed_call!(
                    FAMILY,
                    0x0049_5560,
                    process_array_word(e, Ptr::new(process), slot - 4)
                );
                if held != 0 {
                    let weight = typed_call!(
                        FAMILY,
                        0x0049_5460,
                        super::transform::scale_of(e, Ptr::new(held))
                    );
                    typed_call!(
                        FAMILY,
                        0x0049_5480,
                        set_sequence_weight(e, Ptr::new(sequence), weight)
                    );
                    weight_unset = false;
                }
            }
            if weight_unset && (slot == 5 || slot == 6) {
                typed_call!(
                    FAMILY,
                    0x0049_5480,
                    set_sequence_weight(e, Ptr::new(sequence), 0.0)
                );
            }
        }
    }
    if e.call(SEQUENCE_STATE, &args![sequence]).i32() == 3 {
        e.vcall(sequence, 0x8c, &args![0.0f32, 0u32]);
    }

    let state = e.call(SEQUENCE_STATE, &args![sequence]).i32();
    let replaced_in_place = (state != 0
        && e.call(SEQUENCE_CYCLE_TYPE, &args![sequence]).u32() == 0)
        || (e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1 && sequence == current);
    if replaced_in_place
        && (!e.call(IS_IN_MENU_MODE, &args![]).bool()
            || e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1)
    {
        e.mem.set_i32(action_at(this, slot_index), 0);
        typed_call!(
            FAMILY,
            0x0049_54c0,
            reset_last_scaled_time(e, Ptr::new(sequence))
        );
        return Ptr::new(sequence);
    }

    let pipboy_object: u32 = e.global(PIPBOY_QUERY_OBJECT);
    let skip_clearing = root_is_first_person_in_menu(e, a, player)
        && !e.call(PIPBOY_QUERY, &args![pipboy_object]).bool()
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 0;
    if !skip_clearing {
        let mut handled = false;
        if e.call(IS_IN_PIPBOY_MENU, &args![]).bool() {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            let second_node = e.call(PLAYER_NODE, &args![player, 1u32]).u32();
            if root == second_node && kind == 1 && slot_arg == 0 && current != 0 {
                typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, requested, 0.0));
                current = 0;
                e.mem.set_u8(a + Animation::c_skip_next_blend.off, 1);
                handled = true;
            }
        }
        if !handled {
            if current != 0 && slot == 2 {
                let held_group =
                    typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(current)));
                let held_type = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![held_group]).i32();
                if kind == 0xe2 || (kind == 0xf0 && (0xe6..=0xeb).contains(&held_type)) {
                    typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, requested, 0.0));
                    current = 0;
                }
            } else if current_state != 0 && current != 0 {
                if current_state == 1 {
                    if requested != slot
                        || e.mem.i8(a + Animation::c_skip_next_blend.off) != 0
                        || e.call(SEQUENCE_STATE, &args![sequence]).i32() != 0
                    {
                        typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, requested, 0.0));
                    } else if requested == 4
                        && (kind as i32 <= 0x19 || kind as i32 > 0xd4)
                        && !e.call(GROUP_ID_IS_AIM, &args![low_half(kind)]).bool()
                    {
                        typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, 5, 0.0));
                        typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, 6, 0.0));
                    }
                } else {
                    if reference != player && slot == 1 {
                        return Ptr::NULL;
                    }
                    typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, requested, 0.0));
                    current = 0;
                }
            }
        }
    }

    e.mem.set_u16(group_at(this, slot_index), group);
    e.mem
        .set_u32(current_sequence_at(this, slot_index), sequence);
    // The seam after the slot's stores (`0x494E19`, ADR-0016): JIP LN NVSE's SetAnimGroup hook,
    // which makes the same two stores and then runs the play-group events, with the animation,
    // the group, its type and the actor.
    if e.hook_users(engine_core::extend::Hook::SetAnimGroup) != 0 {
        e.site(0x0049_4e19, &[a, u32::from(group), kind, reference]);
    }

    // Whether the new sequence can be morphed from the old one.
    if !root_is_first_person_in_menu(e, a, player) && sequence != 0 && current != 0 {
        let new_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
        let old_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(current)));
        e.with_stack(4, |e, new_ref| {
            typed_call!(
                FAMILY,
                0x0063_3c90,
                queued::pointer_init(e, new_ref, new_group)
            );
            e.with_stack(4, |e, old_ref| {
                typed_call!(
                    FAMILY,
                    0x0063_3c90,
                    queued::pointer_init(e, old_ref, old_group)
                );
                let old_group = e.mem.u32(old_ref.addr());
                if e.call(GROUP_BYTE_28, &args![old_group]).u8() as i8 != 0 {
                    let old_group = e.mem.u32(old_ref.addr());
                    let old_value = e.call(GROUP_BYTE_28, &args![old_group]).u8() as i8;
                    let new_group = e.mem.u32(new_ref.addr());
                    let new_value = e.call(GROUP_BYTE_28, &args![new_group]).u8() as i8;
                    if old_value == new_value {
                        let old_count =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
                        let new_count =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
                        if old_count == new_count {
                            if e.call(SEQUENCE_MORPH_COMPATIBLE, &args![sequence, current])
                                .bool()
                            {
                                morph = true;
                            } else {
                                let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
                                let root_name = object_name(e, root);
                                let new_name = object_name(e, sequence);
                                let old_name = object_name(e, current);
                                e.call(LOG, &args![LOG_MORPH_TAGS, old_name, new_name, root_name]);
                            }
                        } else {
                            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
                            let root_name = object_name(e, root);
                            let new_count = typed_call!(
                                leaf::FAMILY,
                                0x0084_e3a0,
                                leaf::word_at_c(e, sequence)
                            );
                            let new_name = object_name(e, sequence);
                            let old_count =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
                            let old_name = object_name(e, current);
                            e.call(
                                LOG,
                                &args![
                                    LOG_MORPH_CONTROLLERS,
                                    old_name,
                                    old_count,
                                    new_name,
                                    new_count,
                                    root_name
                                ],
                            );
                        }
                    }
                }
                if morph && sequence == current {
                    let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
                    let root_name = object_name(e, root);
                    let name = object_name(e, current);
                    e.call(LOG, &args![LOG_MORPH_SELF, name, root_name]);
                    morph = false;
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_cec0,
                    dispatch::refs::release_held(e, old_ref)
                );
            });
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, new_ref)
            );
        });
    }

    // The blend time.
    let mut blend = float_setting(e, SETTING_BLEND_TIME);
    let mut frames = 0u8;
    if current != 0 {
        let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(current)));
        frames = typed_call!(FAMILY, 0x0049_5520, max_blend_byte_b(e, group));
    }
    let new_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
    if typed_call!(FAMILY, 0x0049_54e0, max_blend_byte_a(e, new_group)) > frames {
        let new_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
        frames = typed_call!(FAMILY, 0x0049_54e0, max_blend_byte_a(e, new_group));
    }
    if frames != 0 {
        let thirty = double_constant(e, DOUBLE_THIRTY);
        blend = narrow(f64::from(frames) / thirty);
    }
    let mut menu_blend = false;
    if e.call(IS_IN_MENU_MODE, &args![]).bool() {
        let object = typed_call!(
            FAMILY,
            0x0049_0f80,
            player_pointer_at_69c(e, Ptr::new(player))
        );
        menu_blend = e.call(NODE_ACCEPTS_OBJECT, &args![a + 8, object]).bool();
    }
    if menu_blend
        || e.call(IS_MENU_ID_VISIBLE, &args![MENU_ID_PIPBOY_WAIT, 0u32])
            .bool()
    {
        blend = float_setting(e, SETTING_BLEND_TIME_MENU);
    }
    if (0xb1..=0xc7).contains(&(kind as i32))
        && current != 0
        && reference != player
        && f64::from(blend) < double_constant(e, DOUBLE_HALF)
    {
        let new_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
        let new_move = e.call(GROUP_MOVE_TYPE, &args![new_group]).i32();
        let old_group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(current)));
        let old_move = e.call(GROUP_MOVE_TYPE, &args![old_group]).i32();
        if (new_move == 1) != (old_move == 1) {
            blend = e.global::<f32>(FLOAT_HALF);
        }
    }
    if e.call(GROUP_ID_IS_ATTACK, &args![low_half(previous_type)])
        .bool()
        && (0xad..=0xc7).contains(&(kind as i32))
        && reference == player
    {
        blend = 0.0;
    }
    if e.mem.i8(a + Animation::c_skip_next_blend.off) != 0 {
        blend = 0.0;
    }
    let divisor = float_setting(e, SETTING_MOVEMENT_SCALE);
    blend = narrow(f64::from(blend) / f64::from(divisor));
    set_sequence_phase(e, sequence, 0.0);

    if current == 0 && (slot == 5 || slot == 6) {
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        let weight = typed_call!(
            FAMILY,
            0x0049_5460,
            super::transform::scale_of(e, Ptr::new(sequence))
        );
        e.call(
            MANAGER_ACTIVATE,
            &args![manager, sequence, 0u32, 1u32, weight, blend, 0u32],
        );
    } else if f64::from(blend) < double_constant(e, DOUBLE_HUNDREDTH) {
        let weight = typed_call!(
            FAMILY,
            0x0049_5460,
            super::transform::scale_of(e, Ptr::new(sequence))
        );
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        e.call(
            MANAGER_ACTIVATE,
            &args![manager, sequence, 0u32, 1u32, weight, 0.0f32, 0u32],
        );
    } else if morph {
        let new_weight = typed_call!(
            FAMILY,
            0x0049_5460,
            super::transform::scale_of(e, Ptr::new(sequence))
        );
        let old_weight = typed_call!(
            FAMILY,
            0x0049_5460,
            super::transform::scale_of(e, Ptr::new(current))
        );
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        e.call(
            MANAGER_MORPH_FADE,
            &args![manager, current, sequence, blend, 0u32, old_weight, new_weight],
        );
    } else {
        let mut crossed = false;
        if current != 0 && e.call(SEQUENCE_STATE, &args![current]).i32() != 0 {
            let weight = typed_call!(
                FAMILY,
                0x0049_5460,
                super::transform::scale_of(e, Ptr::new(sequence))
            );
            let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
            crossed = e
                .call(
                    MANAGER_CROSS_FADE,
                    &args![manager, current, sequence, blend, 0u32, 1u32, weight, 0u32],
                )
                .bool();
        }
        if !crossed {
            let tes: u32 = e.global(TES_GLOBAL);
            if e.call(TES_CHECK, &args![tes]).bool() {
                let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
                e.call(
                    MANAGER_ACTIVATE,
                    &args![manager, sequence, 0u32, 1u32, 1.0f32, 0.0f32, 0u32],
                );
            } else {
                let reference_object = e.mem.u32(a + Animation::p_actor_ref.off);
                if reference_object != 0
                    && e.vcall(reference_object, 0x100, &args![]).bool()
                    && typed_call!(FAMILY, 0x0049_5580, setting_byte(e)) != 0
                    && e.mem.u32(reference_object + 0xac) != 0
                {
                    let ragdoll = e.mem.u32(reference_object + 0xac);
                    if typed_call!(FAMILY, 0x0049_55a0, ragdoll_byte(e, Ptr::new(ragdoll))) != 0 {
                        let ragdoll = e.mem.u32(reference_object + 0xac);
                        e.call(RAGDOLL_REFRESH, &args![ragdoll]);
                    }
                }
                let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
                e.call(
                    MANAGER_BLEND_IN,
                    &args![manager, sequence, 0.0f32, blend, 0u32, 0u32],
                );
            }
        }
    }

    if current != 0 && current != sequence {
        let state = e.call(SEQUENCE_STATE, &args![current]).i32();
        if state > 0 && (state <= 2 || state == 5) {
            let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
            e.call(MANAGER_DEACTIVATE, &args![manager, current, 0.0f32]);
        }
    }
    e.mem.set_u32(action_at(this, slot_index), 0);
    Ptr::new(sequence)
}

// Typed from 00496080
/// `Animation::ClearGroup` (Xbox PDB): clears the group playing in slot `slot`, blending its
/// sequence out over `blend_time`. The two combined slots run the ladder of single slots: 0x14
/// clears 7 (and 0 unless `cSkipNextBlend` is set; neither while the menu mode type is 1), 1,
/// and then what 0x15 clears (2 unless the menu mode type is 1, 3); 4, and 0x15, clear 5, 6 and
/// then slot 4 itself. For a single slot below 8 whose sequence has a state, deactivates the
/// sequence (and its `+0x58` partner) on the controller manager and remembers slot 1's sequence
/// as the last movement sequence. Then empties the slot: no sequence, group and next group 0xff,
/// action -1. The slot number is not range checked, as in the game.
pub fn clear_group(e: &mut Engine, this: Ptr, slot: i32, blend_time: f32) {
    let a = this.addr();
    let mut final_slot = slot;
    if slot != 4 {
        let mut combined = true;
        if slot == 0x14 {
            if e.call(MENU_MODE_TYPE, &args![]).i32() != 1 {
                clear_slot(e, this, 7, blend_time);
                if e.mem.u8(a + Animation::c_skip_next_blend.off) as i8 == 0 {
                    clear_slot(e, this, 0, blend_time);
                }
            }
            clear_slot(e, this, 1, blend_time);
        } else if slot != 0x15 {
            combined = false;
        }
        if combined {
            if e.call(MENU_MODE_TYPE, &args![]).i32() != 1 {
                clear_slot(e, this, 2, blend_time);
            }
            clear_slot(e, this, 3, blend_time);
            clear_slot(e, this, 5, blend_time);
            clear_slot(e, this, 6, blend_time);
            final_slot = 4;
        }
    } else {
        clear_slot(e, this, 5, blend_time);
        clear_slot(e, this, 6, blend_time);
        final_slot = 4;
    }
    clear_slot(e, this, final_slot, blend_time);
}

/// The tail of [`clear_group`] for one slot (the recursive call's body in the translation): the
/// manager deactivates the slot's sequence and its partner, then the slot is emptied.
fn clear_slot(e: &mut Engine, this: Ptr, slot: i32, blend_time: f32) {
    let a = this.addr();
    if ni_pointer_get(e, a + Animation::sp_manager.off) != 0 && slot < 8 {
        let current = e.mem.u32(current_sequence_at(this, slot as u32));
        if current != 0 && e.call(SEQUENCE_STATE, &args![current]).u32() != 0 {
            let partner = e.call(SEQUENCE_WORD_58, &args![current]).u32();
            if partner != 0 {
                let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
                e.call(MANAGER_DEACTIVATE, &args![manager, partner, blend_time]);
            }
            let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
            let current = e.mem.u32(current_sequence_at(this, slot as u32));
            e.call(MANAGER_DEACTIVATE, &args![manager, current, blend_time]);
            if slot == 1 {
                let sequence = e.mem.u32(current_sequence_at(this, 1));
                e.mem
                    .set_u32(a + Animation::p_last_movement_sequence.off, sequence);
            }
        }
    }
    e.mem.set_u32(current_sequence_at(this, slot as u32), 0);
    e.mem.set_u16(group_at(this, slot as u32), 0xff);
    e.mem.set_u16(next_group_at(this, slot as u32), 0xff);
    e.mem.set_i32(action_at(this, slot as u32), -1);
}

// ---- Movement, scene graph, speed and the group stages ------------------------------

const ACCUM_ROOT_SETUP: u32 = 0x0043_fa80;
const ACCUM_ROOT_SETUP_ARGUMENT: u32 = 0x011a_9448;
const OBJECT_CONTROLLERS: u32 = 0x0043_b230;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const RTTI_CONTROLLER_KIND: u32 = 0x011f_3714;
const RTTI_CONTROLLER_TARGET_KIND: u32 = 0x011f_371c;
const SLOT_CONTROLLER_TARGET: u32 = 0xc4;
const CONTROLLER_NEXT: u32 = 0x004a_8a90;
const QUATERNION_IDENTITY: u32 = 0x011a_9ea4;
const SEQUENCE_TEXT_KEYS: u32 = 0x0070_0300;
const TEXT_KEY_TEXT: u32 = 0x0071_7e50;
const TEXT_KEY_TIME: u32 = 0x006a_7f50;
const STRING_LENGTH: u32 = 0x0044_a670;
const STRNICMP: u32 = 0x00ec_7ec0;
const TOLOWER: u32 = 0x00ec_67aa;
const TEXT_KEY_PREFIX_A: u32 = 0x0101_dcc0;
const SEQUENCE_PRIORITY: u32 = 0x004e_f9a0;
const GROUP_BONE_PRIORITY: u32 = 0x0050_8d90;
const SEQUENCE_FLOAT_3C: u32 = 0x0059_8040;
const SPECIAL_IDLE_FREE: u32 = 0x0049_8910;
const ACTOR_WORD_108: u32 = 0x004f_8960;
const SHADER_ACCUMULATOR: u32 = 0x00b4_f5c0;
const SHADER_ACCUMULATOR_TEST: u32 = 0x00b6_3680;
const ACTOR_FLAG_SET: u32 = 0x008b_0140;
const MOVEMENT_SPEED: u32 = 0x006d_2c40;
const NODE_WORLD_TRANSLATION: u32 = 0x0043_c490;
const DOUBLE_MICRO: u32 = 0x0101_dae8;
const ANIM_IDLE_FREE: u32 = 0x0049_8670;
const ACTIVE_SET_ELEMENT: u32 = 0x0062_9ab0;
const NI_POINTER_SET: u32 = 0x0066_b0d0;

// Typed from 0048fef0
/// `NiControllerManager::DeactivateAll` (Xbox PDB): deactivates every active sequence with the
/// ease-out time `ease_out`.
pub fn deactivate_all(e: &mut Engine, this: Ptr, ease_out: f32) {
    let active = this.addr() + NiControllerManager::active_sequences.off;
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, active)) {
        let slot = e.call(ACTIVE_SET_ELEMENT, &args![active, i]).u32();
        let sequence = e.mem.u32(slot);
        e.call(MANAGER_DEACTIVATE, &args![this, sequence, ease_out]);
        i += 1;
    }
}

// Typed from 0048ff50
/// `Animation::ShutdownAllAnimIdles` (Xbox PDB): flags the animation as shut down, frees the
/// special idles (`SpecialIdleFree(1, 1)`), and frees and clears each of the two "free when
/// inactive" idles that are set.
pub fn shutdown_all_anim_idles(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + Animation::b_shut_down.off, 1);
    e.call(SPECIAL_IDLE_FREE, &args![this, 1u32, 1u32]);
    for i in 0..2 {
        let slot = animation_entry(this, Animation::sp_anim_idle_free_when_inactive, i, 4);
        if ni_pointer_get(e, slot) != 0 {
            e.call(ANIM_IDLE_FREE, &args![this, slot]);
            e.call(NI_POINTER_SET, &args![slot, 0u32]);
        }
    }
}

// Typed from 004955c0
/// `Animation::ForceSection` (Xbox PDB): forces slot `slot` (0x14 and 0x15 stand for 1 and 4) to
/// group `group`. With `action` -1 it clears the slot and, for a group the map knows, takes the
/// entry's sequence (selected by `selector`) as the slot's current sequence and activates it at
/// once; otherwise, for a loaded group, starts the entry's sequence through `StartGroup_ov2` and
/// stores `action` as the slot's action. Then stores the group in the slot and `time` in `time`.
pub fn force_section(
    e: &mut Engine,
    this: Ptr,
    slot: i32,
    group: u16,
    action: i32,
    time: f32,
    selector: u8,
) {
    let a = this.addr();
    let index = match slot {
        0x14 => 1,
        0x15 => 4,
        other => other,
    } as u32;
    if action == -1 {
        typed_call!(FAMILY, 0x0049_6080, clear_group(e, this, slot, 0.0));
        if group != 0xff {
            if let Some(entry) = sequence_map_get(e, this, group) {
                if e.vcall(entry, 0x10, &args![selector]).u32() != 0 {
                    let sequence = e.vcall(entry, 0x10, &args![selector]).u32();
                    e.mem.set_u32(current_sequence_at(this, index), sequence);
                    let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
                    let sequence = e.mem.u32(current_sequence_at(this, index));
                    e.call(
                        MANAGER_ACTIVATE,
                        &args![manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
                    );
                }
            }
        }
    } else if typed_call!(FAMILY, 0x0049_4710, group_loaded(e, this, group)) {
        if let Some(entry) = sequence_map_get(e, this, group) {
            let sequence = e.vcall(entry, 0x10, &args![selector]).u32();
            typed_call!(
                FAMILY,
                0x0049_49a0,
                start_group_ov2(e, this, Ptr::new(sequence), group, slot)
            );
        }
        e.mem.set_i32(action_at(this, index), action);
    }
    e.mem.set_u16(group_at(this, index), group);
    e.mem.set_f32(a + Animation::time.off, time);
}

// Typed from 00495be0
/// `Animation::ShouldBeMoving` (Xbox PDB): whether the sequence in slot 1 is the one that wins
/// the sound-priority bone of slot 1 (the highest `GetPriority` among the eight current
/// sequences, ties going to slot 1) while slot 1's group is of a type from 3 to 14. False
/// without a slot 1 sequence or a sound-priority bone.
pub fn should_be_moving(e: &mut Engine, this: Ptr) -> bool {
    let first = e.mem.u32(current_sequence_at(this, 1));
    if first == 0 {
        return false;
    }
    let bone_at = animation_entry(this, Animation::sound_priority_bone, 1, 4);
    let bone = e.mem.u32(bone_at);
    if bone == 0 {
        return false;
    }
    let bone_name = object_name(e, bone);
    let group = e.mem.u16(group_at(this, 1));
    let kind = group_type(e, group) as i32;
    if !(3..=0xe).contains(&kind) {
        return false;
    }
    let mut best = 0u32;
    let mut best_priority = 0u8;
    for slot in 0..8u32 {
        let sequence = e.mem.u32(current_sequence_at(this, slot));
        if sequence == 0 {
            continue;
        }
        let priority = e
            .call(SEQUENCE_PRIORITY, &args![sequence, bone_name, 0u32])
            .u8();
        if priority > best_priority {
            best = e.mem.u32(current_sequence_at(this, slot));
            best_priority = priority;
        } else if priority == best_priority && slot == 1 {
            best = e.mem.u32(current_sequence_at(this, 1));
            best_priority = priority;
        }
    }
    best == e.mem.u32(current_sequence_at(this, 1))
}

// Typed from 00495da0
/// `Animation::SyncSequences` (Xbox PDB): starts the sequence of group `group` that corresponds
/// to `sequence` (`GetCorrespondingSequence`, for an entry that keeps several sequences) in the
/// slot of the group's type. Returns 0 for group 0xff, an unknown group, an entry that holds a
/// single sequence, or no corresponding sequence.
pub fn sync_sequences(e: &mut Engine, this: Ptr, sequence: Ptr, group: u16) -> Ptr {
    if group == 0xff {
        return Ptr::NULL;
    }
    let Some(entry) = sequence_map_get(e, this, group) else {
        return Ptr::NULL;
    };
    let mut multiple = 0u32;
    if !e.vcall(entry, 0xc, &args![]).bool() {
        multiple = entry;
    }
    if multiple == 0 {
        return Ptr::NULL;
    }
    let corresponding = typed_call!(
        FAMILY,
        0x0048_f500,
        multiple_corresponding_sequence(e, Ptr::new(multiple), sequence, -1)
    );
    if corresponding.is_null() {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x0049_49a0,
        start_group_ov2(e, this, corresponding, group, -1)
    )
}

/// The text keys of `sequence` as (entry array, count): `00700300` then [`text_key_entries`].
fn text_keys_of(e: &mut Engine, sequence: u32) -> (u32, u32) {
    let keys = e.call(SEQUENCE_TEXT_KEYS, &args![sequence]).u32();
    e.with_stack(4, |e, count| {
        let entries = typed_call!(
            FAMILY,
            0x0049_5f30,
            text_key_entries(e, Ptr::new(keys), count)
        );
        (entries, e.mem.u32(count.addr()))
    })
}

/// The text of text key `entry` (`NiFixedString` to `const char*`).
fn text_key_text(e: &mut Engine, entry: u32) -> u32 {
    let text = e.call(TEXT_KEY_TEXT, &args![entry]).u32();
    e.call(FIXED_STRING_CSTR, &args![text]).u32()
}

/// `tolower` of the character that follows a matched prefix (a signed `char` widened to `int`);
/// only the low byte is the result.
fn lower_next_character(e: &mut Engine, text: u32, length: u32) -> u8 {
    let next = e.mem.u8(text.wrapping_add(length)) as i8 as i32;
    e.call(TOLOWER, &args![next]).u8()
}

// Typed from 00495e40
/// Looks through the text keys of the sequence in slot 4 for a key that starts with `"a:"`
/// (case-insensitive). On the first match stores that key's time in `*time` (when `time` is not
/// null) and returns the lower case character that follows the prefix; returns 0 for no sequence,
/// no match or an empty prefix.
pub fn text_key_after_a(e: &mut Engine, this: Ptr, time: Ptr) -> u8 {
    let sequence = e.mem.u32(current_sequence_at(this, 4));
    if sequence == 0 {
        return 0;
    }
    let (entries, count) = text_keys_of(e, sequence);
    let prefix = TEXT_KEY_PREFIX_A;
    let length = e.call(STRING_LENGTH, &args![prefix]).u32();
    if length == 0 {
        return 0;
    }
    for index in 0..count {
        let entry = entries.wrapping_add(index.wrapping_mul(8));
        let text = text_key_text(e, entry);
        if text != 0 && e.call(STRNICMP, &args![text, prefix, length]).u32() == 0 {
            if !time.is_null() {
                let key_time = e.call(TEXT_KEY_TIME, &args![entry]).f32();
                e.mem.set_f32(time.addr(), key_time);
            }
            return lower_next_character(e, text, length);
        }
    }
    0
}

// Typed from 00495f50
/// Like [`text_key_after_a`] for the sequence in slot `slot` and the prefix `prefix`: clears
/// `*time` first (when not null), and only accepts a key whose time is at or after the sequence's
/// `float` at +0x3c. Returns the lower case character after the prefix, or 0 (also for no
/// sequence or a null prefix).
pub fn text_key_after(e: &mut Engine, this: Ptr, slot: i32, prefix: Ptr, time: Ptr) -> u8 {
    if !time.is_null() {
        e.mem.set_f32(time.addr(), 0.0);
    }
    let sequence = e.mem.u32(current_sequence_at(this, slot as u32));
    if sequence == 0 || prefix.is_null() {
        return 0;
    }
    let limit = e.call(SEQUENCE_FLOAT_3C, &args![sequence]).f32();
    let (entries, count) = text_keys_of(e, sequence);
    let length = e.call(STRING_LENGTH, &args![prefix]).u32();
    if length == 0 {
        return 0;
    }
    for index in 0..count {
        let entry = entries.wrapping_add(index.wrapping_mul(8));
        let text = text_key_text(e, entry);
        if text != 0 && e.call(STRNICMP, &args![text, prefix, length]).u32() == 0 {
            let key_time = e.call(TEXT_KEY_TIME, &args![entry]).f32();
            if limit <= key_time {
                if !time.is_null() {
                    let key_time = e.call(TEXT_KEY_TIME, &args![entry]).f32();
                    e.mem.set_f32(time.addr(), key_time);
                }
                return lower_next_character(e, text, length);
            }
        }
    }
    0
}

// Typed from 00496340
/// Resets the transform at +0x30 of `this` (an interpolator) and sets the byte at +0x54. When the
/// byte at +0xe is 1 the transform becomes the invalid default; otherwise it becomes the zero
/// translation, the identity quaternion and scale 1.0.
pub fn reset_interpolator_transform(e: &mut Engine, this: Ptr) {
    let transform = this.addr() + 0x30;
    if e.mem.u8(this.addr() + 0xe) == 1 {
        e.with_stack(0x20, |e, record| {
            typed_call!(FAMILY, 0x0049_4260, super::transform::construct(e, record));
            for i in 0..8u32 {
                let word = e.mem.u32(record.addr() + 4 * i);
                e.mem.set_u32(transform + 4 * i, word);
            }
        });
    } else {
        typed_call!(
            FAMILY,
            0x0049_63b0,
            set_transform_translate(e, Ptr::new(transform), Ptr::new(ZERO_VECTOR))
        );
        typed_call!(
            FAMILY,
            0x0049_63e0,
            set_transform_rotate(e, Ptr::new(transform), Ptr::new(QUATERNION_IDENTITY))
        );
        typed_call!(
            FAMILY,
            0x0049_6420,
            set_transform_scale(e, Ptr::new(transform), 1.0)
        );
    }
    e.mem.set_u8(this.addr() + 0x54, 1);
}

// Typed from 00496280
/// Resets the accumulation root of the animation: when `pAccumRoot` is set, zeroes
/// `AccumRootTranslate` (`004964d0`, outside this batch, done here), gives the root the matrix at
/// `ACCUM_ROOT_SETUP_ARGUMENT` and a zero translation, then goes through the root's controllers
/// and, for each one that casts to the controller kind whose target casts to the target kind,
/// runs [`reset_interpolator_transform`] on that target.
pub fn reset_accum_root(e: &mut Engine, this: Ptr) {
    let root = e.mem.u32(this.addr() + Animation::p_accum_root.off);
    if root == 0 {
        return;
    }
    let target = this.addr() + Animation::accum_x.off;
    for i in 0..3u32 {
        let word = e.mem.u32(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(target + 4 * i, word);
    }
    e.call(ACCUM_ROOT_SETUP, &args![root, ACCUM_ROOT_SETUP_ARGUMENT]);
    typed_call!(
        FAMILY,
        0x0044_0460,
        super::bone::set_translate(e, Ptr::new(root), Ptr::new(ZERO_VECTOR))
    );
    let mut controller = e.call(OBJECT_CONTROLLERS, &args![root]).u32();
    while controller != 0 {
        let kind = e
            .call(DYNAMIC_CAST, &args![RTTI_CONTROLLER_KIND, controller])
            .u32();
        if kind != 0 {
            let target = e.vcall(kind, SLOT_CONTROLLER_TARGET, &args![0u32]).u32();
            if target != 0 {
                let target_kind = e
                    .call(DYNAMIC_CAST, &args![RTTI_CONTROLLER_TARGET_KIND, target])
                    .u32();
                if target_kind != 0 {
                    typed_call!(
                        FAMILY,
                        0x0049_6340,
                        reset_interpolator_transform(e, Ptr::new(target_kind))
                    );
                }
            }
        }
        controller = e.call(CONTROLLER_NEXT, &args![controller]).u32();
    }
}

// ---- Model queue, cloning check and skinned-node search ----------------------------

const NODE_SKIN: u32 = 0x0043_fad0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const KF_MODEL_ANIM_GROUP: u32 = 0x0055_85e0;
const KF_MODEL_ADD_REF: u32 = 0x0043_be10;
const SIMPLE_LIST_PUSH_BACK: u32 = 0x0090_5820;
const SIMPLE_LIST_POP_FRONT: u32 = 0x0063_f7b0;
const SIMPLE_LIST_DELETE: u32 = 0x0047_02f0;
const MODEL_LOADER_LOAD_KF: u32 = 0x0044_71c0;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const SOURCE_FILE: u32 = 0x0101_d930;
const SPRINTF_S: u32 = 0x0040_6d00;
const SPECIAL_ANIMS_FORMAT: u32 = 0x0101_7f74;
const SPECIAL_ANIMS_FOLDER: u32 = 0x0101_3448;
const SETTING_CLONING: u32 = 0x011c_5778;
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const FLAG_OBJECT_GLOBAL: u32 = 0x011d_df38;
const FLAG_OBJECT_CHECK: u32 = 0x0042_ce10;
const PLAYER_REFERENCE: u32 = 0x0047_b200;

/// Runs `body` between the scope guard's constructor (tag 0x33, source line `line` of
/// the animation source file) and its destructor.
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x33u32, 1u32, SOURCE_FILE, line],
        );
        let result = body(e);
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
        result
    })
}

// Typed from 00490e60
/// `Animation::ShouldQueueSequenceCloning` (Xbox PDB): true when a KF should be queued instead of
/// cloned right away. False without the player object, its (loaded) 3D, or when the cloning
/// setting at `011c5778` is 0. When the animation root is the player's first or second 3D root,
/// or the player's `+0x69c` object accepts it, the answer is whether the Pip-Boy wait menu is
/// visible. Otherwise false when any of the other checks hold.
pub fn should_queue_sequence_cloning(e: &mut Engine, this: Ptr) -> bool {
    let a = this.addr();
    let player: u32 = e.global(PLAYER_SINGLETON);
    if player == 0 {
        return false;
    }
    if e.call(PLAYER_NODE, &args![player, 0u32]).u32() == 0 {
        return false;
    }
    let setting = e.call(SETTING_VALUE_ADDRESS, &args![SETTING_CLONING]).u32();
    if e.mem.u32(setting) == 0 {
        return false;
    }
    let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
    let first = e.call(PLAYER_NODE, &args![player, 0u32]).u32();
    let mut menu_check = root == first;
    if !menu_check {
        let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
        let second = e.call(PLAYER_NODE, &args![player, 1u32]).u32();
        menu_check = root == second;
    }
    if !menu_check {
        let object = typed_call!(
            FAMILY,
            0x0049_0f80,
            player_pointer_at_69c(e, Ptr::new(player))
        );
        menu_check = e.call(NODE_ACCEPTS_OBJECT, &args![a + 8, object]).bool();
    }
    if menu_check {
        return e
            .call(IS_MENU_ID_VISIBLE, &args![MENU_ID_PIPBOY_WAIT, 0u32])
            .bool();
    }
    let flag_object: u32 = e.global(FLAG_OBJECT_GLOBAL);
    if e.call(FLAG_OBJECT_CHECK, &args![flag_object]).bool() {
        return false;
    }
    let player_reference = e.call(PLAYER_REFERENCE, &args![]).u32();
    if e.mem.u32(a + Animation::p_actor_ref.off) == player_reference {
        return false;
    }
    if e.call(IS_IN_MENU_MODE, &args![]).bool() {
        return false;
    }
    let tes: u32 = e.global(TES_GLOBAL);
    !e.call(TES_CHECK, &args![tes]).bool()
}

// Typed from 00490fa0
/// Queues the keyframe model `kf` on `kfModelList` (two references added) when it has an animation
/// group.
pub fn queue_kf_model(e: &mut Engine, this: Ptr, kf: u32) {
    e.with_stack(4, |e, group_ref| {
        let group = e.call(KF_MODEL_ANIM_GROUP, &args![kf]).u32();
        e.call(NI_POINTER_INIT, &args![group_ref, group]);
        if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, group_ref.addr())
        ) != 0
        {
            e.call(KF_MODEL_ADD_REF, &args![kf]);
            e.call(KF_MODEL_ADD_REF, &args![kf]);
            e.with_stack(4, |e, cell| {
                e.mem.set_u32(cell.addr(), kf);
                e.call(
                    SIMPLE_LIST_PUSH_BACK,
                    &args![this.addr() + Animation::kf_model_list.off, cell],
                );
            });
        }
        e.call(NI_POINTER_RELEASE, &args![group_ref]);
    });
}

// Typed from 004910d0
/// `Animation::FindSkinnedNode` (Xbox PDB), taking `node`: true when `node` or one of its
/// descendants has a skin. The virtual function at +0x18 gives the object whose word at +0xbc
/// `NODE_SKIN` reads; the one at +0xc gives the node whose children are searched.
pub fn find_skinned_node(e: &mut Engine, node: Ptr) -> bool {
    walk_skinned(e, node.addr())
}

/// The recursion of [`find_skinned_node`]: `node` or a descendant has a skin.
fn walk_skinned(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let skin_owner = e.vcall(node, 0x18, &args![]).u32();
    if skin_owner != 0 && e.call(NODE_SKIN, &args![skin_owner]).u32() != 0 {
        return true;
    }
    let children = e.vcall(node, 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0u32;
        while index < e.call(NODE_CHILD_COUNT, &args![children]).u32() {
            let child = e.call(NODE_CHILD_AT, &args![children, index]).u32();
            if child != 0 && walk_skinned(e, child) {
                return true;
            }
            index += 1;
        }
    }
    false
}

// Typed from 00493900
/// `Animation::UpdateMovement` (Xbox PDB): [`update_movement_no_world_update`] for `actor`, then
/// `UpdateSceneGraphNoController`.
pub fn update_movement(e: &mut Engine, this: Ptr, actor: Ptr) {
    typed_call!(
        FAMILY,
        0x0049_39d0,
        update_movement_no_world_update(e, this, actor)
    );
    typed_call!(
        FAMILY,
        0x0049_3bd0,
        super::queued::update_scene_graph_no_controller(e, this)
    );
}

// Typed from 004939d0
/// `Animation::UpdateMovementNoWorldUpdate` (Xbox PDB): with an animation root, an accumulation
/// root and the "movement updated" bit clear, sets the actor's flag bits (1 always, 2 from the
/// shader accumulator test of the actor's form ID, 4 from the speed of its movement object) and
/// updates the biped under the animation root for `time`; `movementDelta.z` becomes the change of
/// the accumulation root's first child's world height. Finally sets the "movement updated" bit.
pub fn update_movement_no_world_update(e: &mut Engine, this: Ptr, actor: Ptr) {
    let a = this.addr();
    if ni_pointer_get(e, a + Animation::p_anim_root.off) == 0 {
        return;
    }
    if e.mem.u32(a + Animation::p_accum_root.off) == 0 {
        return;
    }
    if typed_call!(FAMILY, 0x0049_3b90, movement_updated(e, this)) {
        return;
    }
    let player: u32 = e.global(PLAYER_SINGLETON);
    let process = e.vcall(actor.addr(), 0x1d0, &args![]).u32();
    let movement = if process != 0 {
        e.vcall(process, 0x10, &args![]).u32()
    } else {
        0
    };
    let check_speed = actor.addr() == player
        || (e.call(ACTOR_WORD_108, &args![actor]).i32() != 1
            && typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, actor.addr())
            ) == 0);
    if check_speed && movement != 0 {
        // The game compares the speed with 0.0 and keeps the answer in a local it never reads.
        e.call(MOVEMENT_SPEED, &args![movement]);
    }
    e.call(ACTOR_FLAG_SET, &args![actor, 1u32, 1u32]);
    let accumulator = e.call(SHADER_ACCUMULATOR, &args![]).u32();
    let mut accumulator_accepts = false;
    if accumulator != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        accumulator_accepts = e
            .call(SHADER_ACCUMULATOR_TEST, &args![accumulator, form_id, 0u32])
            .bool();
    }
    e.call(
        ACTOR_FLAG_SET,
        &args![actor, !accumulator_accepts as u32, 2u32],
    );
    let slow = movement != 0 && {
        let speed = e.call(MOVEMENT_SPEED, &args![movement]).f64();
        speed < double_constant(e, DOUBLE_MICRO)
    };
    e.call(ACTOR_FLAG_SET, &args![actor, !slow as u32, 4u32]);

    let accum_root = e.mem.u32(a + Animation::p_accum_root.off);
    let child = e.call(NODE_CHILD_AT, &args![accum_root, 0u32]).u32();
    let translation = e.call(NODE_WORLD_TRANSLATION, &args![child]).u32();
    let height_before = e.mem.f32(translation + 8);
    let time = e.mem.f32(a + Animation::time.off);
    let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
    typed_call!(
        FAMILY,
        0x004f_0040,
        super::bip::update_all_but_bip(e, Ptr::new(root), time)
    );
    let accum_root = e.mem.u32(a + Animation::p_accum_root.off);
    let child = e.call(NODE_CHILD_AT, &args![accum_root, 0u32]).u32();
    let translation = e.call(NODE_WORLD_TRANSLATION, &args![child]).u32();
    let height_after = e.mem.f32(translation + 8);
    e.mem.set_f32(
        a + Animation::movement_z.off,
        narrow(f64::from(height_after) - f64::from(height_before)),
    );
    typed_call!(FAMILY, 0x0049_3860, set_movement_updated(e, this, 1));
}

// Typed from 00490330
/// `Animation::AddSpecialAnimations` (Xbox PDB): for every file name in the `BSSimpleList` `list`,
/// loads `"<directory>\\SpecialAnims\\<name>"` as a KF and adds it. Does nothing for a null list.
/// The list and its strings are not freed.
pub fn add_special_animations(e: &mut Engine, this: Ptr, list: Ptr, directory: u32) {
    if list.is_null() {
        return;
    }
    let mut node = list.addr();
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let name = e.mem.u32(item);
        e.with_stack(0x104, |e, path| {
            e.call(
                SPRINTF_S,
                &args![
                    path,
                    0x104u32,
                    SPECIAL_ANIMS_FORMAT,
                    directory,
                    SPECIAL_ANIMS_FOLDER,
                    name
                ],
            );
            let loader = model_loader(e);
            let kf = e.call(MODEL_LOADER_LOAD_KF, &args![loader, path]).u32();
            let queue_cloning = should_queue_sequence_cloning(e, this);
            if kf != 0 {
                e.call(0x0049_0500, &args![this, kf, queue_cloning]);
            }
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00490400
/// `Animation::AddAnimationsFromList` (Xbox PDB): loads and adds every KF file named in the
/// `BSSimpleList` `list` (freeing each name and removing it from the list), then deletes the
/// list. Does nothing for a null list.
pub fn add_animations_from_list(e: &mut Engine, this: Ptr, list: Ptr) {
    if list.is_null() {
        return;
    }
    with_scope_guard(e, 0x2ee, |e| {
        let queue_cloning = should_queue_sequence_cloning(e, this);
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let name = e.mem.u32(item);
            let loader = model_loader(e);
            let kf = e.call(MODEL_LOADER_LOAD_KF, &args![loader, name]).u32();
            e.call(0x0049_0500, &args![this, kf, queue_cloning]);
            e.call(OPERATOR_DELETE, &args![name]);
            e.call(SIMPLE_LIST_POP_FRONT, &args![list]);
        }
        if !list.is_null() {
            e.call(SIMPLE_LIST_DELETE, &args![list, 1u32]);
        }
    });
}

// ---- The movement of a frame --------------------------------------------------------

const TIME_SCALE_GET: u32 = 0x0084_d030;
const TIME_SCALE_OBJECT: u32 = 0x011f_6394;
const ACTOR_FLAGS_ANY: u32 = 0x0049_38e0;
const REFERENCE_SCALE: u32 = 0x0056_7400;
const NODE_ROTATION: u32 = 0x006a_9540;
const MATRIX_TRANSFORM_VERTICES: u32 = 0x00a5_82f0;
const DOUBLE_FOUR: u32 = 0x0101_db80;

// Typed from 00494390
/// The movement of the frame for `actor`: writes three floats at `out` (the `movementDelta`, with
/// its components clamped to four times the speed of the group playing in slot 1 or 4 when that
/// is positive, divided by the actor's scale for the actor kinds 3, 5, 8 and 10 on x and y, z
/// zeroed when `flatten` is set, and rotated by the animation root's world rotation into `out`
/// when `rotate` is set). Returns false without an animation root.
pub fn movement(e: &mut Engine, this: Ptr, out: Ptr, actor: Ptr, rotate: u8, flatten: u8) -> bool {
    let a = this.addr();
    if ni_pointer_get(e, a + Animation::p_anim_root.off) == 0 {
        return false;
    }
    let time_scale = e.call(TIME_SCALE_GET, &args![TIME_SCALE_OBJECT]).f64();
    let multiplier = e.mem.f32(a + Animation::m_f_global_time_multiplier.off);
    let scaled_time = narrow(time_scale * f64::from(multiplier));
    let zero = [
        e.mem.u32(ZERO_VECTOR),
        e.mem.u32(ZERO_VECTOR + 4),
        e.mem.u32(ZERO_VECTOR + 8),
    ];
    let mut movement = [
        e.mem.f32(a + Animation::movement_x.off),
        e.mem.f32(a + Animation::movement_y.off),
        e.mem.f32(a + Animation::movement_z.off),
    ];
    let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
    let rotation = e.call(NODE_ROTATION, &args![root]).u32();
    let mut matrix = [0u32; 9];
    for (i, word) in matrix.iter_mut().enumerate() {
        *word = e.mem.u32(rotation + 4 * word_index(i));
    }

    let actor_flag = e.vcall(actor.addr(), 0x21c, &args![]).bool();
    let walking = e.mem.u32(current_sequence_at(this, 1));
    if !actor_flag && e.call(ACTOR_FLAGS_ANY, &args![actor]).bool() && walking != 0 {
        let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(walking)));
        let kind = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).i32();
        if kind >= 3 {
            let walking = e.mem.u32(current_sequence_at(this, 1));
            let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(walking)));
            let kind = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).i32();
            if kind <= 0x10 {
                let walking = e.mem.u32(current_sequence_at(this, 1));
                let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(walking)));
                let speed = e.call(GROUP_SPEED, &args![group]).f64();
                let move_speed = e.mem.f32(a + Animation::m_f_move_speed.off);
                let reference = e.mem.u32(a + Animation::p_actor_ref.off);
                let reference_scale = e.call(REFERENCE_SCALE, &args![reference]).f64();
                let product = speed * f64::from(move_speed) * f64::from(scaled_time);
                let mut limit = narrow(reference_scale * product);
                let attack = e.mem.u32(current_sequence_at(this, 4));
                if attack != 0 && e.call(SEQUENCE_STATE, &args![attack]).i32() == 1 {
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(attack)));
                    let speed = e.call(GROUP_SPEED, &args![group]).f64();
                    let attack_speed = e.mem.f32(a + Animation::m_f_attack_speed.off);
                    let reference = e.mem.u32(a + Animation::p_actor_ref.off);
                    let reference_scale = e.call(REFERENCE_SCALE, &args![reference]).f64();
                    let product = speed * f64::from(attack_speed) * f64::from(scaled_time);
                    let attack_limit = narrow(reference_scale * product);
                    if limit < attack_limit {
                        limit = attack_limit;
                    }
                }
                let ceiling = narrow(f64::from(limit) * double_constant(e, DOUBLE_FOUR));
                if f64::from(limit) > double_constant(e, DOUBLE_ZERO) {
                    for value in movement.iter_mut() {
                        if ceiling < *value {
                            *value = limit;
                        }
                    }
                    for value in movement.iter_mut() {
                        if *value < -ceiling {
                            *value = -limit;
                        }
                    }
                }
            }
        }
    }
    if !actor.is_null() {
        let kind = e.vcall(actor.addr(), 0x214, &args![]).u32();
        if matches!(kind, 3 | 5 | 8 | 10) {
            let scale = e.call(REFERENCE_SCALE, &args![actor]).f32();
            movement[0] = narrow(f64::from(movement[0]) / f64::from(scale));
            movement[1] = narrow(f64::from(movement[1]) / f64::from(scale));
        }
    }
    if flatten != 0 {
        movement[2] = 0.0;
    }
    if rotate == 0 {
        for (i, value) in movement.iter().enumerate() {
            e.mem.set_f32(out.addr() + 4 * word_index(i), *value);
        }
    } else {
        e.with_stack(36 + 12 + 12, |e, block_words| {
            let (matrix_at, zero_at, vector_at) = (
                block_words.addr(),
                block_words.addr() + 36,
                block_words.addr() + 48,
            );
            for (i, word) in matrix.iter().enumerate() {
                e.mem.set_u32(matrix_at + 4 * word_index(i), *word);
            }
            for (i, word) in zero.iter().enumerate() {
                e.mem.set_u32(zero_at + 4 * word_index(i), *word);
            }
            for (i, value) in movement.iter().enumerate() {
                e.mem.set_f32(vector_at + 4 * word_index(i), *value);
            }
            e.call(
                MATRIX_TRANSFORM_VERTICES,
                &args![matrix_at, zero_at, 1u32, vector_at, out],
            );
        });
    }
    true
}

// Typed from 00495740
/// `Animation::PickBestAnimation` (Xbox PDB): the animation group id the animation can actually
/// play in place of `group`. `group` itself when the map has a sequence for it; otherwise the
/// first of these that has one: the group with the 0x8000 bit cleared (when set), the same for the
/// player's own animation with the 0x7000 bits cleared, the group three lower for an iron-sights
/// action, the weapon variants of the group (weapon 3 maps to 2, the others except 2 and 4 to 4)
/// and the base group (low byte and bits 12..14 only), the groups of the slot-5/6 types, the
/// movement-type substitutes (types 7..10 map to 3..6), and finally the group with its low byte
/// cleared (unless `flag` is set); 0 when there is none.
pub fn pick_best_animation(e: &mut Engine, this: Ptr, group: u16, flag: u8) -> u16 {
    // Whether the map holds a sequence for `candidate`.
    fn playable(e: &mut Engine, this: Ptr, candidate: u16) -> bool {
        match sequence_map_get(e, this, candidate) {
            Some(entry) => e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32() != 0,
            None => false,
        }
    }
    // The answer of a nested pick counts when its low byte is the group's.
    fn same_type(answer: u16, group: u16) -> bool {
        answer & 0xff == group & 0xff
    }

    if playable(e, this, group) {
        return group;
    }
    if group & 0x8000 != 0 {
        let answer = typed_call!(
            FAMILY,
            0x0049_5740,
            pick_best_animation(e, this, group & 0x7fff, 1)
        );
        if same_type(answer, group) {
            return answer;
        }
        if e.call(GROUP_ID_IS_IRON_SIGHTS, &args![group]).bool()
            && same_type(answer, group.wrapping_sub(3))
        {
            return answer;
        }
    }
    let player: u32 = e.global(PLAYER_SINGLETON);
    if e.mem.u32(this.addr() + Animation::p_actor_ref.off) == player
        && this.addr() == e.call(PLAYER_GET_ANIMATION, &args![player, 1u32]).u32()
        && group & 0x7000 != 0
    {
        let slot_type = e
            .mem
            .i32(SEQUENCE_TYPE_SLOT.wrapping_add((u32::from(group) & 0xff).wrapping_mul(0x24)));
        if (4..=6).contains(&slot_type) {
            let answer = typed_call!(
                FAMILY,
                0x0049_5740,
                pick_best_animation(e, this, group & 0xfff, 1)
            );
            if same_type(answer, group) {
                return answer;
            }
            if e.call(GROUP_ID_IS_IRON_SIGHTS, &args![group]).bool()
                && same_type(answer, group.wrapping_sub(3))
            {
                return answer;
            }
        }
    }
    if e.call(GROUP_ID_IS_IRON_SIGHTS, &args![group]).bool() {
        return typed_call!(
            FAMILY,
            0x0049_5740,
            pick_best_animation(e, this, group.wrapping_sub(3), 1)
        );
    }
    let kind = group_type(e, group);
    let slot_type = type_column(e, SEQUENCE_TYPE_SLOT, kind);
    if (5..=6).contains(&slot_type) {
        return 0;
    }
    if group & 0xf00 != 0 {
        let weapon = e.call(GROUP_ID_WEAPON, &args![group]).i32();
        if weapon != 2 {
            if weapon == 3 {
                let candidate = group & 0xf0ff | 0x200;
                if playable(e, this, candidate) {
                    return candidate;
                }
            } else if weapon != 4 {
                let candidate = group & 0xf0ff | 0x400;
                if playable(e, this, candidate) {
                    return candidate;
                }
            }
        }
        let candidate = group & 0xf0ff;
        if playable(e, this, candidate) {
            return candidate;
        }
    }
    if group & 0x8000 != 0 {
        let answer = typed_call!(
            FAMILY,
            0x0049_5740,
            pick_best_animation(e, this, group & 0x7fff, 1)
        );
        if same_type(answer, group) {
            return answer;
        }
    }
    if group != 0 {
        let kind = group_type(e, group);
        let substitute = match kind {
            7 => Some(group & 0x7f00 | 3),
            8 => Some(group & 0x7f00 | 4),
            9 => Some(group & 0x7f00 | 5),
            10 => Some(group & 0x7f00 | 6),
            _ => None,
        };
        if let Some(substitute) = substitute {
            let answer = typed_call!(
                FAMILY,
                0x0049_5740,
                pick_best_animation(e, this, substitute, 1)
            );
            if same_type(answer, substitute) {
                return answer;
            }
        }
    }
    if flag != 0 {
        return 0;
    }
    if group & 0x7000 != 0 {
        let answer = typed_call!(
            FAMILY,
            0x0049_5740,
            pick_best_animation(e, this, group & 0xfff, 1)
        );
        if same_type(answer, group) {
            return answer;
        }
    }
    if group & 0xff != 0 {
        return typed_call!(
            FAMILY,
            0x0049_5740,
            pick_best_animation(e, this, group & 0x7f00, 0)
        );
    }
    0
}

// ---- The Animation object's constructor ----------------------------------------------------

const SIMPLE_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
const MAP_CONSTRUCT: u32 = 0x0049_c050;
const MEMSET: u32 = 0x0040_3d30;

// Typed from 0048f810
/// `Animation::Animation` (Xbox PDB): constructs the members (the `NiPointer`s, the lists, the
/// `NiTMap` with 0x65 buckets), copies the zero vector into `movementDelta` and
/// `AccumRootTranslate`, fills the group/action arrays with their "none" values (0xff / -1),
/// sets the speed multipliers to 1.0 and `sQueuedReloadGroup` to 0xff. Returns `this`.
pub fn animation_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let a = this.addr();
    typed_call!(
        FAMILY,
        0x0063_3c90,
        queued::pointer_init(e, Ptr::new(a + 0x8), Ptr::new(0))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, a + 0x10));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, a + 0x1c));
    typed_call!(
        FAMILY,
        0x0063_3c90,
        queued::pointer_init(e, Ptr::new(a + 0xd8), Ptr::new(0))
    );
    e.call(SIMPLE_LIST_CONSTRUCT, &args![a + 0x104]);
    typed_call!(
        FAMILY,
        0x0063_3c90,
        queued::pointer_init(e, Ptr::new(a + 0x124), Ptr::new(0))
    );
    typed_call!(
        FAMILY,
        0x0063_3c90,
        queued::pointer_init(e, Ptr::new(a + 0x128), Ptr::new(0))
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            a + 0x12c,
            4u32,
            2u32,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_RELEASE
        ],
    );
    e.call(SIMPLE_LIST_CONSTRUCT, &args![a + 0x134]);
    e.call(NI_POINTER_SET, &args![a + 0x8, 0u32]);
    e.mem.set_u32(a + Animation::p_accum_root.off, 0);
    for field in [Animation::movement_x.off, Animation::accum_x.off] {
        for word in 0..3 {
            let value = e.mem.u32(ZERO_VECTOR + 4 * word);
            e.mem.set_u32(a + field + 4 * word, value);
        }
    }
    e.mem.set_f32(a + Animation::m_fLooking.off, 0.0);
    e.mem.set_u8(a + Animation::c_skip_update.off, 0xff);
    e.mem.set_u8(a + Animation::c_skip_next_blend.off, 0);
    typed_call!(FAMILY, 0x0048_fb20, set_flag_bits(e, this, 0, 0xff, 0));
    e.mem.set_u32(a + Animation::p_actor_ref.off, 0);
    e.mem
        .set_u32(a + Animation::p_last_movement_sequence.off, 0);
    e.mem.set_f32(a + Animation::time.off, 0.0);
    for slot in [0xd8u32, 0x124, 0x128, 0x12c, 0x130] {
        e.call(NI_POINTER_SET, &args![a + slot, 0u32]);
    }
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let map = if block == 0 {
        0
    } else {
        e.call(MAP_CONSTRUCT, &args![block, 0x65u32]).u32()
    };
    e.mem.set_u32(a + Animation::p_anim_sequence_map.off, map);
    e.call(MEMSET, &args![a + 0x28, 0u32, 0x20u32]);
    e.call(MEMSET, &args![a + 0xe0, 0u32, 0x20u32]);
    e.call(MEMSET, &args![a + 0x4c, 0xffu32, 0x10u32]);
    e.call(MEMSET, &args![a + 0x9c, 0xffu32, 0x10u32]);
    e.call(MEMSET, &args![a + 0x5c, 0xffff_ffffu32, 0x20u32]);
    e.call(MEMSET, &args![a + 0x7c, 0xffff_ffffu32, 0x20u32]);
    e.call(MEMSET, &args![a + 0xac, 0xffff_ffffu32, 0x20u32]);
    e.mem.set_f32(a + Animation::m_f_move_speed.off, 1.0);
    e.mem.set_f32(a + Animation::m_f_attack_speed.off, 1.0);
    e.mem
        .set_f32(a + Animation::m_f_global_time_multiplier.off, 1.0);
    e.mem.set_f32(a + Animation::m_f_reload_modifier.off, 1.0);
    e.mem.set_f32(a + Animation::m_f_equip_modifier.off, 1.0);
    e.mem
        .set_u16(a + Animation::s_queued_reload_group.off, 0xff);
    e.mem.set_u8(a + Animation::b_shut_down.off, 0);
    this
}

// ---- The Animation object's destructor and set-up -------------------------------------

const MODEL_LOADER_CANCEL_REPLACEMENT_KF_LIST: u32 = 0x0044_5430;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const RTTI_CONTROLLER_FIRST: u32 = 0x011f_36bc;
const RTTI_CONTROLLER_SECOND: u32 = 0x011f_36e4;
const MANAGER_RESET: u32 = 0x00a2_e9a0;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x0049_c410;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const KF_MODEL_RELEASE: u32 = 0x0043_bac0;
const SIMPLE_LIST_CLEAR: u32 = 0x0047_0470;
const SIMPLE_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const MAP_GET_AT: u32 = 0x0049_c390;
const SEQUENCE_ACTIVATE: u32 = 0x00a3_4f20;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;

// Typed from 0048fb50
/// `Animation::~Animation` body (the map has no name for it): shuts down the idles, cancels the
/// replacement KF list, and when there is a controller manager removes the two controllers it put
/// on the animation root, deactivates all its sequences and detaches it from its target. Then
/// deletes every `AnimSequenceBase` of the map, releases the KF models of the list, frees the map
/// and the replay delay entries, and destroys the members in reverse order of construction.
pub fn animation_destruct(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    typed_call!(FAMILY, 0x0048_ff50, shutdown_all_anim_idles(e, this));
    let loader = model_loader(e);
    e.call(
        MODEL_LOADER_CANCEL_REPLACEMENT_KF_LIST,
        &args![loader, this],
    );
    if ni_pointer_get(e, a + Animation::sp_manager.off) != 0 {
        let first = if ni_pointer_get(e, a + Animation::p_anim_root.off) != 0 {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            e.call(GET_CONTROLLER, &args![root, RTTI_CONTROLLER_FIRST])
                .u32()
        } else {
            0
        };
        let second = if ni_pointer_get(e, a + Animation::p_anim_root.off) != 0 {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            e.call(GET_CONTROLLER, &args![root, RTTI_CONTROLLER_SECOND])
                .u32()
        } else {
            0
        };
        if first != 0 {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            e.call(REMOVE_CONTROLLER, &args![root, first]);
        }
        if second != 0 {
            let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
            e.call(REMOVE_CONTROLLER, &args![root, second]);
        }
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        typed_call!(
            FAMILY,
            0x0048_fef0,
            deactivate_all(e, Ptr::new(manager), 0.0)
        );
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        e.call(MANAGER_RESET, &args![manager]);
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        let target = e.call(MANAGER_TARGET, &args![manager]).u32();
        if target != 0 && e.vcall(target, 0xc, &args![]).u32() != 0 {
            let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
            e.call(REMOVE_CONTROLLER, &args![target, manager]);
        }
        e.call(NI_POINTER_SET, &args![a + Animation::sp_manager.off, 0u32]);
    }

    // Delete the sequence containers of the map.
    let map = e.mem.u32(a + Animation::p_anim_sequence_map.off);
    let mut position = e.call(MAP_FIRST_POSITION, &args![map]).u32();
    while position != 0 {
        e.with_stack(12, |e, cells| {
            let (position_cell, key_cell, value_cell) =
                (cells.addr(), cells.addr() + 4, cells.addr() + 8);
            e.mem.set_u32(position_cell, position);
            e.mem.set_u32(value_cell, 0);
            e.call(
                MAP_GET_NEXT,
                &args![map, position_cell, key_cell, value_cell],
            );
            position = e.mem.u32(position_cell);
            let value = e.mem.u32(value_cell);
            if value != 0 {
                e.vcall(value, 0, &args![1u32]);
            }
        });
    }

    // Release the KF models.
    let mut node = a + Animation::kf_model_list.off;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let model = e.mem.u32(item);
        e.call(KF_MODEL_RELEASE, &args![model]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.call(SIMPLE_LIST_CLEAR, &args![a + 0x104]);
    let map = e.mem.u32(a + Animation::p_anim_sequence_map.off);
    e.call(MAP_REMOVE_ALL, &args![map]);
    let map = e.mem.u32(a + Animation::p_anim_sequence_map.off);
    if map != 0 {
        e.vcall(map, 0, &args![1u32]);
    }
    e.mem.set_u32(a + Animation::p_anim_sequence_map.off, 0);
    e.mem.set_u32(a + Animation::p_accum_root.off, 0);

    // Free the replay delay entries.
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, a + 0x134)
    ) {
        let mut node = a + Animation::replay_delay_list.off;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(item);
            e.call(OPERATOR_DELETE, &args![entry]);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        e.call(SIMPLE_LIST_CLEAR, &args![a + 0x134]);
    }

    // Destroy the members in reverse order.
    e.call(SIMPLE_LIST_DESTRUCT, &args![a + 0x134]);
    e.call(
        VECTOR_DESTRUCT,
        &args![a + 0x12c, 4u32, 2u32, NI_POINTER_RELEASE],
    );
    e.call(NI_POINTER_RELEASE, &args![a + 0x128]);
    e.call(NI_POINTER_RELEASE, &args![a + 0x124]);
    e.call(SIMPLE_LIST_DESTRUCT, &args![a + 0x104]);
    e.call(NI_POINTER_RELEASE, &args![a + 0xd8]);
    e.call(NI_POINTER_RELEASE, &args![a + 0x8]);
}

const SOUND_PRIORITY_BONE_NAMES: u32 = 0x0119_9bcc;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_TYPE_COMPARED: u32 = 0x2a;
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
const MANAGER_CONSTRUCT: u32 = 0x00a2_efa0;

// Typed from 0048ffd0
/// Sets up an animation from its keyframe list (the map has no name for it; the arguments are the
/// KF file `list`, the animation root node `root`, the owning reference `actor` and
/// `play_idle`). Returns false without doing anything when an argument is null or the sequence map
/// already has the entry for group 0; otherwise stores the reference and root, finds the sound
/// priority bones, creates the `NiControllerManager` for the root, loads and adds every KF file
/// (deleting the list), and when the map then has an entry for group 0 and `play_idle` is set,
/// activates its sequence and applies a zero translation to the root. Returns whether the map has
/// that entry.
pub fn animation_setup(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
    root: Ptr,
    actor: Ptr,
    play_idle: bool,
) -> bool {
    with_scope_guard(e, 0x238, |e| {
        if list.is_null() || root.is_null() || actor.is_null() {
            return false;
        }
        let a = this.addr();
        e.mem.set_u32(a + Animation::p_actor_ref.off, actor.addr());
        e.with_stack(4, |e, out| {
            if ni_pointer_get(e, a + Animation::p_anim_sequence_map.off) != 0 {
                let map = ni_pointer_get(e, a + Animation::p_anim_sequence_map.off);
                if e.call(MAP_GET_AT, &args![map, 0u32, out]).bool() {
                    return false;
                }
            }
            // The actor's base form type, compared with 0x2a (the value is not used afterwards).
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            let _is_form_type_2a = e.call(FORM_TYPE, &args![form]).u32() == FORM_TYPE_COMPARED;
            e.call(NI_POINTER_SET, &args![a + 0x8, root]);
            for i in 0..8u32 {
                let bone_name = e.mem.u32(SOUND_PRIORITY_BONE_NAMES + 4 * i);
                if bone_name != 0 {
                    let bone =
                        typed_call!(FAMILY, 0x0049_0310, find_object(e, actor, root, bone_name));
                    e.mem
                        .set_u32(a + Animation::sound_priority_bone.off + 4 * i, bone);
                }
            }
            let anim_root = ni_pointer_get(e, a + 0x8);
            typed_call!(
                FAMILY,
                0x0049_02f0,
                node_set_flag(e, Ptr::new(anim_root), 0)
            );
            let block = e.call(NI_OPERATOR_NEW, &args![0x7cu32]).u32();
            let manager = if block == 0 {
                0
            } else {
                let anim_root = ni_pointer_get(e, a + 0x8);
                e.call(MANAGER_CONSTRUCT, &args![block, anim_root, 1u32])
                    .u32()
            };
            e.call(NI_POINTER_SET, &args![a + 0xd8, manager]);
            let queue_cloning = should_queue_sequence_cloning(e, this);
            while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let name = e.mem.u32(item);
                let loader = model_loader(e);
                let kf = e.call(MODEL_LOADER_LOAD_KF, &args![loader, name]).u32();
                if kf != 0 && e.call(KF_MODEL_ANIM_GROUP, &args![kf]).u32() != 0 {
                    e.call(0x0049_0500, &args![this, kf, queue_cloning]);
                }
                e.call(OPERATOR_DELETE, &args![name]);
                e.call(SIMPLE_LIST_POP_FRONT, &args![list]);
            }
            if ni_pointer_get(e, a + Animation::p_accum_root.off) != 0 {
                let accum_root = ni_pointer_get(e, a + Animation::p_accum_root.off);
                e.call(
                    ACCUM_ROOT_SETUP,
                    &args![accum_root, ACCUM_ROOT_SETUP_ARGUMENT],
                );
            }
            if !list.is_null() {
                e.call(SIMPLE_LIST_DELETE, &args![list, 1u32]);
            }
            let map = ni_pointer_get(e, a + Animation::p_anim_sequence_map.off);
            let found = e.call(MAP_GET_AT, &args![map, 0u32, out]).bool();
            if found && play_idle {
                let entry = e.mem.u32(out.addr());
                let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                if sequence != 0 {
                    e.call(
                        SEQUENCE_ACTIVATE,
                        &args![sequence, 0x64u32, 1u32, 1.0f32, 0.0f32, 0u32, 0u32],
                    );
                    e.with_stack(12, |e, translation| {
                        e.call(
                            UPDATE_DATA_CONSTRUCT,
                            &args![translation, 0.0f32, 1u32, 0u32],
                        );
                        let anim_root = ni_pointer_get(e, a + 0x8);
                        e.call(NODE_UPDATE, &args![anim_root, translation]);
                    });
                    e.vcall(sequence, 0x8c, &args![0.0f32, 0u32]);
                }
            }
            found
        })
    })
}

// ---- Adding a KF model to the animation -----------------------------------------------------

const KF_MODEL_SEQUENCE: u32 = 0x007f_a950;
const IS_KIND_OF: u32 = 0x0043_b300;
const RTTI_ANIM_GROUP_SEQUENCE: u32 = 0x011c_7d74;
const ANIM_GROUP_SEQUENCE_CONSTRUCT: u32 = 0x004e_e9f0;
const MANAGER_ADD_SEQUENCE: u32 = 0x00a2_f0c0;
const MANAGER_REMOVE_SEQUENCE: u32 = 0x00a2_ec50;
const ACCUM_ROOT_NAME: u32 = 0x011f_49e0;
const MAP_SET_AT: u32 = 0x0049_c170;
const MAP_REMOVE_AT: u32 = 0x0049_c250;
const SEQUENCE_OBJECT_NAME_AT: u32 = 0x00a3_07c0;
const FIXED_STRING_INIT: u32 = 0x0043_8170;
const FIXED_STRING_FREE: u32 = 0x0043_81b0;
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
const LOG_SEQUENCE_TYPE_NOT_FOUND: u32 = 0x0101_da38;
const LOG_UNABLE_TO_ADD: u32 = 0x0101_d9a8;
const LOG_OBJECT_NOT_IN_SKELETON: u32 = 0x0101_d970;

// Typed from 00490500
/// `Animation::AddAnimation` (Xbox PDB): adds the keyframe model `kf` to the animation. Returns
/// true when it was added (or was already there), false when its group has no sequence type, the
/// sequence cannot be added to the controller manager, or a clamped looping sequence is refused.
///
/// - The group's sequence type indexes the per-type table; for types that keep several sequences
///   the existing entry of the group's id in `pAnimSequenceMap` becomes an `AnimSequenceMultiple`,
///   otherwise an existing single sequence is replaced (unless it is the same group, or one of the
///   idles in use), after dropping it from the manager, from `pCurrentSequence`/`group` and
///   `pLastMovementSequence`.
/// - With `queue_cloning`, for types other than 0 and 0x17 and while the Pip-Boy wait menu is not
///   showing, the model is only queued on `kfModelList` and true is returned.
/// - Otherwise the sequence is cloned (unless it is a `BSAnimGroupSequence` with a single
///   reference), stored in the map entry, added to the controller manager, and the accumulation
///   root and group are registered (`AddGroup`).
///
/// The failure report loops over the sequence's objects with a null name buffer, exactly as the
/// game does, so it logs `(null)` for each object the skeleton lacks.
pub fn add_animation(e: &mut Engine, this: Ptr, kf: u32, queue_cloning: bool) -> bool {
    e.with_stack(4, |e, group_ref| {
        let group = e.call(KF_MODEL_ANIM_GROUP, &args![kf]).u32();
        typed_call!(
            FAMILY,
            0x0063_3c90,
            queued::pointer_init(e, group_ref, Ptr::new(group))
        );
        let result = add_animation_with_group(e, this, kf, queue_cloning, group_ref.addr());
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, group_ref)
        );
        result
    })
}

/// `AddAnimation` after the animation group is held in `group_ref`.
fn add_animation_with_group(
    e: &mut Engine,
    this: Ptr,
    kf: u32,
    queue_cloning: bool,
    group_ref: u32,
) -> bool {
    if ni_pointer_get(e, group_ref) == 0 {
        return false;
    }
    let group = ni_pointer_get(e, group_ref);
    let sequence_type = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).i32();
    let group = ni_pointer_get(e, group_ref);
    let key = e.call(ANIM_GROUP_ID, &args![group]).u16();
    if sequence_type == 0xff {
        if e.call(KF_MODEL_SEQUENCE, &args![kf]).u32() != 0 {
            let file = ni_pointer_get(e, kf);
            let sequence = e.call(KF_MODEL_SEQUENCE, &args![kf]).u32();
            let sequence_name = object_name(e, sequence);
            e.call(
                LOG,
                &args![LOG_SEQUENCE_TYPE_NOT_FOUND, sequence_name, file],
            );
        }
        return false;
    }
    with_scope_guard(e, 0x31a, |e| {
        add_animation_body(e, this, kf, queue_cloning, sequence_type, key)
    })
}

/// The part of `AddAnimation` inside its scope guard.
fn add_animation_body(
    e: &mut Engine,
    this: Ptr,
    kf: u32,
    queue_cloning: bool,
    sequence_type: i32,
    key: u16,
) -> bool {
    let a = this.addr();
    let map = ni_pointer_get(e, a + Animation::p_anim_sequence_map.off);
    let (found, mut entry) = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        let found = e.call(MAP_GET_AT, &args![map, key, cell]).bool();
        (found, e.mem.u32(cell.addr()))
    });
    if !found {
        let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
        entry = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x0049_0e10, single_construct(e, Ptr::new(block))).addr()
        };
        e.call(MAP_SET_AT, &args![map, key, entry]);
    }

    if e.vcall(entry, 0xc, &args![]).bool()
        && e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32() != 0
    {
        let keeps_several = e
            .mem
            .u8(SEQUENCE_TYPE_TABLE.wrapping_add((sequence_type as u32).wrapping_mul(0x24)))
            != 0;
        if keeps_several {
            e.call(MAP_REMOVE_AT, &args![map, key]);
            let old = entry;
            let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
            entry = if block == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x0048_f0c0,
                    multiple_from_other(e, Ptr::new(block), Ptr::new(old))
                )
                .addr()
            };
            e.call(MAP_SET_AT, &args![map, key, entry]);
        } else {
            let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
            let current_group =
                typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(current)));
            let kf_group = e.call(KF_MODEL_ANIM_GROUP, &args![kf]).ptr::<()>();
            if current_group == kf_group {
                return true;
            }
            let mut replace = true;
            for slot in [a + 0x12c, a + 0x130] {
                if ni_pointer_get(e, slot) != 0 {
                    let idle = ni_pointer_get(e, slot);
                    let idle_sequence =
                        typed_call!(FAMILY, 0x0049_0e40, idle_sequence(e, Ptr::new(idle))).addr();
                    let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                    if idle_sequence == current {
                        replace = false;
                        break;
                    }
                }
            }
            if replace {
                let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                if current == e.mem.u32(a + Animation::p_last_movement_sequence.off) {
                    e.mem
                        .set_u32(a + Animation::p_last_movement_sequence.off, 0);
                }
                let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
                e.call(MANAGER_REMOVE_SEQUENCE, &args![manager, current]);
            }
            let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
            if current != 0 {
                for i in 0..8u32 {
                    let slot = animation_entry(this, Animation::p_current_sequence, i, 4);
                    if e.mem.u32(slot) == current {
                        e.mem.set_u32(slot, 0);
                        let group_slot = animation_entry(this, Animation::group, i, 2);
                        e.mem.set_u16(group_slot, 0);
                    }
                }
            }
            if ni_pointer_get(e, a + Animation::p_last_movement_sequence.off) != 0 {
                let current = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                if current == ni_pointer_get(e, a + Animation::p_last_movement_sequence.off) {
                    e.mem
                        .set_u32(a + Animation::p_last_movement_sequence.off, 0);
                }
            }
            e.vcall(entry, 4, &args![0u32, 1u32]);
        }
    }

    // Queue the model instead of adding it now.
    if queue_cloning
        && !e
            .call(IS_MENU_ID_VISIBLE, &args![MENU_ID_PIPBOY_WAIT, 0u32])
            .bool()
        && sequence_type != 0x17
        && sequence_type != 0
        && sequence_type != 0xe0
    {
        e.call(KF_MODEL_ADD_REF, &args![kf]);
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), kf);
            e.call(SIMPLE_LIST_PUSH_BACK, &args![a + 0x104, cell]);
        });
        return true;
    }

    let new_sequence = e.call(KF_MODEL_SEQUENCE, &args![kf]).u32();
    if (3..=0x10).contains(&sequence_type)
        && e.call(SEQUENCE_CYCLE_TYPE, &args![new_sequence]).u32() == 2
    {
        e.call(MAP_REMOVE_AT, &args![map, key]);
        if entry != 0 {
            e.vcall(entry, 0, &args![1u32]);
        }
        return false;
    }

    let use_sequence = if e
        .call(IS_KIND_OF, &args![RTTI_ANIM_GROUP_SEQUENCE, new_sequence])
        .bool()
        && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, new_sequence)) == 1
    {
        // The sequence has a single reference (`+4` is its count): reuse it.
        new_sequence
    } else {
        let block = e.call(NI_OPERATOR_NEW, &args![0x78u32]).u32();
        if block == 0 {
            0
        } else {
            let group = e.call(KF_MODEL_ANIM_GROUP, &args![kf]).u32();
            e.call(
                ANIM_GROUP_SEQUENCE_CONSTRUCT,
                &args![block, group, new_sequence],
            )
            .u32()
        }
    };
    e.vcall(entry, 4, &args![use_sequence, 1u32]);
    let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
    let added = e
        .call(
            MANAGER_ADD_SEQUENCE,
            &args![manager, use_sequence, ACCUM_ROOT_NAME, 1u32],
        )
        .bool();
    if added {
        if ni_pointer_get(e, a + Animation::p_accum_root.off) == 0 {
            let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
            let accum_root = typed_call!(
                FAMILY,
                0x0049_0d90,
                manager_accum_root(e, Ptr::new(manager))
            );
            e.mem
                .set_u32(a + Animation::p_accum_root.off, accum_root.addr());
        }
        let group = e.call(KF_MODEL_ANIM_GROUP, &args![kf]).u32();
        typed_call!(FAMILY, 0x0049_46a0, add_group(e, this, Ptr::new(group)));
        return true;
    }

    // The manager refused the sequence: report which objects the skeleton
    // lacks, undo, and give up.
    let mut removed = false;
    let root = ni_pointer_get(e, a + 0x8);
    let root_name = object_name(e, root);
    let sequence_name = object_name(e, use_sequence);
    e.call(LOG, &args![LOG_UNABLE_TO_ADD, sequence_name, root_name]);
    e.call(DISABLE_WARNINGS, &args![1u32]);
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, use_sequence)) {
        // The name buffer the game passes here is null, so `GetObjectNameAt`
        // writes nothing and the name stays null.
        let name = 0u32;
        e.call(SEQUENCE_OBJECT_NAME_AT, &args![use_sequence, i, name]);
        let root = ni_pointer_get(e, a + 0x8);
        let missing = e.with_stack(4, |e, fixed| {
            e.call(FIXED_STRING_INIT, &args![fixed, name]);
            let found = e.vcall(root, 0x9c, &args![fixed]).u32();
            e.call(FIXED_STRING_FREE, &args![fixed]);
            found == 0
        });
        if missing {
            e.call(LOG, &args![LOG_OBJECT_NOT_IN_SKELETON, name]);
        }
        e.call(OPERATOR_DELETE, &args![name]);
        i += 1;
    }
    e.call(DISABLE_WARNINGS, &args![0u32]);
    if use_sequence != 0 {
        if use_sequence == ni_pointer_get(e, a + Animation::p_last_movement_sequence.off) {
            e.mem
                .set_u32(a + Animation::p_last_movement_sequence.off, 0);
        }
        let manager = ni_pointer_get(e, a + Animation::sp_manager.off);
        e.call(MANAGER_REMOVE_SEQUENCE, &args![manager, use_sequence]);
        removed = e.vcall(entry, 8, &args![use_sequence, 1u32]).bool();
    }
    if entry != 0 && removed {
        e.call(MAP_REMOVE_AT, &args![map, key]);
        e.vcall(entry, 0, &args![1u32]);
    }
    false
}

// ---- Update: one frame of the animation -----------------------------------------------------

const MODEL_QUEUE_NOT_EMPTY: u32 = 0x0049_3830;
const QUEUED_MODEL_COUNTER: u32 = 0x011c_56e8;
const SEQUENCE_SCALED_TIME: u32 = 0x004e_ec60;
const SEQUENCE_STEP_FLAG: u32 = 0x011e_0783;
const GROUP_TIME: u32 = 0x005f_3780;
const GROUP_IS_SPECIAL_TYPE: u32 = 0x005f_4d60;
const GROUP_PLAY_NOTES: u32 = 0x005f_2b60;
const ACTOR_FLAGS_WORD: u32 = 0x0088_46e0;
const ACTOR_GET_ANIM_GROUP: u32 = 0x0089_7910;
const ACTOR_GET_ANIM_ACTION: u32 = 0x008a_7570;
const ACTOR_SET_HAVOK_WEAPON: u32 = 0x008a_5eb0;
const VATS_CURRENT_ACTION: u32 = 0x009c_71c0;
const RTTI_ACCUM_CONTROLLER: u32 = 0x011f_36ec;
const RTTI_CAST_TARGET: u32 = 0x011f_36fc;
const BLEND_OUT: u32 = 0x0049_94f0;
const RESET_CONTROLLERS: u32 = 0x0049_6280;
const IDLE_SET_WORD_8: u32 = 0x0040_3550;
const IDLE_STATE_STEP: u32 = 0x0049_7040;
const NODE_FLAG_CHECK: u32 = 0x0045_6610;
const SOUND_FLAG_CHECK: u32 = 0x0070_9cb0;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const SLOT_HAS_PROCESS: u32 = 0x100;
const GROUP_MOVEMENT_VECTOR: u32 = 0x005f_4c90;
const VECTOR_SCALE: u32 = 0x0045_bb20;
const GROUP_IS_AIM_OF: u32 = 0x0049_37c0;
const GROUP_IS_ATTACK_OF: u32 = 0x0049_37e0;
const ACTOR_IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
const ACTOR_SET_ANIM_ACTION: u32 = 0x008a_73e0;
const LOG_IDLE_FREE_ANIMATING: u32 = 0x0101_da98;
const SIMPLE_LIST_REMOVE_ITEM: u32 = 0x0090_5330;

/// The elapsed time of a sequence (`00493770`, a stored `float`).
fn sequence_elapsed(e: &mut Engine, sequence: u32) -> f64 {
    e.call(0x0049_3770, &args![sequence]).f64()
}

/// `section < elapsed` where an unordered pair (a NaN) counts as "not before".
fn section_is_before(section: f64, elapsed: f64) -> bool {
    section < elapsed
}

/// `GetTime(group of sequence, index)` and the time `00493800` gives for the sequence: the pair
/// `Update` compares (the section time against the time the animation is at).
fn section_and_elapsed(e: &mut Engine, this: Ptr, sequence: u32, index: i32) -> (f64, f64) {
    let elapsed = e.call(0x0049_3800, &args![this, sequence]).f64();
    let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
    let section = e.call(GROUP_TIME, &args![group, index]).f64();
    (section, elapsed)
}

/// `SetPhase(phase, 0)` of `sequence`.
fn set_phase(e: &mut Engine, sequence: u32, phase: f32) {
    typed_call!(
        FAMILY,
        0x00a3_28b0,
        super::sequence_update::set_phase(e, Ptr::new(sequence), phase, 0)
    );
}

/// `loopCount[slot] = nextLoops[slot]; StartGroup(nextGroup[slot], -1); nextGroup[slot] = 0xff`:
/// the next queued group takes over the slot.
fn start_next_group(e: &mut Engine, this: Ptr, slot: u32) {
    let loops = e.mem.u32(next_loops_at(this, slot));
    e.mem.set_u32(loop_count_at(this, slot), loops);
    let group = e.mem.u16(next_group_at(this, slot));
    typed_call!(FAMILY, 0x0049_48c0, start_group(e, this, group, -1));
    e.mem.set_u16(next_group_at(this, slot), 0xff);
}

/// `BlendOut(slot, 0)`.
fn blend_out(e: &mut Engine, this: Ptr, slot: u32) {
    e.call(BLEND_OUT, &args![this, slot, 0u32]);
}

/// `((group movement * scaledTime) * movement scale setting) * m_fMoveSpeed`, computed through
/// the `NiPoint3` helpers into temporaries; the three result words.
fn scaled_group_movement(e: &mut Engine, this: Ptr, group: Ptr, scaled_time: f32) -> [u32; 3] {
    e.with_stack(48, |e, buffers| {
        let first = buffers.addr();
        let (second, third, fourth) = (first + 12, first + 24, first + 36);
        let move_speed = e.mem.f32(a_field(this, Animation::m_f_move_speed.off));
        let setting = float_setting(e, SETTING_MOVEMENT_SCALE);
        e.call(GROUP_MOVEMENT_VECTOR, &args![group, first]);
        e.call(VECTOR_SCALE, &args![first, second, scaled_time]);
        e.call(VECTOR_SCALE, &args![second, third, setting]);
        e.call(VECTOR_SCALE, &args![third, fourth, move_speed]);
        [
            e.mem.u32(fourth),
            e.mem.u32(fourth + 4),
            e.mem.u32(fourth + 8),
        ]
    })
}

/// `this.addr() + offset`, for a field of `Animation`.
fn a_field(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// `Update`'s handling of `sQueuedReloadGroup` while no models are queued: plays the queued group
/// when the actor's weapon is drawn and tells the player object and the actor. Returns early
/// (leaving the queued group set) when the weapon of slot 4 is in an attack.
fn update_queued_reload(e: &mut Engine, this: Ptr, actor: Ptr) {
    let a = this.addr();
    let saved = e.mem.u32(current_sequence_at(this, 4));
    let action = e.mem.i32(action_at(this, 4));
    let mut play = false;
    if action > 0 && action <= 3 {
        if action <= 2 && saved != 0 {
            let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(saved)));
            // The aim test comes first; a held attack ends the block.
            if !e.call(GROUP_IS_AIM_OF, &args![group]).bool()
                && e.call(GROUP_IS_ATTACK_OF, &args![group]).bool()
            {
                return;
            }
        }
        play = true;
    }
    if play {
        let reference = e.mem.u32(a + Animation::p_actor_ref.off);
        if e.call(ACTOR_IS_WEAPON_DRAWN, &args![reference]).bool() {
            let queued = e.mem.u16(a + Animation::s_queued_reload_group.off);
            typed_call!(FAMILY, 0x0049_4740, play_group(e, this, queued, 1, -1, -1));
            let player: u32 = e.global(PLAYER_SINGLETON);
            if actor.addr() == player {
                let queued = e.mem.u16(a + Animation::s_queued_reload_group.off);
                e.vcall(player, 0x4b0, &args![queued, 1u32]);
            }
            let mut has_item = false;
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let equipped = e.vcall(process, 0x148, &args![]).u32();
                let owner = if equipped != 0 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let equipped = e.vcall(process, 0x148, &args![]).u32();
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, equipped))
                } else {
                    // The game calls `004938c0` with null here too.
                    0
                };
                if reload_loop_flag(e, owner) {
                    has_item = true;
                }
            }
            let sequence = e.mem.u32(current_sequence_at(this, 4));
            let action = if has_item { 0x11u32 } else { 9u32 };
            e.call(ACTOR_SET_ANIM_ACTION, &args![actor, action, sequence]);
        }
    }
    e.mem
        .set_u16(a + Animation::s_queued_reload_group.off, 0xff);
}

/// The queued reload's question at `0x4913C4`: `004938c0(weapon)`, the weapon's reload-loop byte
/// (+0x384). The exe asks it even with no weapon.
fn reload_loop_flag(e: &mut Engine, weapon: u32) -> bool {
    e.call(0x0049_38c0, &args![weapon]).bool()
}

/// The movement sequence's first interpolator at `0x492EBD`: `004937a0(sequence, 0)`, which reads
/// the first entry of the controlled blocks whether or not there is one.
fn movement_interpolator(e: &mut Engine, sequence: u32) -> u32 {
    e.call(SEQUENCE_INTERPOLATOR_AT, &args![sequence, 0u32])
        .u32()
}

/// The countdown of `replayDelayList`: every delay loses `delta_time`, and the ones that reach
/// zero are removed and freed.
fn update_replay_delays(e: &mut Engine, this: Ptr, delta_time: f32) {
    let list = this.addr() + Animation::replay_delay_list.off;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        return;
    }
    let mut node = list;
    while node != 0 {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let delay = e.mem.u32(cell);
        let remaining = narrow(f64::from(e.mem.f32(delay + 4)) - f64::from(delta_time));
        e.mem.set_f32(delay + 4, remaining);
        if remaining <= 0.0 {
            node = if node == list {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
            };
            let item = e.with_stack(4, |e, item| {
                e.mem.set_u32(item.addr(), delay);
                e.call(SIMPLE_LIST_REMOVE_ITEM, &args![list, item]);
                e.mem.u32(item.addr())
            });
            e.call(OPERATOR_DELETE, &args![item]);
            if node == 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
            {
                node = list;
            }
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

/// The two `spAnimIdleFreeWhenInactiveA` idles: frees one whose sequence is gone, and complains
/// about (and drops) one that is still animating.
fn update_free_idles(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    for slot in 0..2u32 {
        let field = a + Animation::sp_anim_idle_free_when_inactive.off + slot * 4;
        if ni_pointer_get(e, field) == 0 {
            continue;
        }
        let idle = ni_pointer_get(e, field);
        let sequence = typed_call!(FAMILY, 0x0049_0e40, idle_sequence(e, Ptr::new(idle)));
        if sequence.is_null() {
            let idle = ni_pointer_get(e, field);
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, idle)) != 0 {
                e.call(ANIM_IDLE_FREE, &args![this, field]);
            }
            continue;
        }
        let idle = ni_pointer_get(e, field);
        let sequence = typed_call!(FAMILY, 0x0049_0e40, idle_sequence(e, Ptr::new(idle)));
        if e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1 {
            let idle = ni_pointer_get(e, field);
            let owner = e.call(MANAGER_TARGET, &args![idle]).u32();
            let idle = ni_pointer_get(e, field);
            let sequence = typed_call!(FAMILY, 0x0049_0e40, idle_sequence(e, Ptr::new(idle)));
            let name = object_name(e, sequence.addr());
            // Both virtual functions at +0x130 take no argument: `name` and the first result
            // stay on the stack as the log's arguments.
            let owner_text = e.vcall(owner, 0x130, &args![]).u32();
            let reference = e.mem.u32(a + Animation::p_actor_ref.off);
            let reference_text = e.vcall(reference, 0x130, &args![]).u32();
            e.call(
                LOG,
                &args![LOG_IDLE_FREE_ANIMATING, reference_text, owner_text, name],
            );
            e.call(NI_POINTER_SET, &args![field, 0u32]);
        } else {
            let idle = ni_pointer_get(e, field);
            let sequence = typed_call!(FAMILY, 0x0049_0e40, idle_sequence(e, Ptr::new(idle)));
            if e.call(SEQUENCE_STATE, &args![sequence]).i32() == 0 {
                e.call(ANIM_IDLE_FREE, &args![this, field]);
            }
        }
    }
}

/// An `NiUpdateData` for `time`, applied to the animation root with `NODE_UPDATE`.
fn update_root_with_time(e: &mut Engine, this: Ptr, time: f32, first_flag: u32) {
    e.with_stack(12, |e, data| {
        e.call(UPDATE_DATA_CONSTRUCT, &args![data, time, first_flag, 0u32]);
        let root = ni_pointer_get(e, this.addr() + Animation::p_anim_root.off);
        e.call(NODE_UPDATE, &args![root, data]);
    });
}

// Typed from 00491180
/// `Animation::Update` (Xbox PDB): one frame of the animation. In order: adds the queued KF models
/// (up to the setting `SETTING_CLONING` allows); otherwise plays a queued reload group; counts
/// down the replay delays; frees the idles that are done; then, with an animation root, either
/// sets the time and updates the root (when `time_override` is not -1, or when `cSkipUpdate` is
/// 0x14) or advances `time` by `delta_time` scaled by the global time multiplier. For every slot
/// of the eight it applies the per-type speed modifiers to the sequence's phase and steps the
/// slot's action (the stage of the animation: intro, loop, outro) according to the category of the
/// group's type, starting the next group or blending out when a stage ends. Then the accumulation
/// root's translation gives the movement of the frame (`movementDelta`, scaled by the reference's
/// scale; a special override when the actor's flags ask for one), the notes of the groups are
/// played for the slots whose scaled time moved, and the idle state step runs. `cSkipUpdate`
/// returns to 0xff.
///
/// `actor` is the reference being animated (its virtual function at +0x100 says whether it has a
/// process), `delta_time` the frame time.
pub fn update(e: &mut Engine, this: Ptr, actor: Ptr, delta_time: f32, time_override: f32) {
    let a = this.addr();
    let time_scale = e.call(TIME_SCALE_GET, &args![TIME_SCALE_OBJECT]).f64();
    let multiplier = e.mem.f32(a + Animation::m_f_global_time_multiplier.off);
    let scaled_time = narrow(time_scale * f64::from(multiplier));

    if e.call(MODEL_QUEUE_NOT_EMPTY, &args![this]).bool() {
        loop {
            let limit_address = e.call(SETTING_VALUE_ADDRESS, &args![SETTING_CLONING]).u32();
            let limit = e.mem.u32(limit_address);
            let counter: u32 = e.global(QUEUED_MODEL_COUNTER);
            if counter >= limit {
                break;
            }
            let queue = a + Animation::kf_model_list.off;
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, queue));
            let model = e.mem.u32(cell);
            typed_call!(FAMILY, 0x0049_0500, add_animation(e, this, model, false));
            e.call(KF_MODEL_RELEASE, &args![model]);
            e.call(SIMPLE_LIST_POP_FRONT, &args![queue]);
            if !e.call(MODEL_QUEUE_NOT_EMPTY, &args![this]).bool() {
                break;
            }
            let counter: u32 = e.global(QUEUED_MODEL_COUNTER);
            e.set_global(QUEUED_MODEL_COUNTER, counter.wrapping_add(1));
        }
    } else if e.mem.u16(a + Animation::s_queued_reload_group.off) != 0xff {
        update_queued_reload(e, this, actor);
    }

    update_replay_delays(e, this, delta_time);

    // The actor counts as "with a process" when its virtual function at +0x100 says so.
    let mut process_actor = 0u32;
    if !actor.is_null() && e.vcall(actor.addr(), SLOT_HAS_PROCESS, &args![]).bool() {
        process_actor = actor.addr();
    }
    update_free_idles(e, this);

    if ni_pointer_get(e, a + Animation::p_anim_root.off) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x0049_3860, set_movement_updated(e, this, 0));
    e.mem.set_f32(a + Animation::movement_x.off, 0.0);
    e.mem.set_f32(a + Animation::movement_y.off, 0.0);

    let skip_update = e.mem.i8(a + Animation::c_skip_update.off);
    let minus_one = double_constant(e, DOUBLE_MINUS_ONE);
    if skip_update == 0x14 {
        let time = if f64::from(time_override) == minus_one {
            e.mem.f32(a + Animation::time.off)
        } else {
            time_override
        };
        update_root_with_time(e, this, time, 0);
        return;
    }

    // The sequences and scaled times the slots had before this frame.
    let phase_time = delta_time;
    let mut sequences_before = [0u32; 8];
    let mut scaled_before = [0f32; 8];
    for slot in 0..8u32 {
        let group = e.mem.u16(group_at(this, slot));
        let mut current_type = group_type(e, group);
        let next_group = e.mem.u16(next_group_at(this, slot));
        let next_type = group_type(e, next_group);
        if current_type == 0xff && next_type != 0xff {
            start_next_group(e, this, slot);
            let group = e.mem.u16(group_at(this, slot));
            current_type = group_type(e, group);
        }
        let sequence = typed_call!(
            FAMILY,
            0x0049_1040,
            current_sequence_of_group(e, this, slot)
        )
        .addr();
        sequences_before[slot as usize] = sequence;
        scaled_before[slot as usize] = 0.0;
        if current_type != 0xff && sequence != 0 {
            let time = e.mem.f32(a + Animation::time.off);
            scaled_before[slot as usize] =
                e.call(SEQUENCE_SCALED_TIME, &args![sequence, time]).f32();
        }
    }

    if f64::from(time_override) != minus_one {
        e.mem.set_f32(a + Animation::time.off, time_override);
        let time = e.mem.f32(a + Animation::time.off);
        update_root_with_time(e, this, time, 1);
        return;
    }

    let multiplier = e.mem.f32(a + Animation::m_f_global_time_multiplier.off);
    let phase_time = narrow(f64::from(phase_time) * f64::from(multiplier));
    let time = e.mem.f32(a + Animation::time.off);
    e.mem.set_f32(
        a + Animation::time.off,
        narrow(f64::from(time) + f64::from(phase_time)),
    );

    let player: u32 = e.global(PLAYER_SINGLETON);
    for slot in 0..8u32 {
        let sequence = typed_call!(
            FAMILY,
            0x0049_1040,
            current_sequence_of_group(e, this, slot)
        )
        .addr();
        let mut apply_modifiers = true;
        let group = e.mem.u16(group_at(this, slot));
        let current_type = group_type(e, group);
        let next_group = e.mem.u16(next_group_at(this, slot));
        let next_type = group_type(e, next_group);
        if current_type == 0xff || sequence == 0 {
            continue;
        }
        if slot == 3 {
            apply_modifiers = false;
        }
        let hold = match e.mem.i8(a + Animation::c_skip_update.off) as i32 {
            4 => (4..=6).contains(&slot),
            0x14 => true,
            0x15 => (2..=6).contains(&slot),
            0x17 => slot != 7 && slot != 0,
            other => slot as i32 == other,
        };
        if hold {
            apply_modifiers = false;
        }

        if !apply_modifiers {
            let phase = narrow(sequence_elapsed(e, sequence) - f64::from(phase_time));
            set_phase(e, sequence, phase);
        } else if e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1 {
            // The speed modifier of the group's type, as an offset in `Animation`.
            let modifier = if (3..=0x10).contains(&current_type) {
                Some(Animation::m_f_move_speed.off)
            } else if current_type == 0x18 || current_type == 0x19 {
                Some(Animation::m_f_equip_modifier.off)
            } else if (0x18..=0xa8).contains(&current_type) {
                Some(Animation::m_f_attack_speed.off)
            } else if (0xb1..=0xc7).contains(&current_type) {
                Some(Animation::m_f_reload_modifier.off)
            } else {
                None
            };
            if let Some(offset) = modifier {
                let elapsed = sequence_elapsed(e, sequence);
                let factor = e.mem.f32(a + offset);
                let phase = narrow(
                    elapsed + (f64::from(phase_time) * f64::from(factor) - f64::from(phase_time)),
                );
                set_phase(e, sequence, phase);
            }
        }

        if !(apply_modifiers && e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1) {
            continue;
        }
        let category = type_column(e, SEQUENCE_TYPE_CATEGORY, current_type) as u32;
        if category > 10 {
            continue;
        }
        update_slot_stage(
            e,
            this,
            slot,
            sequence,
            current_type,
            next_type,
            process_actor,
            player,
            &mut scaled_before[slot as usize],
            category,
        );
    }

    update_movement_and_notes(
        e,
        this,
        actor,
        process_actor,
        scaled_time,
        &sequences_before,
        &scaled_before,
    );
}

/// The per-category stage stepping of `Update` for one slot (the jump table on the category in the
/// type table). `scaled_before` is the slot's scaled time of the start of the frame, which some
/// categories adjust.
#[allow(clippy::too_many_arguments)]
fn update_slot_stage(
    e: &mut Engine,
    this: Ptr,
    slot: u32,
    sequence: u32,
    current_type: u32,
    next_type: u32,
    process_actor: u32,
    player: u32,
    scaled_before: &mut f32,
    category: u32,
) {
    let a = this.addr();
    match category {
        0 | 1 => {
            if e.call(SEQUENCE_CYCLE_TYPE, &args![sequence]).u32() == 0 {
                loop {
                    let action = e.mem.i32(action_at(this, slot));
                    if action >= 1 {
                        break;
                    }
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, action);
                    if !section_is_before(section, elapsed) {
                        break;
                    }
                    let action = e.mem.i32(action_at(this, slot));
                    if action == 0 || action == 1 {
                        e.mem.set_i32(action_at(this, slot), 1);
                    }
                }
                if next_type != 0xff {
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, 1);
                    if section <= elapsed {
                        start_next_group(e, this, slot);
                    }
                } else {
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, 1);
                    if section <= elapsed && e.mem.i32(loop_count_at(this, slot)) != 0 {
                        e.mem.set_i32(action_at(this, slot), 0);
                        let end = e.call(SEQUENCE_END_TIME, &args![sequence]).f64();
                        let begin = e.call(SEQUENCE_BEGIN_TIME, &args![sequence]).f64();
                        let length = narrow(end - begin);
                        let phase = narrow(sequence_elapsed(e, sequence) - f64::from(length));
                        set_phase(e, sequence, phase);
                        let loops = e.mem.i32(loop_count_at(this, slot));
                        if loops != -1 {
                            e.mem.set_i32(loop_count_at(this, slot), loops - 1);
                        }
                    } else {
                        let (section, elapsed) = section_and_elapsed(e, this, sequence, 1);
                        if section <= elapsed {
                            blend_out(e, this, slot);
                        }
                    }
                }
            } else {
                if e.mem.i32(action_at(this, slot)) == 0 {
                    let action = e.mem.i32(action_at(this, slot));
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, action);
                    if section < elapsed {
                        e.mem.set_i32(action_at(this, slot), 1);
                    }
                }
                if next_type != 0xff {
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, 1);
                    if section <= elapsed {
                        let hands_free = slot == 1
                            && e.call(ACTOR_FLAGS_WORD, &args![process_actor]).u32() & 0xf == 0;
                        if hands_free {
                            blend_out(e, this, slot);
                        } else {
                            let loops = e.mem.u32(next_loops_at(this, slot));
                            e.mem.set_u32(loop_count_at(this, slot), loops);
                            let group = e.mem.u16(next_group_at(this, slot));
                            typed_call!(FAMILY, 0x0049_48c0, start_group(e, this, group, -1));
                        }
                        e.mem.set_u16(next_group_at(this, slot), 0xff);
                    }
                } else {
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, 1);
                    if section <= elapsed {
                        blend_out(e, this, slot);
                    }
                }
            }
        }
        2 => {
            loop {
                let action = e.mem.i32(action_at(this, slot));
                if action >= 3 {
                    break;
                }
                let (section, elapsed) = section_and_elapsed(e, this, sequence, action);
                if !section_is_before(section, elapsed) {
                    break;
                }
                let next = match e.mem.i32(action_at(this, slot)) {
                    0 => Some(1),
                    1 => Some(2),
                    2 => Some(3),
                    _ => None,
                };
                if let Some(next) = next {
                    e.mem.set_i32(action_at(this, slot), next);
                }
            }
            if next_type != 0xff {
                let (section, elapsed) = section_and_elapsed(e, this, sequence, 3);
                if section <= elapsed {
                    start_next_group(e, this, slot);
                }
            } else {
                let (section, elapsed) = section_and_elapsed(e, this, sequence, 2);
                if section <= elapsed && e.mem.i32(loop_count_at(this, slot)) != 0 {
                    e.call(RESET_CONTROLLERS, &args![this]);
                    e.mem.set_i32(action_at(this, slot), 1);
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                    let second = e.call(GROUP_TIME, &args![group, 2i32]).f64();
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                    let first = e.call(GROUP_TIME, &args![group, 1i32]).f64();
                    let length = narrow(second - first);
                    let phase = narrow(sequence_elapsed(e, sequence) - f64::from(length));
                    set_phase(e, sequence, phase);
                    *scaled_before = narrow(f64::from(*scaled_before) - f64::from(length));
                    let loops = e.mem.i32(loop_count_at(this, slot));
                    if loops != -1 && loops < 0xff {
                        e.mem.set_i32(loop_count_at(this, slot), loops - 1);
                    }
                } else {
                    let (section, elapsed) = section_and_elapsed(e, this, sequence, 3);
                    if section <= elapsed {
                        let idle = ni_pointer_get(e, a + Animation::sp_anim_idle.off);
                        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle)) == 1 {
                            let idle = ni_pointer_get(e, a + Animation::sp_anim_idle.off);
                            e.call(IDLE_SET_WORD_8, &args![idle, 3u32]);
                        } else {
                            blend_out(e, this, slot);
                        }
                    }
                }
            }
        }
        3 | 4 | 6 | 10 => {
            advance_action(e, this, slot, sequence, 2);
            if e.mem.i32(action_at(this, slot)) == 2 {
                let (section, elapsed) = section_and_elapsed(e, this, sequence, 2);
                if section <= elapsed {
                    if next_type == 0xff {
                        blend_out(e, this, slot);
                        if process_actor != 0 {
                            let kind = type_column(e, SEQUENCE_TYPE_CATEGORY, current_type);
                            if kind == 3 || kind == 4 {
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, process_actor)
                                );
                                if process != 0 {
                                    if process_actor == player {
                                        e.call(ACTOR_SET_HAVOK_WEAPON, &args![process_actor]);
                                    } else {
                                        e.vcall(process, 0x614, &args![0x4000u32]);
                                    }
                                }
                            }
                        }
                    } else {
                        start_next_group(e, this, slot);
                    }
                }
            }
        }
        5 | 7 => finish_last_stage(e, this, slot, sequence, next_type, 4),
        8 => finish_last_stage(e, this, slot, sequence, next_type, 3),
        _ => {
            // Category 9.
            advance_action(e, this, slot, sequence, 3);
            if e.mem.i32(action_at(this, slot)) == 2 && process_actor != 0 {
                let process = typed_call!(
                    leaf::FAMILY,
                    0x008d_8520,
                    leaf::word_at_68(e, process_actor)
                );
                if process != 0 {
                    let process = typed_call!(
                        leaf::FAMILY,
                        0x008d_8520,
                        leaf::word_at_68(e, process_actor)
                    );
                    let aiming = e.vcall(process, 0x6dc, &args![]).bool()
                        && e.call(ACTOR_GET_ANIM_ACTION, &args![process_actor]).i32() == 2;
                    let reference = e.mem.u32(a + Animation::p_actor_ref.off);
                    let aiming = aiming
                        || (reference == player
                            && typed_call!(
                                leaf::FAMILY,
                                0x0044_ddc0,
                                leaf::word_at_8(e, VATS_OBJECT)
                            ) == 4
                            && e.call(VATS_CURRENT_ACTION, &args![VATS_OBJECT]).u32() != 0);
                    if aiming {
                        let group =
                            typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                        let second = e.call(GROUP_TIME, &args![group, 2i32]).f64();
                        if f64::from(*scaled_before) <= second {
                            let group = typed_call!(
                                FAMILY,
                                0x0048_f7f0,
                                sequence_group(e, Ptr::new(sequence))
                            );
                            let second = e.call(GROUP_TIME, &args![group, 2i32]).f64();
                            let group = typed_call!(
                                FAMILY,
                                0x0048_f7f0,
                                sequence_group(e, Ptr::new(sequence))
                            );
                            let first = e.call(GROUP_TIME, &args![group, 1i32]).f64();
                            let length = narrow(second - first);
                            loop {
                                let action = e.mem.i32(action_at(this, slot));
                                let (section, elapsed) =
                                    section_and_elapsed(e, this, sequence, action);
                                if !section_is_before(section, elapsed) {
                                    break;
                                }
                                let phase =
                                    narrow(sequence_elapsed(e, sequence) - f64::from(length));
                                set_phase(e, sequence, phase);
                                *scaled_before =
                                    narrow(f64::from(*scaled_before) - f64::from(length));
                            }
                            let action = e.mem.i32(action_at(this, slot));
                            e.mem.set_i32(action_at(this, slot), action - 1);
                        }
                    }
                }
            }
            let flag: u8 = e.global(SEQUENCE_STEP_FLAG);
            if flag != 0 && e.mem.i32(action_at(this, slot)) == 1 {
                let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                let second = e.call(GROUP_TIME, &args![group, 2i32]).f64();
                if f64::from(*scaled_before) <= second {
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                    let second = e.call(GROUP_TIME, &args![group, 2i32]).f64();
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
                    let first = e.call(GROUP_TIME, &args![group, 1i32]).f64();
                    let length = narrow(second - first);
                    let phase = narrow(sequence_elapsed(e, sequence) + f64::from(length));
                    set_phase(e, sequence, phase);
                    *scaled_before = narrow(f64::from(*scaled_before) + f64::from(length));
                    let action = e.mem.i32(action_at(this, slot));
                    e.mem.set_i32(action_at(this, slot), action + 1);
                }
            }
            if e.mem.i32(action_at(this, slot)) == 3 {
                let (section, elapsed) = section_and_elapsed(e, this, sequence, 3);
                if section <= elapsed {
                    if next_type == 0xff {
                        blend_out(e, this, slot);
                    } else {
                        start_next_group(e, this, slot);
                    }
                }
            }
        }
    }
}

/// While `action[slot]` is below `last`, moves it up one when the section after it has passed
/// (`GetTime(action + 1) < elapsed`).
fn advance_action(e: &mut Engine, this: Ptr, slot: u32, sequence: u32, last: i32) {
    if e.mem.i32(action_at(this, slot)) < last {
        let action = e.mem.i32(action_at(this, slot));
        let (section, elapsed) = section_and_elapsed(e, this, sequence, action + 1);
        if section < elapsed {
            let action = e.mem.i32(action_at(this, slot));
            e.mem.set_i32(action_at(this, slot), action + 1);
        }
    }
}

/// The ending shared by categories 5, 7 and 8: after `advance_action` has brought the stage to
/// `last`, the slot blends out or hands over to the next group when that section has passed.
fn finish_last_stage(
    e: &mut Engine,
    this: Ptr,
    slot: u32,
    sequence: u32,
    next_type: u32,
    last: i32,
) {
    advance_action(e, this, slot, sequence, last);
    if e.mem.i32(action_at(this, slot)) == last {
        let (section, elapsed) = section_and_elapsed(e, this, sequence, last);
        if section <= elapsed {
            if next_type == 0xff {
                blend_out(e, this, slot);
            } else {
                start_next_group(e, this, slot);
            }
        }
    }
}

/// The end of `Update`: the movement of the frame (`movementDelta`) from the accumulation root's
/// translation, the notes of the slots whose scaled time moved, the idle state step and the reset
/// of the one-frame flags.
fn update_movement_and_notes(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    process_actor: u32,
    scaled_time: f32,
    sequences_before: &[u32; 8],
    scaled_before: &[f32; 8],
) {
    let a = this.addr();
    let player: u32 = e.global(PLAYER_SINGLETON);
    let accum_root = e.mem.u32(a + Animation::p_accum_root.off);
    if accum_root != 0 {
        let translate = a + Animation::accum_x.off;
        let old_translate = [
            e.mem.f32(translate),
            e.mem.f32(translate + 4),
            e.mem.f32(translate + 8),
        ];
        let mut use_override = false;
        let mut override_vector = [
            e.mem.f32(ZERO_VECTOR),
            e.mem.f32(ZERO_VECTOR + 4),
            e.mem.f32(ZERO_VECTOR + 8),
        ];
        if e.call(ACTOR_FLAGS_ANY, &args![process_actor]).bool() {
            let mask = e.call(ACTOR_FLAGS_WORD, &args![process_actor]).u16();
            let first = e.mem.u32(current_sequence_at(this, 1));
            if first != 0 && mask & 0xf != 0 {
                let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(first)));
                if e.call(GROUP_IS_SPECIAL_TYPE, &args![group]).bool() {
                    use_override = true;
                }
                let first = e.mem.u32(current_sequence_at(this, 1));
                let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(first)));
                let kind = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).i32();
                if kind == 0xe3 {
                    use_override = true;
                } else {
                    let first = e.mem.u32(current_sequence_at(this, 1));
                    let state = e.call(SEQUENCE_STATE, &args![first]).i32();
                    if state == 2 || state == 5 {
                        use_override = true;
                    }
                }
                let controller = e
                    .call(GET_CONTROLLER, &args![accum_root, RTTI_ACCUM_CONTROLLER])
                    .u32();
                // The interpolator that the accumulation root's controller blends for this frame;
                // its priority (the signed byte at +0x10) beats the sequence's for the root bone.
                let blend = e.vcall(controller, 0xc4, &args![0u32]).u32();
                if blend != 0 {
                    let priority = typed_call!(
                        FAMILY,
                        0x0049_3750,
                        interpolator_priority(e, Ptr::new(blend))
                    );
                    let first = e.mem.u32(current_sequence_at(this, 1));
                    let target = movement_interpolator(e, first);
                    // The cast's result is stored in a local that is never read.
                    e.call(DYNAMIC_CAST, &args![RTTI_CAST_TARGET, target]);
                    let root_name = object_name(e, accum_root);
                    let first = e.mem.u32(current_sequence_at(this, 1));
                    let sequence_priority = e
                        .call(SEQUENCE_PRIORITY, &args![first, root_name, 0u32])
                        .u8() as i32;
                    if sequence_priority < priority {
                        use_override = false;
                    }
                }
                if use_override {
                    let mut wanted = 0u32;
                    if mask & 0x200 != 0 {
                        wanted = if mask & 1 != 0 {
                            7
                        } else if mask & 2 != 0 {
                            8
                        } else if mask & 4 != 0 {
                            9
                        } else if mask & 8 != 0 {
                            10
                        } else {
                            0
                        };
                    } else if mask & 0xff00 != 0 {
                        wanted = if mask & 1 != 0 {
                            3
                        } else if mask & 2 != 0 {
                            4
                        } else if mask & 4 != 0 {
                            5
                        } else if mask & 8 != 0 {
                            6
                        } else {
                            0
                        };
                    }
                    let first = e.mem.u32(current_sequence_at(this, 1));
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(first)));
                    let kind = e.call(ANIM_GROUP_SEQUENCE_TYPE, &args![group]).u32();
                    if wanted == kind {
                        let words = scaled_group_movement(e, this, group, scaled_time);
                        override_vector = words.map(f32::from_bits);
                    } else {
                        let found_group = e
                            .call(
                                ACTOR_GET_ANIM_GROUP,
                                &args![process_actor, wanted, 0u32, 0u32, 0u32],
                            )
                            .u16();
                        let found_type = group_type(e, found_group);
                        if found_type != 0 {
                            if let Some(entry) = sequence_map_get(e, this, found_group) {
                                let sequence = e.vcall(entry, 0x10, &args![0xffff_ffffu32]).u32();
                                if sequence != 0 {
                                    let group = typed_call!(
                                        FAMILY,
                                        0x0048_f7f0,
                                        sequence_group(e, Ptr::new(sequence))
                                    );
                                    let words = scaled_group_movement(e, this, group, scaled_time);
                                    override_vector = words.map(f32::from_bits);
                                }
                            }
                        }
                    }
                }
            }
        }
        let time = e.mem.f32(a + Animation::time.off);
        e.call(UPDATE_BIP_ONLY, &args![this, time, translate, 1u32]);
        if use_override {
            e.mem
                .set_f32(a + Animation::movement_x.off, override_vector[0]);
            e.mem
                .set_f32(a + Animation::movement_y.off, override_vector[1]);
        } else {
            e.with_stack(24, |e, buffers| {
                let (out, old) = (buffers.addr(), buffers.addr() + 12);
                for (i, value) in old_translate.iter().enumerate() {
                    e.mem.set_f32(old + 4 * word_index(i), *value);
                }
                e.call(VECTOR_SUBTRACT, &args![translate, out, old]);
                let (x, y) = (e.mem.f32(out), e.mem.f32(out + 4));
                e.mem.set_f32(a + Animation::movement_x.off, x);
                e.mem.set_f32(a + Animation::movement_y.off, y);
            });
        }
        let scale = e.call(REFERENCE_SCALE, &args![actor]).f64();
        let x = e.mem.f32(a + Animation::movement_x.off);
        e.mem
            .set_f32(a + Animation::movement_x.off, narrow(scale * f64::from(x)));
        let scale = e.call(REFERENCE_SCALE, &args![actor]).f64();
        let y = e.mem.f32(a + Animation::movement_y.off);
        e.mem
            .set_f32(a + Animation::movement_y.off, narrow(scale * f64::from(y)));
        let last_address = a + Animation::p_last_movement_sequence.off;
        if !use_override
            && e.mem.u32(current_sequence_at(this, 1)) == 0
            && e.mem.u32(last_address) != 0
        {
            let last = e.mem.u32(last_address);
            if e.call(SEQUENCE_STATE, &args![last]).u32() != 0 {
                e.mem.set_f32(a + Animation::movement_y.off, 0.0);
                e.mem.set_f32(a + Animation::movement_x.off, 0.0);
            }
        }
        if e.mem.u32(last_address) != 0 {
            let last = e.mem.u32(last_address);
            if e.call(SEQUENCE_STATE, &args![last]).u32() == 0 {
                e.mem.set_u32(last_address, 0);
            }
        }
    }

    let mut notes_blocked = false;
    if process_actor != 0
        && typed_call!(
            leaf::FAMILY,
            0x008d_8520,
            leaf::word_at_68(e, process_actor)
        ) != 0
    {
        let process = typed_call!(
            leaf::FAMILY,
            0x008d_8520,
            leaf::word_at_68(e, process_actor)
        );
        notes_blocked = e.vcall(process, 0x2d8, &args![]).bool();
    }
    if !notes_blocked {
        let root = ni_pointer_get(e, a + Animation::p_anim_root.off);
        let mut play_notes = !e.call(NODE_FLAG_CHECK, &args![root]).bool();
        if !play_notes {
            let player_animation = e.call(PLAYER_GET_ANIMATION, &args![player, 1u32]).u32();
            play_notes =
                this.addr() == player_animation && e.call(SOUND_FLAG_CHECK, &args![]).bool();
        }
        if play_notes {
            for slot in 0..8u32 {
                let skip = e.mem.u8(a + Animation::c_skip_update.off);
                let step = match skip {
                    0x14 => false,
                    0x15 => !(2..=4).contains(&slot),
                    0x17 => slot == 7 || slot == 0,
                    _ => slot as i32 != e.mem.i8(a + Animation::c_skip_update.off) as i32,
                };
                if step {
                    play_slot_notes(
                        e,
                        this,
                        actor,
                        slot,
                        sequences_before[slot as usize],
                        scaled_before[slot as usize],
                    );
                }
            }
        }
    }

    let idle = ni_pointer_get(e, a + Animation::sp_anim_idle.off);
    if idle != 0 {
        let idle = ni_pointer_get(e, a + Animation::sp_anim_idle.off);
        e.call(IDLE_STATE_STEP, &args![idle, this]);
    }
    if e.mem.i8(a + Animation::c_skip_next_blend.off) != 0 {
        e.mem.set_u8(a + Animation::c_skip_next_blend.off, 0);
    }
    e.mem.set_u8(a + Animation::c_skip_update.off, 0xff);
}

/// One slot of the notes pass at the end of `Update`: when the slot still plays the sequence it
/// played before the frame (in a state that animates), no other sequence outranks it for the
/// slot's sound bone, and its scaled time moved, the group's notes between the two times are
/// played.
fn play_slot_notes(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    slot: u32,
    sequence_before: u32,
    scaled_before: f32,
) {
    let sequence = typed_call!(
        FAMILY,
        0x0049_1040,
        current_sequence_of_group(e, this, slot)
    )
    .addr();
    if sequence == 0 || sequence_before != sequence {
        return;
    }
    let animating = e.call(SEQUENCE_STATE, &args![sequence]).i32() == 1
        || e.call(SEQUENCE_STATE, &args![sequence]).i32() == 2
        || e.call(SEQUENCE_STATE, &args![sequence]).i32() == 5;
    if !animating {
        return;
    }
    let mut owns_bone = true;
    let bone_name = e.mem.u32(SOUND_PRIORITY_BONE_NAMES + slot * 4);
    let bone_at = animation_entry(this, Animation::sound_priority_bone, slot, 4);
    if bone_name == 0 {
        owns_bone = false;
    } else if e.mem.u32(bone_at) != 0 {
        let mut best = 0u32;
        let mut best_priority = 0u8;
        for other in 0..8u32 {
            if e.mem.u32(current_sequence_at(this, other)) != 0 && e.mem.u32(bone_at) != 0 {
                let bone = e.mem.u32(bone_at);
                let name = object_name(e, bone);
                if name != 0 {
                    let candidate = e.mem.u32(current_sequence_at(this, other));
                    let group =
                        typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(candidate)));
                    let priority = e.call(GROUP_BONE_PRIORITY, &args![group, slot]).u8();
                    if priority > best_priority {
                        best = candidate;
                        best_priority = priority;
                    }
                }
            }
        }
        if best == 0 || best != sequence {
            owns_bone = false;
        }
    }
    if !owns_bone {
        return;
    }
    let time = e.mem.f32(this.addr() + Animation::time.off);
    let current = e.call(SEQUENCE_SCALED_TIME, &args![sequence, time]).f32();
    let lowest = -f64::from(e.global::<f32>(FLOAT_MAX));
    if f64::from(current) != lowest
        && f64::from(scaled_before) != lowest
        && scaled_before != current
    {
        let group = typed_call!(FAMILY, 0x0048_f7f0, sequence_group(e, Ptr::new(sequence)));
        e.call(
            GROUP_PLAY_NOTES,
            &args![group, actor, scaled_before, current, sequence],
        );
    }
}
