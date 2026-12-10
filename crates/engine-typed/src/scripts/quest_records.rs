//! The quest records' small members: a stage's two-byte data and item list, a stage item's
//! clean-up and deleting destructor, and a quest target's constructor and destructor.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The item list of a stage (`00717e50`, `this + 4`).
const STAGE_ITEM_LIST: u32 = 0x0071_7e50;
/// The byte an item answers (`005dc980`, `this` = the item).
const ITEM_BYTE: u32 = 0x005d_c980;
/// Removes the first node of a list (`0063f7b0`, `this` = the list).
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// `operator delete` (`00401030`, cdecl).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `0046ffb0`: destroys the object at its address.
const DESTRUCT_AT: u32 = 0x0046_ffb0;
/// The quest stage item's destructor fields: the log date (+0x68), the result script (+0xc) and
/// the conditions (+4).
const LOG_DATE: u32 = 0x68;
const RESULT_SCRIPT: u32 = 0xc;
const CONDITIONS: u32 = 4;
/// A global word cleared first (`011cb86c`) and a global string emptied next
/// (`011cb8a0`, through `004037f0`).
const CLEARED_WORD: u32 = 0x011c_b86c;
const EMPTIED_STRING: u32 = 0x011c_b8a0;
const STRING_SET: u32 = 0x0040_37f0;
/// The log date's deleting destructor (`007b3fa0`, one stack word: the delete flag).
const LOG_DATE_DELETE: u32 = 0x007b_3fa0;
/// The embedded `Script`'s destructor (`005aa1a0`) and the condition list's (`006808b0`).
const SCRIPT_DESTRUCT: u32 = 0x005a_a1a0;
const CONDITION_DESTRUCT: u32 = 0x0068_08b0;
/// `TeleportPath::TeleportPath` (`006f48b0`) and its destructor (`006f4930`).
const TELEPORT_PATH_CONSTRUCT: u32 = 0x006f_48b0;
const TELEPORT_PATH_DESTRUCT: u32 = 0x006f_4930;
/// The `TESCondition` constructor (`00680890`).
const CONDITION_CONSTRUCT: u32 = 0x0068_0890;

// Typed from 0060f240
/// Zeroes the two bytes at `this` and `this + 1` and returns `this`.
pub fn stage_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u8(this.addr() + 1, 0);
    this
}

// Typed from 0060f260
/// Destructor-shaped clean-up: the stage's item list ([`stage_clear_item_list`]) on `this`, then
/// `0046ffb0` on the member at `this + 4`.
pub fn stage_cleanup(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0060_f3a0, stage_clear_item_list(e, this));
    e.call(DESTRUCT_AT, &args![this.addr() + 4]);
}

// Typed from 0060f2c0
/// Walks the list at `this` and answers the first non-null item whose byte (`005dc980`) equals
/// `value`, or 0 when none does.
pub fn stage_find_item(e: &mut Engine, this: Ptr, value: u8) -> u32 {
    let mut node = e.call(STAGE_ITEM_LIST, &args![this]).u32();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 && e.call(ITEM_BYTE, &args![item]).u32() & 0xff == u32::from(value) {
            return item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0060f3a0
/// Empties the item list of `this` (a quest stage; the list is fetched once through
/// `00717e50`): while the list is non-null and not empty (`008256d0`), deletes its first item
/// when there is one ([`stage_item_deleting_destructor`] with 1) and removes the first node
/// (`0063f7b0`).
pub fn stage_clear_item_list(e: &mut Engine, this: Ptr) {
    let list = e.call(STAGE_ITEM_LIST, &args![this]).u32();
    if list == 0 {
        return;
    }
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x0060_f410,
                stage_item_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
        e.call(LIST_REMOVE_HEAD, &args![list]);
    }
}

// Typed from 0060f410
/// The quest stage item's scalar deleting destructor: runs the destructor body
/// ([`stage_item_destructor`]) and frees the item (`operator delete`) when bit 0 of `flags` is
/// set. Returns `this`.
pub fn stage_item_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0060_f5f0, stage_item_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0060f5f0
/// The destructor body of a quest stage item: clears the global word at `011cb86c`, empties the
/// global string at `011cb8a0` (`004037f0` with a null text and 0), deletes the log date (+0x68)
/// when there is one (`007b3fa0` with 1), then destroys the embedded script (+0xc) and the
/// condition list (+4).
pub fn stage_item_destructor(e: &mut Engine, this: Ptr) {
    e.set_global::<u32>(CLEARED_WORD, 0);
    e.call(STRING_SET, &args![EMPTIED_STRING, 0u32, 0u32]);
    let log_date = e.mem.u32(this.addr() + LOG_DATE);
    if log_date != 0 {
        e.call(LOG_DATE_DELETE, &args![log_date, 1u32]);
    }
    e.call(SCRIPT_DESTRUCT, &args![this.addr() + RESULT_SCRIPT]);
    e.call(CONDITION_DESTRUCT, &args![this.addr() + CONDITIONS]);
}

// Typed from 0060ff70
/// Constructor of a `TESQuestTarget` (0x48 bytes): constructs the conditions (+4) and the target
/// path (+0x10), clears the target reference (+0xc) and the flags byte (+0). Returns `this`.
pub fn quest_target_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(CONDITION_CONSTRUCT, &args![this.addr() + 4]);
    e.call(TELEPORT_PATH_CONSTRUCT, &args![this.addr() + 0x10]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u8(this.addr(), 0);
    this
}

// Typed from 0060ffe0
/// Destructor of a `TESQuestTarget`: destroys the target path (+0x10, `006f4930`) and then the
/// conditions (+4, `006808b0`).
pub fn quest_target_destructor(e: &mut Engine, this: Ptr) {
    e.call(TELEPORT_PATH_DESTRUCT, &args![this.addr() + 0x10]);
    e.call(CONDITION_DESTRUCT, &args![this.addr() + 4]);
}

/// The target's fields: the flags byte (+0), the target reference (+0xc) and the conditions (+4).
const TARGET_FLAGS: u32 = 0;
const TARGET_REFERENCE: u32 = 0xc;
/// The file reader: chunk type (`004726b0`), chunk data (`00472890`), byte-swap flag
/// (`00401680`), the `memset` wrapper (`00403d30`) and the target data's swap (`00503210`).
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_SWAP_FLAG: u32 = 0x0040_1680;
const MEMSET_WRAPPER: u32 = 0x0040_3d30;
const SWAP_TARGET_DATA: u32 = 0x0050_3210;
/// The `QSTA` chunk tag, as the little-endian word the file reader returns.
const CHUNK_QSTA: u32 = 0x4154_5351;
/// `TESForm::GetFile` (`00484e60`), `AddCompileIndex` (`00485d50`), the form lookup
/// (`004839c0`) and `__RTDynamicCast` (`00ec43fb`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `TESForm` and `TESObjectREFR`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The editor ID slot of a form's vtable, the warning printer and its formats.
const SLOT_EDITOR_ID: u32 = 0x130;
const WARNING: u32 = 0x005b_5e40;
const MSG_REFERENCE_NOT_FOUND: u32 = 0x0104_aff0;
const MSG_NO_REFERENCE: u32 = 0x0104_afb4;
/// `00717e50`: the target's condition list; `00680a20`: `TESCondition::InitItem`.
const CONDITIONS_OF: u32 = 0x0071_7e50;
const CONDITION_INIT_ITEM: u32 = 0x0068_0a20;
/// `005d43c0`: a reference's extra data list; `0041c8d0`: its reference pointer.
const REFERENCE_EXTRA_DATA: u32 = 0x005d_43c0;
const EXTRA_REFERENCE_POINTER: u32 = 0x0041_c8d0;

// Typed from 00610040
/// `TESQuestTarget::InitItem` (Xbox PDB): resolves the target reference's form ID (adjusted
/// to the quest's file with `TESForm::AddCompileIndex`, looked up and cast to
/// `TESObjectREFR`), with a warning naming the form ID and the quest (form ID, editor ID from
/// vtable slot 0x130) when it is not found, or a warning naming the quest when there is no
/// reference. Then initializes the target's conditions with the quest when it has them.
pub fn quest_target_init_item(e: &mut Engine, this: Ptr, quest: Ptr) {
    let reference = e.mem.u32(this.addr() + TARGET_REFERENCE);
    if reference == 0 {
        let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        e.call(WARNING, &args![MSG_NO_REFERENCE, form_id, editor_id]);
    } else {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), reference);
            let file = e.call(FORM_GET_FILE, &args![quest, 0xffff_ffffu32]).u32();
            e.call(FORM_ADD_COMPILE_INDEX, &args![cell, file]);
            let form_id = e.mem.u32(cell.addr());
            let form = e.call(LOOKUP_FORM_BY_ID, &args![form_id]).u32();
            let found = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_REFR, 0u32],
                )
                .u32();
            e.mem.set_u32(this.addr() + TARGET_REFERENCE, found);
            if e.mem.u32(this.addr() + TARGET_REFERENCE) == 0 {
                let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
                let quest_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
                let form_id = e.mem.u32(cell.addr());
                e.call(
                    WARNING,
                    &args![MSG_REFERENCE_NOT_FOUND, form_id, quest_id, editor_id],
                );
            }
        });
    }
    if e.call(CONDITIONS_OF, &args![this]).u32() != 0 {
        let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
        e.call(CONDITION_INIT_ITEM, &args![conditions, quest]);
    }
}

// Typed from 00610120
/// The target's chunk loader: with a file whose current chunk is `QSTA`, reads it into a zeroed
/// 8-byte buffer (swapped by `00503210` when the reader swaps) and takes the target
/// reference's form ID from its first word and the flags from its fifth byte. Anything else is
/// ignored.
pub fn quest_target_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() || e.call(FILE_CHUNK_TYPE, &args![file]).u32() != CHUNK_QSTA {
        return;
    }
    e.with_stack(8, |e, buffer| {
        e.call(MEMSET_WRAPPER, &args![buffer, 0u32, 8u32]);
        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0u32]);
        if e.call(FILE_SWAP_FLAG, &args![file]).bool() {
            e.call(SWAP_TARGET_DATA, &args![buffer]);
        }
        let reference = e.mem.u32(buffer.addr());
        e.mem.set_u32(this.addr() + TARGET_REFERENCE, reference);
        let flags = e.mem.u8(buffer.addr() + 4);
        e.mem.set_u8(this.addr() + TARGET_FLAGS, flags);
    });
}

// Typed from 00610190
/// Bit 0 of the target's flags byte.
pub fn quest_target_flag_bit_0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + TARGET_FLAGS) & 1 != 0
}

// Typed from 006101b0
/// `TESQuestTarget::GetReference` (Xbox PDB): the target reference; with `follow` set and the
/// reference's flag 0x20 (`00440d80`) set, the reference its extra data points to
/// (`ExtraDataList::GetReferencePointer`) when there is one.
pub fn quest_target_get_reference(e: &mut Engine, this: Ptr, follow: u8) -> Ptr {
    let mut reference = e.mem.u32(this.addr() + TARGET_REFERENCE);
    if reference != 0
        && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
        && follow != 0
    {
        let extra = e.call(REFERENCE_EXTRA_DATA, &args![reference]).u32();
        let pointed = e.call(EXTRA_REFERENCE_POINTER, &args![extra]).u32();
        if pointed != 0 {
            reference = pointed;
        }
    }
    Ptr::new(reference)
}
