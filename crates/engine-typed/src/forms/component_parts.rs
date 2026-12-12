//! The form components' units after `TESForm`'s (`run_00488f10` to `run_0048ef40`), each as the
//! exe does it: `TESModel` and its counted word array, `TESModelList`, `TESModelTextureSwap`,
//! `TESProduceForm`, `TESRaceForm`, `TESReactionForm`, `TESScriptableForm`, the string component
//! of `0048ce80`, `TESSpellList`, `TESTexture` and its texture paths, `TESValueForm`,
//! `TESWeightForm`, the float getter `0048ee50` and `AnimSequenceBase`'s constructor (each class
//! from its vtable's RTTI name), and the leveled list's revert step the linker placed among them.
//!
//! A component starts with its vtable. `TESModel`: the model path (`BSStringT`, +4) and a counted
//! word array (+0xc: a count byte, then the words' block at +0x10). `TESModelTextureSwap` is a
//! `TESModel` with a list at +0x18. `TESModelList`, `TESSpellList`: two list heads at +4 and +0xc.
//! `TESReactionForm`: a list head at +4. `TESRaceForm`: the race at +4. `TESScriptableForm`: the
//! script (+4) and its initialised byte (+8). `TESTexture`: the texture name (`BSStringT`, +4).
//! `TESWeightForm`: the weight (+4).
//!
//! **Native.** The one-line bodies the exe calls are done in place, each the body it holds
//! (checked in the exe): the base component's constructor (`00402d30`, whose vtable the class's
//! own replaces at once) and the empty list head's (`0096a2d0`, both words zeroed); the base
//! destructor (`00483710`, the dispatch family's empty body) is left out. A save buffer's change
//! flags (`00428110`, `0042ce30`) and their test (`004280f0`) are the extra data family's typed
//! calls with the exe's stack local; the shared `InitializeDataComponent` body `008c6060` (the word
//! at +4 cleared) is the AI family's typed call; the list nodes' and strings' one-word bodies are the leaves'
//! typed calls; `TESForm`'s chunk writers and form lookup ([`tesform`]) and this module's own
//! functions are typed calls, and so is the C runtime's `memcpy` wrapper (`00401460`). What stays
//! a call by address: the allocator and its free, `strcpy_s`, `strrchr`, the RTTI cast, the strings' constructor, destructor, text setter, text and
//! length, the lists' removal and destructor, the components' `InitializeDataComponent` and
//! `ClearDataComponent` bodies, the counted array's release, `TESModel`'s destructor body, the
//! leveled list's removal of its script-added entries, the biped icon path and the save buffers'
//! write and read. JIP LN NVSE's seam at `0048e761` (G83, the biped icon path) stays at its call.
//!
//! The one float, `0048ee50`'s, is only loaded: the exe's `FLD`, which quiets a signalling NaN.

use super::{component_members, leveled_list};
use super::{tesform, FAMILY};
use crate::{ai, crt, extra_data};
use crate::{draw_f, scene};
use engine_core::extend::jip_patches;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ptr};

/// `BSStringT`'s constructor, destructor, text setter (text, length), length and text.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_TEXT: u32 = 0x0040_8da0;
/// `strcpy_s` (cdecl: destination, size, source) and `strrchr` (cdecl: text, character).
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_FIND_LAST: u32 = 0x0040_ab30;
/// `__RTDynamicCast` (cdecl: object, vftable delta, source type, target type, is-reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_TEXTURE: u32 = 0x0118_3218;
/// A simple list's destructor and the removal of its head and of the item after a node.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE_AFTER: u32 = 0x0090_5330;
/// The save buffer's write (data, size, flag) and the load buffer's read (data, size).
const SAVE_BUFFER_WRITE: u32 = 0x0086_5e50;
const LOAD_BUFFER_READ: u32 = 0x0086_4980;

/// `BaseFormComponent`'s vtable, which its constructor (`00402d30`) stores.
const MODEL_VTABLE: u32 = 0x0101_cf44;
const MODEL_LIST_VTABLE: u32 = 0x0101_d0d4;
const TEXTURE_SWAP_VTABLE: u32 = 0x0101_d124;
const PRODUCE_FORM_VTABLE: u32 = 0x0101_d2a4;
const RACE_FORM_VTABLE: u32 = 0x0101_d398;
const REACTION_FORM_VTABLE: u32 = 0x0101_d46c;
const SCRIPTABLE_FORM_VTABLE: u32 = 0x0101_d518;
const SPELL_LIST_VTABLE: u32 = 0x0101_d628;
const TEXTURE_VTABLE: u32 = 0x0101_d7c4;
const VALUE_FORM_VTABLE: u32 = 0x0101_d81c;
const WEIGHT_FORM_VTABLE: u32 = 0x0101_d874;
const ANIM_SEQUENCE_BASE_VTABLE: u32 = 0x0101_d8e8;

/// The classes' `InitializeDataComponent` and `ClearDataComponent` bodies.
const MODEL_INITIALIZE: u32 = 0x0048_9040;
const MODEL_LIST_CLEAR: u32 = 0x0048_9b40;
const TEXTURE_SWAP_INITIALIZE: u32 = 0x0048_a470;
const PRODUCE_FORM_INITIALIZE: u32 = 0x0048_b590;
const REACTION_FORM_INITIALIZE: u32 = 0x0048_bad0;
const REACTION_FORM_CLEAR: u32 = 0x0048_baf0;
const SPELL_LIST_CLEAR: u32 = 0x0048_d0d0;
const WEIGHT_FORM_INITIALIZE: u32 = 0x0091_0b10;
/// `TESModel`'s destructor body and the counted word array's release.
const MODEL_DESTRUCT: u32 = 0x0048_9070;
const COUNTED_WORDS_RELEASE: u32 = 0x0048_9620;
/// The leveled list's removal of its script-added entries.
/// The biped model form's icon path (cdecl: form, which).
const BIPED_ICON_PATH: u32 = 0x0048_0ef0;
/// JIP LN NVSE's G83 seam at the call of [`BIPED_ICON_PATH`].
const BIPED_ICON_PATH_SITE: u32 = 0x0048_e761;

/// The list heads, the string, the counted array and the other fields named in the module comment.
const MODEL_PATH: u32 = 4;
const MODEL_WORDS: u32 = 0xc;
const COUNTED_BLOCK: u32 = 4;
const TEXTURE_SWAP_LIST: u32 = 0x18;
const FIRST_LIST: u32 = 4;
const SECOND_LIST: u32 = 0xc;
const RACE: u32 = 4;
const SCRIPT: u32 = 4;
const SCRIPT_INITIALIZED: u32 = 8;
const STRING_PART: u32 = 4;
const WEIGHT: u32 = 4;
const WEIGHT_SIZE: u32 = 4;
/// `0048ee50`'s float.
const FLOAT_B8: u32 = 0xb8;
/// A pointer array's count and its block of element pointers.
const ARRAY_COUNT: u32 = 0;
const ARRAY_BLOCK: u32 = 4;
const WORD_SIZE: u32 = 4;

/// The change flags: the leveled list's script-added entries, the form list's and the weight.
const CHANGE_LEVELED_ADDED: u32 = 0x8000_0000;
const CHANGE_LIST: u32 = 4;
const CHANGE_WEIGHT: u32 = 2;
/// The chunks `RNAM` and `FNAM`.
const CHUNK_RNAM: u32 = 0x4d41_4e52;
const CHUNK_FNAM: u32 = 0x4d41_4e46;
/// The scalar deleting destructors' flag that frees the object.
const DELETE_FLAG: u32 = 1;

/// The texture paths' buffers (`MAX_PATH`), the extension's separator, the suffixes `"_n.dds"` and
/// `"_sk.dds"`, the folder `"Textures\"` and the empty string.
const PATH_SIZE: u32 = 0x104;
const EXTENSION_DOT: u32 = b'.' as u32;
const NORMAL_MAP_SUFFIX: u32 = 0x0101_d7ec;
const SKIN_MAP_SUFFIX: u32 = 0x0101_d7f4;
const TEXTURES_FOLDER: u32 = 0x0101_d7fc;
const EMPTY_STRING: u32 = 0x0101_1584;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// An empty list head's constructor (`0096a2d0`) in place.
fn construct_list(e: &mut Engine, list: u32) {
    e.mem.set_u32(list, 0);
    e.mem.set_u32(at(list, 4), 0);
}

/// Whether a save buffer's change flags (`00428110`, its save kind, stored in the exe's local) have
/// any of `mask` (`004280f0`).
fn save_kind_has(e: &mut Engine, buffer: u32, mask: u32) -> bool {
    e.with_stack(4, |e, out| {
        let kind = typed_call!(
            extra_data::FAMILY,
            0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer, out.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, kind, mask)
        )
    })
}

// Typed from 00488f10
/// The leveled list's revert step (`thiscall`, `RET 4`, the load buffer): with the buffer's flags
/// (`0042ce30`, through the exe's local) holding the script-added entries' flag, those entries are
/// taken out.
pub fn leveled_list_revert(e: &mut Engine, this: u32, buffer: u32) {
    let added = e.with_stack(4, |e, out| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_ce30,
            extra_data::classes::buffer_flags_to(e, buffer, out.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, flags, CHANGE_LEVELED_ADDED)
        )
    });
    if added {
        typed_call!(
            FAMILY,
            0x0048_7980,
            leveled_list::remove_script_added(e, this)
        );
    }
}

// Typed from 00488f50
/// `TESModel`'s constructor: the base, its vtable, the path, the counted word array and
/// `InitializeDataComponent`. Returns `this`.
pub fn model_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, MODEL_VTABLE);
    e.call(STRING_CONSTRUCT, &args![at(this, MODEL_PATH)]);
    typed_call!(
        FAMILY,
        0x0048_8fd0,
        counted_words_construct(e, at(this, MODEL_WORDS))
    );
    e.call(MODEL_INITIALIZE, &args![this]);
    this
}

// Typed from 00488fd0
/// The counted word array's constructor: no count and no block. Returns `this`.
pub fn counted_words_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u8(this, 0);
    e.mem.set_u32(at(this, COUNTED_BLOCK), 0);
    this
}

// Typed from 00488ff0
/// The counted word array's destructor: its release (`00489620`), whose `AL` it answers.
pub fn counted_words_destruct(e: &mut Engine, this: u32) -> bool {
    e.call(COUNTED_WORDS_RELEASE, &args![this]).bool()
}

// Typed from 00489010
/// `TESModel`'s scalar deleting destructor (`thiscall`, `RET 4`): its destructor body, then the
/// object freed when `flags` has bit 0. Returns `this`.
pub fn model_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(MODEL_DESTRUCT, &args![this]);
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 004899f0
/// The counted word array's copy of `other` (`thiscall`, `RET 4`): released, then a new block of
/// the count's words (the size all ones when the multiply overflows, as the exe's checked `new[]`
/// does) filled from `other`'s.
pub fn counted_words_copy(e: &mut Engine, this: u32, other: u32) {
    e.call(COUNTED_WORDS_RELEASE, &args![this]);
    let count = e.mem.u8(other);
    e.mem.set_u8(this, count);
    let (bytes, overflow) = u32::from(e.mem.u8(this)).overflowing_mul(WORD_SIZE);
    let size = if overflow { u32::MAX } else { bytes };
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr();
    e.mem.set_u32(at(this, COUNTED_BLOCK), block);
    let length = u32::from(e.mem.u8(this)) * WORD_SIZE;
    let source = e.mem.u32(at(other, COUNTED_BLOCK));
    let destination = e.mem.u32(at(this, COUNTED_BLOCK));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(destination), Ptr::new(source), length)
    );
}

// Typed from 00489a60
/// `TESModelList`'s constructor: the base, its vtable and its two empty lists. Returns `this`.
pub fn model_list_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, MODEL_LIST_VTABLE);
    construct_list(e, at(this, FIRST_LIST));
    construct_list(e, at(this, SECOND_LIST));
    this
}

// Typed from 00489ae0
/// `TESModelList`'s destructor: its vtable, `ClearDataComponent`, then the list at +4's destructor.
pub fn model_list_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, MODEL_LIST_VTABLE);
    e.call(MODEL_LIST_CLEAR, &args![this]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, FIRST_LIST)))
    );
}

// Typed from 0048a010
/// A pointer array's clear (`ECX`, no stack word): with a block, each non-null element's counted
/// word array deleted (`0048a0a0`, flag 1) and the block freed; the count cleared in any case. The
/// count and the block are read again on every step, as the exe reads them.
pub fn pointer_array_clear(e: &mut Engine, this: u32) {
    if e.mem.u32(at(this, ARRAY_BLOCK)) != 0 {
        let mut index = 0u32;
        while index < e.mem.u32(at(this, ARRAY_COUNT)) {
            let block = e.mem.u32(at(this, ARRAY_BLOCK));
            let element = e.mem.u32(at(block, index.wrapping_mul(WORD_SIZE)));
            if element != 0 {
                typed_call!(
                    FAMILY,
                    0x0048_a0a0,
                    counted_words_delete(e, element, DELETE_FLAG)
                );
            }
            index = index.wrapping_add(1);
        }
        let block = e.mem.u32(at(this, ARRAY_BLOCK));
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(block))
        );
        e.mem.set_u32(at(this, ARRAY_BLOCK), 0);
    }
    e.mem.set_u32(at(this, ARRAY_COUNT), 0);
}

// Typed from 0048a0a0
/// The counted word array's scalar deleting destructor (`thiscall`, `RET 4`): its destructor, then
/// the object freed when `flags` has bit 0. Returns `this`.
pub fn counted_words_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_8ff0, counted_words_destruct(e, this));
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 0048a3d0
/// `TESModelTextureSwap`'s constructor: the `TESModel` base, its vtable, its empty list and
/// `InitializeDataComponent`. Returns `this`.
pub fn texture_swap_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_8f50, model_construct(e, this));
    e.mem.set_u32(this, TEXTURE_SWAP_VTABLE);
    construct_list(e, at(this, TEXTURE_SWAP_LIST));
    e.call(TEXTURE_SWAP_INITIALIZE, &args![this]);
    this
}

// Typed from 0048b560
/// `TESProduceForm`'s constructor: the base, its vtable and `InitializeDataComponent`. Returns
/// `this`.
pub fn produce_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, PRODUCE_FORM_VTABLE);
    e.call(PRODUCE_FORM_INITIALIZE, &args![this]);
    this
}

// Typed from 0048b800
/// `TESRaceForm`'s constructor: the base, its vtable and `InitializeDataComponent` (`008c6060`, the
/// shared body that clears the word at +4). Returns `this`.
pub fn race_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, RACE_FORM_VTABLE);
    typed_call!(
        ai::FAMILY,
        0x008c_6060,
        ai::actor_package::null_instance_data(e, Ptr::new(this))
    );
    this
}

// Typed from 0048b830
/// `TESRaceForm`'s record save: with a race, its form id as chunk `RNAM`.
pub fn race_form_save(e: &mut Engine, this: u32) {
    let race = e.mem.u32(at(this, RACE));
    if race != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, race));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_RNAM, id)
        );
    }
}

// Typed from 0048ba00
/// `TESReactionForm`'s constructor: the base, its vtable, its empty list and
/// `InitializeDataComponent`. Returns `this`.
pub fn reaction_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, REACTION_FORM_VTABLE);
    construct_list(e, at(this, FIRST_LIST));
    e.call(REACTION_FORM_INITIALIZE, &args![this]);
    this
}

// Typed from 0048ba70
/// `TESReactionForm`'s destructor: its vtable, `ClearDataComponent`, then its list's destructor.
pub fn reaction_form_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, REACTION_FORM_VTABLE);
    e.call(REACTION_FORM_CLEAR, &args![this]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, FIRST_LIST)))
    );
}

// Typed from 0048cb40
/// A form list's resolve after a load (`thiscall`, `RET 4`, the load buffer), with the buffer's
/// change flag 4: each item's form id replaced by its form; an empty item, or one whose form is not
/// found (the item freed), unlinked after the previous node (the walk going on from that node's
/// next) or, at the head, by the head's removal (the walk staying on the node). The walk ends at a
/// null or empty node.
pub fn resolve_form_list(e: &mut Engine, this: u32, buffer: u32) {
    if !save_kind_has(e, buffer, CHANGE_LIST) {
        return;
    }
    let mut node = at(this, FIRST_LIST);
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_at);
        let remove = if item == 0 {
            true
        } else {
            let id = e.mem.u32(item);
            let form = if id != 0 {
                typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
            } else {
                0
            };
            e.mem.set_u32(item, form);
            if e.mem.u32(item) == 0 {
                typed_call!(
                    draw_f::FAMILY,
                    0x0040_1030,
                    draw_f::memory::operator_delete(e, Ptr::new(item))
                );
                true
            } else {
                false
            }
        };
        if !remove {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else if previous != 0 {
            let item_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.call(LIST_REMOVE_AFTER, &args![previous, item_at]);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
        } else {
            e.call(LIST_REMOVE_HEAD, &args![node]);
        }
    }
}

// Typed from 0048cc50
/// `TESScriptableForm`'s constructor: the base, its vtable and `InitializeDataComponent`. Returns
/// `this`.
pub fn scriptable_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, SCRIPTABLE_FORM_VTABLE);
    typed_call!(FAMILY, 0x0048_cc80, scriptable_form_initialize(e, this));
    this
}

// Typed from 0048cc80
/// `TESScriptableForm::InitializeDataComponent` (its vtable's slot 0): no script, not initialised.
pub fn scriptable_form_initialize(e: &mut Engine, this: u32) {
    e.mem.set_u32(at(this, SCRIPT), 0);
    e.mem.set_u8(at(this, SCRIPT_INITIALIZED), 0);
}

// Typed from 0048ce80
/// A string component's clear (`ECX`, no stack word): the string at +4 set to no text.
pub fn string_part_clear(e: &mut Engine, this: u32) {
    e.call(STRING_SET, &args![at(this, STRING_PART), 0u32, 0u32]);
}

// Typed from 0048cea0
/// A string component's record save: with a length (`0048cee0`, asked twice), its text and the
/// length plus one as chunk `FNAM`.
pub fn string_part_save(e: &mut Engine, this: u32) {
    if typed_call!(FAMILY, 0x0048_cee0, string_part_length(e, this)) == 0 {
        return;
    }
    let size = typed_call!(FAMILY, 0x0048_cee0, string_part_length(e, this)).wrapping_add(1);
    let text = e.call(STRING_TEXT, &args![this]).u32();
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, CHUNK_FNAM, text, size)
    );
}

// Typed from 0048cee0
/// A string component's length: the string at +4's (`004048e0`, its `EAX` passed on).
pub fn string_part_length(e: &mut Engine, this: u32) -> u32 {
    e.call(STRING_LENGTH, &args![at(this, STRING_PART)]).u32()
}

// Typed from 0048cfe0
/// `TESSpellList`'s constructor: the base, its vtable and its two empty lists. Returns `this`.
pub fn spell_list_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, SPELL_LIST_VTABLE);
    construct_list(e, at(this, FIRST_LIST));
    construct_list(e, at(this, SECOND_LIST));
    this
}

// Typed from 0048d060
/// `TESSpellList`'s destructor: its vtable, `ClearDataComponent`, then the lists at +0xc and +4's
/// destructors.
pub fn spell_list_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, SPELL_LIST_VTABLE);
    e.call(SPELL_LIST_CLEAR, &args![this]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, SECOND_LIST)))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(at(this, FIRST_LIST)))
    );
}

// Typed from 0048e270
/// `TESTexture`'s constructor: the base, its vtable, the name's string and
/// `InitializeDataComponent`. Returns `this`.
pub fn texture_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, TEXTURE_VTABLE);
    e.call(STRING_CONSTRUCT, &args![at(this, STRING_PART)]);
    typed_call!(FAMILY, 0x0048_e340, texture_initialize(e, this));
    this
}

// Typed from 0048e2e0
/// `TESTexture`'s destructor: its vtable, then the name's string destructor.
pub fn texture_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, TEXTURE_VTABLE);
    e.call(STRING_DESTRUCT, &args![at(this, STRING_PART)]);
}

// Typed from 0048e340
/// `TESTexture::InitializeDataComponent` (its vtable's slot 0): a name with text set to none.
pub fn texture_initialize(e: &mut Engine, this: u32) {
    let name = at(this, STRING_PART);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name)) != 0 {
        e.call(STRING_SET, &args![name, 0u32, 0u32]);
    }
}

/// `source` copied into `destination` (`MAX_PATH` bytes) with everything from its last `.` replaced
/// by `suffix`.
fn replace_extension(e: &mut Engine, source: u32, destination: u32, suffix: u32) {
    e.call(STRING_COPY, &args![destination, PATH_SIZE, source]);
    let dot = e
        .call(STRING_FIND_LAST, &args![destination, EXTENSION_DOT])
        .u32();
    if dot != 0 {
        let used = dot.wrapping_sub(destination);
        e.call(
            STRING_COPY,
            &args![dot, PATH_SIZE.wrapping_sub(used), suffix],
        );
    }
}

// Typed from 0048e660
/// A texture path's normal map (cdecl: source, destination): its extension made `"_n.dds"`.
pub fn normal_map_path(e: &mut Engine, source: u32, destination: u32) {
    replace_extension(e, source, destination, NORMAL_MAP_SUFFIX);
}

// Typed from 0048e6c0
/// A texture path's skin map (cdecl: source, destination): its extension made `"_sk.dds"`.
pub fn skin_map_path(e: &mut Engine, source: u32, destination: u32) {
    replace_extension(e, source, destination, SKIN_MAP_SUFFIX);
}

// Typed from 0048e720
/// `TESTexture`'s default folder (its vtable's slot 6): `"Textures\"`.
pub fn textures_folder(_e: &mut Engine, _this: u32) -> u32 {
    TEXTURES_FOLDER
}

// Typed from 0048e730
/// A form's texture path (cdecl: form, which): the name of the `TESTexture` the form is, or else
/// the biped icon path, or the empty string when that is null.
pub fn form_texture_path(e: &mut Engine, form: u32, which: u32) -> u32 {
    let texture = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_TEXTURE, 0u32],
        )
        .u32();
    if texture != 0 {
        return e.call(STRING_TEXT, &args![texture]).u32();
    }
    let seam = if e.jip_patches() & jip_patches::FIXES != 0 {
        e.site(BIPED_ICON_PATH_SITE, &[form, which])
    } else {
        None
    };
    let path = match seam {
        Some(path) => path,
        None => e.call(BIPED_ICON_PATH, &args![form, which]).u32(),
    };
    if path != 0 {
        path
    } else {
        EMPTY_STRING
    }
}

// Typed from 0048e7a0
/// `TESValueForm`'s constructor: the base, its vtable and `InitializeDataComponent` (`008c6060`, the
/// shared body that clears the word at +4). Returns `this`.
pub fn value_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, VALUE_FORM_VTABLE);
    typed_call!(
        ai::FAMILY,
        0x008c_6060,
        ai::actor_package::null_instance_data(e, Ptr::new(this))
    );
    this
}

// Typed from 0048e7d0
/// `TESValueForm`'s destructor: its vtable.
pub fn value_form_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, VALUE_FORM_VTABLE);
}

// Typed from 0048ea40
/// `TESWeightForm`'s save game (`thiscall`, `RET 4`, the save buffer): with the buffer's change
/// flag 2, the weight written.
pub fn weight_form_save_game(e: &mut Engine, this: u32, buffer: u32) {
    if save_kind_has(e, buffer, CHANGE_WEIGHT) {
        e.call(
            SAVE_BUFFER_WRITE,
            &args![buffer, at(this, WEIGHT), WEIGHT_SIZE, 0u32],
        );
    }
}

// Typed from 0048ea80
/// `TESWeightForm`'s load game (`thiscall`, `RET 4`, the load buffer): with the buffer's change
/// flag 2, the weight read.
pub fn weight_form_load_game(e: &mut Engine, this: u32, buffer: u32) {
    if save_kind_has(e, buffer, CHANGE_WEIGHT) {
        e.call(
            LOAD_BUFFER_READ,
            &args![buffer, at(this, WEIGHT), WEIGHT_SIZE],
        );
    }
}

// Typed from 0048eac0
/// `TESWeightForm`'s constructor: the base, its vtable and `InitializeDataComponent`. Returns
/// `this`.
pub fn weight_form_construct(e: &mut Engine, this: u32) -> u32 {
    component_members::construct(e, this, WEIGHT_FORM_VTABLE);
    e.call(WEIGHT_FORM_INITIALIZE, &args![this]);
    this
}

// Typed from 0048eaf0
/// `TESWeightForm`'s destructor: its vtable.
pub fn weight_form_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, WEIGHT_FORM_VTABLE);
}

// Typed from 0048ee50
/// The float at +0xb8, as `FLD` loads it (`ECX`, no stack word).
pub fn float_at_b8(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at(this, FLOAT_B8))))
}

// Typed from 0048ef40
/// `AnimSequenceBase`'s constructor: its vtable. Returns `this`.
pub fn anim_sequence_base_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, ANIM_SEQUENCE_BASE_VTABLE);
    this
}
