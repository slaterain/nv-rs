//! `TESGlobal` (the unit `run_005a6150`): the constructor, the destructor and its deleting
//! destructor, the record reader and writer, the copy and compare, the editor id setter, the two
//! condition functions that read the player's lists, and the two plain member reads.
//!
//! **Native.** The constructor runs `TESForm`'s (this family's typed call), stores the vtable,
//! constructs the editor id string, sets the type to `'s'`, the value to 0.0 and the form type to
//! 6. The record functions call `TESForm`'s chunk functions (this family's typed calls), keep the
//! vtable slots and, in the reader, JIP LN NVSE's G52 seam where the translation has it. The copy
//! and compare cast with `__RTDynamicCast` by address, call `TESForm`'s component copy and
//! compare (this family's), and move the type and value through the global's getters as the exe
//! does. The condition functions walk the player's lists through the leaves, with the x87
//! arithmetic of the exe's order.
//!
//! **Which thread.** Main and the loaders' threads (the condition functions run where the game
//! runs scripts). Floats: the stepped thresholds multiply with the running thread's x87 word
//! (`x87_mul`), and the value read from a getter is stored as the float the exe stores
//! (`x87_store32`).

use super::{tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::x87::{x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESGlobal`'s vtable (stored by its constructor and its destructor).
const TES_GLOBAL_VTABLE: u32 = 0x0103_6524;
/// The player singleton `011dea3c`.
const PLAYER: u32 = 0x011d_ea3c;
/// The editor id string at +0x18, the type byte at +0x20 and the value at +0x24.
const EDITOR_ID: u32 = 0x18;
const TYPE: u32 = 0x20;
const VALUE: u32 = 0x24;
/// The form type of a global (6) and its type byte for a short (`'s'`).
const FORM_TYPE_GLOBAL: u32 = 6;
const GLOBAL_TYPE_SHORT: u8 = 0x73;
/// `BSStringT<char>`'s constructor (`004037b0`), its destructor (`004037d0`) and its set
/// (`004037f0`: text, length).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
/// `TESForm::cFormType`'s setter (`004f15a0`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The form type and chunk helpers of the record reader and writer, and the file's chunk
/// operations (its type, next chunk, chunk data, data sized, size and swapped-words byte).
const FILE_GET_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// The file's actual chunk size (+0x25C): the one-line body `00401660`, done here in place.
const FILE_CHUNK_SIZE: u32 = 0x25c;
/// JIP LN NVSE's G52 seam in the reader (a fix row): the address the translation checks.
const G52_SITE: u32 = 0x005a_64d7;
/// The player's list of [form, value] items (`004f2770`).
const PLAYER_LIST: u32 = 0x004f_2770;
/// The form data `00504e60` gives, its threshold at +0x28.
const FORM_DATA: u32 = 0x0050_4e60;
const THRESHOLD: u32 = 0x28;
/// The `double` 0.25 at `010290b0` the stepped thresholds scale by.
const STEP: u32 = 0x0102_90b0;
/// `__RTDynamicCast` (cdecl), the `TESForm` source type descriptor and the `TESGlobal` target.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TESFORM_TYPE: u32 = 0x0118_3028;
const GLOBAL_TYPE: u32 = 0x0118_3ad4;
/// The global's type byte and value getters (`00529ea0`, `00526ac0`, thiscall).
const GLOBAL_TYPE_OF: u32 = 0x0052_9ea0;
const GLOBAL_VALUE_OF: u32 = 0x0052_6ac0;

// Typed from 005a6150
/// Bit 0x2 of the word at +0x70.
pub fn flag_2(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x70) & 2
}

// Typed from 005a6260
/// The word at +0x610, the player's list.
pub fn player_list(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x610)
}

// Typed from 005a6170
/// A condition function: walks the player's list while the node's item is not null; for each item
/// whose first word is `form`'s id, the result becomes the highest `i + 1` (0 to 4) whose
/// threshold, `00504e60(form)`'s word at +0x28 times `(i + 1) * 0.25` in the exe's x87 order, the
/// item's second word as an integer reaches. False for a null form.
pub fn count_steps(e: &mut Engine, _reference: Ptr, form: Ptr, _param2: u32, result: Ptr) -> bool {
    if form.is_null() {
        return false;
    }
    let player = e.global::<u32>(PLAYER);
    let mut node = typed_call!(FAMILY, 0x005a_6260, player_list(e, Ptr::new(player)));
    while node != 0 {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(at) == 0 {
            break;
        }
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(at);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        if e.mem.u32(item) == id {
            let data = e.call(FORM_DATA, &args![form]).u32();
            let threshold = e.mem.i32(data + THRESHOLD);
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(at);
            let value = e.mem.i32(item + 4);
            e.mem.set_f64(result.addr(), 0.0);
            let step = e.global::<f64>(STEP);
            for i in 0..4i32 {
                let scaled = x87_mul(f64::from(i + 1), step);
                let limit = x87_mul(f64::from(threshold), scaled);
                if f64::from(value) >= limit {
                    e.mem.set_f64(result.addr(), f64::from(i + 1));
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    true
}

// Typed from 005a6280
/// A condition function: the result 0.0, or 1.0 when the player's list (`004f2770`) holds a form
/// with `form`'s id. The node's item is `*006815c0(node + 4)`, the next node
/// `00726070(node + 4) - 4` (none for 0); the walk stops at a null item. Always true.
pub fn find_form(e: &mut Engine, _reference: Ptr, form: Ptr, _param2: u32, result: Ptr) -> bool {
    e.mem.set_f64(result.addr(), 0.0);
    let player = e.global::<u32>(PLAYER);
    let mut node = e.call(PLAYER_LIST, &args![player]).u32();
    while node != 0 {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node + 4));
        if e.mem.u32(at) == 0 {
            break;
        }
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node + 4));
        let item = e.mem.u32(at);
        let item_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        if item_id == id {
            e.mem.set_f64(result.addr(), 1.0);
            return true;
        }
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node + 4));
        node = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
    true
}

// Typed from 005a6320
/// `TESGlobal`'s constructor: the `TESForm` base, the vtable, the editor id string, the type
/// `'s'`, the value 0.0 and the form type 6. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, TES_GLOBAL_VTABLE);
    e.call(STRING_CONSTRUCT, &args![base + EDITOR_ID]);
    e.mem.set_u8(base + TYPE, GLOBAL_TYPE_SHORT);
    e.mem.set_f32(base + VALUE, 0.0);
    e.call(SET_FORM_TYPE, &args![this, FORM_TYPE_GLOBAL]);
    this
}

// Typed from 005a63a0
/// `TESGlobal`'s vtable slot 0x134: the editor id set to `id`. True.
pub fn set_editor_id(e: &mut Engine, this: Ptr, id: Ptr) -> bool {
    e.call(STRING_SET, &args![this.addr() + EDITOR_ID, id, 0u32]);
    true
}

// Typed from 005a63c0
/// The scalar deleting destructor shape of `TESGlobal`: the destructor, then the block freed on
/// bit 0 of `flags`. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005a_63f0, destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005a63f0
/// `TESGlobal`'s destructor body: the vtable, `00483710` on the form, the editor id string's
/// destructor and `TESForm`'s destructor.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, TES_GLOBAL_VTABLE);
    e.call(0x0048_3710, &args![this]);
    e.call(STRING_DESTROY, &args![base + EDITOR_ID]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 005a6460
/// `TESGlobal`'s record writer: `StartForm`, the type byte as `FNAM`, the value (x87 loaded and
/// stored onto the stack) as `FLTV`, then `CloseForm`.
pub fn save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    let kind = e.mem.u8(base + TYPE);
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, 0x4d41_4e46, u32::from(kind))
    );
    let value = x87_quiet_bits(e.mem.u32(base + VALUE));
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, 0x5654_4c46, value)
    );
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 005a64b0
/// `TESGlobal`'s record reader (vtable slot 0x20): false unless the record is type 6. JIP LN NVSE's
/// G52 seam (a fix row) answering leaves the record unread and answers true. Otherwise `LoadForm`
/// and every chunk: `EDID` (a stack buffer of the chunk's size to slot 0x134), `OBND` (slot 0xE0),
/// `FNAM` (one byte into the type) and `FLTV` (the value). True.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(FILE_GET_TYPE, &args![file]).u32() != FORM_TYPE_GLOBAL {
        return false;
    }
    let base = this.addr();
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(G52_SITE, &[base]).is_some()
    {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    loop {
        let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            // EDID
            0x4449_4445 => {
                let size = e.mem.u32(file.addr() + FILE_CHUNK_SIZE);
                e.with_stack(size, |e, buffer| {
                    e.call(FILE_CHUNK_DATA_SIZED, &args![file, buffer, 0x200u32]);
                    e.vcall(base, 0x134, &args![buffer]);
                });
            }
            // OBND
            0x444e_424f => {
                e.vcall(base, 0xe0, &args![file]);
            }
            // FNAM
            0x4d41_4e46 => {
                e.call(FILE_CHUNK_DATA_SIZED, &args![file, base + TYPE, 1u32]);
            }
            // FLTV
            0x5654_4c46 => {
                e.call(FILE_CHUNK_DATA, &args![file, base + VALUE]);
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005a65e0
/// `TESGlobal`'s copy: nothing when the cast fails; otherwise the components copied from the
/// uncast source, then the source's type byte and value (stored as a float).
pub fn copy(e: &mut Engine, this: Ptr, source: u32) {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, TESFORM_TYPE, GLOBAL_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source)
    );
    let kind = e.call(GLOBAL_TYPE_OF, &args![other]).u8();
    e.mem.set_u8(this.addr() + TYPE, kind);
    let value = e.call(GLOBAL_VALUE_OF, &args![other]).f64();
    e.mem.set_u32(this.addr() + VALUE, x87_store32(value));
}

// Typed from 005a6640
/// `TESGlobal`'s compare: true when the cast fails, the components differ, the type bytes differ
/// or the values (as doubles; unordered counts as different) are not equal.
pub fn compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TESFORM_TYPE, GLOBAL_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), other)
    ) != 0
    {
        return true;
    }
    let mine = e.call(GLOBAL_TYPE_OF, &args![this]).u8();
    let theirs = e.call(GLOBAL_TYPE_OF, &args![other]).u8();
    if mine != theirs {
        return true;
    }
    let mine = e.call(GLOBAL_VALUE_OF, &args![this]).f64();
    let theirs = e.call(GLOBAL_VALUE_OF, &args![other]).f64();
    mine != theirs
}
