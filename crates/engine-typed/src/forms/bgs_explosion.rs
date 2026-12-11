//! `BGSExplosion`'s functions (the Xbox PDB's `bgsexplosion` source unit), each as the exe does
//! it.
//!
//! The form header, flag and chunk calls are `TESForm`'s typed calls, the form id getter is
//! the leaves family's, and the explosion's own helpers (`004fad20` to `004fb7a0`) are this
//! family's; every other callee (the components' constructors, loaders and savers, the file
//! readers, the cast, the model loader and the C runtime) is a call by address.
//!
//! No floats in the code: `Clone3D` passes the scale 1.0 as its bits.

use super::{tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// Component bases and the data block in the explosion (0xA8 bytes).
const FULL_NAME: u32 = 0x30;
const MODEL: u32 = 0x3c;
const ENCHANTABLE: u32 = 0x54;
const PRELOADABLE: u32 = 0x64;
const IMAGE_SPACE_MODIFIABLE: u32 = 0x68;
const IMPACT_PLACED_OBJECT: u32 = 0x70;
const DATA: u32 = 0x74;
const DATA_SIZE: u32 = 0x34;
/// The `BGSExplosionData` fields used: `iFlags` (+0x14), `eSoundLevel` (+0x30).
const DATA_FLAGS_OFFSET: u32 = 0x14;
const DATA_SOUND_LEVEL_OFFSET: u32 = 0x30;

/// The six vtables the destructor puts back.
const VTABLE: u32 = 0x0102_4a94;
const FULL_NAME_VTABLE: u32 = 0x0102_4a80;
const MODEL_VTABLE: u32 = 0x0102_4a5c;
const ENCHANTABLE_VTABLE: u32 = 0x0102_4a44;
const PRELOADABLE_VTABLE: u32 = 0x0102_4a2c;
const IMAGE_SPACE_MODIFIABLE_VTABLE: u32 = 0x0102_4a18;

/// The form type byte of an explosion record (0x51).
const FORM_TYPE_EXPLOSION: u32 = 0x51;

const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_ENAM: u32 = 0x4d41_4e45;
const CHUNK_EITM: u32 = 0x4d54_4945;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_EAMT: u32 = 0x544d_4145;
const CHUNK_MNAM: u32 = 0x4d41_4e4d;
const CHUNK_INAM: u32 = 0x4d41_4e49;

/// The model loader and the form whose model every explosion queues.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const SHARED_MODEL_FORM: u32 = 0x011c_a284;
/// The messages the loaders print.
const MESSAGE_NO_IMPACT_DATA_SET: u32 = 0x0102_4c70;
const MESSAGE_NO_IMPACT_PLACED_OBJECT: u32 = 0x0102_4c18;
/// The three settings `GetSoundLevelValue` reads.
const SOUND_LEVEL_0_SETTING: u32 = 0x011c_dde0;
const SOUND_LEVEL_1_SETTING: u32 = 0x011c_d538;
const SOUND_LEVEL_2_SETTING: u32 = 0x011c_d3b4;

/// Type descriptors: `TESForm`, `TESObjectLIGH`, `TESSound`, `BGSImpactDataSet`,
/// `TESBoundObject` and `BGSExplosion`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_LIGH: u32 = 0x0118_3938;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_BGS_IMPACT_DATA_SET: u32 = 0x0118_62dc;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_BGS_EXPLOSION: u32 = 0x0118_620c;

/// The release the deleting destructor calls.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// Destructor bodies of the model, the full name and the bound object.
const MODEL_DESTRUCTOR: u32 = 0x0048_9070;
const FULL_NAME_DESTRUCTOR: u32 = 0x0059_1300;
const BOUND_OBJECT_DESTRUCTOR: u32 = 0x0050_e9f0;
/// Writes the data block's defaults and swaps its byte order.
const DATA_DEFAULTS: u32 = 0x004f_aa20;
const DATA_ENDIAN: u32 = 0x004f_aaa0;
/// Shared accessors: the words at +0x84, +0x94, +0x90 and +0x70, and the setters of +0x80,
/// +0x94 and +0x70.
const GET_SOUND1: u32 = 0x004f_d3c0;
const GET_SOUND2: u32 = 0x0091_85e0;
const GET_IMPACT_DATA_SET: u32 = 0x0051_6bf0;
const GET_IMPACT_PLACED_OBJECT: u32 = 0x004f_d380;
const SET_LIGHT: u32 = 0x008a_c890;
const SET_SOUND2: u32 = 0x004f_ebf0;
const SET_IMPACT_PLACED_OBJECT: u32 = 0x0057_bd60;
/// The form flag 8's test and setter.
const FORM_FLAG_8_TEST: u32 = 0x0040_13e0;
/// `__RTDynamicCast`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The message function.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The image space modifiable and enchantable components' `InitItem`.
const IMAGE_SPACE_MODIFIABLE_INIT_ITEM: u32 = 0x0048_7490;
const ENCHANTABLE_INIT_ITEM: u32 = 0x0048_3210;
/// Stores a word at +4 of the object (the enchantment, the image space modifier).
const SET_WORD_4: u32 = 0x006e_cd40;
/// Stores a 16-bit value at +8 of the enchantable form.
const ENCHANTABLE_SET_AMOUNT: u32 = 0x0048_3170;
/// `TESForm::LoadData` and `__SaveData`.
const FORM_LOAD_DATA: u32 = 0x0048_61f0;
const FORM_SAVE_DATA: u32 = 0x0048_5e20;
/// The save-side byte-swap switch.
const SWAP_ON_SAVE: u32 = 0x0040_1500;
/// The components' savers.
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const MODEL_SAVE: u32 = 0x0048_91d0;
const ENCHANTABLE_SAVE: u32 = 0x0047_bd70;
const IMAGE_SPACE_MODIFIABLE_SAVE: u32 = 0x0048_7450;
/// The full name loader.
const FULL_NAME_LOAD: u32 = 0x0048_7050;
/// `TESModel::LoadModelChunk`.
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// The file's form type, chunk, next chunk, chunk bytes, chunk word, chunk short, chunk size
/// and byte-swap test.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_GET_CHUNK_BYTES: u32 = 0x0047_2890;
const FILE_GET_CHUNK_WORD: u32 = 0x0047_27f0;
const FILE_GET_CHUNK_SHORT: u32 = 0x0047_2840;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_SWAPS: u32 = 0x0040_1680;
/// `TESForm::CopyAllComponents` and `CompareAllComponents`.
const FORM_COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const FORM_COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
/// `memcpy` and `memcmp`.
const MEMCPY: u32 = 0x0040_1460;
const MEMCMP: u32 = 0x00ec_4835;
/// The length of a model's path.
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
/// `TES::GetLODMult`.
const FORM_LOD_MULT: u32 = 0x0045_c6b0;
/// Queues a model for loading.
const QUEUE_MODEL: u32 = 0x0044_3d30;
/// `ModelLoader::LoadFile`.
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
/// The impact data set's material index and its entry.
const IMPACT_INDEX_FOR_MATERIAL: u32 = 0x0058_e8f0;
const IMPACT_DATA_SET_GET: u32 = 0x0058_e9d0;
/// Returns the setting's value address.
const SETTING_VALUE: u32 = 0x0043_d4d0;
/// The byte at +0xD9 of a reference.
const REFERENCE_BYTE_D9: u32 = 0x004f_b970;
/// `TESBoundObject::Clone3D`.
const BOUND_OBJECT_CLONE3D: u32 = 0x0050_ee50;
/// The cloning process's constructor and destructor and `NiObject::Clone`.
const CLONING_PROCESS_CONSTRUCTOR: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTRUCTOR: u32 = 0x004a_d270;
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
/// `NiCloningProcess` is 0x1C bytes on the stack of `Clone3D`.
const CLONING_PROCESS_SIZE: u32 = 0x1c;

/// Virtual slots of a form: `ClearData`, `LoadObjectBound`, the name and the editor id setter.
const FORM_CLEAR_DATA_SLOT: u32 = 0x18;
const FORM_LOAD_OBJECT_BOUND_SLOT: u32 = 0xe0;
const FORM_GET_EDITOR_ID_SLOT: u32 = 0x130;
const FORM_SET_EDITOR_ID_SLOT: u32 = 0x134;
/// `TESModel` virtual slot 0x14: the model path.
const MODEL_GET_PATH_SLOT: u32 = 0x14;
/// Slot 0x10 of a `BGSPreloadable` component.
const PRELOADABLE_QUEUE_FILES_SLOT: u32 = 0x10;

/// A component pointer, or null when the object itself is null.
fn component(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object + offset
    }
}

/// The editor id and form id of the form, as the messages print them.
fn name_and_id(e: &mut Engine, this: u32) -> (u32, u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.vcall(this, FORM_GET_EDITOR_ID_SLOT, &args![]).u32();
    (name, id)
}

/// The resolution `InitItem` does for a form id: move the id to the running load order (the
/// form's file first), look it up and cast it to `target`. Returns the moved id and the cast form.
fn resolve_form(e: &mut Engine, this: u32, id: u32, target: u32) -> (u32, u32) {
    let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this, -1));
    let id = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, slot.addr(), file)
        );
        e.mem.u32(slot.addr())
    });
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
        )
        .u32();
    (id, cast)
}

/// The form id of a form pointer, 0 for null (the game calls the getter a second time for the
/// id).
fn id_of(e: &mut Engine, this: u32, getter: u32) -> u32 {
    if e.call(getter, &args![this]).u32() != 0 {
        let form = e.call(getter, &args![this]).u32();
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        0
    }
}

// Typed from 00477950
/// `BGSExplosion::GetData` (the body tests the data block's `iFlags`): `iFlags & mask != 0` in
/// `AL`. The rest of `EAX` keeps the upper bytes of `iFlags & mask`, as the game's `SETNZ AL`
/// leaves them.
pub fn get_data(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    let data = typed_call!(FAMILY, 0x004f_adc0, data_block(e, this)).addr();
    let masked = e.mem.u32(data + DATA_FLAGS_OFFSET) & mask;
    (masked & 0xffff_ff00) | u32::from(masked != 0)
}

// Typed from 004fadc0
/// The data block (`this + 0x74`).
pub fn data_block(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(DATA))
}

// Typed from 004fb070
/// The word at +0x80 (`Data.pLight` of an explosion; other classes share the code).
pub fn word_at_80(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x80)
}

// Typed from 004fb090
/// Stores `value` at +0x84 (`Data.pSound1` of an explosion; other classes share the code).
pub fn set_word_84(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x84, value);
}

// Typed from 004fb0b0
/// Stores `value` at +0x90 (`Data.pImpactDataSet` of an explosion; other classes share the
/// code).
pub fn set_word_90(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x90, value);
}

// Typed from 004fb810
/// `BGSExplosion::GetSoundLevelValue`: the value of the setting for `Data.eSoundLevel` 0, 1 or
/// 2; 0 for any other level.
pub fn get_sound_level_value(e: &mut Engine, this: Ptr) -> u32 {
    let setting = match e.mem.u32(this.addr() + DATA + DATA_SOUND_LEVEL_OFFSET) {
        0 => SOUND_LEVEL_0_SETTING,
        1 => SOUND_LEVEL_1_SETTING,
        2 => SOUND_LEVEL_2_SETTING,
        _ => return 0,
    };
    let value = e.call(SETTING_VALUE, &args![setting]).u32();
    e.mem.u32(value)
}

// Typed from 004fb7a0
/// On an impact data set (`this`): the entry for `material`.
pub fn impact_entry(e: &mut Engine, this: Ptr, material: u32) -> u32 {
    let index = e.call(IMPACT_INDEX_FOR_MATERIAL, &args![material]).u32();
    e.call(IMPACT_DATA_SET_GET, &args![this, index]).u32()
}

// Typed from 004fb7d0
/// The impact data set's entry for `material`, or 0 when the explosion has no impact data set.
pub fn impact_entry_of_explosion(e: &mut Engine, this: Ptr, material: u32) -> u32 {
    if e.call(GET_IMPACT_DATA_SET, &args![this]).u32() == 0 {
        return 0;
    }
    let set = e.call(GET_IMPACT_DATA_SET, &args![this]).u32();
    typed_call!(
        FAMILY,
        0x004f_b7a0,
        impact_entry(e, Ptr::new(set), material)
    )
}

// Typed from 004fabf0
/// The constructor of the form `CreateFormOfType` makes for form type 0x51 (0xA8 bytes): the base
/// and component constructors by address, the vtables, the data block's constructor, form type
/// 0x51, `InitializeData` and `0041fd00` on the enchantable component with 2. Answers `this`.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0050_e820, &args![this]);
    e.call(0x0040_2d00, &args![base + FULL_NAME]);
    e.call(0x0048_8f50, &args![base + MODEL]);
    e.call(0x0048_30a0, &args![base + ENCHANTABLE]);
    e.call(0x004f_9d90, &args![base + PRELOADABLE]);
    e.call(0x0048_7420, &args![base + IMAGE_SPACE_MODIFIABLE]);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FULL_NAME, FULL_NAME_VTABLE);
    e.mem.set_u32(base + MODEL, MODEL_VTABLE);
    e.mem.set_u32(base + ENCHANTABLE, ENCHANTABLE_VTABLE);
    e.mem.set_u32(base + PRELOADABLE, PRELOADABLE_VTABLE);
    e.mem
        .set_u32(base + IMAGE_SPACE_MODIFIABLE, IMAGE_SPACE_MODIFIABLE_VTABLE);
    e.call(0x004f_aa00, &args![base + DATA]);
    e.call(0x004f_15a0, &args![this, FORM_TYPE_EXPLOSION]);
    typed_call!(FAMILY, 0x004f_ade0, initialize_data(e, this));
    e.call(0x0041_fd00, &args![base + ENCHANTABLE, 0x2u32]);
    this
}

// Typed from 004facf0
/// Scalar deleting destructor (vtable slot 0x10): runs the destructor body and, when bit 0 of
/// `flags` is set, frees the object. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_ad20, destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 004fad20
/// The destructor body: puts the six vtables back, destroys the model and the full name
/// components and runs the `TESBoundObject` destructor.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + FULL_NAME, FULL_NAME_VTABLE);
    e.mem.set_u32(object + MODEL, MODEL_VTABLE);
    e.mem.set_u32(object + ENCHANTABLE, ENCHANTABLE_VTABLE);
    e.mem.set_u32(object + PRELOADABLE, PRELOADABLE_VTABLE);
    e.mem.set_u32(
        object + IMAGE_SPACE_MODIFIABLE,
        IMAGE_SPACE_MODIFIABLE_VTABLE,
    );
    e.call(MODEL_DESTRUCTOR, &args![object + MODEL]);
    e.call(FULL_NAME_DESTRUCTOR, &args![object + FULL_NAME]);
    e.call(BOUND_OBJECT_DESTRUCTOR, &args![object]);
}

// Typed from 004fade0
/// Vtable slot 0x14 (`InitializeData`): clears the impact placed object and writes the data
/// block's defaults.
pub fn initialize_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + IMPACT_PLACED_OBJECT, 0);
    let data = typed_call!(FAMILY, 0x004f_adc0, data_block(e, this));
    e.call(DATA_DEFAULTS, &args![data]);
}

// Typed from 004fae10
/// `BGSExplosion::InitItem`, vtable slot 0x88: unless bit 3 of the form flags is set, turns the
/// form ids into forms (the id moved to the running load order with the explosion's file first,
/// then cast): the light, the two sounds, the impact data set (a miss is logged) and the impact
/// placed object (a miss is logged). Zero ids are left alone. Then initializes the image space
/// modifiable and enchantable components and marks the form initialized.
pub fn init_item(e: &mut Engine, this: Ptr) {
    if e.call(FORM_FLAG_8_TEST, &args![this]).bool() {
        return;
    }
    let light = typed_call!(FAMILY, 0x004f_b070, word_at_80(e, this));
    if light != 0 {
        let (_, form) = resolve_form(e, this.addr(), light, TYPE_TES_OBJECT_LIGH);
        e.call(SET_LIGHT, &args![this, form]);
    }
    let sound = e.call(GET_SOUND1, &args![this]).u32();
    if sound != 0 {
        let (_, form) = resolve_form(e, this.addr(), sound, TYPE_TES_SOUND);
        typed_call!(FAMILY, 0x004f_b090, set_word_84(e, this, form));
    }
    let sound = e.call(GET_SOUND2, &args![this]).u32();
    if sound != 0 {
        let (_, form) = resolve_form(e, this.addr(), sound, TYPE_TES_SOUND);
        e.call(SET_SOUND2, &args![this, form]);
    }
    let set = e.call(GET_IMPACT_DATA_SET, &args![this]).u32();
    if set != 0 {
        let (id, form) = resolve_form(e, this.addr(), set, TYPE_BGS_IMPACT_DATA_SET);
        typed_call!(FAMILY, 0x004f_b0b0, set_word_90(e, this, form));
        if e.call(GET_IMPACT_DATA_SET, &args![this]).u32() == 0 {
            let (name, form_id) = name_and_id(e, this.addr());
            e.call(
                PRINT_MESSAGE,
                &args![MESSAGE_NO_IMPACT_DATA_SET, id, name, form_id],
            );
        }
    }
    let placed = e.mem.u32(this.addr() + IMPACT_PLACED_OBJECT);
    if placed != 0 {
        let (id, form) = resolve_form(e, this.addr(), placed, TYPE_TES_BOUND_OBJECT);
        e.mem.set_u32(this.addr() + IMPACT_PLACED_OBJECT, form);
        if e.mem.u32(this.addr() + IMPACT_PLACED_OBJECT) == 0 {
            let (name, form_id) = name_and_id(e, this.addr());
            e.call(
                PRINT_MESSAGE,
                &args![MESSAGE_NO_IMPACT_PLACED_OBJECT, id, name, form_id],
            );
        }
    }
    e.call(
        IMAGE_SPACE_MODIFIABLE_INIT_ITEM,
        &args![this.addr() + IMAGE_SPACE_MODIFIABLE, this],
    );
    e.call(
        ENCHANTABLE_INIT_ITEM,
        &args![this.addr() + ENCHANTABLE, this],
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

/// A word chunk read into a zeroed local.
fn read_word(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        e.call(FILE_GET_CHUNK_WORD, &args![file, slot]);
        e.mem.u32(slot.addr())
    })
}

// Typed from 004fb0d0
/// `BGSExplosion::Load` (vtable slot 0x20): reads an explosion record (form type 0x51,
/// compared as a byte) from `file` and returns whether it did. Clears the data (slot 0x18),
/// reads the form header, clears bit 3 of the form flags and loops over the chunks: `EDID`
/// (slot 0x134), `OBND` (slot 0xE0), `FULL` (name), `MODL`/`MODT` (model), `ENAM`/`EITM` (the
/// enchantment id), `ANAM`/`EAMT` (its amount, 16 bits), `MNAM` (the image space modifier),
/// `INAM` (the impact placed object) and `DATA` (the data block, byte-swapped when the file
/// is). Unknown chunks are skipped.
///
/// The exe's stack cookie is not part of the body; the `alloca` buffer of `EDID` is a heap
/// block here.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    if e.call(FILE_GET_FORM_TYPE, &args![file]).u8() as u32 != FORM_TYPE_EXPLOSION {
        return false;
    }
    e.vcall(object, FORM_CLEAR_DATA_SLOT, &args![]);
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, object, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, object, false));
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_ENAM | CHUNK_EITM => {
                let id = read_word(e, file);
                e.call(SET_WORD_4, &args![object + ENCHANTABLE, id]);
            }
            CHUNK_MODL | CHUNK_MODT => {
                let model = component(object, MODEL);
                e.call(MODEL_LOAD_MODEL_CHUNK, &args![model, file]);
            }
            CHUNK_DATA => {
                e.call(FORM_LOAD_DATA, &args![this, file, object + DATA, DATA_SIZE]);
            }
            CHUNK_EDID => {
                // The game takes a stack buffer as large as the chunk and reads at most 0x200
                // bytes into it.
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                let buffer = e.mem.alloc(size.max(1));
                e.call(FILE_GET_CHUNK_BYTES, &args![file, buffer, 0x200u32]);
                e.vcall(object, FORM_SET_EDITOR_ID_SLOT, &args![buffer]);
                e.mem.free(buffer);
            }
            CHUNK_OBND => {
                e.vcall(object, FORM_LOAD_OBJECT_BOUND_SLOT, &args![file]);
            }
            CHUNK_FULL => {
                let name = component(object, FULL_NAME);
                e.call(FULL_NAME_LOAD, &args![name, file]);
            }
            CHUNK_ANAM | CHUNK_EAMT => {
                let amount = e.with_stack(4, |e, slot| {
                    e.mem.set_u16(slot.addr(), 0);
                    e.call(FILE_GET_CHUNK_SHORT, &args![file, slot]);
                    e.mem.u16(slot.addr())
                });
                e.call(ENCHANTABLE_SET_AMOUNT, &args![object + ENCHANTABLE, amount]);
            }
            CHUNK_MNAM => {
                let id = read_word(e, file);
                e.call(SET_WORD_4, &args![object + IMAGE_SPACE_MODIFIABLE, id]);
            }
            CHUNK_INAM => {
                let id = read_word(e, file);
                e.mem.set_u32(object + IMPACT_PLACED_OBJECT, id);
            }
            _ => {}
        }
        if chunk == CHUNK_DATA && e.call(FILE_SWAPS, &args![file]).bool() {
            e.call(DATA_ENDIAN, &args![object + DATA]);
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 004fb3b0
/// `BGSExplosion::Save` (vtable slot 0x2C): writes the record: the name, the model
/// (`MODL`/`MODT`), the enchantment, the image space modifier, the data block (with the light,
/// the two sounds and the impact data set replaced by their form ids while it is written, and
/// byte-swapped around the write when the save swaps), then the impact placed object's form id
/// (`INAM`) when there is one.
pub fn save(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, object));
    e.call(FULL_NAME_SAVE, &args![object + FULL_NAME]);
    e.call(MODEL_SAVE, &args![object + MODEL, CHUNK_MODL, CHUNK_MODT]);
    e.call(ENCHANTABLE_SAVE, &args![object + ENCHANTABLE]);
    e.call(
        IMAGE_SPACE_MODIFIABLE_SAVE,
        &args![object + IMAGE_SPACE_MODIFIABLE],
    );

    let light = typed_call!(FAMILY, 0x004f_b070, word_at_80(e, this));
    let light_id = if typed_call!(FAMILY, 0x004f_b070, word_at_80(e, this)) != 0 {
        let form = typed_call!(FAMILY, 0x004f_b070, word_at_80(e, this));
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        0
    };
    e.call(SET_LIGHT, &args![this, light_id]);
    let sound1 = e.call(GET_SOUND1, &args![this]).u32();
    let id = id_of(e, this.addr(), GET_SOUND1);
    typed_call!(FAMILY, 0x004f_b090, set_word_84(e, this, id));
    let sound2 = e.call(GET_SOUND2, &args![this]).u32();
    let id = id_of(e, this.addr(), GET_SOUND2);
    e.call(SET_SOUND2, &args![this, id]);
    let impact = e.call(GET_IMPACT_DATA_SET, &args![this]).u32();
    let id = id_of(e, this.addr(), GET_IMPACT_DATA_SET);
    typed_call!(FAMILY, 0x004f_b0b0, set_word_90(e, this, id));

    if e.call(SWAP_ON_SAVE, &args![]).bool() {
        e.call(DATA_ENDIAN, &args![object + DATA]);
    }
    e.call(FORM_SAVE_DATA, &args![this, object + DATA, DATA_SIZE]);
    if e.call(SWAP_ON_SAVE, &args![]).bool() {
        e.call(DATA_ENDIAN, &args![object + DATA]);
    }

    e.call(SET_LIGHT, &args![this, light]);
    typed_call!(FAMILY, 0x004f_b090, set_word_84(e, this, sound1));
    e.call(SET_SOUND2, &args![this, sound2]);
    typed_call!(FAMILY, 0x004f_b0b0, set_word_90(e, this, impact));

    if e.call(GET_IMPACT_PLACED_OBJECT, &args![this]).u32() != 0 {
        let placed = e.call(GET_IMPACT_PLACED_OBJECT, &args![this]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, placed));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_INAM, id)
        );
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, object));
}

/// `__RTDynamicCast` of `other` to `BGSExplosion`.
fn cast_to_explosion(e: &mut Engine, other: u32) -> Ptr {
    e.call(
        RT_DYNAMIC_CAST,
        &args![other, 0u32, TYPE_TES_FORM, TYPE_BGS_EXPLOSION, 0u32],
    )
    .ptr()
}

// Typed from 004fb5a0
/// Vtable slot 0x108 (`Copy`): when `other` is an explosion, copies its components, its data
/// block and its impact placed object.
pub fn copy(e: &mut Engine, this: Ptr, other: u32) {
    let source = cast_to_explosion(e, other);
    if source.is_null() {
        return;
    }
    e.call(FORM_COPY_ALL_COMPONENTS, &args![this, source]);
    let source_data = typed_call!(FAMILY, 0x004f_adc0, data_block(e, source));
    let data = typed_call!(FAMILY, 0x004f_adc0, data_block(e, this));
    e.call(MEMCPY, &args![data, source_data, DATA_SIZE]);
    let placed = e.call(GET_IMPACT_PLACED_OBJECT, &args![source]).u32();
    e.call(SET_IMPACT_PLACED_OBJECT, &args![this, placed]);
}

// Typed from 004fb610
/// Vtable slot 0x10C (`Compare`): true when `other` is not an explosion, or its components,
/// data block or impact placed object differ.
pub fn compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let target = cast_to_explosion(e, other);
    if target.is_null() {
        return true;
    }
    if e.call(FORM_COMPARE_ALL_COMPONENTS, &args![this, target])
        .bool()
    {
        return true;
    }
    let target_data = typed_call!(FAMILY, 0x004f_adc0, data_block(e, target));
    if e.call(MEMCMP, &args![this.addr() + DATA, target_data, DATA_SIZE])
        .i32()
        != 0
    {
        return true;
    }
    let mine = e.call(GET_IMPACT_PLACED_OBJECT, &args![this]).u32();
    let theirs = e.call(GET_IMPACT_PLACED_OBJECT, &args![target]).u32();
    mine != theirs
}

// Typed from 004fb6a0
/// The `BGSPreloadable` component's virtual slot 0x10 (`QueueFiles`): queues the explosion's
/// model when it has a path (with `0045c6b0`'s multiplier), calls the same slot of the impact
/// data set's component at +0x18 of the set (when there is a set), then queues the model at
/// +0x3C of the form in `011ca284` when there is that form and its model has a path.
pub fn queue_files(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let explosion = this.addr().wrapping_sub(PRELOADABLE);
    let model = this.addr().wrapping_sub(PRELOADABLE - MODEL);
    if e.call(MODEL_PATH_LENGTH, &args![model]).u32() != 0 {
        let model = if explosion == 0 { 0 } else { model };
        let multiplier = e.call(FORM_LOD_MULT, &args![explosion]).u32();
        let loader = e.global::<u32>(MODEL_LOADER);
        e.call(
            QUEUE_MODEL,
            &args![loader, model, first, second, multiplier, 1u32, 0u32, 0u32],
        );
    }
    // `Data.pImpactDataSet`, at +0x2C of the component.
    let set = e.mem.u32(this.addr() + 0x2c);
    if set != 0 {
        e.vcall(
            set + 0x18,
            PRELOADABLE_QUEUE_FILES_SLOT,
            &args![first, second],
        );
    }
    if e.global::<u32>(SHARED_MODEL_FORM) != 0 {
        let shared = e.global::<u32>(SHARED_MODEL_FORM);
        if e.call(MODEL_PATH_LENGTH, &args![shared + MODEL]).u32() != 0 {
            let shared = e.global::<u32>(SHARED_MODEL_FORM);
            let shared_model = component(shared, MODEL);
            let multiplier = e.call(FORM_LOD_MULT, &args![explosion]).u32();
            let loader = e.global::<u32>(MODEL_LOADER);
            e.call(
                QUEUE_MODEL,
                &args![
                    loader,
                    shared_model,
                    first,
                    second,
                    multiplier,
                    1u32,
                    0u32,
                    0u32
                ],
            );
        }
    }
}

// Typed from 004fb880
/// `BGSExplosion::Clone3D`, vtable slot 0x14C: makes the 3D model for `reference`. Unless the
/// reference's byte at +0xD9 is set, this is `TESBoundObject::Clone3D` (with `flag`).
/// Otherwise the model of the form in `011ca284` (its path, slot 0x14) is loaded through
/// `ModelLoader::LoadFile` and, when that gives an object, cloned with a fresh
/// `NiCloningProcess` (scale 1.0); null when it does not.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn clone3d(e: &mut Engine, this: Ptr, reference: u32, flag: u8) -> u32 {
    if !e.call(REFERENCE_BYTE_D9, &args![reference]).bool() {
        return e
            .call(
                BOUND_OBJECT_CLONE3D,
                &args![this, reference, u32::from(flag)],
            )
            .u32();
    }
    let shared = e.global::<u32>(SHARED_MODEL_FORM);
    let path = e.vcall(shared + MODEL, MODEL_GET_PATH_SLOT, &args![]).u32();
    let loader = e.global::<u32>(MODEL_LOADER);
    let model = e
        .call(
            MODEL_LOADER_LOAD_FILE,
            &args![loader, path, 0u32, 1u32, 0u32, 0u32, 0u32],
        )
        .u32();
    e.with_stack(CLONING_PROCESS_SIZE, |e, process| {
        e.call(
            CLONING_PROCESS_CONSTRUCTOR,
            &args![process, 1.0f32.to_bits()],
        );
        let clone = if model != 0 {
            e.call(NI_OBJECT_CLONE, &args![model, process]).u32()
        } else {
            0
        };
        e.call(CLONING_PROCESS_DESTRUCTOR, &args![process]);
        clone
    })
}
