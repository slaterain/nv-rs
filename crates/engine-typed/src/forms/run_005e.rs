//! The anonymous `run_` units of `fallout_shared` from `005e0830` to `005e9590` (batch forms-033):
//! the array and script-variable helpers, the body-part and idle-marker classes, the note reader
//! and writer, the `BSSimpleArray` resize helpers and the IK entry movers.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Called with `typed_call!`: the
//! leaves (the list walkers, the word getters, the flag tests), this family's own members where a
//! function calls another of the batch, and the C runtime's allocator. Called by address: every
//! function outside the typed families (the form's load and save helpers, the string members, the
//! vtable slots the game overrides) and [`super::FAMILY`]'s overridable `005e3630`, which JIP LN
//! NVSE wraps.
//!
//! **Which thread.** Main and the loaders' threads. Floats: a double goes through the x87's load
//! and store (`x87_load64`; a signalling NaN comes out quiet), and there is no float arithmetic.

use super::FAMILY;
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

/// `"*.wav"` and `"*.ogg"`, the sound picker's patterns.
const WAV_PATTERN: u32 = 0x0104_51c4;
const OGG_PATTERN: u32 = 0x0104_51bc;
/// The string copy and append (cdecl: destination, size, source).
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;
/// `FileFinder::BuildFileList` (pattern, buffer, 8, 0) and the archive's find (pattern, buffer, 8).
const FILE_FINDER_BUILD_FILE_LIST: u32 = 0x00af_e420;
const ARCHIVE_FIND: u32 = 0x00af_7400;
/// A file list's entry count (`this` in `ECX`).
const LIST_COUNT: u32 = 0x005a_e380;
/// The random index, the name hash and its redraw, the list's clear and delete.
const RANDOM_INDEX: u32 = 0x0048_7f50;
const NAME_HASH: u32 = 0x00ae_9d80;
const REDRAW_INDEX: u32 = 0x005a_00a0;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
/// `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The file-lists flag, the ten remembered name hashes, their choices and the slot.
const USE_FILE_LISTS_FLAG: u32 = 0x011a_cdf9;
const RECENT_HASHES: u32 = 0x011c_af04;
const RECENT_CHOICES: u32 = 0x011c_af2c;
const RECENT_SLOT: u32 = 0x011c_af36;
/// The three words the body part's block copies to +0x2C and +0x38.
const DEFAULT_TRIPLE: u32 = 0x011f_426c;
/// `BGSBodyPart`'s and `TESModelPSA`'s vtables (by their RTTI).
const BGS_BODY_PART_VTABLE: u32 = 0x0104_5404;
const TES_MODEL_PSA_VTABLE: u32 = 0x0104_540c;

/// The low byte of a word, as a byte store keeps it.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

// Typed from 005e3630
/// Picks a sound file for the name buffer at `path` (`char[0x104]`, written back) and answers
/// whether one was found. Without the file-lists flag: the archive's find for `path` + `"*.wav"`
/// (the found name copied back). With it: the file list of `"*.ogg"` (of `"*.wav"` when empty), a
/// random entry redrawn while it is the choice remembered for the path's name hash, the pair
/// remembered in the slot (`011caf36`), the entry's name copied back, every entry's name freed,
/// and the list cleared and deleted.
pub fn pick_sound_file(e: &mut Engine, path: Ptr) -> bool {
    e.with_stack(0x318, |e, locals| {
        let wav = locals.addr();
        let base = locals.addr() + 0x108;
        let ogg = locals.addr() + 0x210;
        e.call(STRING_COPY, &args![wav, 0x104u32, path]);
        e.call(STRING_COPY, &args![base, 0x104u32, path]);
        e.call(STRING_APPEND, &args![wav, 0x104u32, WAV_PATTERN]);
        e.call(STRING_COPY, &args![ogg, 0x104u32, path]);
        e.call(STRING_APPEND, &args![ogg, 0x104u32, OGG_PATTERN]);
        if typed_call!(FAMILY, 0x005e_39a0, use_file_lists(e)) == 0 {
            let found = e.call(ARCHIVE_FIND, &args![wav, base, 8u32]).u8();
            if found != 0 {
                e.call(STRING_COPY, &args![path, 0x104u32, base]);
            }
            return found != 0;
        }
        let mut list = e
            .call(FILE_FINDER_BUILD_FILE_LIST, &args![ogg, base, 8u32, 0u32])
            .u32();
        if list == 0 {
            list = e
                .call(FILE_FINDER_BUILD_FILE_LIST, &args![wav, base, 8u32, 0u32])
                .u32();
        }
        if list == 0 {
            return false;
        }
        let count = e.call(LIST_COUNT, &args![list]).u32();
        if count == 0 {
            e.call(LIST_DELETE, &args![list, 1u32]);
            return false;
        }
        let mut choice = e.call(RANDOM_INDEX, &args![]).u32() % count;
        if count > 1 {
            let hash = e.call(NAME_HASH, &args![path]).u32();
            let mut index = 0u32;
            while index < 10 {
                if e.mem
                    .u32(RECENT_HASHES.wrapping_add(4u32.wrapping_mul(index)))
                    == hash
                {
                    let remembered = i32::from(e.mem.i8(RECENT_CHOICES + index)) as u32;
                    while choice == remembered {
                        choice = e.call(REDRAW_INDEX, &args![count]).u32();
                    }
                    break;
                }
                index += 1;
            }
            let slot = i32::from(e.mem.i8(RECENT_SLOT));
            let at = RECENT_HASHES.wrapping_add(slot.wrapping_mul(4) as u32);
            e.mem.set_u32(at, hash);
            e.mem
                .set_u8(RECENT_CHOICES.wrapping_add(slot as u32), low_byte(choice));
            let slot = i32::from(e.mem.i8(RECENT_SLOT));
            e.mem.set_u8(RECENT_SLOT, low_byte((slot % 10) as u32));
        }
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) != 0 {
                if choice == 0 {
                    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let name = e.mem.u32(item);
                    e.call(STRING_COPY, &args![path, 0x104u32, name]);
                }
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let name = e.mem.u32(item);
                e.call(OPERATOR_DELETE, &args![name]);
            }
            choice = choice.wrapping_sub(1);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        e.call(LIST_CLEAR, &args![list]);
        e.call(LIST_DELETE, &args![list, 1u32]);
        true
    })
}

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
