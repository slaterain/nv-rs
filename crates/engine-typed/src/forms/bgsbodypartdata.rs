//! The body part data unit of `fallout shared` (batch forms-002): `BGSBodyPartData`'s
//! constructor, destructor, data functions, `InitItem`, record reader and body part helpers, plus
//! the limb walks it shares with `BGSBodyPart`, each as the exe does it.
//!
//! `BGSBodyPartData` is 0x74 bytes on the PC: the form's vtable at +0, the `TESModel` component
//! at +0x18, the `BGSPreloadable` component at +0x30, the 15 body part pointers at +0x34 and the
//! ragdoll at +0x70.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the allocator, `memset`, the model's and form's destructors, the file's chunk
//! readers, the form lookup and cast, the logger, the data handler and the RTTI casts.
//!
//! `005e4810` (`BSDismemberSkinInstance::SetBodyPartEnabled`) is listed in `overridable.tsv`
//! (ITR overrides it), so the family guard forbids registering it: it stays a translation, and
//! the native code calls it by address.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `TESModel` component offset.
const MODEL: u32 = 0x18;
/// `pPartArray` (Xbox PDB `+0x44`): 15 `BGSBodyPart*`.
const PARTS: u32 = 0x34;
/// Number of body part slots.
const PART_COUNT: u32 = 15;
/// `pRagdollData` (Xbox PDB).
const RAGDOLL: u32 = 0x70;

/// The three vtables the destructor puts back: the form's, the model component's and the
/// preloadable component's.
const VTABLE: u32 = 0x0104_5504;
const MODEL_VTABLE: u32 = 0x0104_54dc;
const PRELOADABLE_VTABLE: u32 = 0x0104_54c4;

/// The form type of a body part data record.
const FORM_TYPE_BODY_PART_DATA: u32 = 0x57;

/// The four-character code of a chunk, as the file stores it.
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}

const CHUNK_EDID: u32 = tag(b"EDID");
const CHUNK_OBND: u32 = tag(b"OBND");
const CHUNK_MODL: u32 = tag(b"MODL");
const CHUNK_MODT: u32 = tag(b"MODT");
const CHUNK_RAGA: u32 = tag(b"RAGA");
const CHUNK_BPTN: u32 = tag(b"BPTN");
const CHUNK_BPNN: u32 = tag(b"BPNN");
const CHUNK_PNAM: u32 = tag(b"PNAM");

/// `BGSBodyPartData::pDefaultBodyPartData` and `pPlayerBodyPartData` (Xbox PDB statics; the code
/// writes these two words).
const DEFAULT_BODY_PART_DATA: u32 = 0x011c_afec;
const PLAYER_BODY_PART_DATA: u32 = 0x011c_aff0;
/// The data handler (`TESDataHandler*`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `"DefaultBodyPartData"` and `"PlayerBodyPartData"`.
const DEFAULT_EDITOR_ID: u32 = 0x0104_5814;
const PLAYER_EDITOR_ID: u32 = 0x0104_5800;
/// `"MASTERFILE: Could not find ragdoll (%08X) for bodypart data '%s' (%08X)."`
const MESSAGE_NO_RAGDOLL: u32 = 0x0104_5640;
/// `"MASTERFILE: Load failed for body part data '%s' (%08X)."`
const MESSAGE_LOAD_FAILED: u32 = 0x0104_5740;
/// `"MASTERFILE: Body part data for '%s' (%08X) advanced file too far. Attempting recovery."`
const MESSAGE_TOO_FAR: u32 = 0x0104_56e8;
/// `"MASTERFILE: Warnings encountered loading part '%s' for body part data '%s' (%08X)."`
const MESSAGE_PART_WARNINGS: u32 = 0x0104_5690;
/// `"MODELS: Invalid body part index %i in body part data %s (%08X)."`
const MESSAGE_BAD_INDEX: u32 = 0x0104_5778;
/// `"MODELS: Body part index %i already in use in body part data %s (%08X)."`
const MESSAGE_INDEX_IN_USE: u32 = 0x0104_57b8;
/// Two `NiRTTI` records `00653270` casts against in the limb functions (at `011f4acc` and
/// `011f49d8`; which classes they describe is not confirmed here, the second is what
/// `BSDismemberSkinInstance::SetBodyPartEnabled` is then called on).
const GEOMETRY_RTTI: u32 = 0x011f_4acc;
const DISMEMBER_SKIN_RTTI: u32 = 0x011f_49d8;

/// Type descriptors (names read from the RTTI): `TESForm`, `BGSRagdoll` and `BGSBodyPartData`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BGS_RAGDOLL: u32 = 0x0118_614c;
const TYPE_BGS_BODY_PART_DATA: u32 = 0x0118_61bc;

/// `operator new` (`cdecl`, size; `00401000`) and the release the deleting destructors call
/// (`cdecl`, pointer; `00401030`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `memset` (`cdecl`: destination, value, count; `00403d30`).
const MEMSET: u32 = 0x0040_3d30;
/// `TESModel` destructor body (`thiscall`, `00489070`).
const MODEL_DESTRUCTOR: u32 = 0x0048_9070;
/// `TESForm::~TESForm` (Xbox PDB), `thiscall`.
const FORM_DESTRUCTOR: u32 = 0x0048_3630;
/// The `BGSBodyPart` scalar deleting destructor (`BGSBodyPart::~BGSBodyPart` in the engine map),
/// `thiscall` (part, flags).
const BODY_PART_DELETE: u32 = 0x005e_50c0;
/// `BGSBodyPart` constructor (`thiscall`, `005e3af0`).
const BODY_PART_CONSTRUCTOR: u32 = 0x005e_3af0;
/// `BGSBodyPart::Load` (Xbox PDB), `thiscall` (part, file), `AL`.
const BODY_PART_LOAD: u32 = 0x005e_4100;
/// The body part's `InitItem` (`thiscall` (part, body part data); no name in the engine map).
const BODY_PART_INIT_ITEM: u32 = 0x005e_3d80;
/// `thiscall` on a body part: the address of a string the warning message prints as the part's
/// name (`006838b0`).
const BODY_PART_NAME: u32 = 0x0068_38b0;
/// `thiscall` on a body part: the node name the limb functions look up (`007fa950`).
const BODY_PART_NODE_NAME: u32 = 0x007f_a950;
/// Bit 3 of the form flags (`AL`), `thiscall` (`004013e0`), and its setter (`thiscall` (form,
/// value), `00484ab0`).
const FORM_FLAG_8_TEST: u32 = 0x0040_13e0;
const FORM_SET_FLAG_8: u32 = 0x0048_4ab0;
/// `TESForm::GetFile` (Xbox PDB), `thiscall` (form, `-1`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB), `cdecl` (pointer to the id, file).
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// Form lookup by id (`cdecl`, one word; `004839c0`).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The message function the loaders call (`cdecl`, format and words; its body returns 0 in this
/// build; `005b5e40`).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// Form virtual slots: the name string the messages print (`0x130`), the editor id setter `Load`
/// calls for `EDID` (`0x134`), `LoadObjectBound` (`0xE0`, Xbox PDB), slot `0x128` (two words; the
/// Xbox PDB has `SetFormID` one slot higher, so its identity is not confirmed) and slot `0xC8`
/// (`SetAltered` in the Xbox PDB, one word).
const FORM_GET_EDITOR_ID_SLOT: u32 = 0x130;
const FORM_SET_EDITOR_ID_SLOT: u32 = 0x134;
const FORM_LOAD_OBJECT_BOUND_SLOT: u32 = 0xe0;
const FORM_SLOT_128: u32 = 0x128;
const FORM_SET_ALTERED_SLOT: u32 = 0xc8;
/// `TESForm::LoadForm` (Xbox PDB), `thiscall` (form, file).
const FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESFile::GetTESForm` (Xbox PDB): the form type of the record being read.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
/// `TESFile::GetTESChunk` (Xbox PDB): the current chunk's code, 0 at the end.
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
/// Moves to the next chunk (`AL`: true while there is one), `thiscall`.
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData_ov3` (Xbox PDB): `thiscall` (file, buffer, size).
const FILE_GET_CHUNK_BYTES: u32 = 0x0047_2890;
/// `TESFile::GetChunkData` (Xbox PDB): `thiscall` (file, pointer to a word).
const FILE_GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// The size of the current chunk, `thiscall` (file).
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESModel::LoadModelChunk` (Xbox PDB), `cdecl` (model, file).
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// A per-thread warning counter (`cdecl`, no arguments: the word at `+0x2B8` of the thread's TLS
/// block; `0046e8a0`).
const THREAD_WARNING_COUNT: u32 = 0x0046_e8a0;
/// `TESDataHandler::AddFormToDataHandler` (Xbox PDB), `thiscall` (handler, form).
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
/// Appends the word at the pointer to a list (`thiscall` (list, pointer), `005ae3d0`).
const LIST_APPEND: u32 = 0x005a_e3d0;
/// Finds a node by name under a root (`cdecl` (root, name), `004aae30`).
const FIND_NODE: u32 = 0x004a_ae30;
/// The parent of a node (`thiscall`, the word at `+0x18`; `009611e0`).
const NODE_PARENT: u32 = 0x0096_11e0;
/// `NiRTTI` cast (`cdecl` (rtti, object), null for a null object; `00653270`).
const RTTI_CAST: u32 = 0x0065_3270;
/// `thiscall` on an object: a pointer derived from it (`0043fad0`).
const OBJECT_DERIVED_POINTER: u32 = 0x0043_fad0;
/// The `index`-th child getters of the limb functions (`thiscall` (container, index), `0043b4a0`
/// for hiding, `0045bc00` for showing) and the child count (`thiscall`, `0043b480`).
const CHILD_AT_FOR_HIDE: u32 = 0x0043_b4a0;
const CHILD_AT_FOR_SHOW: u32 = 0x0045_bc00;
const CHILD_COUNT: u32 = 0x0043_b480;
/// `BSDismemberSkinInstance::SetBodyPartEnabled` (Xbox PDB), `thiscall` (instance, part index as
/// a 16-bit value, enabled byte); overridable, so called by address.
const SET_BODY_PART_ENABLED: u32 = 0x005e_4810;
/// Virtual slot `0x0C` of the object the limb functions are given: a container of children (zero
/// for none).
const OBJECT_CHILDREN_SLOT: u32 = 0x0c;
/// `BGSBodyPart` virtual slot 0 (`QueueFiles` in the Xbox PDB).
const BODY_PART_QUEUE_FILES_SLOT: u32 = 0x00;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// A component pointer, or null when the object itself is null.
fn component(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object + offset
    }
}

/// The body part pointer in slot `index`.
fn part_slot(this: Ptr, index: u32) -> u32 {
    this.addr() + PARTS + index * 4
}

/// The editor id and form id of the form, as the messages print them.
fn name_and_id(e: &mut Engine, this: Ptr) -> (u32, u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.vcall(this.addr(), FORM_GET_EDITOR_ID_SLOT, &[]).u32();
    (name, id)
}

/// The resolution `InitItem` does for a form id: move the id to the running load order (the
/// form's file first), look it up and cast it to `target`. Returns the moved id and the cast
/// form.
fn resolve_form(e: &mut Engine, this: Ptr, id: u32, target: u32) -> (u32, u32) {
    let file = e.call(FORM_GET_FILE, &args![this, 0xffff_ffffu32]).u32();
    let id = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        e.call(FORM_ADD_COMPILE_INDEX, &args![slot, file]);
        e.mem.u32(slot.addr())
    });
    let form = e.call(LOOKUP_FORM, &args![id]).u32();
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
        )
        .u32();
    (id, cast)
}

// Typed from 005e4af0
/// Constructor of the form `CreateFormOfType` (`00465110`) makes for form type 0x57 (0x74
/// bytes); `ECX` is the object. The engine map names it `BGSBodyPartData::BGSBodyPartData` (Xbox
/// PDB); the RTTI name of the vtable it stores at `+0` (`0x0104_5504`) is `BGSBodyPartData`,
/// which agrees. It runs the base and component constructors by address, stores the vtable
/// pointers and sets the fields to their start values.
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie bookkeeping are not
/// translated.
pub fn fn_005e4af0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0048_3370, &args![this]);
    e.call(0x0048_8f50, &args![base + MODEL]);
    e.call(0x004f_9d90, &args![base + 0x30]);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + MODEL, MODEL_VTABLE);
    e.mem.set_u32(base + 0x30, PRELOADABLE_VTABLE);
    e.call(0x004f_15a0, &args![this, 0x57u32]);
    typed_call!(FAMILY, 0x005e_4c40, fn_005e4c40(e, this));
    this
}

// Typed from 005e4b90
/// Scalar deleting destructor (vtable slot `0x10`): runs the destructor body (`005e4bc0`) and,
/// when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn fn_005e4b90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005e_4bc0, fn_005e4bc0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005e4bc0
/// The destructor body: puts the three vtables back, clears the data (`005e4c70`, which deletes
/// the body parts), destroys the model component and runs `TESForm::~TESForm`.
///
/// The C++ exception unwinding frame (`FS:[0]` state table that tracks which members are
/// destroyed) is not translated.
pub fn fn_005e4bc0(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + MODEL, MODEL_VTABLE);
    e.mem.set_u32(object + 0x30, PRELOADABLE_VTABLE);
    typed_call!(FAMILY, 0x005e_4c70, fn_005e4c70(e, this));
    e.call(MODEL_DESTRUCTOR, &args![object + MODEL]);
    e.call(FORM_DESTRUCTOR, &args![this]);
}

// Typed from 005e4c40
/// Vtable slot `0x14` (`InitializeData` in the Xbox PDB): zeroes the 15 body part pointers
/// (`memset` of 0x3C bytes) and the ragdoll.
pub fn fn_005e4c40(e: &mut Engine, this: Ptr) {
    e.call(MEMSET, &args![this.addr() + PARTS, 0u32, 0x3cu32]);
    e.mem.set_u32(at(this.addr(), RAGDOLL), 0);
}

// Typed from 005e4c70
/// Vtable slot `0x18` (`ClearData` in the Xbox PDB): deletes the body parts (`005e51b0`).
pub fn fn_005e4c70(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x005e_51b0, fn_005e51b0(e, this));
}

// Typed from 005e4c90
/// `BGSBodyPartData::InitItem` (Xbox PDB), vtable slot `0x88`: unless bit 3 of the form flags is
/// set, runs each body part's `InitItem` (`005e3d80`, with this form), turns the ragdoll's form
/// id into the form (cast to `BGSRagdoll`; a miss leaves null and logs the id) and marks the form
/// initialized.
pub fn bgs_body_part_data_init_item(e: &mut Engine, this: Ptr) {
    if e.call(FORM_FLAG_8_TEST, &args![this]).bool() {
        return;
    }
    for index in 0..PART_COUNT {
        let part = e.mem.u32(part_slot(this, index));
        if part != 0 {
            e.call(BODY_PART_INIT_ITEM, &args![part, this]);
        }
    }
    let ragdoll = e.mem.u32(at(this.addr(), RAGDOLL));
    if ragdoll != 0 {
        let (id, cast) = resolve_form(e, this, ragdoll, TYPE_BGS_RAGDOLL);
        e.mem.set_u32(at(this.addr(), RAGDOLL), cast);
        if e.mem.u32(at(this.addr(), RAGDOLL)) == 0 {
            let (name, form_id) = name_and_id(e, this);
            e.call(PRINT_MESSAGE, &args![MESSAGE_NO_RAGDOLL, id, name, form_id]);
        }
    }
    e.call(FORM_SET_FLAG_8, &args![this, 1u32]);
}

// Typed from 005e4d80
/// `BGSBodyPartData::Load` (Xbox PDB), vtable slot `0x20`: reads a body part data record (form
/// type `0x57`, compared as the whole returned word) from `file`. Reads the form header
/// (`TESForm::LoadForm`) and loops over the chunks: `EDID` (editor id, virtual slot `0x134`),
/// `OBND` (slot `0xE0`), `MODL`/`MODT` (the model), `RAGA` (the ragdoll's form id) and `BPTN`,
/// `BPNN` or `PNAM`, which start a body part: a new `BGSBodyPart` (0xB0 bytes) reads itself
/// (`BGSBodyPart::Load`). When that fails, the part is deleted, a message is logged and the load
/// answers false. Otherwise a following `BPNN`, `RAGA`, `PNAM` or `BPTN` chunk means the part read
/// past its end: a message is logged and that chunk is handled next without advancing; a change
/// of the thread's warning counter during the part's load logs a message; and the part is added
/// (`AddBodyPart`). Unknown chunks are skipped. Returns true at the end of the record.
///
/// The C++ exception unwinding frame (`FS:[0]`, frees the new body part if its constructor
/// throws) and the security cookie check (`__security_check_cookie`, `00ec408c`) are not
/// translated. The `alloca` buffer for `EDID` is a heap block here.
pub fn bgs_body_part_data_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    if e.call(FILE_GET_FORM_TYPE, &args![file]).u32() != FORM_TYPE_BODY_PART_DATA {
        return false;
    }
    e.call(FORM_LOAD_FORM, &args![this, file]);
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        let mut recovering = false;
        match chunk {
            CHUNK_PNAM | CHUNK_BPNN | CHUNK_BPTN => {
                let memory = e.call(OPERATOR_NEW, &args![0xb0u32]).u32();
                let part = if memory != 0 {
                    e.call(BODY_PART_CONSTRUCTOR, &args![memory]).u32()
                } else {
                    0
                };
                let warnings = e.call(THREAD_WARNING_COUNT, &[]).u32();
                if !e.call(BODY_PART_LOAD, &args![part, file]).bool() {
                    let (name, id) = name_and_id(e, this);
                    e.call(PRINT_MESSAGE, &args![MESSAGE_LOAD_FAILED, name, id]);
                    if part != 0 {
                        e.call(BODY_PART_DELETE, &args![part, 1u32]);
                    }
                    return false;
                }
                let next = e.call(FILE_GET_CHUNK, &args![file]).u32();
                if matches!(next, CHUNK_BPNN | CHUNK_RAGA | CHUNK_PNAM | CHUNK_BPTN) {
                    let (name, id) = name_and_id(e, this);
                    e.call(PRINT_MESSAGE, &args![MESSAGE_TOO_FAR, name, id]);
                    recovering = true;
                }
                if e.call(THREAD_WARNING_COUNT, &[]).u32() != warnings {
                    let (name, id) = name_and_id(e, this);
                    let part_name = e.call(BODY_PART_NAME, &args![part]).u32();
                    e.call(
                        PRINT_MESSAGE,
                        &args![MESSAGE_PART_WARNINGS, part_name, name, id],
                    );
                }
                typed_call!(
                    FAMILY,
                    0x005e_5220,
                    bgs_body_part_data_add_body_part(e, this, Ptr::new(part))
                );
            }
            CHUNK_OBND => {
                e.vcall(object, FORM_LOAD_OBJECT_BOUND_SLOT, &args![file]);
            }
            CHUNK_RAGA => {
                let ragdoll = e.with_stack(4, |e, slot| {
                    e.call(FILE_GET_CHUNK_WORD, &args![file, slot]);
                    e.mem.u32(slot.addr())
                });
                e.mem.set_u32(at(object, RAGDOLL), ragdoll);
            }
            CHUNK_EDID => {
                // The game takes a stack buffer as large as the chunk and reads
                // at most 0x200 bytes into it.
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                let buffer = e.mem.alloc(size.max(1));
                e.call(FILE_GET_CHUNK_BYTES, &args![file, buffer, 0x200u32]);
                e.vcall(object, FORM_SET_EDITOR_ID_SLOT, &args![buffer]);
                e.mem.free(buffer);
            }
            CHUNK_MODL | CHUNK_MODT => {
                let model = component(object, MODEL);
                e.call(MODEL_LOAD_MODEL_CHUNK, &args![model, file]);
            }
            _ => {}
        }
        if !recovering && !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005e50f0
/// `BGSBodyPartData::GetBodyPart` (Xbox PDB): the body part in slot `index` (0 to 14), null for
/// any other index.
pub fn bgs_body_part_data_get_body_part(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    if index > -1 && index < PART_COUNT as i32 {
        e.mem.u32(part_slot(this, index as u32))
    } else {
        0
    }
}

// Typed from 005e5130
/// `BGSBodyPartData::GetBodyPart_ov2` (Xbox PDB): the first body part whose signed byte at
/// `+0x63` (`PART_DATA::cActorValue` in the Xbox PDB) equals `actor_value`, or null.
pub fn bgs_body_part_data_get_body_part_ov2(e: &mut Engine, this: Ptr, actor_value: i32) -> u32 {
    for index in 0..PART_COUNT {
        let part = e.mem.u32(part_slot(this, index));
        if part != 0
            && i32::from(typed_call!(FAMILY, 0x005e_5190, fn_005e5190(e, Ptr::new(part))) as i8)
                == actor_value
        {
            return part;
        }
    }
    0
}

// Typed from 005e5190
/// The byte at `+0x63` of a `BGSBodyPart` (`PART_DATA::cActorValue` in the Xbox PDB; the rest of
/// `EAX` is the object pointer's upper bytes, which callers do not read).
pub fn fn_005e5190(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x63)
}

// Typed from 005e51b0
/// Deletes every body part (the part's deleting destructor `005e50c0` with 1) and clears the 15
/// slots.
pub fn fn_005e51b0(e: &mut Engine, this: Ptr) {
    for index in 0..PART_COUNT {
        let part = e.mem.u32(part_slot(this, index));
        if part != 0 {
            e.call(BODY_PART_DELETE, &args![part, 1u32]);
        }
        e.mem.set_u32(part_slot(this, index), 0);
    }
}

// Typed from 005e5220
/// `BGSBodyPartData::AddBodyPart` (Xbox PDB): puts `part` in the slot its type byte names
/// (`005e5300`). An index of 15 or more is logged and the part is not stored; a slot already in
/// use is logged and its part deleted before the new one is stored. A null part does nothing.
pub fn bgs_body_part_data_add_body_part(e: &mut Engine, this: Ptr, part: Ptr) {
    if part.is_null() {
        return;
    }
    let index = typed_call!(FAMILY, 0x005e_5300, fn_005e5300(e, part)) as i32;
    if index >= 0 && index < PART_COUNT as i32 {
        let slot = part_slot(this, index as u32);
        if e.mem.u32(slot) != 0 {
            let (name, id) = name_and_id(e, this);
            e.call(PRINT_MESSAGE, &args![MESSAGE_INDEX_IN_USE, index, name, id]);
            let old = e.mem.u32(slot);
            if old != 0 {
                e.call(BODY_PART_DELETE, &args![old, 1u32]);
            }
        }
        e.mem.set_u32(slot, part.addr());
    } else {
        let (name, id) = name_and_id(e, this);
        e.call(PRINT_MESSAGE, &args![MESSAGE_BAD_INDEX, index, name, id]);
    }
}

// Typed from 005e5300
/// The byte at `+0x61` of a `BGSBodyPart` (`PART_DATA::cType` in the Xbox PDB), zero-extended.
pub fn fn_005e5300(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr() + 0x61))
}

// Typed from 005e5320
/// Appends to `list` (`005ae3d0`, given the address of a local holding the part) every body part
/// with flag `2` (`005e5380`). A null list does nothing.
pub fn fn_005e5320(e: &mut Engine, this: Ptr, list: u32) {
    if list == 0 {
        return;
    }
    for index in 0..PART_COUNT {
        let part = e.mem.u32(part_slot(this, index));
        if part == 0 {
            continue;
        }
        if typed_call!(FAMILY, 0x005e_5380, fn_005e5380(e, Ptr::new(part))) {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), part);
                e.call(LIST_APPEND, &args![list, slot]);
            });
        }
    }
}

// Typed from 005e5380
/// Bit `2` of the byte at `+0x60` of a `BGSBodyPart` (`PART_DATA::cFlags` in the Xbox PDB).
pub fn fn_005e5380(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x60) & 2 != 0
}

// Typed from 005e53a0
/// `BGSBodyPartData::GenerateDefaultBodyPartData` (Xbox PDB): looks up forms `0x1D` and `0x1C`
/// as body part data into `pDefaultBodyPartData` and `pPlayerBodyPartData`. A missing one is
/// made (`new` of 0x74 bytes and the constructor `005e4af0`, null when the allocation fails),
/// then virtual slot `0x128` gets (`id`, 1) and slot `0x134` the editor id
/// `"DefaultBodyPartData"` / `"PlayerBodyPartData"`; the form is added to the data handler and
/// slot `0xC8` gets 0. A newly made player one is not kept in `pPlayerBodyPartData` (the static
/// is cleared again).
///
/// The C++ exception unwinding frame (`FS:[0]`, frees the new form if its constructor throws) is
/// not translated.
pub fn bgs_body_part_data_generate_default_body_part_data(e: &mut Engine) {
    for (id, global, editor_id) in [
        (0x1du32, DEFAULT_BODY_PART_DATA, DEFAULT_EDITOR_ID),
        (0x1c, PLAYER_BODY_PART_DATA, PLAYER_EDITOR_ID),
    ] {
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let cast = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_BGS_BODY_PART_DATA, 0u32],
            )
            .u32();
        e.set_global(global, cast);
        if e.global::<u32>(global) != 0 {
            continue;
        }
        let memory = e.call(OPERATOR_NEW, &args![0x74u32]).u32();
        let made = if memory != 0 {
            typed_call!(FAMILY, 0x005e_4af0, fn_005e4af0(e, Ptr::new(memory))).addr()
        } else {
            0
        };
        e.set_global(global, made);
        let data = e.global::<u32>(global);
        e.vcall(data, FORM_SLOT_128, &args![id, 1u32]);
        let data = e.global::<u32>(global);
        e.vcall(data, FORM_SET_EDITOR_ID_SLOT, &args![editor_id]);
        let handler = e.global::<u32>(DATA_HANDLER);
        let data = e.global::<u32>(global);
        e.call(ADD_FORM_TO_DATA_HANDLER, &args![handler, data]);
        let data = e.global::<u32>(global);
        e.vcall(data, FORM_SET_ALTERED_SLOT, &args![0u32]);
        if global == PLAYER_BODY_PART_DATA {
            e.set_global(PLAYER_BODY_PART_DATA, 0u32);
        }
    }
}

// Typed from 005e5590
/// Slot `0x10` of the `BGSPreloadable` component's vtable as body part data installs it
/// (`QueueFiles` in the Xbox PDB); `this` is the component at `+0x30`. Calls virtual slot 0
/// (`BGSBodyPart::QueueFiles` in the Xbox PDB) of every body part with the two arguments.
pub fn fn_005e5590(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    for index in 0..PART_COUNT {
        let part = e.mem.u32(this.addr() + 4 + index * 4);
        if part != 0 {
            e.vcall(part, BODY_PART_QUEUE_FILES_SLOT, &args![first, second]);
        }
    }
}

/// The node walk shared by the two limb functions: for each body part other than `skip_index`,
/// finds its node under `root` (`004aae30` with the part's node name) and walks up the parents
/// (`009611e0`). A walk that reaches `root` first leaves the part alone; one that reaches
/// `ancestor` calls `apply` with the part index.
fn for_parts_below(
    e: &mut Engine,
    this: Ptr,
    ancestor: u32,
    root: u32,
    skip_index: u32,
    mut each: impl FnMut(&mut Engine, u32),
) {
    for index in 0..PART_COUNT {
        if index == skip_index {
            continue;
        }
        let part = e.mem.u32(part_slot(this, index));
        if part == 0 {
            continue;
        }
        let name = e.call(BODY_PART_NODE_NAME, &args![part]).u32();
        let mut node = e.call(FIND_NODE, &args![root, name]).u32();
        if node == 0 {
            continue;
        }
        loop {
            if node == root {
                break;
            }
            if node == ancestor {
                each(e, index);
                break;
            }
            node = e.call(NODE_PARENT, &args![node]).u32();
        }
    }
}

/// The skin instances of the limb functions: `object` itself when it has no children (virtual
/// slot `0x0C` answers 0), else each child from `child_at` in turn; each is cast with
/// `GEOMETRY_RTTI`, passed through `0043fad0` and cast with `DISMEMBER_SKIN_RTTI`, and a non-null
/// result goes to `apply`.
fn for_skin_instances(
    e: &mut Engine,
    object: u32,
    children: u32,
    child_at: u32,
    mut on_skin: impl FnMut(&mut Engine, u32),
) {
    let mut child = 0u32;
    loop {
        let geometry = if children != 0 {
            let item = e.call(child_at, &args![children, child]).u32();
            child = child.wrapping_add(1);
            e.call(RTTI_CAST, &args![GEOMETRY_RTTI, item]).u32()
        } else {
            e.call(RTTI_CAST, &args![GEOMETRY_RTTI, object]).u32()
        };
        let inner = if geometry != 0 {
            e.call(OBJECT_DERIVED_POINTER, &args![geometry]).u32()
        } else {
            0
        };
        let skin = e.call(RTTI_CAST, &args![DISMEMBER_SKIN_RTTI, inner]).u32();
        if skin != 0 {
            on_skin(e, skin);
        }
        if children == 0 || child >= e.call(CHILD_COUNT, &args![children]).u32() {
            break;
        }
    }
}

// Typed from 005e55e0
/// Hides the limbs below `ancestor`: for every body part except `skip_index` whose node (found
/// under `root`) has `ancestor` above it before `root`, disables that part index
/// (`BSDismemberSkinInstance::SetBodyPartEnabled` with 0) on every skin instance of `object`
/// (its children from `0043b4a0`, or `object` itself when it has none). The counterpart of
/// `ShowChildLimbs` (`005e5750`).
pub fn fn_005e55e0(
    e: &mut Engine,
    this: Ptr,
    ancestor: u32,
    root: u32,
    skip_index: u32,
    object: u32,
) {
    let children = e.vcall(object, OBJECT_CHILDREN_SLOT, &[]).u32();
    for_parts_below(e, this, ancestor, root, skip_index, |e, index| {
        for_skin_instances(e, object, children, CHILD_AT_FOR_HIDE, |e, skin| {
            e.call(SET_BODY_PART_ENABLED, &args![skin, index & 0xffff, 0u32]);
        });
    });
}

// Typed from 005e5750
/// `BGSBodyPartData::ShowChildLimbs` (Xbox PDB): as `005e55e0`, but enables the part index
/// (`SetBodyPartEnabled` with 1) and takes the children of `object` from `0045bc00`. The game
/// finds the index with a loop over all 15 indices that matches only the part's own, so one call
/// is made per skin instance.
pub fn bgs_body_part_data_show_child_limbs(
    e: &mut Engine,
    this: Ptr,
    ancestor: u32,
    root: u32,
    skip_index: u32,
    object: u32,
) {
    let children = e.vcall(object, OBJECT_CHILDREN_SLOT, &[]).u32();
    for_parts_below(e, this, ancestor, root, skip_index, |e, index| {
        for_skin_instances(e, object, children, CHILD_AT_FOR_SHOW, |e, skin| {
            for other in 0..PART_COUNT {
                if other == index {
                    e.call(SET_BODY_PART_ENABLED, &args![skin, index & 0xffff, 1u32]);
                }
            }
        });
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005e_4af0, fn_005e4af0(Ptr) -> Ptr),
        entry!(0x005e_4b90, fn_005e4b90(Ptr, u32) -> Ptr),
        entry!(0x005e_4bc0, fn_005e4bc0(Ptr)),
        entry!(0x005e_4c40, fn_005e4c40(Ptr)),
        entry!(0x005e_4c70, fn_005e4c70(Ptr)),
        entry!(0x005e_4c90, bgs_body_part_data_init_item(Ptr)),
        entry!(0x005e_4d80, bgs_body_part_data_load(Ptr, Ptr) -> bool),
        entry!(0x005e_50f0, bgs_body_part_data_get_body_part(Ptr, i32) -> u32),
        entry!(
            0x005e_5130,
            bgs_body_part_data_get_body_part_ov2(Ptr, i32) -> u32
        ),
        entry!(0x005e_5190, fn_005e5190(Ptr) -> u8),
        entry!(0x005e_51b0, fn_005e51b0(Ptr)),
        entry!(0x005e_5220, bgs_body_part_data_add_body_part(Ptr, Ptr)),
        entry!(0x005e_5300, fn_005e5300(Ptr) -> u32),
        entry!(0x005e_5320, fn_005e5320(Ptr, u32)),
        entry!(0x005e_5380, fn_005e5380(Ptr) -> bool),
        entry!(
            0x005e_53a0,
            bgs_body_part_data_generate_default_body_part_data()
        ),
        entry!(0x005e_5590, fn_005e5590(Ptr, u32, u32)),
        entry!(0x005e_55e0, fn_005e55e0(Ptr, u32, u32, u32, u32)),
        entry!(
            0x005e_5750,
            bgs_body_part_data_show_child_limbs(Ptr, u32, u32, u32, u32)
        ),
    ]
}
