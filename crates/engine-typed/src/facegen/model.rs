//! `BSFaceGenModel` (Xbox PDB source unit `bsfacegenmodel`): a face model's two halves, the mesh data
//! (`BSFaceGenModelMeshData`, 0x24 bytes: the EGM file name, its morph data, the model, its
//! geometry, the additional vertices and the morph data) and the texture data
//! (`BSFaceGenModelTextureData`, 0xc bytes: the EGT file name and its data); their constructors,
//! destructors and scalar deleting destructors; `LoadModelMesh` (`00659ce0`), the texture data's
//! load (`0065a760`, and `0065a840` from the mesh's name), `CreateNewMesh` (`0065bbc0`) with the
//! head part made from it (`0065a910`) and `BSFaceGenModelExtraData`'s constructor (`0065be60`); the
//! tri file data (0xf0 bytes, `FffTriFileDataS`): its constructor, destructors, `numModelVtx`
//! (`0065a5a0`) and five of its member vectors' constructors and destructors; the EGM and EGT data
//! (0x34 bytes each: two 0x18-byte record vectors read from the file) with their constructors,
//! destructors and the EGT loader (`00659560`..`00659780`, `006599d0`, `00659ab0`); and the small
//! pieces the head's morphs use (the strided array's store `0065b390`, the extra data's count
//! `0065b3e0`, the morph iterator's steps `0065cf50` and `0065cf90`).
//!
//! **Native.** Every read, store and call stays the exe's, in its order, with its words. Typed
//! calls: this module's own members, the head's morphs (`0065a970`, [`super::head`]) and the
//! leaves' `NiPointer` get (`00559450`), identity (`006815c0`) and `NiPoint3` constructor
//! (`00416870`). Called by address: the base classes, strings, `NiPointer` constructor, assignment
//! and destructor, the allocations, the scope timer, the model loader and the scene graph's
//! functions, the file readers, the tri data's other vectors and every virtual call. The locals the
//! translations keep in the engine's heap (the timers, the cloning process, the tri stream,
//! `CreateNewMesh`'s four pointers) are kept there too, and those on the stack on the stack, so a
//! callee sees the same words. The exe's exception frames unwind nothing a caller sees, and
//! `0065a840`'s stack cookie check is not modelled (as in the translations). Nothing here is
//! wrapped, patched or replaced by an extender or a fix.
//!
//! **Floats.** Models are loaded on loading threads and on main (the race menu): the family's row,
//! [`Threads::Both`](engine_core::typed::Threads::Both). The only floats are copied: the cloning
//! process's 1.0, the update's 0.0 and the tri vertices past the model's, each word loaded and
//! stored through the x87 as the exe does (a signalling NaN comes out quiet).

use super::{head, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `BSFaceGenModel`: its vtable (`01065af4`), the mesh data (+8) and the texture data (+0xc).
const MODEL_VTABLE: u32 = 0x0106_5af4;
const MODEL_MESH_DATA: u32 = 8;
const MODEL_TEXTURE_DATA: u32 = 0xc;
/// `BSFaceGenModelMeshData`: the EGM data (+8), `spModelRoot` (+0xc), `spModel` (+0x10), the
/// additional vertices (+0x14) and their count (+0x18), `spMorph` (+0x1c), the reference count
/// (+0x20).
const MESH_EGM_DATA: u32 = 8;
const MESH_ROOT: u32 = 0xc;
const MESH_MODEL: u32 = 0x10;
const MESH_VERTICES: u32 = 0x14;
const MESH_VERTEX_COUNT: u32 = 0x18;
const MESH_MORPH: u32 = 0x1c;
const MESH_REFERENCES: u32 = 0x20;
/// `BSFaceGenModelTextureData`: the EGT data (+8).
const TEXTURE_EGT_DATA: u32 = 8;

/// `BSStringT<char>`: constructor, destructor and set (text, length word) (`thiscall`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
/// `NiPointer`: from a raw pointer, assignment (one word) and destructor (`thiscall`).
const NI_POINTER_FROM_RAW: u32 = 0x0063_3c90;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `operator new`, `operator delete`, the Ni allocation and its sized free (`cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_FREE_SIZED: u32 = 0x00aa_1460;
/// `NiRefObject`'s constructor and destructor bodies.
const REF_OBJECT_CONSTRUCT: u32 = 0x0049_68b0;
const REF_OBJECT_DESTRUCT: u32 = 0x0049_6910;
/// The scope timer (kind, 1, file, line; its end) and the file name it is given.
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
const SOURCE_FILE: u32 = 0x0106_5b00;
/// The byte setting that says whether face generation is on (`cdecl`).
const FACE_GEN_ENABLED: u32 = 0x0043_faf0;

/// The EGM and EGT data: `_eh_vector_constructor_iterator_` (block, size, count, constructor,
/// destructor) and `_eh_vector_destructor_iterator_` (block, size, count, destructor); the file
/// name's string from a C string and its destructor; the readers (`cdecl`: the name, the object,
/// +4, +0x1c); each data's element constructor, destructor and clean-up.
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
const NAME_FROM_C: u32 = 0x0044_a4c0;
const NAME_DESTRUCT: u32 = 0x0044_a540;
const READ_EGM_FILE: u32 = 0x00aa_fc80;
const READ_EGT_FILE: u32 = 0x00ab_2640;
const EGM_ELEMENT_CONSTRUCT: u32 = 0x0065_cca0;
const EGM_ELEMENT_DESTRUCT: u32 = 0x0065_cd10;
const EGM_ELEMENT_CLEAR: u32 = 0x0065_cd70;
const EGT_ELEMENT_CONSTRUCT: u32 = 0x0065_cdd0;
const EGT_ELEMENT_DESTRUCT: u32 = 0x0065_ce40;
const EGT_ELEMENT_CLEAR: u32 = 0x0065_cef0;
/// The EGM and EGT data's size.
const MORPH_DATA_SIZE: u32 = 0x34;

/// `LoadModelMesh`: the model loader global and `ModelLoader::LoadFile` (six words);
/// `TES::CreateDeepCopySameTextures` on the global at `011dea10`; the cloning process (0x20 bytes:
/// constructor with a `float`, destructor); the "could not load" message and its printer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
const TES: u32 = 0x011d_ea10;
const CREATE_DEEP_COPY_SAME_TEXTURES: u32 = 0x0045_7ba0;
const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTRUCT: u32 = 0x004a_d270;
const LOAD_FAILED_MESSAGE: u32 = 0x0106_5b50;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// A node's child count and child; an object's name and its text; the text comparison (`cdecl`,
/// 0 when equal) and the geometry names by mesh kind (a word per kind).
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CHILD: u32 = 0x0043_b4a0;
const OBJECT_NAME: u32 = 0x0041_3f40;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
const COMPARE_TEXT: u32 = 0x0040_4dc0;
const MESH_NAMES: u32 = 0x0119_b734;
/// A child's slot that answers it as a geometry.
const SLOT_AS_GEOMETRY: u32 = 0x1c;
/// `NiAVObject::RemoveProperty_ov2` with the property type `004af340` answers,
/// `NiObjectNET::RemoveAllControllers`, `NiObjectNET::RemoveAllExtraData` (`00a5bfa0`, by its
/// body), the skin instance and its root setter, the node flag setter,
/// `NiAVObject::UpdateProperties`, the update data's constructor (0xc bytes: a `float`, two words)
/// and the update.
const REMOVE_PROPERTY: u32 = 0x00a5_b230;
const PROPERTY_TYPE: u32 = 0x004a_f340;
const REMOVE_ALL_CONTROLLERS: u32 = 0x00a5_c050;
const REMOVE_ALL_EXTRA_DATA: u32 = 0x00a5_bfa0;
const SKIN_INSTANCE: u32 = 0x0043_fad0;
const SKIN_SET_ROOT: u32 = 0x0043_7730;
const NODE_SET_FLAG: u32 = 0x0049_02f0;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const UPDATE: u32 = 0x00a5_9c60;
/// The tri file's stream (0x40 bytes: from a path, destructor) and `fffReadTriFile` (`cdecl`:
/// the stream, the tri data; a byte).
const TRI_STREAM_CONSTRUCT: u32 = 0x0044_a4c0;
const TRI_STREAM_DESTRUCT: u32 = 0x0044_a540;
const READ_TRI_FILE: u32 = 0x00ab_5ec0;
/// The tri data's size.
const TRI_DATA_SIZE: u32 = 0xf0;
/// A geometry's vertex count (a `u16`) and its data.
const GEOMETRY_VERTEX_COUNT: u32 = 0x0045_6650;
const GEOMETRY_DATA: u32 = 0x0054_95f0;
/// The hair and head morph data's constructors (0xc and 0x18 bytes; one word: the tri data).
const MORPH_DATA_HAIR_CONSTRUCT: u32 = 0x0066_21d0;
const MORPH_DATA_HEAD_CONSTRUCT: u32 = 0x0066_0ba0;
/// The mesh kind of a head.
const HEAD_KIND: i32 = -1;
/// `vector constructor iterator` (`stdcall`: block, size, count, constructor).
const ARRAY_CONSTRUCT: u32 = 0x0040_1050;
/// The trivial element constructor it is given (the leaves' identity).
const TRIVIAL_CONSTRUCT: u32 = 0x0068_15c0;
/// `NiGeometryData::SetConsistency` (one word) and the geometry's data pointer (+0xb8).
const SET_CONSISTENCY: u32 = 0x00a6_7050;
const GEOMETRY_DATA_POINTER: u32 = 0xb8;

/// The tri data: its vertex vector's size (12-byte vertices) and vertex, the morph vector (+0xd8)
/// with its size and element (0x38 bytes, the vertex count at +0x1c).
const TRI_VERTEX_COUNT: u32 = 0x0065_c700;
const TRI_VERTEX: u32 = 0x0065_c720;
const TRI_MORPHS: u32 = 0xd8;
const TRI_MORPH_COUNT: u32 = 0x0065_cc30;
const TRI_MORPH: u32 = 0x0066_2890;
const TRI_MORPH_VERTICES: u32 = 0x1c;
/// The tri data's other member vectors: the vertex-sized ones' constructor and the colour ones'
/// (`0065c630`, `0065c750`), and their destructors (`0065c6a0`, `0065c7c0`).
const VERTEX_VECTOR_CONSTRUCT: u32 = 0x0065_c630;
const COLOUR_VECTOR_CONSTRUCT: u32 = 0x0065_c750;
const VERTEX_VECTOR_DESTRUCT: u32 = 0x0065_c6a0;
const COLOUR_VECTOR_DESTRUCT: u32 = 0x0065_c7c0;
/// A member vector's base (constructor with the allocator by value, destructor), and the five
/// vectors' `_Buy`s and `_Tidy`s.
const VECTOR_BASE_CONSTRUCT: u32 = 0x0065_d3a0;
const VECTOR_BASE_DESTRUCT: u32 = 0x0065_cfb0;
const VECTOR_48_BUY: u32 = 0x0065_d1c0;
const VECTOR_90_BUY: u32 = 0x0065_d2b0;
const VECTOR_A8_BUY: u32 = 0x0065_d3e0;
const VECTOR_C0_BUY: u32 = 0x0065_d4e0;
const MORPHS_BUY: u32 = 0x0065_d5e0;
const VECTOR_48_TIDY: u32 = 0x0065_d240;
const VECTOR_90_TIDY: u32 = 0x0065_d330;
const VECTOR_A8_TIDY: u32 = 0x0065_d460;
const VECTOR_C0_TIDY: u32 = 0x0065_d560;
const MORPHS_TIDY: u32 = 0x0065_d660;

/// The texture data's size and its load's timer kind and line; `LoadModelMesh`'s.
const TEXTURE_DATA_SIZE: u32 = 0xc;
const TEXTURE_TIMER: (u32, u32) = (0x39, 0x1c0);
const MESH_DATA_SIZE: u32 = 0x24;
const MESH_TIMER: (u32, u32) = (0x38, 0x11e);
/// `0065a840`: the mesh's name (`006505d0`, `thiscall` on the model), `strcpy_s`, `strrchr`,
/// `strcat_s` (`cdecl`), `".egt"`, the buffer's size and `0065c2c0` (`thiscall` on the model).
const MESH_NAME: u32 = 0x0065_05d0;
const STRRCHR: u32 = 0x0040_ab30;
const EGT_EXTENSION: u32 = 0x0106_5b90;
const NAME_BUFFER: u32 = 0x104;
const LOAD_EGT_DATA: u32 = 0x0065_c2c0;

/// `CreateNewMesh`: `NiObject::Clone_ov2`, `NiObject::CreateDeepCopy` (one word: the pointer to
/// fill), the clone's slot that sets its data, the skin instance's data (+0xc) and its setter, the
/// morph extra data's constructor (0x18 bytes; three words) and `NiObjectNET::AddExtraData_ov2`.
const CLONE: u32 = 0x00a5_d680;
const CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const SLOT_SET_DATA: u32 = 0xe4;
const SKIN_DATA: u32 = 0x0043_b230;
const SKIN_SET_DATA: u32 = 0x004a_ddc0;
const MORPH_EXTRA_DATA_CONSTRUCT: u32 = 0x0066_24c0;
const ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
/// `BSFaceGenModelExtraData` (0x10 bytes): `NiExtraData`'s constructor (one word: the name), the
/// name `00607340` answers, the vtable and `spModel` (+0xc).
const EXTRA_DATA_SIZE: u32 = 0x10;
const EXTRA_DATA_CONSTRUCT: u32 = 0x00a7_b440;
const EXTRA_DATA_NAME: u32 = 0x0060_7340;
const MODEL_EXTRA_DATA_VTABLE: u32 = 0x0106_5bf4;
const EXTRA_DATA_MODEL: u32 = 0xc;

/// The strided array's bounds check (one word), the iterator's step (`0065dae0`) and its default
/// constructor (`0065db40`).
const STRIDED_CHECK: u32 = 0x0045_34f0;
const ITERATOR_STEP: u32 = 0x0065_dae0;
const ITERATOR_CONSTRUCT: u32 = 0x0065_db40;

/// `NiPointer<T>::get` on the pointer at `slot` (the leaves').
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `NiPointer<T>::operator=` on the pointer at `slot`.
fn pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    e.call(NI_POINTER_ASSIGN, &args![slot, object]);
}

/// The model's mesh data word.
fn mesh_data(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(MODEL_MESH_DATA))
}

/// `spModel` of the model's mesh data, read again as the exe does.
fn model_geometry(e: &mut Engine, this: Ptr) -> u32 {
    let mesh = mesh_data(e, this);
    pointer_get(e, mesh.wrapping_add(MESH_MODEL))
}

/// A geometry's vertex count (the `u16` widened).
fn vertex_count(e: &mut Engine, geometry: u32) -> u32 {
    u32::from(e.call(GEOMETRY_VERTEX_COUNT, &args![geometry]).u16())
}

/// A scalar deleting destructor's tail: `operator delete` on `this` when `flags & 1`.
fn delete_if(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The EGM and EGT data's constructors: their two 0x18-byte elements at +4, the file name as a
/// temporary string, the file read into them (name, object, +4, +0x1c), the temporary destroyed.
fn morph_data_new(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    construct: u32,
    destruct: u32,
    read: u32,
) -> Ptr {
    let base = this.addr();
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![base.wrapping_add(4), 0x18u32, 2u32, construct, destruct],
    );
    e.with_stack(0x1c, |e, string| {
        e.call(NAME_FROM_C, &args![string, name]);
        e.call(
            read,
            &args![string, base, base.wrapping_add(4), base.wrapping_add(0x1c)],
        );
        e.call(NAME_DESTRUCT, &args![string]);
    });
    this
}

/// The EGM and EGT data's destructors: the clean-up on each element, then both destroyed.
fn morph_data_drop(e: &mut Engine, this: Ptr, clear: u32, destruct: u32) {
    let base = this.addr();
    e.call(clear, &args![base.wrapping_add(4)]);
    e.call(clear, &args![base.wrapping_add(0x1c)]);
    e.call(
        VECTOR_DESTRUCTOR_ITERATOR,
        &args![base.wrapping_add(4), 0x18u32, 2u32, destruct],
    );
}

// Typed from 00659560
/// The EGM data's constructor (unnamed in the engine map; `thiscall`, one word: the file name):
/// its two elements (`0065cca0`, `0065cd10`), then `fffReadEgmFile` (`00aafc80`). Answers `this`.
pub fn egm_data_new(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    morph_data_new(
        e,
        this,
        name,
        EGM_ELEMENT_CONSTRUCT,
        EGM_ELEMENT_DESTRUCT,
        READ_EGM_FILE,
    )
}

// Typed from 00659600
/// The EGM data's destructor (unnamed in the engine map; `thiscall`): `0065cd70` on each element,
/// then both destroyed (`0065cd10`).
pub fn egm_data_drop(e: &mut Engine, this: Ptr) {
    morph_data_drop(e, this, EGM_ELEMENT_CLEAR, EGM_ELEMENT_DESTRUCT);
}

// Typed from 00659670
/// The EGT data's constructor (unnamed in the engine map; `thiscall`, one word: the file name):
/// its two elements (`0065cdd0`, `0065ce40`), then `fffReadEgtFile` (`00ab2640`). Answers `this`.
pub fn egt_data_new(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    morph_data_new(
        e,
        this,
        name,
        EGT_ELEMENT_CONSTRUCT,
        EGT_ELEMENT_DESTRUCT,
        READ_EGT_FILE,
    )
}

// Typed from 00659710
/// The EGT data's destructor (unnamed in the engine map; `thiscall`): `0065cef0` on each element,
/// then both destroyed (`0065ce40`).
pub fn egt_data_drop(e: &mut Engine, this: Ptr) {
    morph_data_drop(e, this, EGT_ELEMENT_CLEAR, EGT_ELEMENT_DESTRUCT);
}

// Typed from 00659780
/// The EGT data's load (unnamed in the engine map; `cdecl`, one word: the file name): 0x34 bytes
/// from `operator new` made the EGT data ([`egt_data_new`]); null when the allocation fails.
pub fn egt_data_load(e: &mut Engine, name: u32) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![MORPH_DATA_SIZE]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x0065_9670, egt_data_new(e, Ptr::new(block), name))
}

// Typed from 006599d0
/// The EGM data's scalar deleting destructor (unnamed in the engine map; `thiscall`, one word: the
/// flags): [`egm_data_drop`], then `operator delete` when `flags & 1`. Answers `this`.
pub fn egm_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_9600, egm_data_drop(e, this));
    delete_if(e, this, flags)
}

// Typed from 00659ab0
/// The EGT data's scalar deleting destructor (unnamed in the engine map; `thiscall`, one word: the
/// flags): [`egt_data_drop`], then `operator delete` when `flags & 1`. Answers `this`.
pub fn egt_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_9710, egt_data_drop(e, this));
    delete_if(e, this, flags)
}

// Typed from 00659800
/// `BSFaceGenModelMeshData`'s constructor (unnamed in the engine map; `thiscall`): the EGM file
/// name, `spModelRoot`, `spModel` and `spMorph` made from 0, no EGM data, the model, root and morph
/// pointers assigned 0, no additional vertices, reference count 0. Answers `this`.
pub fn mesh_data_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(STRING_CONSTRUCT, &args![base]);
    for offset in [MESH_ROOT, MESH_MODEL, MESH_MORPH] {
        e.call(NI_POINTER_FROM_RAW, &args![base.wrapping_add(offset), 0u32]);
    }
    e.mem.set_u32(base.wrapping_add(MESH_EGM_DATA), 0);
    for offset in [MESH_MODEL, MESH_ROOT, MESH_MORPH] {
        pointer_assign(e, base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base.wrapping_add(MESH_VERTICES), 0);
    e.mem.set_u32(base.wrapping_add(MESH_VERTEX_COUNT), 0);
    e.mem.set_u32(base.wrapping_add(MESH_REFERENCES), 0);
    this
}

// Typed from 006598d0
/// `BSFaceGenModelMeshData`'s destructor (unnamed in the engine map; `thiscall`): the model, root
/// and morph pointers assigned 0, the additional vertices freed (`operator delete`) and the EGM
/// data deleted ([`egm_data_delete`] with 1) when set, the three `NiPointer`s' destructors
/// (morph, model, root), the file name's.
pub fn mesh_data_drop(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [MESH_MODEL, MESH_ROOT, MESH_MORPH] {
        pointer_assign(e, base.wrapping_add(offset), 0);
    }
    let vertices = e.mem.u32(base.wrapping_add(MESH_VERTICES));
    if vertices != 0 {
        e.call(OPERATOR_DELETE, &args![vertices]);
    }
    let egm = e.mem.u32(base.wrapping_add(MESH_EGM_DATA));
    if egm != 0 {
        typed_call!(FAMILY, 0x0065_99d0, egm_data_delete(e, Ptr::new(egm), 1));
    }
    for offset in [MESH_MORPH, MESH_MODEL, MESH_ROOT] {
        e.call(NI_POINTER_DESTRUCT, &args![base.wrapping_add(offset)]);
    }
    e.call(STRING_DESTRUCT, &args![base]);
}

// Typed from 00659a00
/// `BSFaceGenModelTextureData`'s constructor (unnamed in the engine map; `thiscall`): the EGT file
/// name, no EGT data. Answers `this`.
pub fn texture_data_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(STRING_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr().wrapping_add(TEXTURE_EGT_DATA), 0);
    this
}

// Typed from 00659a20
/// `BSFaceGenModelTextureData`'s destructor (unnamed in the engine map; `thiscall`): the EGT data
/// deleted ([`egt_data_delete`] with 1) when set, then the file name's destructor.
pub fn texture_data_drop(e: &mut Engine, this: Ptr) {
    let egt = e.mem.u32(this.addr().wrapping_add(TEXTURE_EGT_DATA));
    if egt != 0 {
        typed_call!(FAMILY, 0x0065_9ab0, egt_data_delete(e, Ptr::new(egt), 1));
    }
    e.call(STRING_DESTRUCT, &args![this]);
}

// Typed from 00659ae0
/// `BSFaceGenModel`'s constructor (unnamed in the engine map; `thiscall`): the `NiRefObject` part,
/// the vtable, no mesh data, no texture data. Answers `this`.
pub fn model_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, MODEL_VTABLE);
    e.mem.set_u32(base.wrapping_add(MODEL_MESH_DATA), 0);
    e.mem.set_u32(base.wrapping_add(MODEL_TEXTURE_DATA), 0);
    this
}

// Typed from 00659b20
/// `BSFaceGenModel`'s scalar deleting destructor (Xbox PDB name; `thiscall`, one word: the flags):
/// [`model_drop`], then the sized free of 0x10 bytes (`00aa1460`) when `flags & 1`. Answers
/// `this`.
pub fn model_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_9b50, model_drop(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE_SIZED, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00659b50
/// `BSFaceGenModel`'s destructor body (unnamed in the engine map; `thiscall`): the vtable, the mesh
/// data ([`mesh_data_delete`] with 1) and the texture data ([`texture_data_delete`] with 1) deleted
/// when set, then the `NiRefObject` destructor body.
pub fn model_drop(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MODEL_VTABLE);
    let mesh = e.mem.u32(base.wrapping_add(MODEL_MESH_DATA));
    if mesh != 0 {
        typed_call!(FAMILY, 0x0065_9c10, mesh_data_delete(e, Ptr::new(mesh), 1));
    }
    let texture = e.mem.u32(base.wrapping_add(MODEL_TEXTURE_DATA));
    if texture != 0 {
        typed_call!(
            FAMILY,
            0x0065_9c40,
            texture_data_delete(e, Ptr::new(texture), 1)
        );
    }
    e.call(REF_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00659c10
/// `BSFaceGenModelMeshData`'s scalar deleting destructor (unnamed in the engine map; `thiscall`,
/// one word: the flags): [`mesh_data_drop`], then `operator delete` when `flags & 1`. Answers
/// `this`.
pub fn mesh_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_98d0, mesh_data_drop(e, this));
    delete_if(e, this, flags)
}

// Typed from 00659c40
/// `BSFaceGenModelTextureData`'s scalar deleting destructor (unnamed in the engine map;
/// `thiscall`, one word: the flags): [`texture_data_drop`], then `operator delete` when
/// `flags & 1`. Answers `this`.
pub fn texture_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_9a20, texture_data_drop(e, this));
    delete_if(e, this, flags)
}

// Typed from 00659c70
/// A model's load (unnamed in the engine map; `thiscall`, six words: the EGM name, the model path,
/// the tri path, the EGT name, the mesh kind, the keep-properties byte): 0 while face generation is
/// off (`0043faf0`); else [`load_model_mesh`] (EGM name, model, tri, kind, byte) or-ed with
/// [`load_texture_data`] (EGT name), both made.
#[allow(clippy::too_many_arguments)]
pub fn load(
    e: &mut Engine,
    this: Ptr,
    egm: u32,
    model: u32,
    tri: u32,
    egt: u32,
    kind: i32,
    keep_properties: u8,
) -> bool {
    if e.call(FACE_GEN_ENABLED, &args![]).u8() == 0 {
        return false;
    }
    let mesh = typed_call!(
        FAMILY,
        0x0065_9ce0,
        load_model_mesh(e, this, egm, model, tri, kind, keep_properties)
    );
    let texture = typed_call!(FAMILY, 0x0065_a760, load_texture_data(e, this, egt));
    mesh | texture
}

// Typed from 00659ce0
/// `BSFaceGenModel::LoadModelMesh` (engine map; `thiscall`, five words: the EGM name, the model
/// path, the tri path, the mesh kind, the keep-properties byte). 1 at once when the mesh data
/// exists or there is no EGM name. Otherwise, inside a scope timer (kind 0x38, line 0x11e): new
/// mesh data (0x24 bytes, [`mesh_data_new`]) named by the EGM name. With a model path the model
/// (`ModelLoader::LoadFile(path + 7, 0, 1, 0, 1, 1)`; without it the message and 0) is deep copied
/// as `spModelRoot` and its geometry found ([`load_model`]); with a tri path the morph data is made
/// from the tri file ([`load_tri`]). Finally the geometry's data consistency is set to 0
/// ([`set_consistency`]) and the answer is 1.
pub fn load_model_mesh(
    e: &mut Engine,
    this: Ptr,
    egm: u32,
    model: u32,
    tri: u32,
    kind: i32,
    keep_properties: u8,
) -> bool {
    if mesh_data(e, this) != 0 || egm == 0 {
        return true;
    }
    let timer = e.mem.alloc(8);
    let (timer_kind, line) = MESH_TIMER;
    e.call(
        TIMER_SCOPE_CONSTRUCT,
        &args![timer, timer_kind, 1u32, SOURCE_FILE, line],
    );
    let loaded = load_model_mesh_timed(e, this, egm, model, tri, kind, keep_properties);
    e.call(TIMER_SCOPE_DESTROY, &args![timer]);
    e.mem.free(timer);
    loaded
}

/// [`load_model_mesh`] inside its timer.
fn load_model_mesh_timed(
    e: &mut Engine,
    this: Ptr,
    egm: u32,
    model: u32,
    tri: u32,
    kind: i32,
    keep_properties: u8,
) -> bool {
    let block = e.call(OPERATOR_NEW, &args![MESH_DATA_SIZE]).u32();
    let mesh = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0065_9800, mesh_data_new(e, Ptr::new(block))).addr()
    };
    let slot = this.addr().wrapping_add(MODEL_MESH_DATA);
    e.mem.set_u32(slot, mesh);
    let mesh = e.mem.u32(slot);
    e.call(STRING_SET, &args![mesh, egm, 0u32]);
    if model != 0 {
        let loader = e.mem.u32(MODEL_LOADER);
        let root = e
            .call(
                MODEL_LOADER_LOAD_FILE,
                &args![loader, model.wrapping_add(7), 0u32, 1u32, 0u32, 1u32, 1u32],
            )
            .u32();
        if root == 0 {
            e.call(PRINT_MESSAGE, &args![LOAD_FAILED_MESSAGE, model]);
            return false;
        }
        load_model(e, this, root, kind, keep_properties);
    }
    if tri != 0 {
        load_tri(e, this, tri, kind);
    }
    let mesh = mesh_data(e, this);
    if mesh != 0 && pointer_get(e, mesh.wrapping_add(MESH_MODEL)) != 0 {
        let geometry = pointer_get(e, mesh.wrapping_add(MESH_MODEL));
        typed_call!(FAMILY, 0x0065_a620, set_consistency(e, geometry, 0));
    }
    true
}

/// Whether child `child` of `count` is the geometry `kind` asks for: kind 0 with a single child and
/// any kind past 1 take it; kinds 0 and 1 otherwise by its name against the kind's.
fn wanted_child(e: &mut Engine, child: u32, kind: i32, count: u32) -> bool {
    match kind {
        0 if count == 1 => true,
        0 | 1 => {
            let name = e.call(OBJECT_NAME, &args![child]).u32();
            let text = e.call(FIXED_STRING_TEXT, &args![name]).u32();
            let index = u32::from_ne_bytes(kind.to_ne_bytes());
            let wanted = e.mem.u32(MESH_NAMES.wrapping_add(index.wrapping_mul(4)));
            e.call(COMPARE_TEXT, &args![text, wanted]).u32() == 0
        }
        _ => true,
    }
}

/// `LoadModelMesh`'s model part (`root` the loaded model), under a cloning process (1.0): the deep
/// copy as `spModelRoot`; with one, `spModel` the first child's geometry (vtable slot 0x1c) that
/// [`wanted_child`] takes; that geometry loses, unless the byte is set, its property of type 5, its
/// controllers and `00a5bfa0`'s, a skin instance takes it as its root, and it gets flag 1; then the
/// loaded model updates its properties and itself (time 0).
fn load_model(e: &mut Engine, this: Ptr, root: u32, kind: i32, keep_properties: u8) {
    let process = e.mem.alloc(0x20);
    e.call(CLONING_PROCESS_CONSTRUCT, &args![process, 1.0f32.to_bits()]);
    let tes = e.mem.u32(TES);
    let copy = e
        .call(CREATE_DEEP_COPY_SAME_TEXTURES, &args![tes, root, process])
        .u32();
    let mesh = mesh_data(e, this);
    pointer_assign(e, mesh.wrapping_add(MESH_ROOT), copy);
    let mesh = mesh_data(e, this);
    if pointer_get(e, mesh.wrapping_add(MESH_ROOT)) != 0 {
        let mesh = mesh_data(e, this);
        let model_root = pointer_get(e, mesh.wrapping_add(MESH_ROOT));
        let count = e.call(NODE_CHILD_COUNT, &args![model_root]).u32();
        let mut index = 0u32;
        while index < count {
            let mesh = mesh_data(e, this);
            let model_root = pointer_get(e, mesh.wrapping_add(MESH_ROOT));
            let child = e.call(NODE_CHILD, &args![model_root, index]).u32();
            if child != 0 && wanted_child(e, child, kind, count) {
                let geometry = e.vcall(child, SLOT_AS_GEOMETRY, &args![]).u32();
                let mesh = mesh_data(e, this);
                pointer_assign(e, mesh.wrapping_add(MESH_MODEL), geometry);
            }
            if model_geometry(e, this) != 0 {
                break;
            }
            index += 1;
        }
        if model_geometry(e, this) != 0 {
            strip_geometry(e, this, keep_properties);
        }
        e.call(UPDATE_PROPERTIES, &args![root]);
        e.with_stack(0xc, |e, update| {
            e.call(
                UPDATE_DATA_CONSTRUCT,
                &args![update, 0.0f32.to_bits(), 0u32, 0u32],
            );
            e.call(UPDATE, &args![root, update]);
        });
    }
    e.call(CLONING_PROCESS_DESTRUCT, &args![process]);
    e.mem.free(process);
}

/// The found geometry made ready to morph (see [`load_model`]); `spModel` is read again before
/// each call, as the exe does.
fn strip_geometry(e: &mut Engine, this: Ptr, keep_properties: u8) {
    if keep_properties == 0 {
        let property = e.call(PROPERTY_TYPE, &args![]).u32();
        let geometry = model_geometry(e, this);
        e.call(REMOVE_PROPERTY, &args![geometry, property]);
    }
    let geometry = model_geometry(e, this);
    e.call(REMOVE_ALL_CONTROLLERS, &args![geometry]);
    let geometry = model_geometry(e, this);
    e.call(REMOVE_ALL_EXTRA_DATA, &args![geometry]);
    let geometry = model_geometry(e, this);
    if e.call(SKIN_INSTANCE, &args![geometry]).u32() != 0 {
        let geometry = model_geometry(e, this);
        let skinned = model_geometry(e, this);
        let skin = e.call(SKIN_INSTANCE, &args![skinned]).u32();
        e.call(SKIN_SET_ROOT, &args![skin, geometry]);
    }
    let geometry = model_geometry(e, this);
    e.call(NODE_SET_FLAG, &args![geometry, 1u32]);
}

/// `LoadModelMesh`'s tri part: new tri data (0xf0 bytes, [`tri_data_new`]) read from the file
/// through a stream; when it read and the geometry's vertex count is the tri data's
/// ([`num_model_vtx`]), `spMorph` becomes hair morph data (any kind but -1) or head morph data,
/// and a head keeps the tri vertices past the geometry's ([`keep_additional_vertices`]); the tri
/// data is deleted ([`tri_data_delete`] with 1).
fn load_tri(e: &mut Engine, this: Ptr, path: u32, kind: i32) {
    let block = e.call(OPERATOR_NEW, &args![TRI_DATA_SIZE]).u32();
    let tri = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0065_a4c0, tri_data_new(e, Ptr::new(block))).addr()
    };
    let stream = e.mem.alloc(0x40);
    e.call(TRI_STREAM_CONSTRUCT, &args![stream, path]);
    let read = e.call(READ_TRI_FILE, &args![stream, tri]).u8() != 0;
    let matches = read && {
        let geometry = model_geometry(e, this);
        let vertices = vertex_count(e, geometry);
        vertices == typed_call!(FAMILY, 0x0065_a5a0, num_model_vtx(e, Ptr::new(tri)))
    };
    e.call(TRI_STREAM_DESTRUCT, &args![stream]);
    e.mem.free(stream);
    if matches {
        let (size, construct) = if kind == HEAD_KIND {
            (0x18u32, MORPH_DATA_HEAD_CONSTRUCT)
        } else {
            (0xcu32, MORPH_DATA_HAIR_CONSTRUCT)
        };
        let block = e.call(NI_ALLOCATE, &args![size]).u32();
        let morph = if block == 0 {
            0
        } else {
            e.call(construct, &args![block, tri]).u32()
        };
        let mesh = mesh_data(e, this);
        pointer_assign(e, mesh.wrapping_add(MESH_MORPH), morph);
        if kind == HEAD_KIND {
            let total = e.call(TRI_VERTEX_COUNT, &args![tri]).u32();
            let geometry = model_geometry(e, this);
            if total > vertex_count(e, geometry) {
                keep_additional_vertices(e, this, tri);
            }
        }
    }
    if tri != 0 {
        typed_call!(FAMILY, 0x0065_a650, tri_data_delete(e, Ptr::new(tri), 1));
    }
}

/// The head's additional vertices: their count (the tri data's past the geometry's), an array of
/// that many 12-byte points (`operator new`, the size saturating as the compiler's overflow check
/// does; each point made by the vector constructor iterator with the trivial constructor), and each
/// tri vertex past [`num_model_vtx`] copied in through a `NiPoint3` made on the stack (its words
/// loaded and stored through the x87, z first).
fn keep_additional_vertices(e: &mut Engine, this: Ptr, tri: u32) {
    let total = e.call(TRI_VERTEX_COUNT, &args![tri]).u32();
    let geometry = model_geometry(e, this);
    let vertices = vertex_count(e, geometry);
    let mesh = mesh_data(e, this);
    e.mem.set_u32(
        mesh.wrapping_add(MESH_VERTEX_COUNT),
        total.wrapping_sub(vertices),
    );
    let mesh = mesh_data(e, this);
    let count = e.mem.u32(mesh.wrapping_add(MESH_VERTEX_COUNT));
    let size = count.saturating_mul(0xc);
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block != 0 {
        e.call(
            ARRAY_CONSTRUCT,
            &args![block, 0xcu32, count, TRIVIAL_CONSTRUCT],
        );
    }
    let mesh = mesh_data(e, this);
    e.mem.set_u32(mesh.wrapping_add(MESH_VERTICES), block);
    let mut index = 0u32;
    loop {
        let mesh = mesh_data(e, this);
        if index >= e.mem.u32(mesh.wrapping_add(MESH_VERTEX_COUNT)) {
            break;
        }
        let mut words = [0u32; 3];
        for word in [2u32, 1, 0] {
            let first = typed_call!(FAMILY, 0x0065_a5a0, num_model_vtx(e, Ptr::new(tri)));
            let vertex = e
                .call(TRI_VERTEX, &args![tri, first.wrapping_add(index)])
                .u32();
            words[word as usize] = x87_quiet_bits(e.mem.u32(vertex.wrapping_add(4 * word)));
        }
        e.with_stack(12, |e, point| {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point.addr(), words[0], words[1], words[2])
            );
            let mesh = mesh_data(e, this);
            let target = e
                .mem
                .u32(mesh.wrapping_add(MESH_VERTICES))
                .wrapping_add(index.wrapping_mul(0xc));
            for word in 0..3 {
                let value = e.mem.u32(made.wrapping_add(4 * word));
                e.mem.set_u32(target.wrapping_add(4 * word), value);
            }
        });
        index += 1;
    }
}

/// A member vector's constructor as compiled here: the allocator built in a pushed stack word
/// (which holds `this` from the `PUSH ECX`) handed to the vector base by value, then `_Buy(0)`.
fn vector_new(e: &mut Engine, this: u32, buy: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, this);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, slot));
        let allocator = e.mem.u32(slot);
        e.call(VECTOR_BASE_CONSTRUCT, &args![this, allocator]);
    });
    e.call(buy, &args![this, 0u32]);
    this
}

/// A member vector's destructor: `_Tidy`, then the base's destructor.
fn vector_drop(e: &mut Engine, this: u32, tidy: u32) {
    e.call(tidy, &args![this]);
    e.call(VECTOR_BASE_DESTRUCT, &args![this]);
}

// Typed from 0065a4c0
/// The tri file data's constructor (unnamed in the engine map; `thiscall`): its ten member vectors
/// made in order (at 0, +0x18, +0x30, +0x48, +0x60, +0x78, +0x90, +0xa8, +0xc0, +0xd8). Answers
/// `this`.
pub fn tri_data_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let at = |offset: u32| base.wrapping_add(offset);
    e.call(VERTEX_VECTOR_CONSTRUCT, &args![at(0)]);
    e.call(VERTEX_VECTOR_CONSTRUCT, &args![at(0x18)]);
    e.call(COLOUR_VECTOR_CONSTRUCT, &args![at(0x30)]);
    typed_call!(FAMILY, 0x0065_c820, vector_48_new(e, at(0x48)));
    e.call(VERTEX_VECTOR_CONSTRUCT, &args![at(0x60)]);
    e.call(COLOUR_VECTOR_CONSTRUCT, &args![at(0x78)]);
    typed_call!(FAMILY, 0x0065_c8f0, vector_90_new(e, at(0x90)));
    typed_call!(FAMILY, 0x0065_c9c0, vector_a8_new(e, at(0xa8)));
    typed_call!(FAMILY, 0x0065_ca90, vector_c0_new(e, at(0xc0)));
    typed_call!(FAMILY, 0x0065_cb60, morphs_new(e, at(TRI_MORPHS)));
    this
}

// Typed from 0065a5a0
/// `FffTriFileDataS::numModelVtx` (engine map; `thiscall`): the vertex vector's size, lowered to
/// the smallest morph's vertex count (each morph asked for twice when it lowers it, as the exe
/// does).
pub fn num_model_vtx(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let morphs = base.wrapping_add(TRI_MORPHS);
    let mut count = e.call(TRI_VERTEX_COUNT, &args![base]).u32();
    let mut index = 0u32;
    while index < e.call(TRI_MORPH_COUNT, &args![morphs]).u32() {
        let morph = e.call(TRI_MORPH, &args![morphs, index]).u32();
        if e.mem.u32(morph.wrapping_add(TRI_MORPH_VERTICES)) < count {
            let morph = e.call(TRI_MORPH, &args![morphs, index]).u32();
            count = e.mem.u32(morph.wrapping_add(TRI_MORPH_VERTICES));
        }
        index += 1;
    }
    count
}

// Typed from 0065a620
/// A geometry's data consistency (unnamed in the engine map; `thiscall` on the geometry, one word):
/// `NiGeometryData::SetConsistency` on the data pointer at +0xb8.
pub fn set_consistency(e: &mut Engine, geometry: u32, consistency: u32) {
    let data = pointer_get(e, geometry.wrapping_add(GEOMETRY_DATA_POINTER));
    e.call(SET_CONSISTENCY, &args![data, consistency]);
}

// Typed from 0065a650
/// The tri file data's scalar deleting destructor (unnamed in the engine map; `thiscall`, one
/// word: the flags): [`tri_data_drop`], then `operator delete` when `flags & 1`. Answers `this`.
pub fn tri_data_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0065_a680, tri_data_drop(e, this));
    delete_if(e, this, flags)
}

// Typed from 0065a680
/// The tri file data's destructor (unnamed in the engine map; `thiscall`): its ten member vectors
/// destroyed in reverse order.
pub fn tri_data_drop(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let at = |offset: u32| base.wrapping_add(offset);
    typed_call!(FAMILY, 0x0065_cbd0, morphs_drop(e, at(TRI_MORPHS)));
    typed_call!(FAMILY, 0x0065_cb00, vector_c0_drop(e, at(0xc0)));
    typed_call!(FAMILY, 0x0065_ca30, vector_a8_drop(e, at(0xa8)));
    typed_call!(FAMILY, 0x0065_c960, vector_90_drop(e, at(0x90)));
    e.call(COLOUR_VECTOR_DESTRUCT, &args![at(0x78)]);
    e.call(VERTEX_VECTOR_DESTRUCT, &args![at(0x60)]);
    typed_call!(FAMILY, 0x0065_c890, vector_48_drop(e, at(0x48)));
    e.call(COLOUR_VECTOR_DESTRUCT, &args![at(0x30)]);
    e.call(VERTEX_VECTOR_DESTRUCT, &args![at(0x18)]);
    e.call(VERTEX_VECTOR_DESTRUCT, &args![at(0)]);
}

// Typed from 0065a760
/// The texture data's load (unnamed in the engine map; `thiscall`, one word: the EGT name; the
/// texture half of [`load`]): 1 at once when the texture data exists or there is no name;
/// otherwise, inside a scope timer (kind 0x39, line 0x1c0), new texture data (0xc bytes,
/// [`texture_data_new`]) whose file name takes the name; answers 1.
pub fn load_texture_data(e: &mut Engine, this: Ptr, egt: u32) -> bool {
    let slot = this.addr().wrapping_add(MODEL_TEXTURE_DATA);
    if e.mem.u32(slot) != 0 || egt == 0 {
        return true;
    }
    let timer = e.mem.alloc(8);
    let (timer_kind, line) = TEXTURE_TIMER;
    e.call(
        TIMER_SCOPE_CONSTRUCT,
        &args![timer, timer_kind, 1u32, SOURCE_FILE, line],
    );
    let block = e.call(OPERATOR_NEW, &args![TEXTURE_DATA_SIZE]).u32();
    let texture = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0065_9a00, texture_data_new(e, Ptr::new(block))).addr()
    };
    e.mem.set_u32(slot, texture);
    let texture = e.mem.u32(slot);
    e.call(STRING_SET, &args![texture, egt, 0u32]);
    e.call(TIMER_SCOPE_DESTROY, &args![timer]);
    e.mem.free(timer);
    true
}

// Typed from 0065a840
/// The texture data named after the mesh (unnamed in the engine map; `thiscall`): without texture
/// data, the name `006505d0` gives (when there is one) copied into a 0x104-byte stack buffer
/// (`strcpy_s`); when it has a `.`, the last one and what follows replaced with `".egt"`
/// (`strcat_s`), that loaded as the EGT name ([`load_texture_data`]) and `0065c2c0` called.
pub fn texture_from_mesh_name(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr().wrapping_add(MODEL_TEXTURE_DATA)) != 0 {
        return;
    }
    let name = e.call(MESH_NAME, &args![this]).u32();
    if name == 0 {
        return;
    }
    e.with_stack(NAME_BUFFER, |e, buffer| {
        let buffer = buffer.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), NAME_BUFFER, Ptr::new(name))
        );
        let dot = e.call(STRRCHR, &args![buffer, u32::from(b'.')]).u32();
        if dot != 0 {
            e.mem.set_u8(dot, 0);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    Ptr::new(buffer),
                    NAME_BUFFER,
                    Ptr::new(EGT_EXTENSION)
                )
            );
            typed_call!(FAMILY, 0x0065_a760, load_texture_data(e, this, buffer));
            e.call(LOAD_EGT_DATA, &args![this]);
        }
    });
}

// Typed from 0065a910
/// A head part's mesh (unnamed in the engine map; `thiscall`, two words: the face generation
/// coordinates, the `NiPointer` that receives the mesh): 0 without coordinates or when
/// [`create_new_mesh`] fails; else the EGM morphs applied to the new mesh
/// ([`head::apply_coordinates`] with the coordinates and 1), and when that fails the pointer is
/// cleared and the answer is 0.
pub fn make_mesh(e: &mut Engine, this: Ptr, coordinates: u32, mesh: u32) -> bool {
    if coordinates == 0 {
        return false;
    }
    let made = typed_call!(FAMILY, 0x0065_bbc0, create_new_mesh(e, this, mesh));
    if !made {
        return false;
    }
    let geometry = pointer_get(e, mesh);
    let applied = typed_call!(
        FAMILY,
        0x0065_a970,
        head::apply_coordinates(e, this, coordinates, geometry, 1)
    );
    if !applied {
        pointer_assign(e, mesh, 0);
    }
    applied
}

// Typed from 0065b390
/// A strided array's store (unnamed in the engine map; `thiscall`, two words: the index, a point):
/// the bounds check `004534f0`, then the point's three words stored at `base + index * stride`
/// (base at +0, stride at +4).
pub fn strided_set(e: &mut Engine, this: u32, index: u32, point: u32) {
    e.call(STRIDED_CHECK, &args![this, index]);
    let stride = e.mem.u32(this.wrapping_add(4));
    let target = index.wrapping_mul(stride).wrapping_add(e.mem.u32(this));
    for word in 0..3 {
        let value = e.mem.u32(point.wrapping_add(4 * word));
        e.mem.set_u32(target.wrapping_add(4 * word), value);
    }
}

// Typed from 0065b3e0
/// The morph extra data's count (unnamed in the engine map; `thiscall`, one byte): the word at
/// +0x14 when the byte is set, else the word at +0x10.
pub fn extra_data_count(e: &mut Engine, this: u32, second: bool) -> u32 {
    let offset = if second { 0x14 } else { 0x10 };
    e.mem.u32(this.wrapping_add(offset))
}

// Typed from 0065bbc0
/// `BSFaceGenModel::CreateNewMesh` (engine map; `thiscall`, one word: the `NiPointer` that receives
/// the mesh). Two local `NiPointer`s made from 0 and the target cleared; 0 without mesh data,
/// `spModel` or its data. Otherwise the geometry is cloned (`NiObject::Clone_ov2`) into the target,
/// its data deep copied and set as the clone's data (vtable slot 0xe4); a skin instance with skin
/// data gets a deep copy of it (`004addc0`); the clone gets the morph extra data (0x18 bytes, with
/// the additional vertices and their count; when allocated) and a `BSFaceGenModelExtraData`
/// naming this model ([`extra_data_new`]). Answers 1.
pub fn create_new_mesh(e: &mut Engine, this: Ptr, mesh: u32) -> bool {
    let locals = e.mem.alloc(0x10);
    let (data_copy, skin_copy, deep_data, deep_skin) =
        (locals, locals + 4, locals + 8, locals + 0xc);
    e.call(NI_POINTER_FROM_RAW, &args![data_copy, 0u32]);
    e.call(NI_POINTER_FROM_RAW, &args![skin_copy, 0u32]);
    pointer_assign(e, mesh, 0);
    let usable = mesh_data(e, this) != 0 && model_geometry(e, this) != 0 && {
        let model = model_geometry(e, this);
        e.call(GEOMETRY_DATA, &args![model]).u32() != 0
    };
    if !usable {
        e.call(NI_POINTER_DESTRUCT, &args![skin_copy]);
        e.call(NI_POINTER_DESTRUCT, &args![data_copy]);
        e.mem.free(locals);
        return false;
    }
    let model = model_geometry(e, this);
    let clone = e.call(CLONE, &args![model]).u32();
    pointer_assign(e, mesh, clone);
    e.call(NI_POINTER_FROM_RAW, &args![deep_data, 0u32]);
    let model = model_geometry(e, this);
    let data = e.call(GEOMETRY_DATA, &args![model]).u32();
    e.call(CREATE_DEEP_COPY, &args![data, deep_data]);
    let copied = pointer_get(e, deep_data);
    pointer_assign(e, data_copy, copied);
    let target = pointer_get(e, mesh);
    let copied = pointer_get(e, data_copy);
    e.vcall(target, SLOT_SET_DATA, &args![copied]);
    let target = pointer_get(e, mesh);
    let skin = e.call(SKIN_INSTANCE, &args![target]).u32();
    if skin != 0 && e.call(SKIN_DATA, &args![skin]).u32() != 0 {
        e.call(NI_POINTER_FROM_RAW, &args![deep_skin, 0u32]);
        let skin_data = e.call(SKIN_DATA, &args![skin]).u32();
        e.call(CREATE_DEEP_COPY, &args![skin_data, deep_skin]);
        let copied = pointer_get(e, deep_skin);
        pointer_assign(e, skin_copy, copied);
        let copied = pointer_get(e, skin_copy);
        e.call(SKIN_SET_DATA, &args![skin, copied]);
        e.call(NI_POINTER_DESTRUCT, &args![deep_skin]);
    }
    let block = e.call(NI_ALLOCATE, &args![0x18u32]).u32();
    let morph = if block == 0 {
        0
    } else {
        let count = e
            .mem
            .u32(mesh_data(e, this).wrapping_add(MESH_VERTEX_COUNT));
        let vertices = e.mem.u32(mesh_data(e, this).wrapping_add(MESH_VERTICES));
        let target = pointer_get(e, mesh);
        e.call(
            MORPH_EXTRA_DATA_CONSTRUCT,
            &args![block, target, vertices, count],
        )
        .u32()
    };
    if morph != 0 {
        let target = pointer_get(e, mesh);
        e.call(ADD_EXTRA_DATA, &args![target, morph]);
    }
    let block = e.call(NI_ALLOCATE, &args![EXTRA_DATA_SIZE]).u32();
    let extra = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0065_be60,
            extra_data_new(e, Ptr::new(block), this.addr())
        )
        .addr()
    };
    let target = pointer_get(e, mesh);
    e.call(ADD_EXTRA_DATA, &args![target, extra]);
    e.call(NI_POINTER_DESTRUCT, &args![deep_data]);
    e.call(NI_POINTER_DESTRUCT, &args![skin_copy]);
    e.call(NI_POINTER_DESTRUCT, &args![data_copy]);
    e.mem.free(locals);
    true
}

// Typed from 0065be60
/// `BSFaceGenModelExtraData`'s constructor (by the vtable it stores; unnamed in the engine map;
/// `thiscall`, one word: the model): `NiExtraData` named by `00607340`, the vtable, `spModel` made
/// from 0 and assigned the model. Answers `this`.
pub fn extra_data_new(e: &mut Engine, this: Ptr, model: u32) -> Ptr {
    let base = this.addr();
    let name = e.call(EXTRA_DATA_NAME, &args![]).u32();
    e.call(EXTRA_DATA_CONSTRUCT, &args![base, name]);
    e.mem.set_u32(base, MODEL_EXTRA_DATA_VTABLE);
    let slot = base.wrapping_add(EXTRA_DATA_MODEL);
    e.call(NI_POINTER_FROM_RAW, &args![slot, 0u32]);
    pointer_assign(e, slot, model);
    this
}

// Typed from 0065c820
/// The tri data's vector at +0x48: its constructor (unnamed in the engine map; `thiscall`): the
/// base, then `_Buy(0)` (`0065d1c0`). Answers `this`.
pub fn vector_48_new(e: &mut Engine, this: u32) -> u32 {
    vector_new(e, this, VECTOR_48_BUY)
}

// Typed from 0065c890
/// The tri data's vector at +0x48: its destructor (unnamed in the engine map): `_Tidy`
/// (`0065d240`), then the base's destructor.
pub fn vector_48_drop(e: &mut Engine, this: u32) {
    vector_drop(e, this, VECTOR_48_TIDY);
}

// Typed from 0065c8f0
/// The tri data's vector at +0x90: its constructor (unnamed in the engine map): the base, then
/// `_Buy(0)` (`0065d2b0`). Answers `this`.
pub fn vector_90_new(e: &mut Engine, this: u32) -> u32 {
    vector_new(e, this, VECTOR_90_BUY)
}

// Typed from 0065c960
/// The tri data's vector at +0x90: its destructor (unnamed in the engine map): `_Tidy`
/// (`0065d330`), then the base's destructor.
pub fn vector_90_drop(e: &mut Engine, this: u32) {
    vector_drop(e, this, VECTOR_90_TIDY);
}

// Typed from 0065c9c0
/// The tri data's vector at +0xa8: its constructor (unnamed in the engine map): the base, then
/// `_Buy(0)` (`0065d3e0`). Answers `this`.
pub fn vector_a8_new(e: &mut Engine, this: u32) -> u32 {
    vector_new(e, this, VECTOR_A8_BUY)
}

// Typed from 0065ca30
/// The tri data's vector at +0xa8: its destructor (unnamed in the engine map): `_Tidy`
/// (`0065d460`), then the base's destructor.
pub fn vector_a8_drop(e: &mut Engine, this: u32) {
    vector_drop(e, this, VECTOR_A8_TIDY);
}

// Typed from 0065ca90
/// The tri data's vector at +0xc0: its constructor (unnamed in the engine map): the base, then
/// `_Buy(0)` (`0065d4e0`). Answers `this`.
pub fn vector_c0_new(e: &mut Engine, this: u32) -> u32 {
    vector_new(e, this, VECTOR_C0_BUY)
}

// Typed from 0065cb00
/// The tri data's vector at +0xc0: its destructor (unnamed in the engine map): `_Tidy`
/// (`0065d560`), then the base's destructor.
pub fn vector_c0_drop(e: &mut Engine, this: u32) {
    vector_drop(e, this, VECTOR_C0_TIDY);
}

// Typed from 0065cb60
/// The tri data's morph vector (+0xd8): its constructor (unnamed in the engine map): the base, then
/// `_Buy(0)` (`0065d5e0`). Answers `this`.
pub fn morphs_new(e: &mut Engine, this: u32) -> u32 {
    vector_new(e, this, MORPHS_BUY)
}

// Typed from 0065cbd0
/// The tri data's morph vector (+0xd8): its destructor (unnamed in the engine map): `_Tidy`
/// (`0065d660`), then the base's destructor.
pub fn morphs_drop(e: &mut Engine, this: u32) {
    vector_drop(e, this, MORPHS_TIDY);
}

// Typed from 0065cf50
/// An iterator's post-increment (unnamed in the engine map; `thiscall`, two words: the result, an
/// unread word): its two words kept, the iterator stepped (`0065dae0`), the kept words written to
/// the result, which is answered.
pub fn iterator_post_step(e: &mut Engine, this: u32, result: u32, _unused: u32) -> u32 {
    let first = e.mem.u32(this);
    let second = e.mem.u32(this.wrapping_add(4));
    e.call(ITERATOR_STEP, &args![this]);
    e.mem.set_u32(result, first);
    e.mem.set_u32(result.wrapping_add(4), second);
    result
}

// Typed from 0065cf90
/// An iterator's pre-increment (unnamed in the engine map; `thiscall`): `0065db40`, then `this`.
pub fn iterator_pre_step(e: &mut Engine, this: u32) -> u32 {
    e.call(ITERATOR_CONSTRUCT, &args![this]);
    this
}

/// This module's functions, by exe address (public: its differential test turns these on alone,
/// so the other units' callees can be stand-ins).
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_9560, egm_data_new(Ptr, u32) -> Ptr),
        entry!(0x0065_9600, egm_data_drop(Ptr)),
        entry!(0x0065_9670, egt_data_new(Ptr, u32) -> Ptr),
        entry!(0x0065_9710, egt_data_drop(Ptr)),
        entry!(0x0065_9780, egt_data_load(u32) -> Ptr),
        entry!(0x0065_99d0, egm_data_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_9ab0, egt_data_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_9800, mesh_data_new(Ptr) -> Ptr),
        entry!(0x0065_98d0, mesh_data_drop(Ptr)),
        entry!(0x0065_9a00, texture_data_new(Ptr) -> Ptr),
        entry!(0x0065_9a20, texture_data_drop(Ptr)),
        entry!(0x0065_9ae0, model_new(Ptr) -> Ptr),
        entry!(0x0065_9b20, model_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_9b50, model_drop(Ptr)),
        entry!(0x0065_9c10, mesh_data_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_9c40, texture_data_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_9c70, load(Ptr, u32, u32, u32, u32, i32, u8) -> bool),
        entry!(0x0065_9ce0, load_model_mesh(Ptr, u32, u32, u32, i32, u8) -> bool),
        entry!(0x0065_a4c0, tri_data_new(Ptr) -> Ptr),
        entry!(0x0065_a5a0, num_model_vtx(Ptr) -> u32),
        entry!(0x0065_a620, set_consistency(u32, u32)),
        entry!(0x0065_a650, tri_data_delete(Ptr, u32) -> Ptr),
        entry!(0x0065_a680, tri_data_drop(Ptr)),
        entry!(0x0065_a760, load_texture_data(Ptr, u32) -> bool),
        entry!(0x0065_a840, texture_from_mesh_name(Ptr)),
        entry!(0x0065_a910, make_mesh(Ptr, u32, u32) -> bool),
        entry!(0x0065_b390, strided_set(u32, u32, u32)),
        entry!(0x0065_b3e0, extra_data_count(u32, bool) -> u32),
        entry!(0x0065_bbc0, create_new_mesh(Ptr, u32) -> bool),
        entry!(0x0065_be60, extra_data_new(Ptr, u32) -> Ptr),
        entry!(0x0065_c820, vector_48_new(u32) -> u32),
        entry!(0x0065_c890, vector_48_drop(u32)),
        entry!(0x0065_c8f0, vector_90_new(u32) -> u32),
        entry!(0x0065_c960, vector_90_drop(u32)),
        entry!(0x0065_c9c0, vector_a8_new(u32) -> u32),
        entry!(0x0065_ca30, vector_a8_drop(u32)),
        entry!(0x0065_ca90, vector_c0_new(u32) -> u32),
        entry!(0x0065_cb00, vector_c0_drop(u32)),
        entry!(0x0065_cb60, morphs_new(u32) -> u32),
        entry!(0x0065_cbd0, morphs_drop(u32)),
        entry!(0x0065_cf50, iterator_post_step(u32, u32, u32) -> u32),
        entry!(0x0065_cf90, iterator_pre_step(u32) -> u32),
    ]
}
