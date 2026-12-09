//! The body part unit of `fallout shared` (batch forms-002): `BGSBodyPart`'s destructor, its
//! record reader, its file queueing, the limb functions and the scalar deleting destructor, each
//! as the exe does it.
//!
//! `BGSBodyPart` is 0xB0 bytes: the vtable at +0, five `BSStringT` names from +4, the
//! `ExplosionSpecialDebris` model at +0x2C, the `PSAModel` at +0x44 and the `PART_DATA` at +0x5C.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the models' destructors, the string functions, the allocator, the byte swap, the
//! file's chunk readers, the model loaders, the limb helpers and the logger.
//!
//! `005e4810` (`BSDismemberSkinInstance::SetBodyPartEnabled`) is listed in `overridable.tsv`
//! (ITR overrides it), so the family guard forbids registering it here: it stays a translation,
//! and the native code calls it by address.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! the debris scale is only moved and compared, and the one x87 quieting is done with
//! `x87_quiet`.

use super::FAMILY;
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `BGSBodyPart`'s vtable.
const BODY_PART_VTABLE: u32 = 0x0104_5404;
/// Calls slot 4 of the two models (+0x2C, +0x44) (`(part)`).
const CLEAR_MODELS: u32 = 0x005e_3d50;
/// `TESModelPSA`'s destructor (`(model)`).
const MODEL_PSA_DESTRUCT: u32 = 0x0051_b950;
/// `TESModel`'s destructor (`(model)`).
const MODEL_DESTRUCT: u32 = 0x0048_9070;
/// `BSStringT<char>`'s destructor (`(string)`).
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `BSStringT<char>`'s setter `(string, text, 0)`.
const STRING_SET: u32 = 0x0040_37f0;
/// Byte-swaps the word at a pointer (cdecl `(pointer, flag)`; the flag byte is not read).
const BYTE_SWAP: u32 = 0x0040_1080;

/// `TESFile::GetTESChunk` (Xbox PDB): the current chunk's tag.
const CHUNK_TAG: u32 = 0x0047_26b0;
/// The current chunk's size.
const CHUNK_SIZE: u32 = 0x0040_1660;
/// `TESFile::GetChunkData` (Xbox PDB, `_ov3`): `(file, buffer, size)`.
const CHUNK_DATA: u32 = 0x0047_2890;
/// Moves to the next chunk; `false` at the end of the record.
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// Whether the file's byte order is swapped (the byte at +0x299).
const IS_BYTE_SWAPPED: u32 = 0x0040_1680;
/// The file's form version (the 16-bit word at +0x254).
const FORM_VERSION: u32 = 0x0040_3570;
/// `TESModel::LoadModelChunk` (Xbox PDB, cdecl `(model, file)`).
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModel::LoadModelTextureChunk` (Xbox PDB, cdecl `(model, file)`).
const LOAD_MODEL_TEXTURE_CHUNK: u32 = 0x0048_93e0;
/// Prints a message (cdecl, the text).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `"MODELS: Debris scale value of zero loaded.  Please set to non-zero value in editor."`
const ZERO_DEBRIS_SCALE_MESSAGE: u32 = 0x0104_5430;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// The `float` a zero debris scale is replaced with.
const DEFAULT_DEBRIS_SCALE: u32 = 0x0101_e2bc;

/// The model's path (`0048cee0` on a `TESModel`).
const MODEL_PATH: u32 = 0x0048_cee0;
/// The model loader (the pointer at `011c3b3c`) and its queueing call
/// `(loader, model, a, b, 1, 1, 0, 0)`.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const QUEUE_MODEL: u32 = 0x0044_3d30;

/// The node's child count (`(node)`).
const CHILD_COUNT: u32 = 0x0043_b480;
/// The node's child `index` (`(node, index)`).
const CHILD_AT: u32 = 0x0043_b4a0;
/// The first word of a geometry (its skin instance).
const SKIN_INSTANCE: u32 = 0x0043_fad0;
/// Cast to `BSDismemberSkinInstance` (cdecl `(rtti, object)`, null for a null object).
const DYNAMIC_CAST: u32 = 0x0065_3270;
/// `BSDismemberSkinInstance`'s `NiRTTI`.
const DISMEMBER_SKIN_RTTI: u32 = 0x011f_49d8;
/// `BSDismemberSkinInstance::SetBodyPartEnabled` (`005e4810`; overridable, see the module
/// comment).
const SET_BODY_PART_ENABLED: u32 = 0x005e_4810;

/// The `BGSBodyPart` fields used here: the explosion special debris model at +0x2C, the
/// `PART_DATA` at +0x5C, the vtable at +0.
const EXPLOSION_SPECIAL_DEBRIS: u32 = 0x2c;
const PART_DATA: u32 = 0x5c;

/// The `PART_DATA` fields byte-swapped by `005e3fe0`: `fDamageMult`, `fTrackingMaxAngle`,
/// `fExplosionGenericDebrisScale`, `fDismemberGenericDebrisScale`, the six floats of
/// `kGoreTranslate` and `kGoreRotate`, and `fExplosionSpecialDebrisScale`.
const PART_DATA_SWAPPED: [u32; 11] = [
    0, 0x14, 0x18, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40, 0x50,
];
/// The three `PART_DATA` debris scales checked for zero: `fExplosionSpecialDebrisScale`,
/// `fDismemberGenericDebrisScale`, `fExplosionGenericDebrisScale`.
const PART_DATA_SCALES: [u32; 3] = [0x50, 0x28, 0x18];
/// The `PART_DATA` pointers of [`bgs_body_part_queue_files`] and the vtable offset each is
/// queued through: the generic debris forms and impact data sets at +0x18, the explosions at
/// +0x64.
const PART_DATA_POINTERS: [(u32, u32); 6] = [
    (0x0c, 0x18), // pExplosionGenericDebris
    (0x10, 0x64), // pExplosion
    (0x20, 0x18), // pDismemberGenericDebris
    (0x24, 0x64), // pDismemberExplosion
    (0x44, 0x18), // pDismemberImpactDataSet
    (0x48, 0x18), // pExplosionImpactDataSet
];

/// The low 16 bits of a word, what the exe's 16-bit arguments hold.
fn low_half(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

const CHUNK_BPTN: u32 = u32::from_le_bytes(*b"BPTN");
const CHUNK_PNAM: u32 = u32::from_le_bytes(*b"PNAM");
const CHUNK_BPNN: u32 = u32::from_le_bytes(*b"BPNN");
const CHUNK_BPNT: u32 = u32::from_le_bytes(*b"BPNT");
const CHUNK_BPNI: u32 = u32::from_le_bytes(*b"BPNI");
const CHUNK_BPND: u32 = u32::from_le_bytes(*b"BPND");
const CHUNK_NAM1: u32 = u32::from_le_bytes(*b"NAM1");
const CHUNK_NAM2: u32 = u32::from_le_bytes(*b"NAM2");
const CHUNK_NAM3: u32 = u32::from_le_bytes(*b"NAM3");
const CHUNK_NAM4: u32 = u32::from_le_bytes(*b"NAM4");
const CHUNK_NAM5: u32 = u32::from_le_bytes(*b"NAM5");

// Typed from 005e3c60
/// `BGSBodyPart`'s destructor: its vtable, the models' slot 4 (`005e3d50`), then the members in
/// reverse order: `PSAModel`, `ExplosionSpecialDebris` and the five names.
///
/// The C++ exception-unwinding frame (`FS:[0]`) that keeps destroying the remaining members when
/// a destructor throws is not translated.
pub fn fn_005e3c60(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BODY_PART_VTABLE);
    e.call(CLEAR_MODELS, &args![this]);
    e.call(MODEL_PSA_DESTRUCT, &args![base + 0x44]);
    e.call(MODEL_DESTRUCT, &args![base + 0x2c]);
    for offset in [0x24, 0x1c, 0x14, 0xc, 4] {
        e.call(STRING_DESTRUCT, &args![base + offset]);
    }
}

// Typed from 005e3fe0
/// Byte-swaps the `PART_DATA` floats (`00401080` on each, with a zero byte): `fDamageMult`,
/// `fTrackingMaxAngle`, `fExplosionGenericDebrisScale`, `fDismemberGenericDebrisScale`, the six
/// floats of `kGoreTranslate` and `kGoreRotate` (+0x2C to +0x40) and
/// `fExplosionSpecialDebrisScale`.
pub fn fn_005e3fe0(e: &mut Engine, this: Ptr) {
    for offset in PART_DATA_SWAPPED {
        e.call(BYTE_SWAP, &args![this.addr() + offset, 0u32]);
    }
}

/// Reads the current chunk into a new buffer of its size (the game's `__alloca_probe_16` stack
/// buffer; a heap block here, kept in `buffers` until `Load` returns).
fn read_chunk(e: &mut Engine, file: Ptr, buffers: &mut Vec<u32>) -> u32 {
    let size = e.call(CHUNK_SIZE, &args![file]).u32();
    let buffer = e.mem.alloc(size);
    buffers.push(buffer);
    e.call(CHUNK_DATA, &args![file, buffer, 0u32]);
    buffer
}

/// Reads the current chunk and sets the string at `target` to it.
fn read_string_chunk(e: &mut Engine, file: Ptr, target: u32, buffers: &mut Vec<u32>) {
    let buffer = read_chunk(e, file, buffers);
    e.call(STRING_SET, &args![target, buffer, 0u32]);
}

fn next_chunk(e: &mut Engine, file: Ptr) -> bool {
    e.call(NEXT_CHUNK, &args![file]).bool()
}

fn chunk_tag(e: &mut Engine, file: Ptr) -> u32 {
    e.call(CHUNK_TAG, &args![file]).u32()
}

fn form_version(e: &mut Engine, file: Ptr) -> u32 {
    e.call(FORM_VERSION, &args![file]).u32() & 0xffff
}

// Typed from 005e4100
/// `BGSBodyPart::Load` (Xbox PDB): reads a body part's chunks from `file` (false for a null
/// file). In order: optional `BPTN` (`PartName`) and `PNAM` (`PSAModel`, `LoadModelChunk`), then
/// `BPNN` (`NodeName`) and `BPNT` (`TargetName`), optional `BPNI` (`IKStartNodeName`), then
/// `BPND`: 0x54 bytes into `Data`, byte-swapped (`005e3fe0`) before and after the read when the
/// file is swapped. A zero (ordered equal to 0.0) `fExplosionSpecialDebrisScale`,
/// `fDismemberGenericDebrisScale` or `fExplosionGenericDebrisScale` becomes the float at
/// `0101e2bc`, and any such replacement prints a message. Then `NAM1` (a non-empty chunk is the
/// `ExplosionSpecialDebris` model's path, through its slot 0x18); for form versions below 3 the
/// `NAM2` and `NAM3` chunks are read and dropped; then `NAM4` (`GoreObjectName`) and `NAM5` (the
/// model's texture chunk). A required chunk that is missing, or a record that ends before it,
/// returns false, except that a missing `NAM2`, `NAM3` or `NAM4` returns whether the form version
/// is below 2, and a missing `NAM5` (or the end after `NAM4`) returns true. Every chunk read moves
/// to the next one; reaching the end after `BPTN`, `PNAM`, `BPNN`, `BPNT`, `BPNI` or `BPND`
/// returns false.
///
/// The `/GS` stack-cookie check (`00ec408c`) is not translated; the `__alloca_probe_16` stack
/// buffers are heap blocks freed on return.
pub fn bgs_body_part_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() {
        return false;
    }
    let mut buffers = Vec::new();
    let result = load_chunks(e, this.addr(), file, &mut buffers);
    for buffer in buffers {
        e.mem.free(buffer);
    }
    result
}

/// The body of [`bgs_body_part_load`] after the null check.
fn load_chunks(e: &mut Engine, base: u32, file: Ptr, buffers: &mut Vec<u32>) -> bool {
    if chunk_tag(e, file) == CHUNK_BPTN {
        read_string_chunk(e, file, base + 0x1c, buffers);
        if !next_chunk(e, file) {
            return false;
        }
    }
    if chunk_tag(e, file) == CHUNK_PNAM {
        e.call(LOAD_MODEL_CHUNK, &args![base + 0x44, file]);
        if !next_chunk(e, file) {
            return false;
        }
    }
    if chunk_tag(e, file) != CHUNK_BPNN {
        return false;
    }
    read_string_chunk(e, file, base + 4, buffers);
    if !next_chunk(e, file) {
        return false;
    }
    if chunk_tag(e, file) != CHUNK_BPNT {
        return false;
    }
    read_string_chunk(e, file, base + 0xc, buffers);
    if !next_chunk(e, file) {
        return false;
    }
    if chunk_tag(e, file) == CHUNK_BPNI {
        read_string_chunk(e, file, base + 0x14, buffers);
        if !next_chunk(e, file) {
            return false;
        }
    }
    if chunk_tag(e, file) != CHUNK_BPND {
        return false;
    }
    let data = base + PART_DATA;
    if e.call(IS_BYTE_SWAPPED, &args![file]).bool() {
        typed_call!(FAMILY, 0x005e_3fe0, fn_005e3fe0(e, Ptr::new(data)));
    }
    e.call(CHUNK_DATA, &args![file, data, 0x54u32]);
    if e.call(IS_BYTE_SWAPPED, &args![file]).bool() {
        typed_call!(FAMILY, 0x005e_3fe0, fn_005e3fe0(e, Ptr::new(data)));
    }
    let mut replaced = false;
    for field in PART_DATA_SCALES {
        let zero: f64 = e.global(ZERO);
        // FCOMP; TEST AH,0x44; JP: only an ordered equal (C3 alone) replaces.
        if e.mem.f32(data + field) as f64 == zero {
            let scale: f32 = e.global(DEFAULT_DEBRIS_SCALE);
            e.mem.set_f32(data + field, x87_quiet(scale));
            replaced = true;
        }
    }
    if replaced {
        e.call(PRINT_MESSAGE, &args![ZERO_DEBRIS_SCALE_MESSAGE]);
    }
    if !next_chunk(e, file) {
        return false;
    }
    if chunk_tag(e, file) != CHUNK_NAM1 {
        return false;
    }
    if e.call(CHUNK_SIZE, &args![file]).u32() != 0 {
        let buffer = read_chunk(e, file, buffers);
        e.vcall(base + EXPLOSION_SPECIAL_DEBRIS, 0x18, &args![buffer]);
    }
    if form_version(e, file) < 3 {
        if !next_chunk(e, file) || chunk_tag(e, file) != CHUNK_NAM2 {
            return form_version(e, file) < 2;
        }
        if e.call(CHUNK_SIZE, &args![file]).u32() != 0 {
            read_chunk(e, file, buffers);
        }
        if !next_chunk(e, file) || chunk_tag(e, file) != CHUNK_NAM3 {
            return form_version(e, file) < 2;
        }
        if e.call(CHUNK_SIZE, &args![file]).u32() != 0 {
            read_chunk(e, file, buffers);
        }
    }
    if !next_chunk(e, file) || chunk_tag(e, file) != CHUNK_NAM4 {
        return form_version(e, file) < 2;
    }
    if e.call(CHUNK_SIZE, &args![file]).u32() != 0 {
        read_string_chunk(e, file, base + 0x24, buffers);
    }
    if !next_chunk(e, file) || chunk_tag(e, file) != CHUNK_NAM5 {
        return true;
    }
    if e.call(CHUNK_SIZE, &args![file]).u32() != 0 {
        e.call(LOAD_MODEL_TEXTURE_CHUNK, &args![base + 0x2c, file]);
    }
    true
}

// Typed from 005e45e0
/// `BGSBodyPart::QueueFiles` (Xbox PDB): queues the `ExplosionSpecialDebris` model with the model
/// loader (`00443d30` on the loader at `011c3b3c`, `(model, a, b, 1, 1, 0, 0)`) when it has a
/// path, then passes `(a, b)` to slot 0x10 of the embedded object at +0x18 of the generic debris
/// forms and impact data sets and at +0x64 of the explosions of `Data`, each when set.
pub fn bgs_body_part_queue_files(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let base = this.addr();
    if e.call(MODEL_PATH, &args![base + EXPLOSION_SPECIAL_DEBRIS])
        .u32()
        != 0
    {
        let loader: u32 = e.global(MODEL_LOADER);
        e.call(
            QUEUE_MODEL,
            &args![
                loader,
                base + EXPLOSION_SPECIAL_DEBRIS,
                a,
                b,
                1u32,
                1u32,
                0u32,
                0u32
            ],
        );
    }
    for (field, offset) in PART_DATA_POINTERS {
        let form = e.mem.u32(base + PART_DATA + field);
        if form != 0 {
            e.vcall(form + offset, 0x10, &args![a, b]);
        }
    }
}

/// [`bgs_body_part_hide_limb`] and [`bgs_body_part_unhide_limb`]: for a node (slot 0x0C
/// non-null) every child in turn, the count re-read each time; for a geometry (slot 0x18
/// non-null) whose skin instance is a `BSDismemberSkinInstance`, partition `part` set to
/// `part_enabled` and partition `part + 200` to `cap_enabled`.
fn set_limb(e: &mut Engine, part: u32, object: Ptr, part_enabled: u8, cap_enabled: u8) {
    if object.is_null() {
        return;
    }
    if e.vcall(object.addr(), 0xc, &args![]).u32() != 0 {
        let node = e.vcall(object.addr(), 0xc, &args![]).u32();
        let mut index = 0u32;
        while index < e.call(CHILD_COUNT, &args![node]).u32() {
            let child = e.call(CHILD_AT, &args![node, index]).u32();
            set_limb(e, part, Ptr::new(child), part_enabled, cap_enabled);
            index += 1;
        }
    } else if e.vcall(object.addr(), 0x18, &args![]).u32() != 0 {
        let geometry = e.vcall(object.addr(), 0x18, &args![]).u32();
        let skin = e.call(SKIN_INSTANCE, &args![geometry]).u32();
        let dismember = e
            .call(DYNAMIC_CAST, &args![DISMEMBER_SKIN_RTTI, skin])
            .u32();
        if dismember != 0 {
            // Overridable: by address, never in place.
            e.call(
                SET_BODY_PART_ENABLED,
                &args![
                    dismember,
                    u32::from(low_half(part)),
                    u32::from(part_enabled)
                ],
            );
            e.call(
                SET_BODY_PART_ENABLED,
                &args![
                    dismember,
                    u32::from(low_half(part.wrapping_add(200))),
                    u32::from(cap_enabled)
                ],
            );
        }
    }
}

// Typed from 005e4730
/// `BGSBodyPart::HideLimb` (Xbox PDB, cdecl `(part, object)`): through `object` and its
/// descendants, disables partition `part` and enables its cap `part + 200` on every dismember
/// skin instance.
pub fn bgs_body_part_hide_limb(e: &mut Engine, part: u32, object: Ptr) {
    set_limb(e, part, object, 0, 1);
}

// Typed from 005e4890
/// `BGSBodyPart::UnhideLimb` (Xbox PDB, cdecl `(part, object)`): through `object` and its
/// descendants, enables partition `part` and disables its cap `part + 200` on every dismember
/// skin instance.
pub fn bgs_body_part_unhide_limb(e: &mut Engine, part: u32, object: Ptr) {
    set_limb(e, part, object, 1, 0);
}

// Typed from 005e50c0
/// `BGSBodyPart::~BGSBodyPart` (Xbox PDB name; the body is the scalar deleting destructor): the
/// destructor (`005e3c60`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn bgs_body_part_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005e_3c60, fn_005e3c60(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005e_3c60, fn_005e3c60(Ptr)),
        entry!(0x005e_3fe0, fn_005e3fe0(Ptr)),
        entry!(0x005e_4100, bgs_body_part_load(Ptr, Ptr) -> bool),
        entry!(0x005e_45e0, bgs_body_part_queue_files(Ptr, u32, u32)),
        entry!(0x005e_4730, bgs_body_part_hide_limb(u32, Ptr)),
        entry!(0x005e_4890, bgs_body_part_unhide_limb(u32, Ptr)),
        entry!(0x005e_50c0, bgs_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
