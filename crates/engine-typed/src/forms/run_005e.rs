//! The anonymous `run_` units of `fallout_shared` from `005e0830` to `005e9590` (batch forms-033):
//! the array and script-variable helpers, the body-part and idle-marker classes, the note reader
//! and writer, the `BSSimpleArray` resize helpers and the IK entry movers; and from `005f0040` to
//! `005f0ac0`: the voice type class and the creature sounds class.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Called with `typed_call!`: the
//! leaves (the list walkers, the word getters, the flag tests) and this family's own members where
//! a function calls another of the batch. Called by address: every function outside the typed
//! families (the form's load and save helpers, the string members, the C runtime's allocator, the
//! vtable slots the game overrides).
//!
//! **Which thread.** Main and the loaders' threads. Floats: a double goes through the x87's load
//! and store (`x87_load64`; a signalling NaN comes out quiet), and there is no float arithmetic.

use super::FAMILY;
use crate::image;
use engine_core::abi::RetVal;
use engine_core::typed::leaf;
use engine_core::x87::x87_load64;
use engine_core::{args, typed_call, Engine, Ptr};

/// `NiTArray<const char*>`'s vtable and the allocator of its data (`0096afc0`, cdecl).
const ARRAY_VTABLE: u32 = 0x0103_d418;
const ALLOCATE_DATA: u32 = 0x0096_afc0;
/// The string constructor at +0x18 of a `ScriptVariable` (`004037b0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;

// Typed from 005e0830
/// Sets the name (`004f8ac0` with `name`), then calls the object's vtable +0x18 with `flag` and
/// answers what it answers (the call is the last instruction before the return).
pub fn set_name_then_slot(e: &mut Engine, this: Ptr, name: u32, flag: u8) -> u32 {
    e.call(0x004f_8ac0, &args![this, name]);
    e.vcall(this.addr(), 0x18, &args![u32::from(flag)]).u32()
}

// Typed from 005e0860
/// Finds the item of the `BSSimpleList` at `+0x10C` whose name (the word at the item's `+8`)
/// equals `name`: stores it in `*found` and returns true. False for a null `name`, or when the
/// walk reaches an empty node or the end.
pub fn find_item_by_name(e: &mut Engine, this: Ptr, name: u32, found: Ptr) -> bool {
    if name == 0 {
        return false;
    }
    let mut node = this.addr().wrapping_add(0x10c);
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            .into_ret()
            .u8()
            != 0
        {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_slot);
        let item_name = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if e.call(0x0040_4dc0, &args![item_name, name]).u32() == 0 {
            e.mem.set_u32(found.addr(), item);
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 005e0a30
/// The `NiTArray<const char*>` constructor: capacity `max_size` (+8), grow-by `grow_by` (+0xE),
/// size and used count 0 (+0xA, +0xC), and data from `0096afc0` for a non-zero capacity, else
/// null (+4). Returns `this`.
pub fn construct_array(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, ARRAY_VTABLE);
    e.mem.set_u16(t + 8, max_size);
    e.mem.set_u16(t + 0xe, grow_by);
    e.mem.set_u16(t + 0xa, 0);
    e.mem.set_u16(t + 0xc, 0);
    if e.mem.u16(t + 8) as i32 > 0 {
        let count = u32::from(e.mem.u16(t + 8));
        let data = e.call(ALLOCATE_DATA, &args![count]).u32();
        e.mem.set_u32(t + 4, data);
    } else {
        e.mem.set_u32(t + 4, 0);
    }
    this
}

/// `00537e90` (`thiscall`, `this` plus one stack word): stores the word at `this+0`.
const STORE_MEMBER: u32 = 0x0053_7e90;
/// `00458b50` (`thiscall`; a word): the value of a member.
const MEMBER_VALUE: u32 = 0x0045_8b50;
const SECOND_MEMBER: u32 = 0x08;
/// `00c85750`: the thread's Havok memory router.
const THREAD_ROUTER: u32 = 0x00c8_5750;

// Typed from 005e0b80
/// Forwards `this` and one word to `00537e90`, which stores the word at `this+0` and leaves
/// `this` in `EAX`; answers that.
pub fn forward_to_store(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    e.call(STORE_MEMBER, &args![this, data]).ptr()
}

// Typed from 005e0ad0
/// Runs `005e0b10`, takes the member value (`00458b50`), stores that value plus `size` (`005e0b50`)
/// through `00537e90`, and returns the value. The second argument word is not read.
pub fn store_value_plus_size(e: &mut Engine, this: Ptr, size: u32, _unused_2: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_0b10, member_difference(e, this));
    let value = e.call(MEMBER_VALUE, &args![this]).u32();
    let end = typed_call!(FAMILY, 0x005e_0b50, add(e, value, size));
    e.call(STORE_MEMBER, &args![this, end]);
    value
}

// Typed from 005e0b10
/// The difference of the member values at +0x08 and +0x00 (`005e0b40`); returned.
pub fn member_difference(e: &mut Engine, this: Ptr) -> u32 {
    let second = e
        .call(
            MEMBER_VALUE,
            &args![this.addr().wrapping_add(SECOND_MEMBER)],
        )
        .u32();
    let first = e.call(MEMBER_VALUE, &args![this]).u32();
    typed_call!(FAMILY, 0x005e_0b40, subtract(e, first, second))
}

// Typed from 005e0b40
/// `b - a`.
pub fn subtract(_e: &mut Engine, a: u32, b: u32) -> u32 {
    b.wrapping_sub(a)
}

// Typed from 005e0b50
/// `a + b`.
pub fn add(_e: &mut Engine, a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

// Typed from 005e0b60
/// Hands `block` to the object of the thread's Havok memory router (`00c85750`, `006815c0`)
/// through `005e0b80`. Returns what `005e0b80` returns.
pub fn hand_block_to_router(e: &mut Engine, block: Ptr) -> Ptr {
    let router = e.call(THREAD_ROUTER, &args![]).u32();
    let object = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, router));
    typed_call!(
        FAMILY,
        0x005e_0b80,
        forward_to_store(e, Ptr::new(object), block)
    )
}

// Typed from 005e28b0
/// Constructs a `ScriptVariable` layout object: zeroes the data (`005e28e0`) and constructs the
/// string at +0x18 (`004037b0`). Returns `this`.
pub fn construct_script_variable(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x005e_28e0, zero_script_variable(e, this));
    e.call(STRING_CONSTRUCT, &args![this.addr() + 0x18]);
    this
}

// Typed from 005e28e0
/// Zeroes a `SCRIPT_LOCAL`: `uiID` (+0), the double `fValue` (+8, all bits zero) and
/// `bIsInteger` (+0x10). Returns `this`.
pub fn zero_script_variable(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u8(base + 0x10, 0);
    this
}

// Typed from 005e2910
/// The `ScriptVariable` copy constructor (`RET 4`: the source): zeroes the data, constructs the
/// name at +0x18, copies `uiID` (+0), the `double` `fValue` (+8, through the x87) and
/// `bIsInteger` (+0x10), then the name from the source's (`00501c10`). Returns `this`.
pub fn copy_script_variable(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x005e_28e0, zero_script_variable(e, this));
    e.call(STRING_CONSTRUCT, &args![base + 0x18]);
    let id = e.mem.u32(source);
    e.mem.set_u32(base, id);
    let value = x87_load64(e.mem.u64(source + 8));
    e.mem.set_f64(base + 8, value);
    let flag = e.mem.u8(source + 0x10);
    e.mem.set_u8(base + 0x10, flag);
    e.call(0x0050_1c10, &args![base + 0x18, source + 0x18]);
    this
}

// Typed from 005e29a0
/// Whether a `ScriptVariable` differs from another (`RET 4`: the other): true without one, when
/// `bIsInteger` (+0x10), `uiID` (+0) or the `double` `fValue` (+8, unordered counts as different)
/// differ, or when the names differ (`00501c30` on +0x18).
pub fn script_variable_differs(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let base = this.addr();
    if other == 0 {
        return true;
    }
    if e.mem.u8(base + 0x10) != e.mem.u8(other + 0x10) {
        return true;
    }
    if e.mem.u32(base) != e.mem.u32(other) {
        return true;
    }
    let theirs = x87_load64(e.mem.u64(other + 8));
    let mine = f64::from_bits(e.mem.u64(base + 8));
    if theirs != mine {
        return true;
    }
    e.call(0x0050_1c30, &args![base + 0x18, other + 0x18])
        .bool()
}

/// The list's clear and its deleting destructor (`RET 4`: the flags).
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
/// `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The file-lists flag.
const USE_FILE_LISTS_FLAG: u32 = 0x011a_cdf9;
/// The three words the body part's block copies to +0x2C and +0x38.
const DEFAULT_TRIPLE: u32 = 0x011f_426c;
/// `BGSBodyPart`'s and `TESModelPSA`'s vtables (by their RTTI).
const BGS_BODY_PART_VTABLE: u32 = 0x0104_5404;
const TES_MODEL_PSA_VTABLE: u32 = 0x0104_540c;

// Typed from 005e39a0
/// The byte flag at `011acdf9`: whether the sound picker uses file lists.
pub fn use_file_lists(e: &mut Engine) -> u8 {
    e.mem.u8(USE_FILE_LISTS_FLAG)
}

// Typed from 005e39b0
/// Maps sound flags to one value: 0x10 for bit 0x10, else 0x2000000 for bit 0x200, else 0x4000000
/// for bit 0x400, else 0.
pub fn map_sound_flags(_e: &mut Engine, flags: u32) -> u32 {
    if flags & 0x10 != 0 {
        0x10
    } else if flags & 0x200 != 0 {
        0x0200_0000
    } else if flags & 0x400 != 0 {
        0x0400_0000
    } else {
        0
    }
}

// Typed from 005e3a00
/// Sets the 0x54-byte block at `this` to its start values: the bytes +6 = 5, +7 = 0xFF, +8 = 100,
/// +9 and +0xA = 0; the floats +0, +0x18, +0x28 and +0x50 = 1.0, +0x14 = 0.0; the words +0xC,
/// +0x10, +0x20, +0x24, +0x44, +0x48 = 0; the bytes +0x1C, +0x4C, +0x4D = 0; and the three
/// words at `011f426c` copied to +0x2C and to +0x38.
pub fn body_part_defaults(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + 0x6, 5);
    e.mem.set_f32(base, 1.0);
    e.mem.set_u8(base + 0x7, 0xff);
    e.mem.set_u8(base + 0x8, 100);
    e.mem.set_u8(base + 0x9, 0);
    e.mem.set_u8(base + 0xa, 0);
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_f32(base + 0x14, 0.0);
    e.mem.set_f32(base + 0x18, 1.0);
    e.mem.set_f32(base + 0x50, 1.0);
    e.mem.set_u8(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_f32(base + 0x28, 1.0);
    for target in [base + 0x2c, base + 0x38] {
        for word in 0..3 {
            let value = e.mem.u32(DEFAULT_TRIPLE + 4 * word);
            e.mem.set_u32(target + 4 * word, value);
        }
    }
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x48, 0);
    e.mem.set_u8(base + 0x4c, 0);
    e.mem.set_u8(base + 0x4d, 0);
}

// Typed from 005e3af0
/// `BGSBodyPart`'s constructor: the vtable, the five strings at +0x4, +0xC, +0x14, +0x1C, +0x24,
/// the component at +0x2C, the `TESModelPSA` at +0x44, the block at +0x5C (cleared, then set to
/// its start values), and the members' slot 0. Answers `this`.
pub fn body_part_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, BGS_BODY_PART_VTABLE);
    for offset in [0x4, 0xc, 0x14, 0x1c, 0x24] {
        e.call(0x0040_37b0, &args![base + offset]);
    }
    e.call(0x0048_8f50, &args![base + 0x2c]);
    typed_call!(
        FAMILY,
        0x005e_3be0,
        model_psa_construct(e, Ptr::new(base + 0x44))
    );
    typed_call!(
        FAMILY,
        0x005e_3c00,
        forward_members(e, Ptr::new(base + 0x5c))
    );
    e.call(0x0040_3d30, &args![base + 0x5c, 0u32, 0x54u32]);
    typed_call!(
        FAMILY,
        0x005e_3a00,
        body_part_defaults(e, Ptr::new(base + 0x5c))
    );
    typed_call!(FAMILY, 0x005e_3d20, members_slot_0(e, this));
    this
}

// Typed from 005e3be0
/// `TESModelPSA`'s constructor: the base constructor `00488f50`, then the vtable. Answers `this`.
pub fn model_psa_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0048_8f50, &args![this]);
    e.mem.set_u32(this.addr(), TES_MODEL_PSA_VTABLE);
    this
}

// Typed from 005e3c00
/// Runs `006815c0` on the members at `this + 0x2C` and `this + 0x38`. Answers `this`.
pub fn forward_members(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x2c))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x38))
    );
    this
}

// Typed from 005e3c30
/// `BGSBodyPart`'s scalar deleting destructor: the destructor body `0051b950`, then `operator
/// delete` on bit 0 of `flags`. Answers `this`.
pub fn body_part_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0051_b950, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005e3d20
/// Calls slot 0 of the member objects at `this + 0x2C` and `this + 0x44` (each its own `this`).
pub fn members_slot_0(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr() + 0x2c, 0x0, &args![]);
    e.vcall(this.addr() + 0x44, 0x0, &args![]);
}

// Typed from 005e3d50
/// Calls slot 1 of the member objects at `this + 0x2C` and `this + 0x44` (each its own `this`).
pub fn members_slot_1(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr() + 0x2c, 0x4, &args![]);
    e.vcall(this.addr() + 0x44, 0x4, &args![]);
}

/// `TESForm::GetFile` (`ECX` = the form, one stack word: the index) and `AddCompileIndex`
/// (cdecl: the form id's address, the file).
const TES_FORM_GET_FILE: u32 = 0x0048_4e60;
const TES_FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// The form lookup by id, the cast, and the `TESForm` type descriptor.
const FORM_LOOKUP: u32 = 0x0048_39c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// `BGSExplosion`'s, `BGSDebris`'s and `BGSImpactDataSet`'s type descriptors.
const TYPE_BGS_EXPLOSION: u32 = 0x0118_620c;
const TYPE_BGS_DEBRIS: u32 = 0x0118_61f4;
const TYPE_BGS_IMPACT_DATA_SET: u32 = 0x0118_62dc;

/// One form id resolved against `file`: its file's compile index added to a stack copy, the id
/// looked up and cast from `TESForm` to `target`.
fn resolve_form_id(e: &mut Engine, file: Ptr, form_id: u32, target: u32) -> u32 {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), form_id);
        let compile_file = e
            .call(TES_FORM_GET_FILE, &args![file, 0xffff_ffffu32])
            .u32();
        e.call(TES_FORM_ADD_COMPILE_INDEX, &args![local, compile_file]);
        let id = e.mem.u32(local.addr());
        let found = e.call(FORM_LOOKUP, &args![id]).u32();
        e.call(
            RT_DYNAMIC_CAST,
            &args![found, 0u32, TYPE_TES_FORM, target, 0u32],
        )
        .u32()
    })
}

// Typed from 005e3d80
/// Resolves the form ids this object holds after loading, against `file`: nothing when `file` is
/// null or `004013e0` on it is true; otherwise each non-zero id (`+0x6C`, `+0x68`, `+0x80`,
/// `+0x7C`, `+0x90` passed to `00500a20`, `+0xA4` passed to `00994ef0`) is looked up and cast to
/// its type, the first four stored back where they were read.
pub fn resolve_loaded_ids(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() || e.call(0x0040_13e0, &args![file]).bool() {
        return;
    }
    let id = typed_call!(FAMILY, 0x005e_3fa0, explosion_id(e, this));
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_EXPLOSION);
        e.mem.set_u32(this.addr() + 0x6c, form);
    }
    let id = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_DEBRIS);
        e.mem.set_u32(this.addr() + 0x68, form);
    }
    let id = e.call(0x004f_b070, &args![this]).u32();
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_EXPLOSION);
        e.mem.set_u32(this.addr() + 0x80, form);
    }
    let id = e.call(0x0040_7840, &args![this]).u32();
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_DEBRIS);
        e.mem.set_u32(this.addr() + 0x7c, form);
    }
    let id = e.call(0x004f_d400, &args![this]).u32();
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_IMPACT_DATA_SET);
        e.call(0x0050_0a20, &args![this, form]);
    }
    let id = typed_call!(FAMILY, 0x005e_3fc0, impact_set_id(e, this));
    if id != 0 {
        let form = resolve_form_id(e, file, id, TYPE_BGS_IMPACT_DATA_SET);
        e.call(0x0099_4ef0, &args![this, form]);
    }
}

// Typed from 005e3fa0
/// The word at `this + 0x6C`.
pub fn explosion_id(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6c)
}

// Typed from 005e3fc0
/// The word at `this + 0xA4`.
pub fn impact_set_id(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xa4)
}

/// `BSDismemberSkinInstance::SetBodyPartEnabled` (thiscall: the part word, the enabled byte).
const SET_BODY_PART_ENABLED: u32 = 0x005e_4810;

// Typed from 005e4ab0
/// Asks `this` through slot 0xB4 (with a one-byte local, zero) and answers the result moved back
/// 4 bytes (a base class at +4 cast to the whole object), or 0 for a null result.
pub fn slot_b4_moved(e: &mut Engine, this: Ptr) -> u32 {
    let result = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if result != 0 {
        result.wrapping_sub(4)
    } else {
        0
    }
}

// Typed from 005e4970
/// Shows one body part on an object's dismember skins (the part index, the object): the object's
/// list (slot 0xC); for each entry while the index is below the list's count: the entry's slot
/// 0x18 (the object's for a null entry), its key (`0043fad0`, 0 for a null result), the skin
/// `00653270(011f49d8, key)`; when there is one, for `i` from 0 to 14 the part `i` enabled with the
/// part itself (part + 100) or else both `i` and `i + 200` disabled, then `i * 1000` disabled.
pub fn show_body_part(e: &mut Engine, part: u32, object: u32) {
    let list = e.vcall(object, 0xc, &args![]).u32();
    let mut index = 0u32;
    while list != 0 && index < e.call(0x0043_b480, &args![list]).u32() {
        let entry = if e.call(0x0043_b4a0, &args![list, index]).u32() != 0 {
            let entry = e.call(0x0043_b4a0, &args![list, index]).u32();
            e.vcall(entry, 0x18, &args![]).u32()
        } else {
            e.vcall(object, 0x18, &args![]).u32()
        };
        index += 1;
        let key = if entry != 0 {
            e.call(0x0043_fad0, &args![entry]).u32()
        } else {
            0
        };
        let skin = e.call(0x0065_3270, &args![0x011f_49d8u32, key]).u32();
        if skin == 0 {
            continue;
        }
        for i in 0..0xfu32 {
            if i == part {
                e.call(
                    SET_BODY_PART_ENABLED,
                    &args![skin, part.wrapping_add(100), 1u32],
                );
            } else {
                e.call(SET_BODY_PART_ENABLED, &args![skin, i & 0xffff, 0u32]);
                e.call(SET_BODY_PART_ENABLED, &args![skin, i + 200, 0u32]);
            }
            e.call(SET_BODY_PART_ENABLED, &args![skin, i * 1000, 0u32]);
        }
    }
}

/// `005e4b90`, the deleting destructor the thunk at `005e58e0` jumps into.
const BASE_DELETING_DESTRUCTOR: u32 = 0x005e_4b90;
/// `BGSHeadPart`'s vtable and the two components' (by their RTTI).
const HEAD_PART_VTABLE: u32 = 0x0104_64b4;
const HEAD_PART_BASE_VTABLE: u32 = 0x0104_64a0;
const HEAD_PART_MODEL_VTABLE: u32 = 0x0104_647c;
/// `TESForm`'s constructor and destructor (this family's).
const TES_FORM_CONSTRUCT: u32 = 0x0048_3370;
const TES_FORM_DESTRUCT: u32 = 0x0048_3630;
/// The type-9 form's component constructors and destructors.
const HEAD_PART_CONSTRUCT_18: u32 = 0x0040_2d00;
const HEAD_PART_CONSTRUCT_24: u32 = 0x0048_a3d0;
const HEAD_PART_CONSTRUCT_48: u32 = 0x0096_a2d0;
const HEAD_PART_DESTRUCT_48: u32 = 0x0046_ffb0;
const HEAD_PART_DESTRUCT_24: u32 = 0x0048_a490;
const HEAD_PART_DESTRUCT_18: u32 = 0x0059_1300;
/// Sets the form's type (`004f15a0`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The list accessors the destructor empties through.
const LIST_OF_THE_FORM: u32 = 0x0062_4700;

// Typed from 005e58e0
/// A thunk: the deleting destructor at `005e4b90` with `this` moved back by 0x18 and the flags
/// passed on; its answer (the object pointer in EAX).
pub fn deleting_destructor_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        BASE_DELETING_DESTRUCTOR,
        &args![this.addr().wrapping_sub(0x18), flags],
    )
    .u32()
}

// Typed from 005e72c0
/// The constructor of the type-9 form `00465110` makes (0x50 bytes; `BGSHeadPart` by the RTTI of
/// the vtable `010464b4`): the base and component constructors by address, the three vtables, the
/// start fields, the form type 9 and the flag at +0x44 cleared. Answers `this`.
pub fn head_part_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(TES_FORM_CONSTRUCT, &args![this]);
    e.call(HEAD_PART_CONSTRUCT_18, &args![base + 0x18]);
    e.call(HEAD_PART_CONSTRUCT_24, &args![base + 0x24]);
    e.mem.set_u32(base, HEAD_PART_VTABLE);
    e.mem.set_u32(base + 0x18, HEAD_PART_BASE_VTABLE);
    e.mem.set_u32(base + 0x24, HEAD_PART_MODEL_VTABLE);
    e.call(HEAD_PART_CONSTRUCT_48, &args![base + 0x48]);
    e.call(SET_FORM_TYPE, &args![this, 0x9]);
    typed_call!(FAMILY, 0x005e_7440, clear_part_flag(e, this));
    this
}

// Typed from 005e7440
/// Clears the byte at `this + 0x44`.
pub fn clear_part_flag(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x44, 0);
}

// Typed from 005e7460
/// Empties the list `00624700` gives for `this`.
pub fn empty_its_list(e: &mut Engine, this: Ptr) {
    let list = e.call(LIST_OF_THE_FORM, &args![this]).u32();
    e.call(LIST_CLEAR, &args![list]);
}

// Typed from 005e73a0
/// The destructor body of the type-9 form (`BGSHeadPart`): the three vtables back, the list
/// emptied, then the components at +0x48, +0x24 and +0x18 and `TESForm`'s destructor.
pub fn head_part_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, HEAD_PART_VTABLE);
    e.mem.set_u32(base + 0x18, HEAD_PART_BASE_VTABLE);
    e.mem.set_u32(base + 0x24, HEAD_PART_MODEL_VTABLE);
    typed_call!(FAMILY, 0x005e_7460, empty_its_list(e, this));
    e.call(HEAD_PART_DESTRUCT_48, &args![base + 0x48]);
    e.call(HEAD_PART_DESTRUCT_24, &args![base + 0x24]);
    e.call(HEAD_PART_DESTRUCT_18, &args![base + 0x18]);
    e.call(TES_FORM_DESTRUCT, &args![this]);
}

/// `BGSIdleMarker`'s vtable and its idle collection's (by their RTTI).
const IDLE_MARKER_VTABLE: u32 = 0x0104_664c;
const IDLE_MARKER_COLLECTION_VTABLE: u32 = 0x0104_6638;
/// The idle collection's constructor, destructor and `InitItem`.
const IDLE_COLLECTION_CONSTRUCT: u32 = 0x0047_9790;
const IDLE_COLLECTION_DESTRUCT: u32 = 0x0047_97c0;
const IDLE_COLLECTION_INIT_ITEM: u32 = 0x0047_9b00;
/// The form base's destructor (`TESBoundObject`'s).
const FORM_BASE_DESTRUCT: u32 = 0x0050_e9f0;
/// A form's load, its flag set, and the bool that makes `InitItem` do nothing.
const LOAD_FORM: u32 = 0x0048_5110;
const FORM_SET_FLAG: u32 = 0x0048_4ab0;
const FORM_SKIPS_INIT: u32 = 0x0040_13e0;
/// `005e7370`, the deleting destructor the thunk at `005e7a80` jumps into.
const THUNK_DESTRUCTOR: u32 = 0x005e_7370;
/// The file's chunk readers: the current chunk's tag, the next chunk, the data and its sized
/// form, the chunk's size and whether ids need fixing up.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_DATA: u32 = 0x0047_27f0;
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_FIXES_IDS: u32 = 0x0040_1680;
/// Fixes up one form id (`cdecl`: its address, a byte).
const FIX_UP_FORM_ID: u32 = 0x0040_1080;
/// `operator new` (the free is `operator delete`).
const ALLOCATE: u32 = 0x0040_1000;
/// Fills memory (`cdecl`: address, byte, count).
const FILL_MEMORY: u32 = 0x0040_3d30;
/// The `PTDT` helpers: the 16-byte data fixed up, a second local built from it, and the finish on
/// that local.
const FIX_UP_TARGET_DATA: u32 = 0x0067_ff10;
const BUILD_TARGET: u32 = 0x0067_ffa0;
const TARGET_FINISH: u32 = 0x0048_3710;
/// The form vtable slots the load calls: the editor id read and the bounds load.
const SET_EDITOR_ID_SLOT: u32 = 0x134;
const LOAD_BOUNDS_SLOT: u32 = 0xe0;
/// The chunk tags the loader knows.
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_IDLA: u32 = 0x414c_4449;
const CHUNK_IDLC: u32 = 0x434c_4449;
const CHUNK_IDLF: u32 = 0x464c_4449;
const CHUNK_IDLT: u32 = 0x544c_4449;
const CHUNK_PTDT: u32 = 0x5444_5450;

// Typed from 005e7a90
/// The constructor of the type-0x30 form `00465110` makes (0x40 bytes; `BGSIdleMarker` by the RTTI
/// of the vtable `0104664c`): the form base, the idle collection at +0x30, the two vtables and the
/// form type 0x30. Answers `this`.
pub fn idle_marker_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0050_e820, &args![this]);
    e.call(IDLE_COLLECTION_CONSTRUCT, &args![base + 0x30]);
    e.mem.set_u32(base, IDLE_MARKER_VTABLE);
    e.mem.set_u32(base + 0x30, IDLE_MARKER_COLLECTION_VTABLE);
    e.call(SET_FORM_TYPE, &args![this, 0x30]);
    this
}

// Typed from 005e7a80
/// A thunk: the deleting destructor at `005e7370` with `this` moved back by 0x24 and the flags
/// passed on; its answer (the object pointer in EAX).
pub fn idle_marker_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        THUNK_DESTRUCTOR,
        &args![this.addr().wrapping_sub(0x24), flags],
    )
    .u32()
}

// Typed from 005e7b10
/// A scalar deleting destructor: the destructor body `005e7b40`, then `operator delete` on bit 0
/// of `flags`. Answers `this`.
pub fn idle_marker_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005e_7b40, idle_marker_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005e7a60
/// Whether bit 0 of the byte at `this + 0x44` is set (the byte signed, then masked).
pub fn part_flag_set(e: &mut Engine, this: Ptr) -> bool {
    i32::from(e.mem.i8(this.addr().wrapping_add(0x44))) & 1 != 0
}

// Typed from 005e7b40
/// `BGSIdleMarker`'s destructor body: the two vtables, the idle collection at +0x30 destroyed,
/// then the form base.
pub fn idle_marker_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, IDLE_MARKER_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x30), IDLE_MARKER_COLLECTION_VTABLE);
    e.call(IDLE_COLLECTION_DESTRUCT, &args![base.wrapping_add(0x30)]);
    e.call(FORM_BASE_DESTRUCT, &args![this]);
}

// Typed from 005e7bb0
/// `BGSIdleMarker`'s `InitItem`: unless `004013e0` answers true, the idle collection at +0x30
/// initialised with the marker, then `00484ab0` with 1.
pub fn idle_marker_init_item(e: &mut Engine, this: Ptr) {
    if e.call(FORM_SKIPS_INIT, &args![this]).bool() {
        return;
    }
    e.call(
        IDLE_COLLECTION_INIT_ITEM,
        &args![this.addr().wrapping_add(0x30), this],
    );
    e.call(FORM_SET_FLAG, &args![this, 1u32]);
}

// Typed from 005e7bf0
/// `BGSIdleMarker`'s load (`thiscall`, the file): the form loaded and its flag cleared, then each
/// chunk until the tag is 0 or the record ends: `EDID` (at most 0x200 bytes into a stack block of
/// the chunk's size, then vtable +0x134), `OBND` (vtable +0xe0), `IDLF` (+0x34), `IDLC` (+0x35,
/// one byte, or a word's low byte; a non-zero count frees the old array at +0x38 and allocates a
/// cleared `count * 4`), `IDLA` (the ids when the chunk is exactly `count * 4` bytes, each fixed
/// up by `00401080` when `00401680` says so), `IDLT` (+0x3C), `PTDT` (16 cleared bytes, fixed up
/// when asked, a second local built from them and finished). Answers true.
pub fn idle_marker_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    e.call(LOAD_FORM, &args![this, file]);
    e.call(FORM_SET_FLAG, &args![this, 0u32]);
    loop {
        let tag = e.call(GET_TES_CHUNK, &args![file]).u32();
        if tag == 0 {
            break;
        }
        match tag {
            CHUNK_EDID => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size.wrapping_add(15) & !15, |e, block| {
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, block, 0x200u32]);
                    e.vcall(base, SET_EDITOR_ID_SLOT, &args![block]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, LOAD_BOUNDS_SLOT, &args![file]);
            }
            CHUNK_IDLF => {
                e.call(
                    GET_CHUNK_DATA_SIZED,
                    &args![file, base.wrapping_add(0x34), 1u32],
                );
            }
            CHUNK_IDLC => {
                if e.call(CHUNK_SIZE, &args![file]).u32() == 1 {
                    e.call(
                        GET_CHUNK_DATA_SIZED,
                        &args![file, base.wrapping_add(0x35), 1u32],
                    );
                } else {
                    e.with_stack(4, |e, word| {
                        e.mem.set_u32(word.addr(), 0);
                        e.call(GET_CHUNK_DATA, &args![file, word]);
                        let count = e.mem.u8(word.addr());
                        e.mem.set_u8(base.wrapping_add(0x35), count);
                    });
                }
                if e.mem.u8(base.wrapping_add(0x35)) != 0 {
                    let old = e.mem.u32(base.wrapping_add(0x38));
                    if old != 0 {
                        e.call(OPERATOR_DELETE, &args![old]);
                    }
                    let count = u32::from(e.mem.u8(base.wrapping_add(0x35)));
                    // The same as the translation's `checked_mul(4).unwrap_or(u32::MAX)`: a u32
                    // that overflows four times over answers its maximum either way.
                    let size = count.saturating_mul(4);
                    let array = e.call(ALLOCATE, &args![size]).u32();
                    e.mem.set_u32(base.wrapping_add(0x38), array);
                    let bytes = u32::from(e.mem.u8(base.wrapping_add(0x35))) << 2;
                    let array = e.mem.u32(base.wrapping_add(0x38));
                    e.call(FILL_MEMORY, &args![array, 0u32, bytes]);
                }
            }
            CHUNK_IDLA => {
                if e.mem.u32(base.wrapping_add(0x38)) != 0 {
                    let bytes = u32::from(e.mem.u8(base.wrapping_add(0x35))) << 2;
                    if e.call(CHUNK_SIZE, &args![file]).u32() == bytes {
                        let array = e.mem.u32(base.wrapping_add(0x38));
                        e.call(GET_CHUNK_DATA_SIZED, &args![file, array, bytes]);
                        if e.call(FILE_FIXES_IDS, &args![file]).bool() {
                            let mut index: i32 = 0;
                            while index < i32::from(e.mem.u8(base.wrapping_add(0x35))) {
                                let slot = e
                                    .mem
                                    .u32(base.wrapping_add(0x38))
                                    .wrapping_add((index as u32).wrapping_mul(4));
                                e.call(FIX_UP_FORM_ID, &args![slot, 0u32]);
                                index = index.wrapping_add(1);
                            }
                        }
                    }
                }
            }
            CHUNK_IDLT => {
                e.call(GET_CHUNK_DATA, &args![file, base.wrapping_add(0x3c)]);
            }
            CHUNK_PTDT => {
                e.with_stack(0x20, |e, locals| {
                    let target = locals.addr();
                    let data = target + 0x10;
                    e.call(FILL_MEMORY, &args![data, 0u32, 0x10u32]);
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, data, 0x10u32]);
                    if e.call(FILE_FIXES_IDS, &args![file]).bool() {
                        e.call(FIX_UP_TARGET_DATA, &args![data]);
                    }
                    e.call(BUILD_TARGET, &args![target, data]);
                    e.call(TARGET_FINISH, &args![target]);
                });
            }
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

/// The cast `005e78f0` and `005e79a0` do, its source type descriptor, and the target
/// (`011863b8`, `.?AVBGSHeadPart@@`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE: u32 = 0x0118_3028;
const CAST_TARGET: u32 = 0x0118_63b8;
/// `TESForm::CopyAllComponents` and `CompareAllComponents`.
const COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
/// Adds an item to a head part's list (`005e7790`) and whether a list holds an item (`005f65d0`).
const ADD_TO_HEAD_PART_LIST: u32 = 0x005e_7790;
const LIST_CONTAINS: u32 = 0x005f_65d0;

// Typed from 005e78f0
/// `BGSHeadPart`'s copy (the source form): nothing when the source cast fails; otherwise the
/// components copied from the uncast source, the byte at +0x44, then this form's list emptied and
/// each item of the source's list added (the next node taken before the add), up to an empty node.
pub fn head_part_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, CAST_TARGET, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(COPY_ALL_COMPONENTS, &args![this, source]);
    let byte = e.mem.u8(other + 0x44);
    e.mem.set_u8(base + 0x44, byte);
    let list = e.call(LIST_OF_THE_FORM, &args![this]).u32();
    e.call(LIST_CLEAR, &args![list]);
    let mut node = e.call(LIST_OF_THE_FORM, &args![other]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        e.call(ADD_TO_HEAD_PART_LIST, &args![this, item]);
    }
}

// Typed from 005e79a0
/// `BGSHeadPart`'s compare (the other form; true when they differ): true when the cast fails,
/// `00485270` answers true or the bytes at +0x44 differ; then for each item of the other's list,
/// up to an empty node, true when this form's list does not hold it (`005f65d0`, given the item's
/// address on the stack). False otherwise.
pub fn head_part_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, CAST_TARGET, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.call(COMPARE_ALL_COMPONENTS, &args![this, other]).bool() {
        return true;
    }
    if e.mem.i8(other + 0x44) != e.mem.i8(base + 0x44) {
        return true;
    }
    let mut node = e.call(LIST_OF_THE_FORM, &args![other]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let held = e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            let list = e.call(LIST_OF_THE_FORM, &args![this]).u32();
            e.call(LIST_CONTAINS, &args![list, local]).bool()
        });
        if !held {
            return true;
        }
    }
    false
}

/// The cast `005e7f00` and `005e7f40` do, and the target `0119750c` (`.?AVBGSIdleMarker@@`).
const IDLE_MARKER_TYPE: u32 = 0x0119_750c;

// Typed from 005e7f00
/// `BGSIdleMarker`'s copy (the source form): the source cast, then `TESForm::CopyAllComponents`
/// with the cast source when there is one.
pub fn idle_marker_copy(e: &mut Engine, this: Ptr, source: u32) {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, IDLE_MARKER_TYPE, 0u32],
        )
        .u32();
    if other != 0 {
        e.call(COPY_ALL_COMPONENTS, &args![this, other]);
    }
}

// Typed from 005e7f40
/// `BGSIdleMarker`'s compare (the other form; true when they differ): true when the cast fails,
/// otherwise `TESForm::CompareAllComponents`.
pub fn idle_marker_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, IDLE_MARKER_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    e.call(COMPARE_ALL_COMPONENTS, &args![this, other]).bool()
}

/// `BGSNote`'s fields on PC: the note data, the speaker, the owner quests' list, the type and the
/// read flag.
const NOTE_DATA: u32 = 0x6c;
const NOTE_SPEAKER: u32 = 0x70;
const NOTE_OWNER_QUESTS: u32 = 0x74;
const NOTE_TYPE: u32 = 0x7c;
const NOTE_READ: u32 = 0x7d;
/// `BGSNote`'s vtable and its bases' at +0x30, +0x48, +0x54 and +0x60 (by their RTTI).
const NOTE_VTABLE: u32 = 0x0104_6874;
const NOTE_MODEL_VTABLE: u32 = 0x0104_6850;
const NOTE_FULL_NAME_VTABLE: u32 = 0x0104_683c;
const NOTE_ICON_VTABLE: u32 = 0x0104_681c;
const NOTE_SOUNDS_VTABLE: u32 = 0x0104_6808;
/// The bases' destructors: the list (+0x74), the sounds (+0x60), the icon (+0x54), the full
/// name (+0x48) and the model (+0x30).
const SIMPLE_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const SOUNDS_DESTRUCT: u32 = 0x0047_b520;
const ICON_DESTRUCT: u32 = 0x0040_2c40;
const FULL_NAME_DESTRUCT: u32 = 0x0059_1300;
const MODEL_DESTRUCT: u32 = 0x0048_9070;
/// The deleting destructor of a type-2 note's data (`004f29c0`, `thiscall`).
const NOTE_DATA_DELETE: u32 = 0x004f_29c0;
/// The Ni heap's allocator, the fade node's constructor, and a fixed string's makers.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const FADE_NODE_CONSTRUCT: u32 = 0x00b4_e150;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const SET_NAME: u32 = 0x00a5_b950;
/// The form vtable slot that answers the name the note's node takes.
const NAME_SLOT: u32 = 0x130;
/// The note's own members the load calls by address: the type, the data as a file, as a
/// description, and the sound, speaker and topic setters.
const NOTE_SET_TYPE: u32 = 0x005e_8f90;
const NOTE_DATA_AS_FILE: u32 = 0x005e_9160;
const NOTE_DATA_AS_DESCRIPTION: u32 = 0x005e_91d0;
const NOTE_SET_SOUND: u32 = 0x005e_9130;
const NOTE_SET_SPEAKER: u32 = 0x005e_92d0;
const NOTE_SET_TOPIC: u32 = 0x005e_9270;
/// The component loader of a note's sound file (`TESSoundFile::SetSoundFile`).
const SET_SOUND_FILE: u32 = 0x0048_9100;
/// The description's loader.
const LOAD_DESCRIPTION: u32 = 0x0048_2d50;
/// The note's record writer helpers: the form's start and close, the components' saves, the list
/// of owner quests, the chunk writers and the description's save.
const START_FORM: u32 = 0x0048_55a0;
const CLOSE_FORM: u32 = 0x0048_5680;
const SAVE_FULL_NAME: u32 = 0x0048_7010;
const SAVE_MODEL: u32 = 0x0048_91d0;
const SAVE_TEXTURE: u32 = 0x0048_e370;
const SAVE_SOUNDS: u32 = 0x0047_b560;
const OWNER_QUEST_LIST: u32 = 0x004f_adc0;
const WRITE_BYTE_CHUNK: u32 = 0x0048_58f0;
const WRITE_WORD_CHUNK: u32 = 0x0048_5910;
const WRITE_ARRAY_CHUNK: u32 = 0x0048_56f0;
const SAVE_DESCRIPTION: u32 = 0x0048_2cd0;
const TEXT_LENGTH: u32 = 0x0048_cee0;
const TEXT_OF: u32 = 0x0040_8da0;
const NOTE_SOUND_DATA: u32 = 0x005e_9100;
const NOTE_DESCRIPTION_DATA: u32 = 0x005e_91d0;
const NOTE_FILE_DATA: u32 = 0x005e_9160;
const NOTE_TOPIC_DATA: u32 = 0x005e_9240;
const NOTE_SPEAKER_DATA: u32 = 0x005e_92a0;
/// The note's chunk tags.
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_ICON: u32 = 0x4e4f_4349;
const CHUNK_YNAM: u32 = 0x4d41_4e59;
const CHUNK_ZNAM: u32 = 0x4d41_4e5a;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_ONAM: u32 = 0x4d41_4e4f;
const CHUNK_XNAM: u32 = 0x4d41_4e58;
const CHUNK_SNAM: u32 = 0x4d41_4e53;
const CHUNK_TNAM: u32 = 0x4d41_4e54;
/// The form's chunk readers the note's load uses.
const GET_TES_FORM: u32 = 0x0047_2660;
const LOAD_FULL_NAME: u32 = 0x0048_7050;
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
const IS_TEXTURE_CHUNK: u32 = 0x0048_e3b0;
const SET_PICKUP_SOUND: u32 = 0x006e_cd40;
const SET_PUTDOWN_SOUND: u32 = 0x0040_3550;
const LIST_INSERT: u32 = 0x005a_e3d0;
/// A dword chunk read into a cleared stack word.
fn read_word(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        e.call(GET_CHUNK_DATA, &args![file, word]);
        e.mem.u32(word.addr())
    })
}
/// The component at `this + offset`, or 0 for a null note.
fn component(this: Ptr, offset: u32) -> u32 {
    if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(offset)
    }
}

// Typed from 005e8240
/// Clears the type, the note data, the speaker and the read flag.
pub fn note_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + NOTE_TYPE, 0);
    e.mem.set_u32(base + NOTE_DATA, 0);
    e.mem.set_u32(base + NOTE_SPEAKER, 0);
    e.mem.set_u8(base + NOTE_READ, 0);
}

// Typed from 005e8270
/// Empties the owner quests' list, then releases the note data by type: type 1 frees it, type 2
/// deletes it (`004f29c0` with 1) when there is one; both clear it.
pub fn note_release_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(LIST_CLEAR, &args![base.wrapping_add(NOTE_OWNER_QUESTS)]);
    match e.mem.u8(base + NOTE_TYPE) {
        1 => {
            let data = e.mem.u32(base + NOTE_DATA);
            e.call(OPERATOR_DELETE, &args![data]);
            e.mem.set_u32(base + NOTE_DATA, 0);
        }
        2 => {
            let data = e.mem.u32(base + NOTE_DATA);
            if data != 0 {
                e.call(NOTE_DATA_DELETE, &args![data, 1u32]);
            }
            e.mem.set_u32(base + NOTE_DATA, 0);
        }
        _ => {}
    }
}

// Typed from 005e8170
/// `BGSNote`'s destructor body: the five vtables, the note data released, then the bases in
/// reverse order: the list (+0x74), the sounds (+0x60), the icon (+0x54), the full name (+0x48),
/// the model (+0x30) and the form base.
pub fn note_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NOTE_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x30), NOTE_MODEL_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x48), NOTE_FULL_NAME_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x54), NOTE_ICON_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x60), NOTE_SOUNDS_VTABLE);
    typed_call!(FAMILY, 0x005e_8270, note_release_data(e, this));
    e.call(SIMPLE_LIST_DESTRUCT, &args![base.wrapping_add(0x74)]);
    e.call(SOUNDS_DESTRUCT, &args![base.wrapping_add(0x60)]);
    e.call(ICON_DESTRUCT, &args![base.wrapping_add(0x54)]);
    e.call(FULL_NAME_DESTRUCT, &args![base.wrapping_add(0x48)]);
    e.call(MODEL_DESTRUCT, &args![base.wrapping_add(0x30)]);
    e.call(FORM_BASE_DESTRUCT, &args![this]);
}

// Typed from 005e7f90
/// A new `BSFadeNode` (0xe4 bytes from `00aa13e0`, constructed by `00b4e150` unless the allocation
/// failed) named after the note (vtable +0x130, through a stack `NiFixedString`, `00a5b950`).
/// Answers the node. The second word is not read.
pub fn note_make_fade_node(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![0xe4u32]).u32();
    let node = if block != 0 {
        e.call(FADE_NODE_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    let name = e.vcall(this.addr(), NAME_SLOT, &args![]).u32();
    e.with_stack(4, |e, fixed| {
        let string = e.call(FIXED_STRING_CONSTRUCT, &args![fixed, name]).u32();
        e.call(SET_NAME, &args![node, string]);
        e.call(FIXED_STRING_DESTRUCT, &args![fixed]);
    });
    node
}

// Typed from 005e84e0
/// `BGSNote`'s load (`thiscall`, the file): false for a record that is not form type 0x31.
/// Otherwise the form loaded, then each chunk until the tag is 0 or the record ends: `EDID`,
/// `OBND`, `FULL`, `MODL`/`MODT`, `ICON`, `YNAM`/`ZNAM`, `DATA` (the type), `ONAM` (an owner
/// quest), `XNAM` (a sound file); other tags by the type: 0 `SNAM` (the sound), 1 `TNAM` (the
/// description), 2 a texture chunk, 3 `SNAM` (the speaker) or `TNAM` (the topic). Answers true.
pub fn note_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(GET_TES_FORM, &args![file]).u32() != 0x31 {
        return false;
    }
    let base = this.addr();
    e.call(LOAD_FORM, &args![this, file]);
    loop {
        let tag = e.call(GET_TES_CHUNK, &args![file]).u32();
        if tag == 0 {
            break;
        }
        match tag {
            CHUNK_EDID => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size.wrapping_add(15) & !15, |e, block| {
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, block, 0x200u32]);
                    e.vcall(base, SET_EDITOR_ID_SLOT, &args![block]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, LOAD_BOUNDS_SLOT, &args![file]);
            }
            CHUNK_FULL => {
                e.call(LOAD_FULL_NAME, &args![component(this, 0x48), file]);
            }
            CHUNK_MODL | CHUNK_MODT => {
                e.call(LOAD_MODEL_CHUNK, &args![component(this, 0x30), file]);
            }
            CHUNK_ICON => {
                e.call(LOAD_TEXTURE_CHUNK, &args![component(this, 0x54), file]);
            }
            CHUNK_YNAM => {
                let sound = read_word(e, file);
                e.call(SET_PICKUP_SOUND, &args![base.wrapping_add(0x60), sound]);
            }
            CHUNK_ZNAM => {
                let sound = read_word(e, file);
                e.call(SET_PUTDOWN_SOUND, &args![base.wrapping_add(0x60), sound]);
            }
            CHUNK_DATA => {
                e.with_stack(4, |e, byte| {
                    e.mem.set_u8(byte.addr(), 0);
                    e.call(GET_CHUNK_DATA_SIZED, &args![file, byte, 1u32]);
                    let note_type = u32::from(e.mem.u8(byte.addr()));
                    e.call(NOTE_SET_TYPE, &args![this, note_type]);
                });
            }
            CHUNK_ONAM => {
                let quest = read_word(e, file);
                e.with_stack(4, |e, item| {
                    e.mem.set_u32(item.addr(), quest);
                    e.call(LIST_INSERT, &args![base.wrapping_add(0x74), item]);
                });
            }
            CHUNK_XNAM => {
                let size = e.call(CHUNK_SIZE, &args![file]).u32();
                if size != 0 {
                    e.with_stack(size.wrapping_add(15) & !15, |e, block| {
                        e.call(GET_CHUNK_DATA_SIZED, &args![file, block, size]);
                        if e.call(NOTE_DATA_AS_FILE, &args![this]).u32() != 0 {
                            let sound_file = e.call(NOTE_DATA_AS_FILE, &args![this]).u32();
                            e.call(SET_SOUND_FILE, &args![sound_file, block]);
                        }
                    });
                }
            }
            _ => match i32::from(e.mem.i8(base.wrapping_add(NOTE_TYPE))) {
                0 => {
                    if tag == CHUNK_SNAM {
                        let sound = read_word(e, file);
                        e.call(NOTE_SET_SOUND, &args![this, sound]);
                    }
                }
                1 => {
                    if tag == CHUNK_TNAM {
                        let description = e.call(NOTE_DATA_AS_DESCRIPTION, &args![this]).u32();
                        if description != 0 {
                            e.call(LOAD_DESCRIPTION, &args![description, file]);
                        }
                    }
                }
                2 => {
                    if e.call(IS_TEXTURE_CHUNK, &args![tag]).bool() {
                        let texture = e.call(NOTE_DATA_AS_FILE, &args![this]).u32();
                        if texture != 0 {
                            e.call(LOAD_TEXTURE_CHUNK, &args![texture, file]);
                        }
                    }
                }
                3 => {
                    if tag == CHUNK_SNAM {
                        let speaker = read_word(e, file);
                        e.call(NOTE_SET_SPEAKER, &args![this, speaker]);
                    } else if tag == CHUNK_TNAM {
                        let topic = read_word(e, file);
                        e.call(NOTE_SET_TOPIC, &args![this, topic]);
                    }
                }
                _ => {}
            },
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005e8060
/// The constructor of the type-0x31 form `00465110` makes (0x80 bytes; `BGSNote` by the RTTI of the
/// vtable `01046874`): the form base and the component constructors, the five vtables, the list at
/// +0x74, the form type 0x31 and the note's fields cleared. Answers `this`.
pub fn note_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0050_e820, &args![this]);
    e.call(0x0048_8f50, &args![base + 0x30]);
    e.call(0x0040_2d00, &args![base + 0x48]);
    e.call(0x0040_2c20, &args![base + 0x54]);
    e.call(0x0047_b4f0, &args![base + 0x60]);
    e.mem.set_u32(base, NOTE_VTABLE);
    e.mem.set_u32(base + 0x30, NOTE_MODEL_VTABLE);
    e.mem.set_u32(base + 0x48, NOTE_FULL_NAME_VTABLE);
    e.mem.set_u32(base + 0x54, NOTE_ICON_VTABLE);
    e.mem.set_u32(base + 0x60, NOTE_SOUNDS_VTABLE);
    e.call(0x0096_a2d0, &args![base + 0x74]);
    e.call(SET_FORM_TYPE, &args![this, 0x31]);
    typed_call!(FAMILY, 0x005e_8240, note_clear(e, this));
    this
}

// Typed from 005e8300
/// `BGSNote`'s record writer (vtable slot 0x2C): the form started, the components saved
/// (+0x48, +0x30 with `MODL`/`MODT`, +0x54 with `ICON`, +0x60), the type byte as `DATA`, the
/// owner quests' form ids as `ONAM`, then by the type: 0 the sound's id as `SNAM`; 1 the
/// description saved as `TNAM`; 2 the text's length plus one as the `XNAM` array; 3 the topic's
/// and the speaker's ids as `TNAM` and `SNAM` (each when set); then the form closed.
pub fn note_write(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(START_FORM, &args![this]);
    e.call(SAVE_FULL_NAME, &args![base + 0x48]);
    e.call(
        SAVE_MODEL,
        &args![base + 0x30, 0x4c44_4f4du32, 0x5444_4f4du32],
    );
    e.call(SAVE_TEXTURE, &args![base + 0x54, 0x4e4f_4349u32]);
    e.call(SAVE_SOUNDS, &args![base + 0x60]);
    let kind = e.mem.u8(base + NOTE_TYPE);
    e.call(WRITE_BYTE_CHUNK, &args![CHUNK_DATA, u32::from(kind)]);
    let mut node = e.call(OWNER_QUEST_LIST, &args![this]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let form = e.mem.u32(slot);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.call(WRITE_WORD_CHUNK, &args![CHUNK_ONAM, id]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    match e.mem.i8(base + NOTE_TYPE) {
        0 => {
            let sound = e.call(NOTE_SOUND_DATA, &args![this]).u32();
            if sound != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                e.call(WRITE_WORD_CHUNK, &args![CHUNK_SNAM, id]);
            }
        }
        1 => {
            let description = e.call(NOTE_DESCRIPTION_DATA, &args![this]).u32();
            if description != 0 {
                e.call(SAVE_DESCRIPTION, &args![description, CHUNK_TNAM]);
            }
        }
        2 => {
            let file = e.call(NOTE_FILE_DATA, &args![this]).u32();
            if file != 0 {
                let length = e.call(TEXT_LENGTH, &args![file]).u32();
                let text = e.call(TEXT_OF, &args![file]).u32();
                e.call(
                    WRITE_ARRAY_CHUNK,
                    &args![CHUNK_XNAM, text, length.wrapping_add(1)],
                );
            }
        }
        3 => {
            let topic = e.call(NOTE_TOPIC_DATA, &args![this]).u32();
            if topic != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, topic));
                e.call(WRITE_WORD_CHUNK, &args![CHUNK_TNAM, id]);
            }
            let speaker = e.call(NOTE_SPEAKER_DATA, &args![this]).u32();
            if speaker != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, speaker));
                e.call(WRITE_WORD_CHUNK, &args![CHUNK_SNAM, id]);
            }
        }
        _ => {}
    }
    e.call(CLOSE_FORM, &args![this]);
}

/// The object's flag getter and the flag test both read-flag setters run (the mask is the
/// top bit).
const OBJECT_FLAGS: u32 = 0x0042_8110;
const OBJECT_FLAGS_OTHER: u32 = 0x0042_ce30;
const FLAG_TEST: u32 = 0x0042_80f0;
const FLAG_MASK: u32 = 0x8000_0000;
/// The form's set and clear of the object (`00484da0` and `004534f0`).
const SET_OBJECT: u32 = 0x0048_4da0;
const CLEAR_OBJECT: u32 = 0x0045_34f0;

// Typed from 005e9480
/// Runs `00484da0(object)` on `this`, then sets the byte at +0x7D to 1 when the flag test
/// (`004280f0(0x80000000)`) answers true on what `00428110` (on the object, given a stack local)
/// returns.
pub fn note_mark_read(e: &mut Engine, this: Ptr, object: u32) {
    e.call(SET_OBJECT, &args![this, object]);
    let set = e.with_stack(4, |e, local| {
        let flags = e.call(OBJECT_FLAGS, &args![object, local]).u32();
        e.call(FLAG_TEST, &args![flags, FLAG_MASK]).bool()
    });
    if set {
        e.mem.set_u8(this.addr() + NOTE_READ, 1);
    }
}

// Typed from 005e94d0
/// Runs `004534f0(object)` on `this`, then clears the byte at +0x7D when the flag test
/// (`004280f0(0x80000000)`) answers true on what `0042ce30` (on the object, given a stack local)
/// returns.
pub fn note_clear_read(e: &mut Engine, this: Ptr, object: u32) {
    e.call(CLEAR_OBJECT, &args![this, object]);
    let set = e.with_stack(4, |e, local| {
        let flags = e.call(OBJECT_FLAGS_OTHER, &args![object, local]).u32();
        e.call(FLAG_TEST, &args![flags, FLAG_MASK]).bool()
    });
    if set {
        e.mem.set_u8(this.addr() + NOTE_READ, 0);
    }
}

// Typed from 005e9520
/// A thunk: the deleting destructor at `005e8140` with `this` moved back by 0x30 and the flags
/// passed on; its answer (EAX).
pub fn note_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x005e_8140, &args![this.addr().wrapping_sub(0x30), flags])
        .u32()
}

/// `BGSPerkEntry`'s vtable (by its RTTI) and `00483710`, the base it runs.
const PERK_ENTRY_VTABLE: u32 = 0x0104_6b48;
const PERK_ENTRY_BASE: u32 = 0x0048_3710;

// Typed from 005e9590
/// `BGSPerkEntry`'s destructor: the vtable, then `00483710` on the object.
pub fn perk_entry_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PERK_ENTRY_VTABLE);
    e.call(PERK_ENTRY_BASE, &args![this]);
}

/// `BGSQuestObjective`'s vtable (by its RTTI), the string and list node constructors it runs
/// and its field reset.
const QUEST_OBJECTIVE_VTABLE: u32 = 0x0104_7088;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const OBJECTIVE_RESET: u32 = 0x005e_c1b0;

// Typed from 005ec040
/// Bit 0 of the byte at +0 (a condition item's comparison flags: bit 0 joins it to the next by
/// OR).
pub fn condition_item_or(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) & 1 != 0
}

// Typed from 005ec060
/// Bits 5 to 7 of the byte at +0 as a number 0 to 7 (the byte sign-extended, masked with 0xE0 and
/// shifted right arithmetically by 5): a condition item's comparison operator.
pub fn condition_item_operator(e: &mut Engine, this: Ptr) -> u32 {
    let flags = i32::from(e.mem.u8(this.addr()) as i8);
    ((flags & 0xe0) >> 5) as u32
}

// Typed from 005ec090
/// `BGSQuestObjective`'s constructor: the vtable, the display text at +8, the target list at
/// +0x14, then the fields reset. Answers `this`.
pub fn quest_objective_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), QUEST_OBJECTIVE_VTABLE);
    e.call(STRING_CONSTRUCT, &args![this.byte_add(8)]);
    e.call(LIST_CONSTRUCT, &args![this.byte_add(0x14)]);
    e.call(OBJECTIVE_RESET, &args![this]);
    this
}

/// `BSSimpleArray`'s fields: the buffer at +4, the size at +8 and the capacity at +0xC.
const ARRAY_BUFFER: u32 = 4;
const ARRAY_SIZE: u32 = 8;
const ARRAY_CAPACITY: u32 = 0xc;
/// Places one element of a size at an address (`006e6da0`, cdecl: size, address).
const PLACE_ELEMENT: u32 = 0x006e_6da0;
/// Frees an array's old buffer (`006a8500`, thiscall).
const FREE_ARRAY_BUFFER: u32 = 0x006a_8500;
/// The look IK entries' element mover (`006928a0`).
const MOVE_LOOK_ENTRIES: u32 = 0x0069_28a0;

fn array_buffer(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + ARRAY_BUFFER)
}

fn set_array_buffer(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + ARRAY_BUFFER, value);
}

fn array_capacity(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + ARRAY_CAPACITY)
}

fn set_array_capacity(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + ARRAY_CAPACITY, value);
}

/// Resizes an array's buffer to `capacity` keeping `count` elements: without a buffer, allocates
/// one (slot +4) and sets the capacity; with `count` equal to the capacity, reallocates in place
/// (slot +0xC); otherwise allocates a new buffer, moves the elements (`mover`), frees the old one
/// and keeps the new one.
fn resize_with(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    count: u32,
    mover: fn(&mut Engine, Ptr, u32, u32, u32),
) {
    let buffer = array_buffer(e, this);
    if buffer == 0 {
        let new = e.vcall(this.addr(), 4, &args![capacity]).u32();
        set_array_buffer(e, this, new);
        set_array_capacity(e, this, capacity);
    } else if count == array_capacity(e, this) {
        let new = e.vcall(this.addr(), 0xc, &args![buffer, capacity]).u32();
        set_array_buffer(e, this, new);
    } else {
        let new = e.vcall(this.addr(), 4, &args![capacity]).u32();
        let old = array_buffer(e, this);
        mover(e, this, new, old, count);
        e.call(FREE_ARRAY_BUFFER, &args![this]);
        set_array_buffer(e, this, new);
    }
}

/// Places one element and constructs it when the placement answers an address.
fn place_each(
    e: &mut Engine,
    elements: u32,
    count: u32,
    size: u32,
    make_element: fn(&mut Engine, Ptr) -> Ptr,
) {
    let mut i = 0u32;
    while i < count {
        let place = e
            .call(
                PLACE_ELEMENT,
                &args![size, i.wrapping_mul(size).wrapping_add(elements)],
            )
            .u32();
        if place != 0 {
            make_element(e, Ptr::new(place));
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 005ef650
/// Constructs `count` `unsigned short` elements from `elements` (`006e6da0(2, address)` for
/// each; `this` is not read).
pub fn construct_short_elements(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    let mut i = 0u32;
    while i < count {
        e.call(
            PLACE_ELEMENT,
            &args![2u32, elements.wrapping_add(i.wrapping_mul(2))],
        );
        i = i.wrapping_add(1);
    }
}

/// `005efdd0` as the short array's mover.
fn move_short(e: &mut Engine, this: Ptr, destination: u32, source: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x005e_fdd0,
        move_short_elements(e, this, destination, source, count)
    );
}

// Typed from 005ef6a0
/// Resizes the `unsigned short` array's buffer to `capacity` keeping `count` elements.
pub fn resize_short_array(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    resize_with(e, this, capacity, count, move_short);
}

// Typed from 005ef910
/// Starts the foot IK leg data array: empty, then with a capacity of `capacity` (at least
/// `count`; allocated through slot +4 when not 0) and `count` constructed elements.
pub fn start_leg_array(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    e.mem.set_u32(this.addr() + ARRAY_BUFFER, 0);
    e.mem.set_u32(this.addr() + ARRAY_SIZE, 0);
    e.mem.set_u32(this.addr() + ARRAY_CAPACITY, 0);
    let capacity = if count > capacity { count } else { capacity };
    if capacity > 0 {
        let buffer = e.vcall(this.addr(), 4, &args![capacity]).u32();
        set_array_buffer(e, this, buffer);
        set_array_capacity(e, this, capacity);
    }
    if count > 0 {
        let buffer = array_buffer(e, this);
        typed_call!(
            FAMILY,
            0x005e_f750,
            construct_foot_entries(e, this, buffer, count)
        );
        e.mem.set_u32(this.addr() + ARRAY_SIZE, count);
    }
}

// Typed from 005ef750
/// Constructs `count` 0x38-byte foot IK entries from `elements` (`this` is not read): each
/// placed by `006e6da0(0x38, address)` and constructed by `005ef7f0`.
pub fn construct_foot_entries(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    place_each(e, elements, count, 0x38, |e, place| {
        typed_call!(FAMILY, 0x005e_f7f0, foot_entry_construct(e, place))
    });
}

// Typed from 005ef7f0
/// Constructor of a 0x38-byte foot IK entry: the three `u16` at +0, +2, +4 set to 0xFFFF, the
/// byte at +6 cleared and the floats at +8 to +0x1C set to 0.0 (the words after +0x20 are not
/// written). Answers `this`.
pub fn foot_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 2, 4] {
        e.mem.set_u16(base + offset, 0xffff);
    }
    e.mem.set_u8(base + 6, 0);
    for offset in [8u32, 0xc, 0x10, 0x14, 0x18, 0x1c] {
        e.mem.set_f32(base + offset, 0.0);
    }
    this
}

/// `005efe70` as the foot array's mover.
fn move_foot(e: &mut Engine, this: Ptr, destination: u32, source: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x005e_fe70,
        move_foot_entries(e, this, destination, source, count)
    );
}

// Typed from 005ef860
/// Resizes the foot IK entry array's buffer (`capacity`, `count`), moving the elements with
/// `005efe70`.
pub fn resize_foot_array(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    resize_with(e, this, capacity, count, move_foot);
}

// Typed from 005ef9a0
/// Constructs `count` 0x28-byte look IK entries from `elements` (`this` is not read): each
/// placed by `006e6da0(0x28, address)` and constructed by `005efa40`.
pub fn construct_look_entries(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    place_each(e, elements, count, 0x28, |e, place| {
        typed_call!(FAMILY, 0x005e_fa40, look_entry_construct(e, place))
    });
}

// Typed from 005efa40
/// Constructor of a 0x28-byte look IK entry: the `u16` at +0 and +2 set to 0xFFFF and the floats
/// at +0x1C, +0x20, +0x24 set to 0.0. Answers `this`.
pub fn look_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base, 0xffff);
    e.mem.set_u16(base + 2, 0xffff);
    for offset in [0x1cu32, 0x20, 0x24] {
        e.mem.set_f32(base + offset, 0.0);
    }
    this
}

/// The look array's mover.
fn move_look(e: &mut Engine, this: Ptr, destination: u32, source: u32, count: u32) {
    e.call(MOVE_LOOK_ENTRIES, &args![this, destination, source, count]);
}

// Typed from 005efa80
/// Resizes the look IK entry array's buffer (`capacity`, `count`), moving the elements with
/// `006928a0`.
pub fn resize_look_array(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    resize_with(e, this, capacity, count, move_look);
}

/// `memmove` (cdecl: destination, source, size).
const MEMMOVE: u32 = 0x00ec_7230;

/// Moves `count` elements of `size` bytes one at a time (`memmove` each): forwards when the
/// destination is below the source, backwards when above, nothing when equal or `count` is 0.
fn move_elements(e: &mut Engine, destination: u32, source: u32, count: u32, size: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        let mut index = 0u32;
        while index < count {
            let offset = index.wrapping_mul(size);
            e.call(
                MEMMOVE,
                &args![
                    destination.wrapping_add(offset),
                    source.wrapping_add(offset),
                    size
                ],
            );
            index = index.wrapping_add(1);
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1);
        while index as i32 >= 0 {
            let offset = index.wrapping_mul(size);
            e.call(
                MEMMOVE,
                &args![
                    destination.wrapping_add(offset),
                    source.wrapping_add(offset),
                    size
                ],
            );
            index = index.wrapping_sub(1);
        }
    }
}

// Typed from 005efdd0
/// Moves `count` 16-bit elements from `source` to `destination` one at a time (`memmove` of 2
/// bytes each): forwards when the destination is below the source, backwards when above,
/// nothing when equal or `count` is 0.
pub fn move_short_elements(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 2);
}

// Typed from 005efe70
/// Moves `count` 0x38-byte foot IK entries from `source` to `destination` as the 16-bit mover
/// does.
pub fn move_foot_entries(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 0x38);
}

// Typed from 005eff10
/// Moves `count` 6-byte grab IK entries from `source` to `destination` as the 16-bit mover does.
pub fn move_grab_entries(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    move_elements(e, destination, source, count, 6);
}

// Typed from 005effb0
/// A thunk: the deleting destructor at `005edac0` with `this` moved back by 0x18 and the flags
/// passed on; its answer (EAX).
pub fn grab_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(0x005e_dac0, &args![this.addr().wrapping_sub(0x18), flags])
        .u32()
}

// Typed from 005efbc0
/// Constructs `count` 6-byte grab IK entries from `elements` (`this` is not read): each placed by
/// `006e6da0(6, address)` and constructed by `005efc60`.
pub fn construct_grab_entries(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    place_each(e, elements, count, 6, |e, place| {
        typed_call!(FAMILY, 0x005e_fc60, grab_entry_construct(e, place))
    });
}

// Typed from 005efc60
/// Constructor of a 6-byte grab IK entry: the three `u16` at +0, +2, +4 set to 0xFFFF. Answers
/// `this`.
pub fn grab_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0u32, 2, 4] {
        e.mem.set_u16(this.addr() + offset, 0xffff);
    }
    this
}

/// `005eff10` as the grab array's mover.
fn move_grab(e: &mut Engine, this: Ptr, destination: u32, source: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x005e_ff10,
        move_grab_entries(e, this, destination, source, count)
    );
}

// Typed from 005efc90
/// Resizes the grab IK entry array's buffer (`capacity`, `count`), moving the elements with
/// `005eff10`.
pub fn resize_grab_array(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    resize_with(e, this, capacity, count, move_grab);
}

/// `TESChallenge`'s vtable and its five components' at +0x18, +0x24, +0x2C, +0x38, +0x44 (by
/// their RTTI).
const CHALLENGE_VTABLE: u32 = 0x0104_891c;
const CHALLENGE_TEXT_VTABLE: u32 = 0x0104_8908;
const CHALLENGE_DESCRIPTION_VTABLE: u32 = 0x0104_88f0;
const CHALLENGE_MODEL_VTABLE: u32 = 0x0104_88dc;
const CHALLENGE_ICON_VTABLE: u32 = 0x0104_88bc;
const CHALLENGE_DATA_VTABLE: u32 = 0x0104_88a8;
/// `005f2440` (an animation group's type from its number) and the form-type dispatcher.
const ANIM_GROUP_TYPE: u32 = 0x005f_2440;
/// The six component constructors and destructors of a challenge.
const CHALLENGE_CONSTRUCT_TEXT: u32 = 0x0040_2d00;
const CHALLENGE_CONSTRUCT_DESCRIPTION: u32 = 0x0048_2c50;
const CHALLENGE_CONSTRUCT_MODEL: u32 = 0x0048_cc50;
const CHALLENGE_CONSTRUCT_ICON: u32 = 0x0040_2c20;
const CHALLENGE_CONSTRUCT_DATA: u32 = 0x0047_a130;
const CHALLENGE_DESTRUCT_DATA: u32 = 0x0047_a1a0;
const CHALLENGE_DESTRUCT_ICON: u32 = 0x0040_2c40;
const CHALLENGE_DESTRUCT_TEXT: u32 = 0x0059_1300;
/// The base destructor `005f4f10` runs before the components'.
const BASE_DESTRUCT: u32 = 0x0048_3710;

// Typed from 005f4d60
/// Whether the animation group type of the `u16` at +0x10 (`005f2440`) is 0xE4 or 0xEC to 0xEF
/// (signed compares).
pub fn challenge_group_1(e: &mut Engine, this: Ptr) -> bool {
    let number = u32::from(e.mem.u16(this.addr() + 0x10));
    let value = e.call(ANIM_GROUP_TYPE, &args![number]).i32();
    value == 0xe4 || (value > 0xeb && value <= 0xef)
}

// Typed from 005f4db0
/// Whether the animation group type of the `u16` at +0x10 (`005f2440`) is 0xE5 or 0xF1 to 0xF4
/// (signed compares).
pub fn challenge_group_2(e: &mut Engine, this: Ptr) -> bool {
    let number = u32::from(e.mem.u16(this.addr() + 0x10));
    let value = e.call(ANIM_GROUP_TYPE, &args![number]).i32();
    value == 0xe5 || (value > 0xf0 && value <= 0xf4)
}

// Typed from 005f4e00
/// `TESChallenge`'s constructor (the type-0x71 form, 0x7C bytes): the form base and the component
/// constructors, the six vtables, the data defaults and the form type 0x71. Answers `this`.
pub fn challenge_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(TES_FORM_CONSTRUCT, &args![this]);
    e.call(CHALLENGE_CONSTRUCT_TEXT, &args![base + 0x18]);
    e.call(CHALLENGE_CONSTRUCT_DESCRIPTION, &args![base + 0x24]);
    e.call(CHALLENGE_CONSTRUCT_MODEL, &args![base + 0x2c]);
    e.call(CHALLENGE_CONSTRUCT_ICON, &args![base + 0x38]);
    e.call(CHALLENGE_CONSTRUCT_DATA, &args![base + 0x44]);
    e.mem.set_u32(base, CHALLENGE_VTABLE);
    e.mem.set_u32(base + 0x18, CHALLENGE_TEXT_VTABLE);
    e.mem.set_u32(base + 0x24, CHALLENGE_DESCRIPTION_VTABLE);
    e.mem.set_u32(base + 0x2c, CHALLENGE_MODEL_VTABLE);
    e.mem.set_u32(base + 0x38, CHALLENGE_ICON_VTABLE);
    e.mem.set_u32(base + 0x44, CHALLENGE_DATA_VTABLE);
    typed_call!(FAMILY, 0x005f_4fd0, challenge_defaults(e, this));
    e.call(SET_FORM_TYPE, &args![this, 0x71u32]);
    this
}

// Typed from 005f4ee0
/// `TESChallenge`'s scalar deleting destructor: the destructor body `005f4f10`, then `operator
/// delete` on bit 0 of `flags`. Answers `this`.
pub fn challenge_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005f_4f10, challenge_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005f4f10
/// `TESChallenge`'s destructor body: the six vtables back, then `00483710` on `this`, the
/// components at +0x44, +0x38 and +0x18 destroyed, and the `TESForm` base.
pub fn challenge_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, vtable) in [
        (0x00u32, CHALLENGE_VTABLE),
        (0x18, CHALLENGE_TEXT_VTABLE),
        (0x24, CHALLENGE_DESCRIPTION_VTABLE),
        (0x2c, CHALLENGE_MODEL_VTABLE),
        (0x38, CHALLENGE_ICON_VTABLE),
        (0x44, CHALLENGE_DATA_VTABLE),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    e.call(BASE_DESTRUCT, &args![this]);
    e.call(CHALLENGE_DESTRUCT_DATA, &args![base + 0x44]);
    e.call(CHALLENGE_DESTRUCT_ICON, &args![base + 0x38]);
    e.call(CHALLENGE_DESTRUCT_TEXT, &args![base + 0x18]);
    e.call(TES_FORM_DESTRUCT, &args![this]);
}

// Typed from 005f4fd0
/// `TESChallenge`'s data defaults: 0x18 bytes at +0x54 and 8 at +0x6C cleared, the words at +0x74
/// and +0x78 cleared, then flag bit 2 set (`005f5020`).
pub fn challenge_defaults(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(FILL_MEMORY, &args![base + 0x54, 0u32, 0x18u32]);
    e.call(FILL_MEMORY, &args![base + 0x6c, 0u32, 8u32]);
    e.mem.set_u32(base + 0x74, 0);
    e.mem.set_u32(base + 0x78, 0);
    typed_call!(FAMILY, 0x005f_5020, set_challenge_flag(e, this, 1));
}

// Typed from 005f5020
/// Sets (`set` not 0) or clears bit 2 (0x4) of the `u16` flags at +0x5C.
pub fn set_challenge_flag(e: &mut Engine, this: Ptr, set: u8) {
    let flags = e.mem.u16(this.addr() + 0x5c);
    let flags = if set == 0 { flags & 0xfffb } else { flags | 4 };
    e.mem.set_u16(this.addr() + 0x5c, flags);
}

/// The voice type's editor ID string at +0x1C (PC layout), and the empty string it answers
/// when unset.
const VOICE_EDITOR_ID: u32 = 0x1c;
const EMPTY_EDITOR_ID: u32 = 0x0101_1584;
/// The editor ID setters and getters: the string assign (`004037f0`), the text getter
/// (`00559450`) and the string destructor (`004037d0`).
const STRING_ASSIGN: u32 = 0x0040_37f0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `BGSVoiceType`'s vtable (by its RTTI).
const VOICE_TYPE_VTABLE: u32 = 0x0104_733c;
/// The cast `005f02a0` and `005f02f0` do (`01186318`, `.?AVBGSVoiceType@@`).
const VOICE_TYPE_TYPE: u32 = 0x0118_6318;
/// The file's form type and chunk readers, and the form's load.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FORM_LOAD_FORM: u32 = 0x0048_5110;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// The chunk tags of a voice type.
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_DNAM: u32 = 0x4d41_4e44;
/// `00401500`: whether the file's words are swapped.
const SWAPPED: u32 = 0x0040_1500;
/// The record writer's helpers: the form's start and close, the chunk data and the word
/// chunk.
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
/// The chunk writer's tags.
const CHUNK_CSDT: u32 = 0x5444_5343;
const CHUNK_CSDI: u32 = 0x4944_5343;
const CHUNK_CSDC: u32 = 0x4344_5343;

// Typed from 005f0380
/// A forwarder: hands `this` to `005f0820`.
pub fn creature_sounds_forward(e: &mut Engine, this: Ptr<CreatureSounds>) {
    typed_call!(FAMILY, 0x005f_0820, creature_sounds_clear_all(e, this));
}

// Typed from 005f0040
/// `BGSVoiceType`'s vtable slot 0x134: assigns `id` to the editor ID string (`004037f0` with
/// `id` and 0). Answers true.
pub fn voice_type_set_editor_id(e: &mut Engine, this: Ptr, id: Ptr) -> bool {
    e.call(
        STRING_ASSIGN,
        &args![this.byte_add(VOICE_EDITOR_ID), id, 0u32],
    );
    true
}

// Typed from 005f0060
/// `BGSVoiceType`'s vtable slot 0x130: the editor ID string's text (`00559450`, asked again
/// for the answer), or the empty string at `01011584` when it is null.
pub fn voice_type_editor_id(e: &mut Engine, this: Ptr) -> u32 {
    let text = this.byte_add(VOICE_EDITOR_ID);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)) == 0 {
        EMPTY_EDITOR_ID
    } else {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text))
    }
}

// Typed from 005f00d0
/// `BGSVoiceType`'s destructor body: its vtable, `00483710` on `this`, the editor ID string
/// destroyed and the `TESForm` base.
pub fn voice_type_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VOICE_TYPE_VTABLE);
    e.call(0x0048_3710, &args![this]);
    e.call(STRING_DESTRUCT, &args![this.byte_add(VOICE_EDITOR_ID)]);
    e.call(TES_FORM_DESTRUCT, &args![this]);
}

// Typed from 005f00a0
/// `BGSVoiceType`'s scalar deleting destructor: its destructor body, then `operator delete` on
/// bit 0 of `flags`. Answers `this`.
pub fn voice_type_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005f_00d0, voice_type_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005f01a0
/// `BGSVoiceType`'s `Load` (vtable slot 0x20): false unless the record is type 0x5D. Otherwise
/// the form loaded, then every chunk: `EDID` into a stack buffer of the chunk's size (at most
/// 0x200 bytes) given to vtable slot 0x134, `OBND` to vtable slot 0xE0 with the file, `DNAM`
/// one byte into +0x18. Answers true.
pub fn voice_type_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(FILE_GET_FORM_TYPE, &args![file]).u32() != 0x5d {
        return false;
    }
    e.call(FORM_LOAD_FORM, &args![this, file]);
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            SIG_EDID => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size, |e, buffer| {
                    e.call(FILE_GET_CHUNK_DATA_SIZED, &args![file, buffer, 0x200u32]);
                    e.vcall(this.addr(), 0x134, &args![buffer]);
                });
            }
            SIG_OBND => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            SIG_DNAM => {
                e.call(
                    FILE_GET_CHUNK_DATA_SIZED,
                    &args![file, this.byte_add(0x18), 1u32],
                );
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005f0360
/// Clears 0x58 bytes at `this` (`00403d30`). Answers `this`.
pub fn clear_0x58(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(FILL_MEMORY, &args![this, 0u32, 0x58u32]);
    this
}

// Typed from 005f0140
/// `BGSVoiceType`'s record writer: the form started, the byte at +0x18 as `DNAM` (with
/// `00483710` run on it before and after when the file is swapped), then the form closed.
pub fn voice_type_write(e: &mut Engine, this: Ptr) {
    let data = this.addr() + 0x18;
    e.call(START_FORM, &args![this]);
    if e.call(SWAPPED, &args![]).bool() {
        e.call(0x0048_3710, &args![data]);
    }
    e.call(ADD_CHUNK_DATA, &args![SIG_DNAM, data, 1u32]);
    if e.call(SWAPPED, &args![]).bool() {
        e.call(0x0048_3710, &args![data]);
    }
    e.call(CLOSE_FORM, &args![this]);
}

// Typed from 005f02a0
/// `BGSVoiceType`'s copy (the source form): nothing when the source cast fails; otherwise the
/// byte at +0x18 and `TESForm::CopyAllComponents` with the uncast source.
pub fn voice_type_copy(e: &mut Engine, this: Ptr, source: u32) {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, VOICE_TYPE_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    let byte = e.mem.u8(other + 0x18);
    e.mem.set_u8(this.addr() + 0x18, byte);
    e.call(COPY_ALL_COMPONENTS, &args![this, source]);
}

// Typed from 005f02f0
/// `BGSVoiceType`'s compare (the other form; true when they differ): true when the cast fails
/// or the bytes at +0x18 differ, otherwise `TESForm::CompareAllComponents`.
pub fn voice_type_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, VOICE_TYPE_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.mem.i8(this.addr() + 0x18) != e.mem.i8(other + 0x18) {
        return true;
    }
    e.call(COMPARE_ALL_COMPONENTS, &args![this, other]).bool()
}

// Typed from 005f03a0
/// `CreatureSounds`' chunk writer: for each sound type 0 to 0x15 whose list is set and not
/// empty, the type as `CSDT`, then for each item up to an empty node the sound's form id (0
/// without a sound) as `CSDI` and the chance byte at +4 as `CSDC`.
pub fn creature_sounds_write(e: &mut Engine, this: Ptr<CreatureSounds>) {
    let mut kind = 0i32;
    while kind < 0x16 {
        let mut node = typed_call!(FAMILY, 0x005f_0ac0, creature_sounds_list(e, this, kind));
        if node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            e.call(WRITE_WORD_CHUNK, &args![CHUNK_CSDT, kind]);
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let sound = e.mem.u32(slot);
                let mut id = 0u32;
                let form = e.mem.u32(sound);
                if form != 0 {
                    id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                }
                e.call(WRITE_WORD_CHUNK, &args![CHUNK_CSDI, id]);
                let chance = e.mem.u8(sound + 4);
                e.call(WRITE_BYTE_CHUNK, &args![CHUNK_CSDC, u32::from(chance)]);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
        kind += 1;
    }
}

image! {
    /// `CreatureSounds` (Xbox PDB), 0x58 bytes: 22 list pointers, one per sound type; type `t`
    /// is the word at `+4 * t`.
    pub struct CreatureSounds / CreatureSoundsImage: 0x58 {
        0x00 p_sound_list_array: [u32; 0x16],
    }

    /// `CREATURE_SOUND` (Xbox PDB), 8 bytes.
    pub struct CreatureSound / CreatureSoundImage: 0x08 {
        0x00 p_sound: u32,
        0x04 i_chance: u8,
    }
}

/// Number of sound types (`CreatureSounds::pSoundListArray`, Xbox PDB).
const SOUND_TYPE_COUNT: i32 = 0x16;
/// `00401000` / `00401030`: allocate / free (`cdecl`).
const ALLOCATE_BLOCK: u32 = 0x0040_1000;
const FREE_BLOCK: u32 = 0x0040_1030;
/// The list's calls: its constructor, the head's removal (`0063f7b0`) and its deleting
/// destructor (`004702f0`, `RET 4`: the flags).
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The insert before a node and the append after one (`RET 4`: the item's address).
const LIST_INSERT_BEFORE: u32 = 0x005a_e3d0;
const LIST_APPEND: u32 = 0x0090_5820;
/// `00487f50`: a random number.
const RANDOM: u32 = 0x0048_7f50;

/// The address of sound type `kind`'s list pointer (no bounds check, as the exe indexes it).
fn list_slot(this: Ptr<CreatureSounds>, kind: i32) -> u32 {
    this.addr().wrapping_add((kind as u32).wrapping_mul(4))
}

// Typed from 005f0ac0
/// The list of sound type `kind`, or null when `kind` is outside `0..0x16` (signed).
pub fn creature_sounds_list(e: &mut Engine, this: Ptr<CreatureSounds>, kind: i32) -> u32 {
    let mut list = 0;
    if (0..SOUND_TYPE_COUNT).contains(&kind) {
        list = e.mem.u32(list_slot(this, kind));
    }
    list
}

// Typed from 005f0860
/// Empties sound type `kind`: while its list (`005f0ac0`, read once) is not empty, frees the
/// head item's `CREATURE_SOUND` (`00401030`) and removes the head (`0063f7b0`). Then deletes the
/// list itself when there is one (`004702f0` with 1; the slot is read without a bounds check)
/// and clears the slot.
pub fn creature_sounds_clear_type(e: &mut Engine, this: Ptr<CreatureSounds>, kind: i32) {
    let list = typed_call!(FAMILY, 0x005f_0ac0, creature_sounds_list(e, this, kind));
    while list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let sound = e.mem.u32(item);
        e.call(FREE_BLOCK, &args![sound]);
        e.call(LIST_REMOVE_HEAD, &args![list]);
    }
    let slot = list_slot(this, kind);
    let owned = e.mem.u32(slot);
    if owned != 0 {
        e.call(LIST_DELETE, &args![owned, 1u32]);
    }
    e.mem.set_u32(slot, 0);
}

// Typed from 005f0820
/// Empties every sound type, 0 to 0x15 (`005f0860`; the counter is a signed byte).
pub fn creature_sounds_clear_all(e: &mut Engine, this: Ptr<CreatureSounds>) {
    let mut kind: i8 = 0;
    while i32::from(kind) < SOUND_TYPE_COUNT {
        typed_call!(
            FAMILY,
            0x005f_0860,
            creature_sounds_clear_type(e, this, i32::from(kind))
        );
        kind = kind.wrapping_add(1);
    }
}

// Typed from 005f0900
/// Adds a `CREATURE_SOUND` to type `kind`'s list, kept in ascending chance order (`RET 8`: the
/// sound, the type). Nothing for a null sound or a type outside `0..0x16`. A missing list is
/// made (8 bytes, `00401000`, constructed by `0096a2d0` unless the allocation failed). The walk
/// stops at the first node that is empty or whose item's chance is above the new one's; the
/// sound (from its stack slot) is inserted before that node (`005ae3d0`), or, when the walk ran
/// off the end, appended after the last node (`00905820`) if there was one.
pub fn creature_sounds_add(
    e: &mut Engine,
    this: Ptr<CreatureSounds>,
    sound: Ptr<CreatureSound>,
    kind: i32,
) {
    if sound.is_null() || !(0..SOUND_TYPE_COUNT).contains(&kind) {
        return;
    }
    if e.mem.u32(list_slot(this, kind)) == 0 {
        let block = e.call(ALLOCATE_BLOCK, &args![8u32]).u32();
        let list = if block != 0 {
            e.call(LIST_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
        e.mem.set_u32(list_slot(this, kind), list);
    }
    let mut node = typed_call!(FAMILY, 0x005f_0ac0, creature_sounds_list(e, this, kind));
    let mut previous = 0;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let chance = e.get(
            Ptr::<CreatureSound>::new(e.mem.u32(item)),
            CreatureSound::i_chance,
        );
        if chance > e.get(sound, CreatureSound::i_chance) {
            break;
        }
        previous = node;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), sound.addr());
        if node != 0 {
            e.call(LIST_INSERT_BEFORE, &args![node, argument]);
        } else if previous != 0 {
            e.call(LIST_APPEND, &args![previous, argument]);
        }
    });
}

// Typed from 005f0a30
/// Picks a sound of type `kind` (`RET 4`). Walks the list (`005f0ac0`) until a node is empty or
/// a sound is picked; for each item with a sound, a random number (`00487f50`) modulo 100 below
/// the item's chance picks that sound. Answers the `TESSound` pointer or null.
pub fn creature_sounds_pick(e: &mut Engine, this: Ptr<CreatureSounds>, kind: i32) -> u32 {
    let mut picked = 0;
    let mut node = typed_call!(FAMILY, 0x005f_0ac0, creature_sounds_list(e, this, kind));
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && picked == 0
    {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let creature_sound = Ptr::<CreatureSound>::new(e.mem.u32(item));
        if e.get(creature_sound, CreatureSound::p_sound) != 0 {
            let roll = e.call(RANDOM, &args![]).u32();
            if roll % 100 < u32::from(e.get(creature_sound, CreatureSound::i_chance)) {
                picked = e.get(creature_sound, CreatureSound::p_sound);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    picked
}

// Typed from 005f0640
/// Copies `other` into `this`: every type emptied (`005f0820`), then, with another, for each
/// type 0 to 0x15 (a signed byte counter) each of its items up to an empty node: a new 8-byte
/// block (`00401000`) filled from the item (`005f07f0`) and added to this one's list
/// (`005f0900`).
pub fn creature_sounds_copy(e: &mut Engine, this: Ptr<CreatureSounds>, other: u32) {
    typed_call!(FAMILY, 0x005f_0820, creature_sounds_clear_all(e, this));
    if other == 0 {
        return;
    }
    let mut kind: i8 = 0;
    while i32::from(kind) < SOUND_TYPE_COUNT {
        let mut node = typed_call!(
            FAMILY,
            0x005f_0ac0,
            creature_sounds_list(e, Ptr::new(other), i32::from(kind))
        );
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let sound = e.mem.u32(item);
            let block = e.call(ALLOCATE_BLOCK, &args![8u32]).u32();
            typed_call!(
                FAMILY,
                0x005f_07f0,
                creature_sound_copy(e, Ptr::new(block), Ptr::new(sound))
            );
            typed_call!(
                FAMILY,
                0x005f_0900,
                creature_sounds_add(e, this, Ptr::new(block), i32::from(kind))
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        kind = kind.wrapping_add(1);
    }
}

// Typed from 005f06f0
/// Whether `other` differs (`RET 4`: the other): true without one; then for each type 0 to
/// 0x15 the two lists side by side while both nodes are set and not empty: true when the items'
/// chance bytes (+4) or sounds (+0) differ; true when either walk stopped on a node that is
/// still set. False when every type matches.
pub fn creature_sounds_compare(e: &mut Engine, this: Ptr<CreatureSounds>, other: u32) -> bool {
    if other == 0 {
        return true;
    }
    let mut kind: i8 = 0;
    while i32::from(kind) < SOUND_TYPE_COUNT {
        let mut mine = typed_call!(
            FAMILY,
            0x005f_0ac0,
            creature_sounds_list(e, this, i32::from(kind))
        );
        let mut theirs = typed_call!(
            FAMILY,
            0x005f_0ac0,
            creature_sounds_list(e, Ptr::new(other), i32::from(kind))
        );
        while mine != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, mine))
            && theirs != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs))
        {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
            let my_sound = Ptr::<CreatureSound>::new(e.mem.u32(slot));
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
            let their_sound = Ptr::<CreatureSound>::new(e.mem.u32(slot));
            if e.get(my_sound, CreatureSound::i_chance)
                != e.get(their_sound, CreatureSound::i_chance)
            {
                return true;
            }
            if e.get(my_sound, CreatureSound::p_sound) != e.get(their_sound, CreatureSound::p_sound)
            {
                return true;
            }
            mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
            theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        }
        if mine != 0 || theirs != 0 {
            return true;
        }
        kind = kind.wrapping_add(1);
    }
    false
}

// Typed from 005f07f0
/// Copies a `CREATURE_SOUND` (`cdecl`: destination, source): the sound (+0) and the chance
/// byte (+4), only when both are set.
pub fn creature_sound_copy(
    e: &mut Engine,
    destination: Ptr<CreatureSound>,
    source: Ptr<CreatureSound>,
) {
    if destination.is_null() || source.is_null() {
        return;
    }
    let sound = e.get(source, CreatureSound::p_sound);
    e.set(destination, CreatureSound::p_sound, sound);
    let chance = e.get(source, CreatureSound::i_chance);
    e.set(destination, CreatureSound::i_chance, chance);
}
