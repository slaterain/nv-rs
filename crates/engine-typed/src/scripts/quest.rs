//! The quest and small helper functions of `engine-fallout-script`'s `run_0060bef0.rs`
//! (`0060bef0` to `0060cad0`): `TESQuest`'s constructor, the quest data's constructor, its
//! enable/disable and stage setters, its editor ID getter and its destructors; the copy and fill
//! templates and the `NiTArray` resizes and stores around them; and the seven small thunks of the
//! class's secondary vtables. Typed as members of the scripts family.
//!
//! A body is `thiscall` or `cdecl` as the translation says. Every callee stays by address except
//! the family's own typed ones, which go through `typed_call!`.
//!
//! **Threads and floats.** The quest code runs where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`). The only float maths is the quest data's delay time,
//! stored as a float; the fill template copies float bits through the x87's quieting.

use super::commands;
use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// `QUEST_DATA` (Xbox PDB), 8 bytes.
    pub struct QuestData / QuestDataImage: 0x08 {
        /// `ucFlags` (Xbox PDB): bit 0 is "enabled", bit 1 "running".
        0x00 ucFlags: u8,
        /// `ucPriority` (Xbox PDB).
        0x01 ucPriority: u8,
        0x02 unknown_02: [u8; 2],
        /// `fQuestDelayTime` (Xbox PDB).
        0x04 fQuestDelayTime: f32,
    }

    /// `TESQuest` (Xbox PDB), 0x6c bytes; the same offsets on PC.
    pub struct TESQuest / TESQuestImage: 0x6c {
        0x00 vtable: u32,
        0x04 form: [u8; 0x14],
        0x18 scriptable_form_vtable: u32,
        0x1c scriptable_form: [u8; 8],
        0x24 icon_vtable: u32,
        0x28 icon: [u8; 8],
        0x30 full_name_vtable: u32,
        0x34 full_name: [u8; 8],
        /// The `QUEST_DATA`.
        0x3c data: [u8; 8],
        0x44 stages: u32,
        0x48 stages_tail: u32,
        0x4c objectives: u32,
        0x50 objectives_tail: u32,
        0x54 conditions: u32,
        0x58 conditions_tail: u32,
        /// `pScriptLocals` (Xbox PDB): `ScriptLocals*`.
        0x5c pScriptLocals: u32,
        /// `cCurrentStage` (Xbox PDB).
        0x60 cCurrentStage: u8,
        0x61 unknown_61: [u8; 3],
        /// The `BSStringT<char>` editor ID.
        0x64 editor_id: [u8; 8],
    }
}

/// Offsets in a `TESQuest` (Xbox PDB names): `data` (a [`QuestData`]),
/// `m_listStages`, `m_listObjectives`, `objConditions` and `cFormEditorID`.
const DATA: u32 = 0x3c;
const LIST_STAGES: u32 = 0x44;
const LIST_OBJECTIVES: u32 = 0x4c;
const CONDITIONS: u32 = 0x54;
const EDITOR_ID: u32 = 0x64;

/// The low 16 bits of a word, what a 16-bit store keeps.
#[inline]
fn low_u16(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

// ---- Callees (by exe address) -----------------------------------------------------------

/// `TESForm::TESForm` (`00483370`).
const TES_FORM_CONSTRUCT: u32 = 0x0048_3370;
/// `TESScriptableForm` base constructor (`0048cc50`).
const SCRIPTABLE_FORM_CONSTRUCT: u32 = 0x0048_cc50;
/// `TESIcon` base constructor (`00402c20`).
const ICON_CONSTRUCT: u32 = 0x0040_2c20;
/// `TESFullName` base constructor (`00402d00`).
const FULL_NAME_CONSTRUCT: u32 = 0x0040_2d00;
/// The two-word list node constructor (`0096a2d0`: item and next, both 0).
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// The condition list constructor (`00680890`, a call of `0096a2d0`).
const CONDITION_LIST_CONSTRUCT: u32 = 0x0068_0890;
/// The `BSStringT<char>` constructor (`004037b0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// Writes `TESForm::cFormType` (`004f15a0`, one stack word).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `this + 0x3c`, the address of the quest data (`005a8080`).
const QUEST_DATA_ADDRESS: u32 = 0x005a_8080;

/// `TESQuest`'s vtable and those of its three other bases.
const TES_QUEST_VTABLE: u32 = 0x0104_ac44;
const SCRIPTABLE_FORM_VTABLE: u32 = 0x0104_ac2c;
const ICON_VTABLE: u32 = 0x0104_ac0c;
const FULL_NAME_VTABLE: u32 = 0x0104_abf8;
/// The form type of a quest (`QUST`).
const FORM_TYPE_QUEST: u8 = 0x47;
/// Byte offset of the vtable slot the enable setter calls to flag a change
/// (`AddChange` in the Xbox PDB's `TESForm` vtable).
const ADD_CHANGE_SLOT: u32 = 0x48;
/// The change flag the enable setter passes.
const CHANGE_QUEST_FLAGS: u32 = 2;

/// The quest-objective list helpers: `005d43c0` and `005d43e0` (`thiscall` on
/// the quest; the address of a list), `006815c0` (`thiscall`; the address of
/// the head's item), `0063f7b0` (`thiscall`; removes the head).
const QUEST_STAGES_LIST: u32 = 0x005d_43c0;
const QUEST_OBJECTIVES_LIST: u32 = 0x005d_43e0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `0060f260` (`thiscall`, no stack words): the stage's destructor body, and
/// the free `00401030` (`cdecl`, one word).
const STAGE_DESTRUCT: u32 = 0x0060_f260;
const FREE_BLOCK: u32 = 0x0040_1030;

/// `005f5760` (`thiscall` on the quest; the condition list's address),
/// `00680fe0` (`thiscall` on that list; empties it) and `0041af70`
/// (`thiscall`, `RET 4`: the script locals' scalar deleting destructor).
const QUEST_CONDITIONS: u32 = 0x005f_5760;
const CONDITIONS_CLEAR: u32 = 0x0068_0fe0;
const SCRIPT_LOCALS_DELETE: u32 = 0x0041_af70;

/// The destructors `TESQuest`'s takes down: the editor ID string
/// (`004037d0`), the condition list (`006808b0`), the two lists (`0046ffb0`),
/// `TESFullName` (`00591300`), `TESIcon` (`00402c40`) and `TESForm`
/// (`00483630`), all `thiscall` with no stack words.
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const CONDITION_LIST_DESTRUCT: u32 = 0x0068_08b0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const FULL_NAME_DESTRUCT: u32 = 0x0059_1300;
const ICON_DESTRUCT: u32 = 0x0040_2c40;
const TES_FORM_DESTRUCT: u32 = 0x0048_3630;

/// `""` in `.rdata` (`01011584`).
const EMPTY_TEXT: u32 = 0x0101_1584;

/// `MiscStatManager::Increment` (`004d5c60`, `cdecl`: the statistic),
/// `HUDMainMenu::ShowQuestName` (`0077a480`, `cdecl`: the quest).
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
const SHOW_QUEST_NAME: u32 = 0x0077_a480;

/// The function-static null `NiPointer` `0060c120` compares with
/// (`011cb7dc`), its guard word (`011cb7e0`, bit 0) and its `atexit`
/// destructor (`00fcb330`); CRT `_atexit` (`00ec658f`).
const STATIC_NULL_POINTER: u32 = 0x011c_b7dc;
const STATIC_GUARD: u32 = 0x011c_b7e0;
const STATIC_NULL_DESTRUCT: u32 = 0x00fc_b330;
const ATEXIT: u32 = 0x00ec_658f;
/// `004b0460` (`thiscall` on an `NiPointer`, `RET 4`: another's address; a
/// byte: whether they are equal).
const NI_POINTER_EQUAL: u32 = 0x004b_0460;

/// `00633c90`: an `NiPointer` constructed from a raw pointer (`thiscall`, `RET 4`;
/// stores it and, when non-null, takes a reference through `0040f6e0`); answers
/// `this`.
const NI_POINTER_FROM_RAW: u32 = 0x0063_3c90;
/// `00631820`: `NiPointer` "not equal" (`thiscall`, `RET 4`, the other
/// `NiPointer`'s address); answers a `bool` in `AL`.
const NI_POINTER_NOT_EQUAL: u32 = 0x0063_1820;
/// `0045cec0`: the `NiPointer` destructor (releases through `00401970` when
/// non-null).
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `006e5cc0`: `NiPointer` assignment from another `NiPointer`'s address
/// (`thiscall`, `RET 4`).
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// `005e0ba0`: allocates an array of `n` `NiPointer`s (`cdecl`, one word;
/// the engine map names it `NiTNewInterface<NiPointer<NiAVObject>>::Allocate`).
const NI_POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;
/// `004b0220`: frees such an array when non-null (`cdecl`, one word).
const NI_POINTER_ARRAY_FREE: u32 = 0x004b_0220;

/// The iterator helpers of the copy and fill templates: `0065e750` (`cdecl`,
/// two iterator addresses; a byte tag), `0065fe40` (`cdecl`, one iterator
/// address; the iterator's pointer) and `0065fd70` (`cdecl`, two words: a
/// byte's address and an iterator's; answers the byte's address).
const ITERATOR_CATEGORY: u32 = 0x0065_e750;
const ITERATOR_BASE: u32 = 0x0065_fe40;
const ITERATOR_TAG: u32 = 0x0065_fd70;
/// CRT `memmove_s` (`00ec7ce3`, `cdecl`: destination, its size, source,
/// count).
const MEMMOVE_S: u32 = 0x00ec_7ce3;

/// Runs `body` with a stack `NiPointer` temporary built from null
/// (`00633c90` with 0), passing the address `00633c90` answered, then
/// destroys the temporary (`0045cec0`), as the exe does for each of its three
/// temporaries.
fn with_null_ni_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, temporary| {
        let null = e.call(NI_POINTER_FROM_RAW, &args![temporary, 0u32]).u32();
        let result = body(e, null);
        e.call(NI_POINTER_DESTRUCT, &args![temporary]);
        result
    })
}

// Typed from 0060c4b0
/// The constructor of `TESQuest`: constructs the `TESForm` base and the
/// `TESScriptableForm` (+0x18), `TESIcon` (+0x24) and `TESFullName` (+0x30)
/// bases, sets the four vtables, constructs the quest data (+0x3c), the stage
/// and objective lists (+0x44, +0x4c), the condition list (+0x54) and the
/// editor ID string (+0x64), sets the form type to 0x47, clears the script
/// locals (+0x5c) and finishes with `0060c740` (quest enabled, current stage
/// 0). Returns `this`.
pub fn fn_0060c4b0(e: &mut Engine, this: Ptr<TESQuest>) -> Ptr<TESQuest> {
    let base = this.addr();
    e.call(TES_FORM_CONSTRUCT, &args![this]);
    e.call(SCRIPTABLE_FORM_CONSTRUCT, &args![base + 0x18]);
    e.call(ICON_CONSTRUCT, &args![base + 0x24]);
    e.call(FULL_NAME_CONSTRUCT, &args![base + 0x30]);
    e.mem.set_u32(base, TES_QUEST_VTABLE);
    e.mem.set_u32(base + 0x18, SCRIPTABLE_FORM_VTABLE);
    e.mem.set_u32(base + 0x24, ICON_VTABLE);
    e.mem.set_u32(base + 0x30, FULL_NAME_VTABLE);
    typed_call!(FAMILY, 0x0060_c5c0, fn_0060c5c0(e, Ptr::new(base + DATA)));
    e.call(LIST_CONSTRUCT, &args![base + LIST_STAGES]);
    e.call(LIST_CONSTRUCT, &args![base + LIST_OBJECTIVES]);
    e.call(CONDITION_LIST_CONSTRUCT, &args![base + CONDITIONS]);
    e.call(STRING_CONSTRUCT, &args![base + EDITOR_ID]);
    e.call(SET_FORM_TYPE, &args![this, u32::from(FORM_TYPE_QUEST)]);
    e.set(this, TESQuest::pScriptLocals, 0u32);
    typed_call!(FAMILY, 0x0060_c740, fn_0060c740(e, this));
    this
}

// Typed from 0060c5c0
/// The constructor of `QUEST_DATA`: flags 0, priority 0, delay time 0.0.
pub fn fn_0060c5c0(e: &mut Engine, this: Ptr<QuestData>) -> Ptr<QuestData> {
    e.set(this, QuestData::ucFlags, 0u8);
    e.set(this, QuestData::ucPriority, 0u8);
    e.set(this, QuestData::fQuestDelayTime, 0.0f32);
    this
}

// Typed from 0060c740
/// Marks the quest enabled (`0060c9c0` with 1, which also flags the change)
/// and sets the current stage (`cCurrentStage`) to 0.
pub fn fn_0060c740(e: &mut Engine, this: Ptr<TESQuest>) {
    typed_call!(FAMILY, 0x0060_c9c0, fn_0060c9c0(e, this, 1));
    e.set(this, TESQuest::cCurrentStage, 0u8);
}

// Typed from 0060c9c0
/// Sets (`enable` non-zero) or clears bit 0 of the quest data's flags
/// (found through `005a8080`), then calls the vtable slot at `0x48` with 2
/// (the Xbox PDB's `TESForm::AddChange` with the quest-flags change). `RET 4`:
/// one byte-sized argument.
pub fn fn_0060c9c0(e: &mut Engine, this: Ptr<TESQuest>, enable: u8) {
    let data: Ptr<QuestData> = e.call_as(QUEST_DATA_ADDRESS, &args![this]);
    let flags = e.get(data, QuestData::ucFlags);
    let flags = if enable != 0 { flags | 1 } else { flags & 0xfe };
    e.set(data, QuestData::ucFlags, flags);
    e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
}

// Typed from 0060c440
/// Thunk: moves `this` back by 0xdc and jumps to `00601370`, which answers a word in `EAX`. The
/// stack word is passed on unchanged.
pub fn fn_0060c440(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x0060_1370, &args![this.addr().wrapping_sub(0xdc), flags])
        .u32()
}

// Typed from 0060c450
/// Thunk: moves `this` back by 0x7c and jumps to `00608da0`, which answers a 16-bit value in
/// `AX`. The stack word is passed on unchanged.
pub fn fn_0060c450(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    e.call(
        0x0060_8da0,
        &args![this.addr().wrapping_sub(0x7c), argument],
    )
    .u16()
}

// Typed from 0060c460
/// Thunk: moves `this` back by 0x90 and jumps to `00608e80` (`RET 8`, two stack words, no
/// deliberate result). The stack words are passed on unchanged.
pub fn fn_0060c460(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(
        0x0060_8e80,
        &args![this.addr().wrapping_sub(0x90), first, second],
    );
}

// Typed from 0060c470
/// Thunk: moves `this` back by 0x90 and jumps to `00608e00` (`RET 4`, one stack word, no
/// deliberate result). The stack word is passed on unchanged.
pub fn fn_0060c470(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(
        0x0060_8e00,
        &args![this.addr().wrapping_sub(0x90), argument],
    );
}

// Typed from 0060c480
/// Thunk: moves `this` back by 0x7c and jumps to `00608e80` (`RET 8`, two stack words, no
/// deliberate result). The stack words are passed on unchanged.
pub fn fn_0060c480(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(
        0x0060_8e80,
        &args![this.addr().wrapping_sub(0x7c), first, second],
    );
}

// Typed from 0060c490
/// Thunk: moves `this` back by 0x90 and jumps to `00608da0`, which answers a 16-bit value in
/// `AX`. The stack word is passed on unchanged.
pub fn fn_0060c490(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    e.call(
        0x0060_8da0,
        &args![this.addr().wrapping_sub(0x90), argument],
    )
    .u16()
}

// Typed from 0060c4a0
/// Thunk: moves `this` back by 0x7c and jumps to `00608e00` (`RET 4`, one stack word, no
/// deliberate result). The stack word is passed on unchanged.
pub fn fn_0060c4a0(e: &mut Engine, this: Ptr, argument: u32) {
    e.call(
        0x0060_8e00,
        &args![this.addr().wrapping_sub(0x7c), argument],
    );
}

// Typed from 0060c3c0
/// The word-copy step of a copy template (`cdecl`, six words: first, last, destination and three
/// tag words, not read). Moves `(last - first) >> 2` words (arithmetic shift) with `memmove_s`
/// when there are any, and answers the destination past them.
#[allow(clippy::too_many_arguments)] // the caller's six stack words
pub fn fn_0060c3c0(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let count = ((last.wrapping_sub(first) as i32) >> 2) as u32;
    let end = destination.wrapping_add(count.wrapping_mul(4));
    if count != 0 {
        let bytes = count.wrapping_shl(2);
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    end
}

// Typed from 0060c320
/// A copy template (`cdecl`, four words: first, last, destination, a fourth word). Asks the
/// category of the first and destination iterators (`0065e750` with their addresses), unwraps last
/// and first (`0065fe40` with their addresses, last first) and copies through
/// `0060c3c0(first, last, destination, fourth, category, 0)`, answering its value.
pub fn fn_0060c320(e: &mut Engine, first: u32, last: u32, destination: u32, fourth: u32) -> u32 {
    e.with_stack(0x10, |e, frame| {
        // The argument slots the exe passes by address: first (+0), last
        // (+4), destination (+8).
        let slots = frame.addr();
        e.mem.set_u32(slots, first);
        e.mem.set_u32(slots + 4, last);
        e.mem.set_u32(slots + 8, destination);
        let category = e.call(ITERATOR_CATEGORY, &args![slots, slots + 8]).u8();
        let last_base = e.call(ITERATOR_BASE, &args![slots + 4]).u32();
        let first_base = e.call(ITERATOR_BASE, &args![slots]).u32();
        let destination = e.mem.u32(slots + 8);
        typed_call!(
            FAMILY,
            0x0060_c3c0,
            fn_0060c3c0(
                e,
                first_base,
                last_base,
                destination,
                fourth,
                u32::from(category),
                0
            )
        )
    })
}

// Typed from 0060c270
/// Forwards its first four words to `0060c320` (`cdecl`; its callers push six words, the last two
/// not read) and answers its value.
#[allow(clippy::too_many_arguments)] // the callers' six stack words
pub fn fn_0060c270(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    fourth: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x0060_c320,
        fn_0060c320(e, first, last, destination, fourth)
    )
}

// Typed from 0060c410
/// A float fill (`cdecl`, four words: the destination, the count, the address of the float, a tag
/// word not read): `count` floats copied through `FLD`/`FSTP` (a signalling NaN is quieted).
pub fn fn_0060c410(e: &mut Engine, destination: u32, count: u32, value: u32, _unused_3: u32) {
    let mut at = destination;
    let mut left = count;
    while left != 0 {
        let bits = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(at, bits);
        left -= 1;
        at = at.wrapping_add(4);
    }
}

// Typed from 0060c380
/// A fill template (`cdecl`, five words: the destination, the count, the value's address and two
/// tag words not read): unwraps the destination (`0065fe40` with its address) and fills through
/// `0060c410(destination, count, value, 0)`.
pub fn fn_0060c380(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    let base = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), destination);
        e.call(ITERATOR_BASE, &args![slot]).u32()
    });
    typed_call!(FAMILY, 0x0060_c410, fn_0060c410(e, base, count, value, 0));
}

// Typed from 0060c2e0
/// A fill entry (`cdecl`, three words: the destination, the count and the value's address). Gets a
/// tag byte (`0065fd70` with a stack byte and the destination's address) and fills through
/// `0060c380(destination, count, value, tag, 0)`.
pub fn fn_0060c2e0(e: &mut Engine, destination: u32, count: u32, value: u32) {
    let (tag, destination) = e.with_stack(8, |e, frame| {
        let slot = frame.addr();
        e.mem.set_u32(slot, destination);
        // Three words go to 0065fd70: the tag byte's address, the destination's, and the
        // zero byte pushed first (0060c2ed; it stays on the stack for 0060c380 as its fifth).
        let at = e.call(ITERATOR_TAG, &args![slot + 4, slot, 0u32]).u32();
        (e.mem.u8(at), e.mem.u32(slot))
    });
    typed_call!(
        FAMILY,
        0x0060_c380,
        fn_0060c380(e, destination, count, value, u32::from(tag), 0)
    );
}

// Typed from 0060c840
/// A scalar deleting destructor (`thiscall`, `RET 4`: the flags): the body `0060f260`, then the
/// free `00401030` with bit 0. Answers `this`.
pub fn fn_0060c840(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(STAGE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

// Typed from 0060c7d0
/// `thiscall` on a quest: empties the list from `005d43c0` when there is one: each head item
/// (when not null) is deleted through `0060c840` with 1 and the head removed (`0063f7b0`), until
/// the list is empty (`008256d0`).
pub fn fn_0060c7d0(e: &mut Engine, this: Ptr) {
    let list = e.call(QUEST_STAGES_LIST, &args![this]).u32();
    if list != 0 {
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(at);
            if item != 0 {
                typed_call!(FAMILY, 0x0060_c840, fn_0060c840(e, Ptr::new(item), 1));
            }
            e.call(LIST_REMOVE_HEAD, &args![list]);
        }
    }
}

// Typed from 0060c870
/// `thiscall` on a quest: empties the list from `005d43e0` when there is one: each head item
/// (when not null) is deleted through its vtable slot 0 with 1 and the head removed, until the
/// list is empty.
pub fn fn_0060c870(e: &mut Engine, this: Ptr) {
    let list = e.call(QUEST_OBJECTIVES_LIST, &args![this]).u32();
    if list != 0 {
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(at);
            if item != 0 {
                e.vcall(item, 0, &args![1u32]);
            }
            e.call(LIST_REMOVE_HEAD, &args![list]);
        }
    }
}

// Typed from 0060c8e0
/// `thiscall` on a quest, `RET 4`: a key. Walks the list from `005d43e0` (stopping at a null node
/// or an empty list) and answers the first item whose `00726070` word equals the key; the next node
/// is the node's `00726070` word. 0 when none.
pub fn fn_0060c8e0(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut node = e.call(QUEST_OBJECTIVES_LIST, &args![this]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(at);
        if item != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item)) == key {
            return item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0060c760
/// `thiscall` on a quest: empties the quest's conditions (`005f5760`, `00680fe0`), its two lists
/// (`0060c7d0`, `0060c870`) and deletes its script locals (`pScriptLocals` +0x5c, through
/// `0041af70` with 1), clearing the pointer.
pub fn fn_0060c760(e: &mut Engine, this: Ptr) {
    let conditions = e.call(QUEST_CONDITIONS, &args![this]).u32();
    e.call(CONDITIONS_CLEAR, &args![conditions]);
    typed_call!(FAMILY, 0x0060_c7d0, fn_0060c7d0(e, this));
    typed_call!(FAMILY, 0x0060_c870, fn_0060c870(e, this));
    let locals = e.mem.u32(this.addr() + 0x5c);
    if locals != 0 {
        e.call(SCRIPT_LOCALS_DELETE, &args![locals, 1u32]);
        e.mem.set_u32(this.addr() + 0x5c, 0);
    }
}

// Typed from 0060c660
/// `TESQuest`'s destructor body (`thiscall`, no stack words): the four vtables, `0060c760`, then
/// the members and bases from the last: the editor ID (+0x64), the conditions (+0x54), the
/// objective and stage lists (+0x4c, +0x44), `TESFullName` (+0x30), `TESIcon` (+0x24) and
/// `TESForm`.
pub fn fn_0060c660(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, TES_QUEST_VTABLE);
    e.mem.set_u32(t + 0x18, SCRIPTABLE_FORM_VTABLE);
    e.mem.set_u32(t + 0x24, ICON_VTABLE);
    e.mem.set_u32(t + 0x30, FULL_NAME_VTABLE);
    typed_call!(FAMILY, 0x0060_c760, fn_0060c760(e, this));
    e.call(STRING_DESTRUCT, &args![t + EDITOR_ID]);
    e.call(CONDITION_LIST_DESTRUCT, &args![t + CONDITIONS]);
    e.call(LIST_DESTRUCT, &args![t + LIST_OBJECTIVES]);
    e.call(LIST_DESTRUCT, &args![t + LIST_STAGES]);
    e.call(FULL_NAME_DESTRUCT, &args![t + 0x30]);
    e.call(ICON_DESTRUCT, &args![t + 0x24]);
    e.call(TES_FORM_DESTRUCT, &args![this]);
}

// Typed from 0060c630
/// `TESQuest`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags): `0060c660`, then the
/// free `00401030` with bit 0. Answers `this`.
pub fn fn_0060c630(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0060_c660, fn_0060c660(e, this));
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

// Typed from 0060c5f0
/// `thiscall` on a quest: the editor ID's text (+0x64, asked twice), or `""` when it has none.
pub fn fn_0060c5f0(e: &mut Engine, this: Ptr) -> u32 {
    let id = this.addr() + EDITOR_ID;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, id)) != 0 {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, id))
    } else {
        EMPTY_TEXT
    }
}

// Typed from 0060ca30
/// `thiscall` on a quest, `RET 4`: a byte. A set byte on a quest without bit 1 of the flags (+0x3c)
/// sets it, flags the change (vtable slot `+0x48` with 2), counts statistic 0 and shows the quest's
/// name; a clear byte on a quest with it clears it, flags the change and runs `0060cad0(0)`.
pub fn fn_0060ca30(e: &mut Engine, this: Ptr, on: u8) {
    let at = this.addr() + DATA;
    if on != 0 && e.mem.u8(at) & 2 == 0 {
        let flags = e.mem.u8(at) | 2;
        e.mem.set_u8(at, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        e.call(MISC_STAT_INCREMENT, &args![0u32]);
        e.call(SHOW_QUEST_NAME, &args![this]);
    } else if on == 0 && e.mem.u8(at) & 2 != 0 {
        let flags = e.mem.u8(at) & 0xfd;
        e.mem.set_u8(at, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        typed_call!(FAMILY, 0x0060_cad0, fn_0060cad0(e, 0));
    }
}

// Typed from 0060cad0
/// Lowers a miscellaneous stat by one (`cdecl`: the stat): `MiscStatManager::ModVal(stat, -1)`
/// (`004d5e10`, `cdecl`).
pub fn fn_0060cad0(e: &mut Engine, stat: u32) {
    e.call(0x004d_5e10, &args![stat, 0xffff_ffffu32]);
}

// Typed from 0060c120
/// An `NiTArray<NiPointer<..>>` store at an index (`thiscall`, `RET 8`: the index and the address
/// of the `NiPointer` to store). On first use it makes the static null pointer (`011cb7dc`, guard
/// bit 0 of `011cb7e0`, `00633c90` with 0, its destructor given to `_atexit`). Past the used size
/// (+0xa) the size becomes `index + 1` and a non-null new pointer counts one more (+0xc); within it
/// a non-null new pointer over a null old one counts one more, a null new one over a non-null old
/// one one less. Then the slot (`+4` block) is assigned (`006e5cc0`).
pub fn fn_0060c120(e: &mut Engine, this: Ptr, index: u32, pointer: u32) {
    let t = this.addr();
    let guard = e.global::<u32>(STATIC_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(STATIC_GUARD, guard | 1);
        e.call(NI_POINTER_FROM_RAW, &args![STATIC_NULL_POINTER, 0u32]);
        e.call(ATEXIT, &args![STATIC_NULL_DESTRUCT]);
    }
    let slot = |e: &Engine| e.mem.u32(t + 4).wrapping_add(index.wrapping_mul(4));
    if index >= u32::from(e.mem.u16(t + 0xa)) {
        e.mem.set_u16(t + 0xa, low_u16(index.wrapping_add(1)));
        if e.call(NI_POINTER_NOT_EQUAL, &args![pointer, STATIC_NULL_POINTER])
            .bool()
        {
            let count = e.mem.u16(t + 0xc).wrapping_add(1);
            e.mem.set_u16(t + 0xc, count);
        }
    } else if e
        .call(NI_POINTER_NOT_EQUAL, &args![pointer, STATIC_NULL_POINTER])
        .bool()
    {
        let at = slot(e);
        if e.call(NI_POINTER_EQUAL, &args![at, STATIC_NULL_POINTER])
            .bool()
        {
            let count = e.mem.u16(t + 0xc).wrapping_add(1);
            e.mem.set_u16(t + 0xc, count);
        }
    } else {
        let at = slot(e);
        if e.call(NI_POINTER_NOT_EQUAL, &args![at, STATIC_NULL_POINTER])
            .bool()
        {
            let count = e.mem.u16(t + 0xc).wrapping_sub(1);
            e.mem.set_u16(t + 0xc, count);
        }
    }
    let at = slot(e);
    e.call(NI_POINTER_ASSIGN, &args![at, pointer]);
}

// Typed from 0060c290
/// Copies the pointers `[first, last)` so that they end at `destination` (`cdecl`): the count is
/// `(last - first) >> 2` (signed), the start `destination - 4 * count`; when the count is above 0
/// the words move with `memmove_s(start, 4 * count, first, 4 * count)`. Answers the start.
pub fn fn_0060c290(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let count = (last.wrapping_sub(first) as i32) >> 2;
    let bytes = (count as u32).wrapping_shl(2);
    let start = destination.wrapping_sub(bytes);
    if count > 0 {
        e.call(0x00ec_7ce3, &args![start, bytes, first, bytes]);
    }
    start
}

// Typed from 0060c950
/// Hands each objective of the quest a state (`RET 4`: a word it never reads): for each item of the
/// list `005d43e0` gives, up to an empty slot, `005ec5d0` on the item with 3 when `005a5e70`
/// answers true for it and 2 otherwise.
pub fn fn_0060c950(e: &mut Engine, this: Ptr<TESQuest>, _unused_1: u32) {
    let mut node = typed_call!(FAMILY, 0x005d_43e0, commands::fn_005d43e0(e, this.addr()));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let objective = e.mem.u32(slot);
        let state = if e.call(0x005a_5e70, &args![objective]).bool() {
            3u32
        } else {
            2
        };
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let objective = e.mem.u32(slot);
        e.call(0x005e_c5d0, &args![objective, state]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0060bef0
/// An `NiTArray` of `NiPointer`s resized to `max_size` (`thiscall`, `RET 4`): nothing when it is
/// already `m_usMaxSize`. When the new capacity is below `m_usSize`, each slot from `max_size` up
/// to `m_usSize` that is not null (compared with a null `NiPointer` temporary, `00631820`) is
/// cleared (assigned a null temporary, `006e5cc0`) and `m_usESize` drops by 1; then `m_usSize =
/// max_size`. `m_usMaxSize` takes the new capacity; for 0 the element pointer becomes null,
/// otherwise a new array of that many is allocated (`005e0ba0`), the old slots `0..m_usSize` are
/// assigned into it (`006e5cc0`) and the slots `m_usSize..m_usMaxSize` are assigned a null
/// temporary. The old array is freed (`004b0220`).
pub fn fn_0060bef0(e: &mut Engine, this: Ptr<NiTArray>, max_size: u32) {
    if max_size == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    let slot = |e: &Engine, index: u16| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    if max_size < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = low_u16(max_size);
        while index < e.get(this, NiTArray::m_usSize) {
            let occupied = with_null_ni_pointer(e, |e, null| {
                let at = slot(e, index);
                e.call(NI_POINTER_NOT_EQUAL, &args![at, null]).bool()
            });
            if occupied {
                with_null_ni_pointer(e, |e, null| {
                    let at = slot(e, index);
                    e.call(NI_POINTER_ASSIGN, &args![at, null]);
                });
                let filled = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, filled.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, low_u16(max_size));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low_u16(max_size));
    if max_size == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let count = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let new = e.call(NI_POINTER_ARRAY_ALLOCATE, &args![count]).u32();
        e.set(this, NiTArray::m_pBase, new);
        let mut index: u16 = 0;
        while index < e.get(this, NiTArray::m_usSize) {
            let from = old.wrapping_add(u32::from(index).wrapping_mul(4));
            let at = slot(e, index);
            e.call(NI_POINTER_ASSIGN, &args![at, from]);
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            with_null_ni_pointer(e, |e, null| {
                let at = slot(e, index);
                e.call(NI_POINTER_ASSIGN, &args![at, null]);
            });
            index = index.wrapping_add(1);
        }
    }
    e.call(NI_POINTER_ARRAY_FREE, &args![old]);
}
