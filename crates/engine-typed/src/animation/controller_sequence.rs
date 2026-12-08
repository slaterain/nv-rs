//! The controller sequence's own functions: the sequence object (its items, ID tags, times, notes,
//! owner and state), the arrays it keeps them in, and the code that builds, links, loads, saves,
//! clones, morphs and cross-fades it. The per-frame step is [`super::sequence_update`] and the
//! scaled time and weight hand-out are [`super::sequence`].
//!
//! Fields as the code reads them (Xbox PDB): `NiControllerSequence`'s name (+0x8), item count
//! (+0xc), items (+0x14, 0x10 bytes each), ID tags (+0x18, 0x14 bytes each), weight (+0x1c), text
//! keys (+0x20), cycle type (+0x24), frequency (+0x28), begin and end key times (+0x2c, +0x30),
//! last, weighted last and last scaled times (+0x34, +0x38, +0x3c), owner (+0x40), state (+0x44),
//! offset (+0x48), ease start and end (+0x4c, +0x50), destination frame (+0x54), partner (+0x58),
//! accum root name and object (+0x5c, +0x60), string palette (+0x64), current note index (+0x68),
//! notes (+0x6c) and note count (+0x70).
//!
//! **Floats.** Sequences are updated on the AI threads and on main, so this family is
//! [`Threads::Both`]: the x87 helpers ([`engine_core::x87`]) do every float operation, as the exe's
//! x87 code does, and every float store is rounded through them. Integer and pointer logic is
//! plain.

use super::{sequence, sequence_update, FAMILY};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::types::NiTArray;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

image! {
    /// `NiControllerSequence` (Xbox PDB), 0x74 bytes on PC as on the Xbox, an `NiObject`
    /// derivative: the name, the interpolator and ID-tag arrays, the timing, the owner and
    /// state, and the animation notes. Its float fields are read as words.
    pub struct NiControllerSequence / NiControllerSequenceImage: 0x74 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_kName` (Xbox PDB): an `NiFixedString` handle.
        0x08 m_kName: u32,
        /// `m_uiArraySize` (Xbox PDB).
        0x0C m_uiArraySize: u32,
        /// `m_uiArrayGrowBy` (Xbox PDB).
        0x10 m_uiArrayGrowBy: u32,
        /// `m_pkInterpArray` (Xbox PDB): `InterpArrayItem` (0x10 bytes each).
        0x14 m_pkInterpArray: Ptr,
        /// `m_pkIDTagArray` (Xbox PDB): `IDTag` (0x14 bytes each).
        0x18 m_pkIDTagArray: Ptr,
        /// `m_fSeqWeight` (Xbox PDB).
        0x1C m_fSeqWeight: u32,
        /// `m_spTextKeys` (Xbox PDB): `NiPointer<NiTextKeyExtraData>`.
        0x20 m_spTextKeys: Ptr,
        /// `m_eCycleType` (Xbox PDB).
        0x24 m_eCycleType: u32,
        /// `m_fFrequency` (Xbox PDB).
        0x28 m_fFrequency: u32,
        /// `m_fBeginKeyTime` (Xbox PDB).
        0x2C m_fBeginKeyTime: u32,
        /// `m_fEndKeyTime` (Xbox PDB).
        0x30 m_fEndKeyTime: u32,
        /// `m_fLastTime` (Xbox PDB).
        0x34 m_fLastTime: u32,
        /// `m_fWeightedLastTime` (Xbox PDB).
        0x38 m_fWeightedLastTime: u32,
        /// `m_fLastScaledTime` (Xbox PDB).
        0x3C m_fLastScaledTime: u32,
        /// `m_pkOwner` (Xbox PDB): `NiControllerManager *`.
        0x40 m_pkOwner: Ptr,
        /// `m_eState` (Xbox PDB): `AnimState`.
        0x44 m_eState: u32,
        /// `m_fOffset` (Xbox PDB).
        0x48 m_fOffset: u32,
        /// `m_fStartTime` (Xbox PDB).
        0x4C m_fStartTime: u32,
        /// `m_fEndTime` (Xbox PDB).
        0x50 m_fEndTime: u32,
        /// `m_fDestFrame` (Xbox PDB).
        0x54 m_fDestFrame: u32,
        /// `m_pkPartnerSequence` (Xbox PDB).
        0x58 m_pkPartnerSequence: Ptr,
        /// `m_kAccumRootName` (Xbox PDB): an `NiFixedString` handle.
        0x5C m_kAccumRootName: u32,
        /// `m_pkAccumRoot` (Xbox PDB): `NiAVObject *`.
        0x60 m_pkAccumRoot: Ptr,
        /// `m_spDeprecatedStringPalette` (Xbox PDB).
        0x64 m_spDeprecatedStringPalette: Ptr,
        /// `ssCurAnimNIdx` (Xbox PDB).
        0x68 ssCurAnimNIdx: i16,
        /// `spAnimNotesA` (Xbox PDB): `NiPointer<BSAnimNote> *`.
        0x6C spAnimNotesA: Ptr,
        /// `usNumNotes` (Xbox PDB).
        0x70 usNumNotes: u16,
        /// `bRemovableObjects` (Xbox PDB).
        0x72 bRemovableObjects: bool,
    }

    /// `NiControllerSequence::InterpArrayItem` (Xbox PDB), 0x10 bytes.
    pub struct InterpArrayItem / InterpArrayItemImage: 0x10 {
        /// `m_spInterpolator` (Xbox PDB): `NiPointer<NiInterpolator>`.
        0x00 m_spInterpolator: Ptr,
        /// `m_spInterpCtlr` (Xbox PDB): `NiPointer<NiInterpController>`.
        0x04 m_spInterpCtlr: Ptr,
        /// `m_pkBlendInterp` (Xbox PDB): `NiBlendInterpolator *`.
        0x08 m_pkBlendInterp: Ptr,
        /// `m_ucBlendIdx` (Xbox PDB).
        0x0C m_ucBlendIdx: u8,
        /// `m_ucPriority` (Xbox PDB).
        0x0D m_ucPriority: u8,
        /// The two bytes after the priority.
        0x0E m_pad: u16,
    }

    /// `NiControllerSequence::IDTag` (Xbox PDB), 0x14 bytes: five `NiFixedString` handles.
    pub struct IDTag / IDTagImage: 0x14 {
        /// `m_kAVObjectName` (Xbox PDB).
        0x00 m_kAVObjectName: u32,
        /// `m_kPropertyType` (Xbox PDB).
        0x04 m_kPropertyType: u32,
        /// `m_kCtlrType` (Xbox PDB).
        0x08 m_kCtlrType: u32,
        /// `m_kCtlrID` (Xbox PDB).
        0x0C m_kCtlrID: u32,
        /// `m_kInterpolatorID` (Xbox PDB).
        0x10 m_kInterpolatorID: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes: the position and the read and write functions.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `m_pfnRead` (Xbox PDB).
        0x08 m_pfnRead: u32,
        /// `m_pfnWrite` (Xbox PDB).
        0x0C m_pfnWrite: u32,
    }

}

/// The words of `NiStream` this module reads: the stream header's version (`+4`), the NIF
/// version (`+0xd8`), the top objects (`+0x21c`: elements `+0x220`, size `+0x228`) and the
/// input and output streams (`+0x24c`, `+0x250`).
const STREAM_BS_HEADER: u32 = 0x004;
const STREAM_NIF_VERSION: u32 = 0x0D8;

/// `NiControllerSequence::ms_RTTI` (the class's `NiRTTI` record).
const NI_CONTROLLER_SEQUENCE_RTTI: u32 = 0x011f_36dc;
/// Sizes: an `InterpArrayItem` is 0x10 bytes, an `IDTag` 0x14 bytes.
const INTERP_ITEM_SIZE: u32 = 0x10;
const ID_TAG_SIZE: u32 = 0x14;
/// The top objects' elements and size inside `NiStream`'s `m_kTopObjects`, and its input and
/// output streams.
const STREAM_TOP_ELEMENTS: u32 = 0x220;
const STREAM_TOP_SIZE: u32 = 0x228;
const STREAM_INPUT: u32 = 0x24C;
const STREAM_OUTPUT: u32 = 0x250;

/// `NiControllerSequence`'s vtable, the vtable of the `NiTArray<NiPointer<NiInterpController>>`
/// (`01096620`) that `00a34450` destroys and the vtable of the
/// `NiTObjectArray<NiPointer<NiInterpController>>` that `00a352f0` makes on the stack
/// (`01096688`); `00a47600` frees such an array's elements (`cdecl`, `(elements)`).
const NI_CONTROLLER_SEQUENCE_VTABLE: u32 = 0x0109_6584;
const INTERP_CONTROLLER_ARRAY_VTABLE: u32 = 0x0109_6620;
const SEQUENCE_CONTROLLER_ARRAY_VTABLE: u32 = 0x0109_6688;
const POINTER_ARRAY_FREE: u32 = 0x00a4_7600;
/// The memory manager singleton, its `Allocate` (`this` = the manager, `(size)`) and
/// `Deallocate` (`(block)`); the game's `operator new` (`cdecl`, `(size)`), the table allocator
/// (`cdecl`, `(size)`) and its free (`cdecl`, `(block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
/// The C runtime: `_vector_constructor_iterator_` (`cdecl`, `(array, element size, count,
/// constructor)`), `atexit` (`cdecl`, `(function)`), `strcpy_s` (`cdecl`, `(destination, size,
/// source)`), `strchr` (`cdecl`, `(text, character)`), `sprintf` and `_CIfmod` (`00ec913a`).
/// `InterlockedIncrement` and `InterlockedDecrement` are import slots.
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const ATEXIT: u32 = 0x00ec_658f;
const STRING_COPY_SECURE: u32 = 0x00ec_65a6;
const STRCHR: u32 = 0x00ec_7690;
const SPRINTF: u32 = 0x00ec_623a;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The word that holds the handle of the empty `NiFixedString`, the static `NiFixedString` at
/// `011f49e0` (set at start-up) and the constructor of a `NiFixedString` from characters
/// (`cdecl`, `(chars)`, answers the handle with a count taken).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NO_NAME: u32 = 0x011f_49e0;
const FIXED_STRING_FROM_CHARS: u32 = 0x00a5_b690;
/// The element constructors `_vector_constructor_iterator_` runs: `InterpArrayItem`
/// (`00a31240`), `IDTag` (`00a31680`) and the one of the animation note pointer array
/// (`00b54620`).
const INTERP_ITEM_CONSTRUCTOR: u32 = 0x00a3_1240;
const ID_TAG_CONSTRUCTOR: u32 = 0x00a3_1680;
const POINTER_CONSTRUCTOR: u32 = 0x00b5_4620;
/// `NiStricmp`, `NiStrnicmp` (`cdecl`) and `NiSprintf` (`cdecl`, `(destination, size, format,
/// ...)`).
const NI_SPRINTF: u32 = 0x00a3_05b0;
/// The float constants: `-FLT_MAX` (float `01015f5c`, double `010241b0`), `FLT_MAX` (float
/// `01096548`, double `010231b0`) and the float `0.0001` (`010141cc`) that `00a350d0` raises a
/// non-positive time to.
const NEGATIVE_FLT_MAX_FLOAT: u32 = 0x0101_5f5c;
const NEGATIVE_FLT_MAX_DOUBLE: u32 = 0x0102_41b0;
const FLT_MAX_FLOAT: u32 = 0x0109_6548;
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
const SMALL_TIME: u32 = 0x0101_41cc;
/// The `NiRTTI` records the code compares: `NiMultiTargetTransformController` (`011f36bc`),
/// `BSMultiTargetTreadTransfController` (`011f36e4`), `NiTransformController` (`011f36ec`),
/// `NiInterpController` (`011f36b4`), `NiBlendInterpolator` (`011f36fc`) and
/// `NiDefaultAVObjectPalette` (`011f4a04`).
const NI_MULTI_TARGET_TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36bc;
const BS_MULTI_TARGET_TREAD_TRANSF_CONTROLLER_RTTI: u32 = 0x011f_36e4;
const NI_TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const NI_INTERP_CONTROLLER_RTTI: u32 = 0x011f_36b4;
const NI_BLEND_INTERPOLATOR_RTTI: u32 = 0x011f_36fc;
const NI_DEFAULT_AV_OBJECT_PALETTE_RTTI: u32 = 0x011f_4a04;
/// The character pointer and the length (`int`) that identify the morph keys' text: a key text
/// is a morph key when `NiStrnicmp(text, *011a8244, *011a8248)` is 0.
const MORPH_TAG_POINTER: u32 = 0x011a_8244;
const MORPH_TAG_LENGTH: u32 = 0x011a_8248;
/// The 16-bit "no index" word (`01096320`) and the byte (`01096968`) that is an item's invalid
/// blend index.
const INVALID_INDEX: u32 = 0x0109_6320;
const INVALID_BLEND_INDEX: u32 = 0x0109_6968;
/// Texts: `"PROP"` with a newline, `"PROP"`, `"%s"` with a newline and two `%s`, `"%s = %s"`,
/// `"BSTreadTransfController"` and
/// `"Bip01"` (`0101e460`).
const TEXT_PROP: u32 = 0x0109_6554;
const TEXT_PROP_MARKER: u32 = 0x0109_6614;
const TEXT_FORMAT_PROP: u32 = 0x0109_654c;
const TEXT_FORMAT_STATE: u32 = 0x0109_655c;
const TEXT_TREAD_TRANSF_CONTROLLER: u32 = 0x0109_6564;
const TEXT_BIP01: u32 = 0x0101_e460;
/// The state names `GetViewerString` prints, by state (`INACTIVE`, `ANIMATING`, `EASEIN`,
/// `EASEOUT`, `TRANSSOURCE`, `TRANSDEST`, `MORPHSOURCE`).
const STATE_NAMES: [u32; 7] = [
    0x0102_0fd4,
    0x0102_0fc8,
    0x0102_0fc0,
    0x0102_0fb8,
    0x0102_0fac,
    0x0102_0fa0,
    0x0102_0f94,
];
/// Function-local statics: the name handle of `"BSTreadTransfController"` (`011f36c4`, guard
/// `011f36c8`, destructor for `atexit` `00fdad60`), the one of `"Bip01"` (`011f36cc`, guard
/// `011f36d0`, `00fdad80`) and the null `NiPointer` that `00a32940` compares with (`011f36d4`,
/// guard `011f36d8`, `00fdada0`).
const TREAD_NAME_STATIC: u32 = 0x011f_36c4;
const TREAD_NAME_GUARD: u32 = 0x011f_36c8;
const TREAD_NAME_ATEXIT: u32 = 0x00fd_ad60;
const BIP01_NAME_STATIC: u32 = 0x011f_36cc;
const BIP01_NAME_GUARD: u32 = 0x011f_36d0;
const BIP01_NAME_ATEXIT: u32 = 0x00fd_ad80;
const NULL_POINTER_STATIC: u32 = 0x011f_36d4;
const NULL_POINTER_GUARD: u32 = 0x011f_36d8;
const NULL_POINTER_ATEXIT: u32 = 0x00fd_ada0;
/// The controller functions called by address: `NiInterpController`'s constructor
/// (`00a2f8c0`), `NiMultiTargetTransformController`'s (`00a2feb0`, `(count)`) that makes its
/// interpolators and targets, `NiMultiTargetTransformController`'s vtable (`01096444`),
/// `BSMultiTargetTreadTransfController`'s constructor (`00a36070`, `(count, sum)`), its
/// `FindIndex` (`00a35910`, `(object)`), `GetInterpolator` (`00a358a0`, `(index)`), add
/// (`00a35fe0`, `(object, counter, record)`) and set (`00a35f70`, `(index, object, counter,
/// record)`).
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
const MULTI_TARGET_SET_COUNT: u32 = 0x00a2_feb0;
const NI_MULTI_TARGET_TRANSFORM_CONTROLLER_VTABLE: u32 = 0x0109_6444;
const TREAD_CONTROLLER_CONSTRUCT: u32 = 0x00a3_6070;
const TREAD_CONTROLLER_FIND_INDEX: u32 = 0x00a3_5910;
const TREAD_CONTROLLER_GET_INTERPOLATOR: u32 = 0x00a3_58a0;
const TREAD_CONTROLLER_ADD: u32 = 0x00a3_5fe0;
const TREAD_CONTROLLER_SET: u32 = 0x00a3_5f70;
/// `NiTimeController::SetNext` (`00a67260`, `this` = a controller, `(next)`) and the `NiPointer`
/// assignment that goes through the reference-counting helpers (`0066b0d0`, `this` = the slot,
/// `(object)`).
const CONTROLLER_SET_NEXT: u32 = 0x00a6_7260;
const POINTER_SLOT_ASSIGN: u32 = 0x0066_b0d0;
/// `NiObjectNET`'s `GetController` (`this` = the object, `(rtti)`) and `RemoveController`
/// (`(controller)`).
const OBJECT_NET_GET_CONTROLLER: u32 = 0x00a5_c570;
const OBJECT_NET_REMOVE_CONTROLLER: u32 = 0x00a5_c480;
/// `NiObject`'s functions: constructor, destructor body, the member copy (`this` = the source,
/// `(destination, process)`), `ProcessClone`, the clone helper (`this` = an object,
/// `(process)`), `RegisterStreamables`, `LoadBinary`, `IsEqual`, `GetViewerStrings`; and the
/// empty function (`RET 4`) that `NiObject::SaveBinary`, `LinkObject` and `PostLinkObject` are.
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
const OBJECT_PROCESS_CLONE: u32 = 0x00a5_d430;
const OBJECT_CLONE_NEW: u32 = 0x00a5_d3f0;
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const OBJECT_STREAM_HOOK: u32 = 0x00a8_9af0;
/// The cloning process's map lookup (`this` = the map, `(key, &out)`, answers whether there is a
/// clone) and the two `NiPointer` assignments `ProcessClone` runs on an item: `00a5f860` from a
/// pointer (`this` = the slot, `(object)`) and `00c663d0` from a reference (`this` = the slot,
/// `(&source slot)`).
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const POINTER_ASSIGN_FROM_REFERENCE: u32 = 0x00c6_63d0;
/// `NiStream` (`this` = the stream): `ResolveLinkID` (reads a link id and answers its object),
/// `GetObjectFromLinkID` (answers the object of the next link id), `ReadLinkID` (reads a link id
/// into the list), `SaveFixedString` (`(&handle)`), `LoadFixedString` (`(&handle)`) and
/// `LoadCStringAsFixedString` (`(&handle)`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ea0;
/// The converter of an old file's top object (`cdecl`, `(stream, index, &object, 0)`).
const STREAM_GET_OBJECT_AT: u32 = 0x00a4_7f40;
/// `NiGetViewerString` (`cdecl`): `(text)`, `_ov8` `(name, int)`, `_ov9` `(name, float)`,
/// `_ov11` `(name, text)`; and `NiTimeController::GetViewerString_ov2` (`cdecl`, `(name, cycle
/// type)`).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_OV8: u32 = 0x00a7_d510;
const GET_VIEWER_STRING_OV9: u32 = 0x00a7_d550;
const GET_VIEWER_STRING_OV11: u32 = 0x00a7_d5e0;
const TIME_CONTROLLER_GET_VIEWER_STRING: u32 = 0x00a6_d190;
/// The viewer-string array's growth (`this` = the array, `(new capacity)`) and `SetAt`
/// (`(index, &string)`).
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// Functions of the unit's neighbours: the sequence functions this file does not translate:
/// `00a30640` (an `IDTag` reset), `00a30700` (an `InterpArrayItem`'s destructor), `00a30750` (an
/// `IDTag`'s destructor) and `00a316a0` (the constructor of an empty sequence); `00653290`, a
/// cast (`this` = an object, `(rtti)`, answers the object or 0); and the getter `00dbbc10` that
/// answers the item count (`+0x14`) of a palette's map.
const ID_TAG_RESET: u32 = 0x00a3_0640;
const INTERP_ITEM_DESTRUCT: u32 = 0x00a3_0700;
const ID_TAG_DESTRUCT: u32 = 0x00a3_0750;
const SEQUENCE_CONSTRUCT_EMPTY: u32 = 0x00a3_16a0;
const OBJECT_CAST: u32 = 0x0065_3290;
const PALETTE_ITEM_COUNT: u32 = 0x00db_bc10;
/// Virtual slots. Of every object: `DeleteThis` (4), `GetRTTI` (8), `SaveLinkID` of the
/// `NiStream` (0x30), `CreateClone` (0x48), `RegisterStreamables` (0x54), `IsEqual` (0x5c),
/// `ProcessClone` (0x68); of the sequence: `Deactivate` (0x8c); of a palette: `GetAVObject`
/// (0x8c); of a node: `SetSelectiveUpdateFlags` (0xa0); of a controller: `SetTarget` (0x98),
/// the interpolator count (0xb4), ID (0xb8), index for an ID (0xbc), index for a tag (0xc0),
/// `GetInterpolator` (0xc4), `SetInterpolator` (0xc8), `GetCtlrID` (0xd0), `CreatePoseInterpolator`
/// (0xd4) and `CreateBlendInterpolator` (0xdc); of an interpolator: the check against a palette
/// (0xcc); of a blend interpolator: `AddInterpInfo` (0xdc).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_DEACTIVATE: u32 = 0x8c;
const SLOT_GET_AV_OBJECT: u32 = 0x8c;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_SELECTIVE_UPDATE_FLAGS: u32 = 0xa0;
const SLOT_GET_INTERPOLATOR_COUNT: u32 = 0xb4;
const SLOT_GET_INTERPOLATOR_ID: u32 = 0xb8;
const SLOT_GET_INTERPOLATOR_INDEX: u32 = 0xbc;
const SLOT_GET_INTERPOLATOR_INDEX_FX: u32 = 0xc0;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_INTERPOLATOR_ACCEPTS_PALETTE: u32 = 0xcc;
const SLOT_GET_CTLR_ID: u32 = 0xd0;
const SLOT_CREATE_POSE_INTERPOLATOR: u32 = 0xd4;
const SLOT_CREATE_BLEND_INTERPOLATOR: u32 = 0xdc;

/// The `float` the exe copies with `FLD`/`FSTP` from the word at `source`: its bits, a signalling
/// NaN quieted.
fn quiet_word(e: &Engine, source: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(e.mem.u32(source))
}

/// `FLD dword [source]`: the value the x87 stack holds after loading the float at `source`.
fn load_float(e: &Engine, source: u32) -> f64 {
    x87_load32(e.mem.u32(source))
}

/// `InterlockedIncrement` of an object's reference count at `+4`.
fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis` (virtual slot 4).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the pointer stored at `slot`: when the new pointer
/// differs the old one (if set) is released, the new one is stored and (if set) counted.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// [`assign_pointer`] for a new pointer the exe reads again from `source` after the release of the
/// old one (an assignment from a reference).
fn assign_pointer_from(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source) {
        if old != 0 {
            release(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// `InterlockedIncrement` of a pooled string's count (`handle - 8`) unless it is the empty string.
fn fixed_string_add_ref(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// `InterlockedDecrement` of a pooled string's count (`handle - 8`) unless it is the empty string.
fn fixed_string_release(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// The inline `NiFixedString::operator=` for the handle stored at `slot`: when the new handle
/// differs it is counted first, then the old one is released and the new one stored.
fn assign_fixed_string(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        fixed_string_add_ref(e, new);
        let old = e.mem.u32(slot);
        fixed_string_release(e, old);
        e.mem.set_u32(slot, new);
    }
}

/// The assignment the exe makes from a freshly made `NiFixedString` temporary whose handle is
/// `handle` (counted by its constructor): the same assignment as [`assign_fixed_string`] (the new
/// handle counted, the old one released) followed by the temporary's release.
fn assign_fixed_string_temporary(e: &mut Engine, slot: u32, handle: u32) {
    assign_fixed_string(e, slot, handle);
    fixed_string_release(e, handle);
}

/// The number of bytes in the NUL-terminated text at `text` (the inline `strlen` loop).
fn string_length(e: &Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u8(text.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

/// `strcmp(a, b) == 0` as the exe's inlined loop does it: compares the two strings byte by
/// byte, stopping at the first difference or at the common end.
fn same_text(e: &Engine, a: u32, b: u32) -> bool {
    let mut offset = 0u32;
    loop {
        let left = e.mem.u8(a.wrapping_add(offset));
        let right = e.mem.u8(b.wrapping_add(offset));
        if left != right {
            return false;
        }
        if left == 0 {
            return true;
        }
        offset = offset.wrapping_add(1);
    }
}

/// `NiStrnicmp(text, morph tag, its length) == 0`: whether `text` starts with the morph tag.
fn is_morph_text(e: &mut Engine, text: u32) -> bool {
    let tag = e.global::<u32>(MORPH_TAG_POINTER);
    let length = e.global::<u32>(MORPH_TAG_LENGTH);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1370,
        crate::crt::ni_system::ni_strnicmp(e, text, tag, length)
    ) == 0
}

/// The handle of the `"BSTreadTransfController"` fixed string, made on first use (the guard word
/// `011f36c8` bit 0, the handle stored at `011f36c4`, its destructor given to `atexit`).
fn tread_controller_name(e: &mut Engine) -> u32 {
    if e.mem.u8(TREAD_NAME_GUARD) & 1 == 0 {
        let guard = e.mem.u32(TREAD_NAME_GUARD);
        e.mem.set_u32(TREAD_NAME_GUARD, guard | 1);
        let handle = e
            .call(
                FIXED_STRING_FROM_CHARS,
                &args![TEXT_TREAD_TRANSF_CONTROLLER],
            )
            .u32();
        e.mem.set_u32(TREAD_NAME_STATIC, handle);
        e.call(ATEXIT, &args![TREAD_NAME_ATEXIT]);
    }
    e.mem.u32(TREAD_NAME_STATIC)
}

/// The same for the handle of `"Bip01"` (`011f36cc`, guard `011f36d0`).
fn bip01_name(e: &mut Engine) -> u32 {
    if e.mem.u8(BIP01_NAME_GUARD) & 1 == 0 {
        let guard = e.mem.u32(BIP01_NAME_GUARD);
        e.mem.set_u32(BIP01_NAME_GUARD, guard | 1);
        let handle = e.call(FIXED_STRING_FROM_CHARS, &args![TEXT_BIP01]).u32();
        e.mem.set_u32(BIP01_NAME_STATIC, handle);
        e.call(ATEXIT, &args![BIP01_NAME_ATEXIT]);
    }
    e.mem.u32(BIP01_NAME_STATIC)
}

/// The size argument the inline allocation sequences compute for `count` elements of
/// `element_size` bytes plus the count word: all ones when the product overflows 32 bits or
/// adding the 4 bytes of the count word carries (`MUL`, `SETO`/`NEG`/`OR`, `ADD`, `SETC`/`NEG`/`OR`).
fn block_size(count: u32, element_size: u32) -> u32 {
    let product = u64::from(count) * u64::from(element_size);
    let low = (product & 0xffff_ffff) as u32;
    let size = if product >> 32 != 0 { u32::MAX } else { low };
    let (sum, carry) = size.overflowing_add(4);
    if carry {
        u32::MAX
    } else {
        sum
    }
}

/// The inline array maker of this unit: a block from the memory manager of `count` elements of
/// `element_size` bytes behind a count word, the count stored, `_vector_constructor_iterator_`
/// run with `constructor`. Answers the address of the first element, 0 when the allocation
/// answers 0.
fn new_element_array(e: &mut Engine, count: u32, element_size: u32, constructor: u32) -> u32 {
    let size = block_size(count, element_size);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![block.wrapping_add(4), element_size, count, constructor],
    );
    block.wrapping_add(4)
}

/// The inline array maker for arrays of pointers that are cleared instead of constructed: a
/// block from the memory manager of `count` words behind a count word, the count stored and, for
/// a count that is at least 1, the words cleared. Answers the address of the first word, 0 when
/// the allocation answers 0.
fn new_pointer_array(e: &mut Engine, count: u32) -> u32 {
    let size = block_size(count, 4);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    if (count.wrapping_sub(1) as i32) >= 0 {
        for word in 0..count {
            e.mem
                .set_u32(block.wrapping_add(4).wrapping_add(4 * word), 0);
        }
    }
    block.wrapping_add(4)
}

/// One write through a stream's output `NiBinaryStream`: `function(stream, data, size, &sizes, 1)`
/// with the sizes word set to `size`, and the byte count it answers added to the position.
fn write_stream(e: &mut Engine, output: Ptr<NiBinaryStream>, data: u32, size: u32) {
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), size);
        let function = e.get(output, NiBinaryStream::m_pfnWrite);
        let done = e
            .call(function, &args![output, data, size, sizes, 1u32])
            .u32();
        let position = e.get(output, NiBinaryStream::m_uiAbsoluteCurrentPos);
        e.set(
            output,
            NiBinaryStream::m_uiAbsoluteCurrentPos,
            position.wrapping_add(done),
        );
    });
}

/// The read counterpart of [`write_stream`] (`m_pfnRead`).
fn read_stream(e: &mut Engine, input: Ptr<NiBinaryStream>, data: u32, size: u32) {
    e.with_stack(4, |e, sizes| {
        e.mem.set_u32(sizes.addr(), size);
        let function = e.get(input, NiBinaryStream::m_pfnRead);
        let done = e
            .call(function, &args![input, data, size, sizes, 1u32])
            .u32();
        let position = e.get(input, NiBinaryStream::m_uiAbsoluteCurrentPos);
        e.set(
            input,
            NiBinaryStream::m_uiAbsoluteCurrentPos,
            position.wrapping_add(done),
        );
    });
}

/// The stream's input `NiBinaryStream`.
fn input_of(e: &Engine, stream: u32) -> Ptr<NiBinaryStream> {
    Ptr::new(e.mem.u32(stream.wrapping_add(STREAM_INPUT)))
}

/// The stream's output `NiBinaryStream`.
fn output_of(e: &Engine, stream: u32) -> Ptr<NiBinaryStream> {
    Ptr::new(e.mem.u32(stream.wrapping_add(STREAM_OUTPUT)))
}

/// Appends `text` to the viewer-string array `strings` (the inline sequence of the
/// `GetViewerStrings` functions): when the 16-bit size (`+0xA`) has reached the capacity (`+8`)
/// the array is grown to the step (`+0xE`) plus the size first, then the string is stored at the
/// old size.
fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a307c0
/// `NiControllerSequence::GetObjectNameAt` (Xbox PDB): with no `destination` nothing happens.
/// When the interpolator at `index` (`+0x14`, 0x10 bytes each) is null, writes an empty string.
/// Otherwise takes the tag at `index` (`+0x18`, 0x14 bytes each): with a property type (its second
/// word) writes the name, `"PROP"` and the property type on separate lines through
/// `NiSprintf` (`00a305b0`, size = the
/// three lengths plus 2), without one copies the object name with `strcpy_s` (`00ec65a6`, size =
/// its length + 1).
pub fn ni_controller_sequence_get_object_name_at(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    index: u32,
    destination: u32,
) {
    if destination == 0 {
        return;
    }
    let interpolators = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    if e.mem
        .u32(interpolators.wrapping_add(index.wrapping_mul(INTERP_ITEM_SIZE)))
        == 0
    {
        e.mem.set_u8(destination, 0);
        return;
    }
    let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
    let tag = tags.wrapping_add(index.wrapping_mul(ID_TAG_SIZE));
    let name = e.mem.u32(tag);
    let name_size = string_length(e, name).wrapping_add(1);
    let property_type = e.mem.u32(tag.wrapping_add(4));
    if property_type == 0 {
        e.call(STRING_COPY_SECURE, &args![destination, name_size, name]);
        return;
    }
    let prefix_length = string_length(e, TEXT_PROP);
    let property_length = string_length(e, property_type);
    let size = property_length
        .wrapping_add(prefix_length)
        .wrapping_add(name_size)
        .wrapping_add(1);
    e.call(
        NI_SPRINTF,
        &args![
            destination,
            size,
            TEXT_FORMAT_PROP,
            name,
            TEXT_PROP,
            property_type
        ],
    );
}

// Typed from 00a30880
/// Unnamed in the engine map (`fastcall`): when the state (`+0x44`) is not 0 runs the sequence's
/// virtual slot 0x8c (`Deactivate`) with `(0.0, 0)`; then for each of the `+0xc` interpolator
/// items releases its interpolator controller (second word, cleared) and clears its blend
/// interpolator (third word).
pub fn fn_00a30880(e: &mut Engine, this: Ptr<NiControllerSequence>) {
    if e.get(this, NiControllerSequence::m_eState) != 0 {
        e.vcall(this.addr(), SLOT_DEACTIVATE, &args![0.0f32, 0u32]);
    }
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let slot = items.wrapping_add(offset).wrapping_add(4);
            let controller = e.mem.u32(slot);
            if controller != 0 {
                release(e, controller);
                e.mem.set_u32(slot, 0);
            }
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            e.mem.set_u32(items.wrapping_add(offset).wrapping_add(8), 0);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(INTERP_ITEM_SIZE);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
}

// Typed from 00a30ab0
/// Unnamed in the engine map (`thiscall`, `RET 4`): whether the morph keys of two sequences
/// correspond. False when either has no text keys (`+0x20`). Otherwise walks the other
/// sequence's keys (the count at `+0xc`, an array at `+0x10` of 8-byte entries, the text pointer
/// at +4): for each key whose text starts with the morph tag, this sequence must have a key with
/// the same text (a failed search, or this sequence having no keys, answers false); then the same
/// the other way round; true only when keys of the morph tag were found in the second pass too.
pub fn fn_00a30ab0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
) -> bool {
    let text_keys = e.get(this, NiControllerSequence::m_spTextKeys).addr();
    if text_keys == 0 {
        return false;
    }
    let other_keys = e.get(other, NiControllerSequence::m_spTextKeys).addr();
    if other_keys == 0 {
        return false;
    }
    let keys = e.mem.u32(text_keys.wrapping_add(0x10));
    let count = e.mem.u32(text_keys.wrapping_add(0xc));
    let other_count = e.mem.u32(other_keys.wrapping_add(0xc));
    let other_array = e.mem.u32(other_keys.wrapping_add(0x10));
    let mut found = false;
    if other_count == 0 {
        return false;
    }
    let mut index = 0u32;
    loop {
        let text = e.mem.u32(
            other_array
                .wrapping_add(4)
                .wrapping_add(index.wrapping_mul(8)),
        );
        if is_morph_text(e, text) {
            found = true;
            if count == 0 {
                return false;
            }
            let mut position = 0u32;
            loop {
                let candidate = e
                    .mem
                    .u32(keys.wrapping_add(4).wrapping_add(position.wrapping_mul(8)));
                if same_text(e, text, candidate) {
                    break;
                }
                position = position.wrapping_add(1);
                if position >= count {
                    return false;
                }
            }
        }
        index = index.wrapping_add(1);
        if index >= other_count {
            break;
        }
    }
    if !found {
        return false;
    }
    found = false;
    if count == 0 {
        return false;
    }
    let mut index = 0u32;
    loop {
        let text = e
            .mem
            .u32(keys.wrapping_add(4).wrapping_add(index.wrapping_mul(8)));
        if is_morph_text(e, text) {
            found = true;
            let mut position = 0u32;
            loop {
                let candidate = e.mem.u32(
                    other_array
                        .wrapping_add(4)
                        .wrapping_add(position.wrapping_mul(8)),
                );
                if same_text(e, text, candidate) {
                    break;
                }
                position = position.wrapping_add(1);
                if position >= other_count {
                    return false;
                }
            }
        }
        index = index.wrapping_add(1);
        if index >= count {
            break;
        }
    }
    found
}

// Typed from 00a30cc0
/// Unnamed in the engine map (`thiscall`, `RET 4`; `this` and `other` are `InterpArrayItem`s):
/// whether the two items are equal: their interpolators (first word) are both null or both set
/// and accepted by the first one's `IsEqual` (virtual slot 0x5c), likewise their interpolator
/// controllers (second word), and their priority bytes (`+0xd`) are equal.
pub fn fn_00a30cc0(
    e: &mut Engine,
    this: Ptr<InterpArrayItem>,
    other: Ptr<InterpArrayItem>,
) -> bool {
    let ours = e.get(this, InterpArrayItem::m_spInterpolator).addr();
    let theirs = e.get(other, InterpArrayItem::m_spInterpolator).addr();
    if ours == 0 {
        if theirs != 0 {
            return false;
        }
    } else {
        if theirs == 0 {
            return false;
        }
        if !e.vcall(ours, SLOT_IS_EQUAL, &args![theirs]).bool() {
            return false;
        }
    }
    let ours = e.get(this, InterpArrayItem::m_spInterpCtlr).addr();
    let theirs = e.get(other, InterpArrayItem::m_spInterpCtlr).addr();
    if ours == 0 {
        if theirs != 0 {
            return false;
        }
    } else {
        if theirs == 0 {
            return false;
        }
        if !e.vcall(ours, SLOT_IS_EQUAL, &args![theirs]).bool() {
            return false;
        }
    }
    e.get(this, InterpArrayItem::m_ucPriority) == e.get(other, InterpArrayItem::m_ucPriority)
}

// Typed from 00a30d40
/// Unnamed in the engine map (`thiscall`, `RET 8`, the second word unused; `this` is an `IDTag`,
/// `palette` an object whose word at `+8` is the base of a text table): the five words of the tag
/// are offsets into the table, `-1` meaning none. Saves them, sets the five handles to the empty
/// string, and for each offset that is not `-1` makes the fixed string of the table text at that
/// offset (`00a5b690`) and stores it (the old handle released unless it is the empty string's).
/// Finally the empty handle the function kept is released (not, as it still is the empty
/// string's).
pub fn fn_00a30d40(e: &mut Engine, this: Ptr<IDTag>, palette: Ptr, _unused_1: u32) {
    let mut offsets = [0u32; 5];
    for (index, offset) in offsets.iter_mut().enumerate() {
        *offset = e
            .mem
            .u32(this.addr().wrapping_add(4 * u32::try_from(index).unwrap()));
    }
    let empty = e.global::<u32>(EMPTY_FIXED_STRING);
    for index in 0..5 {
        e.mem.set_u32(this.addr().wrapping_add(4 * index), empty);
    }
    for (index, offset) in offsets.iter().enumerate() {
        if *offset != 0xffff_ffff {
            let slot = this.addr().wrapping_add(4 * u32::try_from(index).unwrap());
            let current = e.mem.u32(slot);
            let table = e.mem.u32(palette.addr().wrapping_add(8));
            let text = table.wrapping_add(*offset);
            if current != text {
                let handle = e.call(FIXED_STRING_FROM_CHARS, &args![text]).u32();
                e.mem.set_u32(slot, handle);
                fixed_string_release(e, current);
            }
        }
    }
    fixed_string_release(e, empty);
}

// Typed from 00a30ea0
/// `NiControllerSequence::RegisterStreamables` (Xbox PDB): false when
/// `NiObject::RegisterStreamables` (`00a5d2f0`) answers false. Otherwise for each of the `+0xc`
/// items registers its interpolator and interpolator controller (virtual slot 0x54, when set)
/// and each of the tag's five strings (the stream's virtual slot 0x20, with the address of the
/// handle); then the text keys (`+0x20`, when set), the name (`+8`) and the accum root name
/// (`+0x5c`) strings, and each animation note (`+0x6c`, 16-bit count `+0x70`) with its slot 0x54.
/// Answers true.
pub fn ni_controller_sequence_register_streamables(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    stream: Ptr,
) -> bool {
    if !e
        .call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut interpolator_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let item = items.wrapping_add(interpolator_offset);
            let interpolator = e.mem.u32(item);
            if interpolator != 0 {
                e.vcall(interpolator, SLOT_REGISTER_STREAMABLES, &args![stream]);
            }
            let controller = e.mem.u32(item.wrapping_add(4));
            if controller != 0 {
                e.vcall(controller, SLOT_REGISTER_STREAMABLES, &args![stream]);
            }
            let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            let tag = tags.wrapping_add(tag_offset);
            for word in 0..5u32 {
                e.vcall(stream.addr(), 0x20, &args![tag.wrapping_add(4 * word)]);
            }
            interpolator_offset = interpolator_offset.wrapping_add(INTERP_ITEM_SIZE);
            index = index.wrapping_add(1);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    let text_keys = e.get(this, NiControllerSequence::m_spTextKeys).addr();
    if text_keys != 0 {
        e.vcall(text_keys, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    e.vcall(stream.addr(), 0x20, &args![this.addr().wrapping_add(8)]);
    e.vcall(stream.addr(), 0x20, &args![this.addr().wrapping_add(0x5c)]);
    let mut note = 0u16;
    if 0 < e.get(this, NiControllerSequence::usNumNotes) {
        loop {
            let notes = e.get(this, NiControllerSequence::spAnimNotesA).addr();
            let note_object = e.mem.u32(notes.wrapping_add(u32::from(note) * 4));
            e.vcall(note_object, SLOT_REGISTER_STREAMABLES, &args![stream]);
            note = note.wrapping_add(1);
            if note >= e.get(this, NiControllerSequence::usNumNotes) {
                break;
            }
        }
    }
    true
}

// Typed from 00a30fb0
/// `NiControllerSequence::IsEqual` (Xbox PDB): false unless `NiObject::IsEqual` (`00a5d470`)
/// holds, the names (`+8`, equal handles or `NiStricmp` equal), the item count (`+0xc`) and the
/// growth (`+0x10`) are equal, every item equals the other's (`00a30cc0`) with the five words of
/// its tag equal, the weights (`+0x1c`) are equal (a NaN is not), the text keys (`+0x20`) are
/// both null or both set and accepted by the first one's `IsEqual` (virtual slot 0x5c), the cycle
/// types (`+0x24`) are equal and the frequency, begin and end times (`+0x28`, `+0x2c`, `+0x30`)
/// are equal as floats, the owners (`+0x40`) are both null or both set and accepted by the first
/// one's `IsEqual`; the answer is whether the accum root names (`+0x5c`) are the same handle.
pub fn ni_controller_sequence_is_equal(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let name = e.get(this, NiControllerSequence::m_kName);
    let other_name = e.get(other, NiControllerSequence::m_kName);
    if name != other_name
        && typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, name, other_name)
        ) != 0
    {
        return false;
    }
    let count = e.get(this, NiControllerSequence::m_uiArraySize);
    if count != e.get(other, NiControllerSequence::m_uiArraySize) {
        return false;
    }
    if e.get(this, NiControllerSequence::m_uiArrayGrowBy)
        != e.get(other, NiControllerSequence::m_uiArrayGrowBy)
    {
        return false;
    }
    let mut index = 0u32;
    if count != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let other_items = e.get(other, NiControllerSequence::m_pkInterpArray).addr();
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            if !typed_call!(
                FAMILY,
                0x00a3_0cc0,
                fn_00a30cc0(
                    e,
                    Ptr::new(items.wrapping_add(item_offset)),
                    Ptr::new(other_items.wrapping_add(item_offset)),
                )
            ) {
                return false;
            }
            let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            let other_tags = e.get(other, NiControllerSequence::m_pkIDTagArray).addr();
            for word in 0..5u32 {
                let ours = e
                    .mem
                    .u32(tags.wrapping_add(tag_offset).wrapping_add(4 * word));
                let theirs = e
                    .mem
                    .u32(other_tags.wrapping_add(tag_offset).wrapping_add(4 * word));
                if ours != theirs {
                    return false;
                }
            }
            index = index.wrapping_add(1);
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    if load_float(e, this.addr().wrapping_add(0x1c))
        != load_float(e, other.addr().wrapping_add(0x1c))
    {
        return false;
    }
    let text_keys = e.get(this, NiControllerSequence::m_spTextKeys).addr();
    let other_text_keys = e.get(other, NiControllerSequence::m_spTextKeys).addr();
    if text_keys == 0 {
        if other_text_keys != 0 {
            return false;
        }
    } else {
        if other_text_keys == 0 {
            return false;
        }
        if !e
            .vcall(text_keys, SLOT_IS_EQUAL, &args![other_text_keys])
            .bool()
        {
            return false;
        }
    }
    if e.get(this, NiControllerSequence::m_eCycleType)
        != e.get(other, NiControllerSequence::m_eCycleType)
    {
        return false;
    }
    for field in [0x28u32, 0x2c, 0x30] {
        if load_float(e, this.addr().wrapping_add(field))
            != load_float(e, other.addr().wrapping_add(field))
        {
            return false;
        }
    }
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    let other_owner = e.get(other, NiControllerSequence::m_pkOwner).addr();
    if owner == 0 {
        if other_owner != 0 {
            return false;
        }
    } else {
        if other_owner == 0 {
            return false;
        }
        if !e.vcall(owner, SLOT_IS_EQUAL, &args![other_owner]).bool() {
            return false;
        }
    }
    e.get(this, NiControllerSequence::m_kAccumRootName)
        == e.get(other, NiControllerSequence::m_kAccumRootName)
}

// Typed from 00a31140
/// `NiControllerSequence::GetViewerString` (Xbox PDB; `cdecl`, `(name, state)`): allocates (the
/// memory manager's `Allocate`) the length of `name` plus 0x20 bytes, writes
/// `"<name> = <state name>"` into it with `sprintf` (`00ec623a`; the state name is the text for
/// the state 0 to 6, a null pointer for anything above) and answers the buffer.
pub fn ni_controller_sequence_get_viewer_string(e: &mut Engine, name: u32, state: u32) -> u32 {
    let length = string_length(e, name);
    let buffer = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, length.wrapping_add(0x20)],
        )
        .u32();
    let state_name = STATE_NAMES.get(state as usize).copied().unwrap_or(0);
    e.call(SPRINTF, &args![buffer, TEXT_FORMAT_STATE, name, state_name]);
    buffer
}

// Typed from 00a31260
/// Unnamed in the engine map (`fastcall`; `this` is an `InterpArrayItem`): releases its
/// interpolator and interpolator controller (both cleared), clears the blend interpolator, sets
/// the blend index to the byte at `01096968` and the priority to 0xff.
pub fn fn_00a31260(e: &mut Engine, this: Ptr<InterpArrayItem>) {
    let interpolator = e.get(this, InterpArrayItem::m_spInterpolator).addr();
    if interpolator != 0 {
        release(e, interpolator);
        e.set(this, InterpArrayItem::m_spInterpolator, Ptr::NULL);
    }
    let controller = e.get(this, InterpArrayItem::m_spInterpCtlr).addr();
    if controller != 0 {
        release(e, controller);
        e.set(this, InterpArrayItem::m_spInterpCtlr, Ptr::NULL);
    }
    e.set(this, InterpArrayItem::m_pkBlendInterp, Ptr::NULL);
    let blend_index = e.mem.u8(INVALID_BLEND_INDEX);
    e.set(this, InterpArrayItem::m_ucBlendIdx, blend_index);
    e.set(this, InterpArrayItem::m_ucPriority, 0xff);
}

// Typed from 00a312d0
/// Unnamed in the engine map (`thiscall`, `RET 0x14`; `this` is an `IDTag`): `IDTag`'s
/// constructor from five fixed-string handles. Starts with the five handles empty (the word at
/// `0109b220` read for each), runs `00a30640` on it, and assigns the five handles that the
/// pointers point to as `NiFixedString::operator=` does (the new handle counted first, the old
/// one released). Answers `this`.
pub fn fn_00a312d0(
    e: &mut Engine,
    this: Ptr<IDTag>,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
    fifth: Ptr,
) -> Ptr<IDTag> {
    for word in 0..5 {
        let empty = e.global::<u32>(EMPTY_FIXED_STRING);
        e.mem.set_u32(this.addr().wrapping_add(4 * word), empty);
    }
    e.call(ID_TAG_RESET, &args![this]);
    for (word, source) in [first, second, third, fourth, fifth].iter().enumerate() {
        let handle = e.mem.u32(source.addr());
        assign_fixed_string(
            e,
            this.addr().wrapping_add(4 * u32::try_from(word).unwrap()),
            handle,
        );
    }
    this
}

// Typed from 00a31400
/// Unnamed in the engine map (`thiscall`, `RET 4`; `this` and `other` are `IDTag`s): the
/// assignment: each of the five handles takes the other's as `NiFixedString::operator=` does.
/// Answers `this`.
pub fn fn_00a31400(e: &mut Engine, this: Ptr<IDTag>, other: Ptr<IDTag>) -> Ptr<IDTag> {
    for word in 0..5u32 {
        let handle = e.mem.u32(other.addr().wrapping_add(4 * word));
        assign_fixed_string(e, this.addr().wrapping_add(4 * word), handle);
    }
    this
}

// Typed from 00a31500
/// Unnamed in the engine map (`thiscall`, `RET 4`): the vector deleting destructor of an array
/// of `InterpArrayItem`s (`this` = the first element, the count is the word before it). With bit
/// 1 of `flags` clear it destroys the one item at `this` with `00a30700` and, when bit 0 is set,
/// frees `this` with the memory manager's `Deallocate`; answers `this`. With bit 1 set it
/// releases, from the last item to the first, the interpolator controller (second word) then the
/// interpolator (first word), frees the block from the count word on when bit 0 is set, and
/// answers that address.
pub fn fn_00a31500(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 == 0 {
        e.call(INTERP_ITEM_DESTRUCT, &args![this]);
        if flags & 1 != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
        }
        return this;
    }
    let block = this.addr().wrapping_sub(4);
    let mut remaining = e.mem.u32(block);
    let mut end = remaining
        .wrapping_mul(INTERP_ITEM_SIZE)
        .wrapping_add(this.addr());
    while (remaining.wrapping_sub(1) as i32) >= 0 {
        remaining = remaining.wrapping_sub(1);
        let controller = e.mem.u32(end.wrapping_sub(0xc));
        end = end.wrapping_sub(INTERP_ITEM_SIZE);
        if controller != 0 {
            release(e, controller);
        }
        let interpolator = e.mem.u32(end);
        if interpolator != 0 {
            release(e, interpolator);
        }
    }
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    Ptr::new(block)
}

// Typed from 00a315b0
/// Unnamed in the engine map (`thiscall`, `RET 4`): the vector deleting destructor of an array
/// of `IDTag`s (`this` = the first element, the count is the word before it). With bit 1 of
/// `flags` clear it destroys the one tag at `this` with `00a30750` and, when bit 0 is set, frees
/// `this`; answers `this`. With bit 1 set it releases the five handles of each tag, from the last
/// tag to the first (the last handle first, an empty-string handle skipped), frees the block from
/// the count word on when bit 0 is set, and answers that address.
pub fn fn_00a315b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 == 0 {
        e.call(ID_TAG_DESTRUCT, &args![this]);
        if flags & 1 != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
        }
        return this;
    }
    let block = this.addr().wrapping_sub(4);
    let mut remaining = e.mem.u32(block);
    let mut end = remaining
        .wrapping_mul(ID_TAG_SIZE)
        .wrapping_add(this.addr());
    while (remaining.wrapping_sub(1) as i32) >= 0 {
        remaining = remaining.wrapping_sub(1);
        end = end.wrapping_sub(ID_TAG_SIZE);
        for word in (0..5u32).rev() {
            let handle = e.mem.u32(end.wrapping_add(4 * word));
            fixed_string_release(e, handle);
        }
    }
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    Ptr::new(block)
}

// Typed from 00a31740
/// Unnamed in the engine map (`thiscall`, `RET 4`): the vector deleting destructor of an array
/// of `NiPointer`s (`this` = the first element, the count is the word before it). With bit 1 of
/// `flags` clear it releases the one pointer at `this` and, when bit 0 is set, frees `this`;
/// answers `this`. With bit 1 set it releases every pointer, from the last to the first, frees
/// the block from the count word on when bit 0 is set, and answers that address.
pub fn fn_00a31740(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 == 0 {
        let object = e.mem.u32(this.addr());
        if object != 0 {
            release(e, object);
        }
        if flags & 1 != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
        }
        return this;
    }
    let block = this.addr().wrapping_sub(4);
    let mut remaining = e.mem.u32(block);
    let mut end = this.addr().wrapping_add(remaining.wrapping_mul(4));
    while (remaining.wrapping_sub(1) as i32) >= 0 {
        remaining = remaining.wrapping_sub(1);
        end = end.wrapping_sub(4);
        let object = e.mem.u32(end);
        if object != 0 {
            release(e, object);
        }
    }
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    Ptr::new(block)
}

// Typed from 00a317e0
/// Unnamed in the engine map (`thiscall`, `RET 8`): takes the interpolator of item `index` out of
/// the sequence into `destination` (a `NiPointer`). It is counted while the item is cleared with
/// `00a31260` and the tag at `index` is reset with `00a30640`; then `destination` is assigned it
/// as the `NiPointer` assignment does (the old object released when different, the new one
/// counted) and the temporary count is released.
pub fn fn_00a317e0(e: &mut Engine, this: Ptr<NiControllerSequence>, index: u32, destination: Ptr) {
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    let interpolator = e
        .mem
        .u32(index.wrapping_mul(INTERP_ITEM_SIZE).wrapping_add(items));
    if interpolator != 0 {
        add_ref(e, interpolator);
    }
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    typed_call!(
        FAMILY,
        0x00a3_1260,
        fn_00a31260(
            e,
            Ptr::new(items.wrapping_add(index.wrapping_mul(INTERP_ITEM_SIZE)))
        )
    );
    let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
    e.call(
        ID_TAG_RESET,
        &args![tags.wrapping_add(index.wrapping_mul(ID_TAG_SIZE))],
    );
    assign_pointer(e, destination.addr(), interpolator);
    if interpolator != 0 {
        release(e, interpolator);
    }
}

// Typed from 00a31880
/// Unnamed in the engine map (`thiscall`, `RET 4`; `this` and `other` are `InterpArrayItem`s): the
/// assignment. The interpolator and interpolator controller (first and second word) are assigned
/// as the `NiPointer` assignment does (the old object released when different, the new one
/// counted), then the blend interpolator, blend index and priority are copied. Answers `this`.
pub fn fn_00a31880(
    e: &mut Engine,
    this: Ptr<InterpArrayItem>,
    other: Ptr<InterpArrayItem>,
) -> Ptr<InterpArrayItem> {
    assign_pointer_from(e, this.addr(), other.addr());
    assign_pointer_from(e, this.addr().wrapping_add(4), other.addr().wrapping_add(4));
    let blend = e.mem.u32(other.addr().wrapping_add(8));
    e.mem.set_u32(this.addr().wrapping_add(8), blend);
    let index = e.mem.u8(other.addr().wrapping_add(0xc));
    e.mem.set_u8(this.addr().wrapping_add(0xc), index);
    let priority = e.mem.u8(other.addr().wrapping_add(0xd));
    e.mem.set_u8(this.addr().wrapping_add(0xd), priority);
    this
}

/// Puts `controller` (just made for `target`) into the owner's controller chain, as the exe does
/// when the target is the owner's own target: `target`'s `RemoveController(controller)`, then
/// `controller`'s next controller (`+0x30`) becomes the owner's and the owner's next controller
/// becomes `controller` (both `NiPointer` assignments).
fn insert_controller_after_owner(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    target: u32,
    controller: u32,
) {
    e.call(OBJECT_NET_REMOVE_CONTROLLER, &args![target, controller]);
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    let owner_next = e.mem.u32(owner.wrapping_add(0x30));
    assign_pointer(e, controller.wrapping_add(0x30), owner_next);
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    assign_pointer(e, owner.wrapping_add(0x30), controller);
}

/// Whether `palette`'s class chain (its `GetRTTI`, virtual slot 8, and the parent links at `+4`)
/// contains `NiDefaultAVObjectPalette`.
fn is_default_palette(e: &mut Engine, palette: u32) -> bool {
    let mut rtti = e.vcall(palette, SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_DEFAULT_AV_OBJECT_PALETTE_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

/// Whether the `NiFixedString` handle `handle` names an `NiTransformController` (its text has a
/// `T` at index 2 and an `f` at index 7: `NiTransf...`); false for a null handle.
fn names_transform_controller(e: &Engine, handle: u32) -> bool {
    handle != 0
        && e.mem.u8(handle.wrapping_add(2)) == b'T'
        && e.mem.u8(handle.wrapping_add(7)) == b'f'
}

// Typed from 00a31910
/// Unnamed in the engine map (it is mapped as `IDTag::IsTreadController`, which its body is not;
/// `thiscall`, `RET 0xc`, the third word unused): makes the controllers the sequence's items need
/// on `target` and links the items to them, `palette` giving the objects. Answers whether a
/// controller was made. The target's `NiMultiTargetTransformController` and
/// `BSMultiTargetTreadTransfController` are looked up (and counted when there). The tags whose
/// controller type (`+8`) is `BSTreadTransfController` are counted and the 16-bit words at `+0x10`
/// of their interpolators summed. Unless a transform controller exists and either the target has a
/// tread controller or there is no tread tag, the number of transform targets is the palette's
/// item count (`00dbbc10`) less that sum for a `NiDefaultAVObjectPalette` and else the number of
/// tags whose controller type text starts `NiTransf`. With no transform targets and no tread tag
/// nothing is made and the answer is false. A missing transform controller (0x40 bytes, vtable
/// `01096444`, made for that number of targets) and a missing tread controller (0x44 bytes,
/// `00a36070` with the tread count and sum) are made when needed; each gets `SetTarget(target)`
/// (virtual slot 0x98), the flag 0x20 and, when the target is the owner's target, is put into the
/// owner's controller chain. Then for each tag: a transform one whose object from the palette
/// (virtual slot 0x8c; not the accum root of a cumulative owner) is entered in the controller's
/// target table (where it is, or in the first empty slot) with the object's flag 0x80 set, its old
/// transform controller removed unless the object is named `"Bip01"` (the text at `0101e460`),
/// and the item gets the controller and that blend interpolator (flag 1 set); a tread one has each
/// of its interpolator's 0x44-byte records added to the tread controller (`00a35fe0`, or
/// `00a35f70` when `00a35910` finds the object), then the item gets the controller and the tread
/// controller's next interpolator (`00a358a0`, flag 1 set).
pub fn fn_00a31910(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    target: Ptr,
    palette: Ptr,
    _unused_1: u32,
) -> bool {
    let target = target.addr();
    let palette = palette.addr();
    let mut created = false;
    let mut transform_controller = e
        .call(
            OBJECT_NET_GET_CONTROLLER,
            &args![target, NI_MULTI_TARGET_TRANSFORM_CONTROLLER_RTTI],
        )
        .u32();
    if transform_controller != 0 {
        add_ref(e, transform_controller);
    }
    let mut tread_controller = e
        .call(
            OBJECT_NET_GET_CONTROLLER,
            &args![target, BS_MULTI_TARGET_TREAD_TRANSF_CONTROLLER_RTTI],
        )
        .u32();
    if tread_controller != 0 {
        add_ref(e, tread_controller);
    }
    let mut tread_count = 0u32;
    let mut tread_sum = 0u16;
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        loop {
            let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            let tag = tags.wrapping_add(index.wrapping_mul(ID_TAG_SIZE));
            let empty = e.global::<u32>(EMPTY_FIXED_STRING);
            if e.mem.u32(tag.wrapping_add(8)) != empty {
                let name = tread_controller_name(e);
                if name == e.mem.u32(tag.wrapping_add(8)) {
                    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                    let interpolator = e
                        .mem
                        .u32(items.wrapping_add(index.wrapping_mul(INTERP_ITEM_SIZE)));
                    let weight = e.mem.u16(interpolator.wrapping_add(0x10));
                    tread_sum = tread_sum.wrapping_add(weight);
                    tread_count = tread_count.wrapping_add(1);
                }
            }
            index = index.wrapping_add(1);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    let tread_sum_word = u32::from(tread_sum);
    let skip_creation =
        transform_controller != 0 && (tread_controller != 0 || (tread_count & 0xffff) == 0);
    if !skip_creation {
        let mut transform_targets = 0u32;
        let mut counted = false;
        if palette != 0 && is_default_palette(e, palette) {
            let items = e.call(PALETTE_ITEM_COUNT, &args![palette]).u32();
            transform_targets = items.wrapping_sub(tread_sum_word) & 0xffff;
            counted = true;
        }
        if !counted {
            let count = e.get(this, NiControllerSequence::m_uiArraySize);
            let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            for position in 0..count {
                let handle = e.mem.u32(
                    tags.wrapping_add(position.wrapping_mul(ID_TAG_SIZE))
                        .wrapping_add(8),
                );
                if handle != e.global::<u32>(EMPTY_FIXED_STRING)
                    && names_transform_controller(e, handle)
                {
                    transform_targets = transform_targets.wrapping_add(1);
                }
            }
        }
        let mut create_tread = false;
        if (transform_targets & 0xffff) == 0 {
            if (tread_count & 0xffff) == 0 {
                if tread_controller != 0 {
                    release(e, tread_controller);
                }
                if transform_controller != 0 {
                    release(e, transform_controller);
                }
                return false;
            }
            create_tread = true;
        } else {
            if transform_controller == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, 0x40u32)
                );
                if block != 0 {
                    e.call(INTERP_CONTROLLER_CONSTRUCT, &args![block]);
                    e.mem.set_u16(block.wrapping_add(0x3c), 0);
                    e.mem
                        .set_u32(block, NI_MULTI_TARGET_TRANSFORM_CONTROLLER_VTABLE);
                    e.mem.set_u32(block.wrapping_add(0x34), 0);
                    e.mem.set_u32(block.wrapping_add(0x38), 0);
                    e.call(MULTI_TARGET_SET_COUNT, &args![block, transform_targets]);
                    add_ref(e, block);
                    transform_controller = block;
                }
                e.vcall(transform_controller, SLOT_SET_TARGET, &args![target]);
                let flags = e.mem.u16(transform_controller.wrapping_add(8));
                e.mem
                    .set_u16(transform_controller.wrapping_add(8), flags | 0x20);
                created = true;
                let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
                if target == e.mem.u32(owner.wrapping_add(0x2c)) {
                    insert_controller_after_owner(e, this, target, transform_controller);
                }
            }
            if (tread_count & 0xffff) != 0 {
                create_tread = true;
            }
        }
        if create_tread && tread_controller == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x44u32)
            );
            if block != 0 {
                let made = e
                    .call(
                        TREAD_CONTROLLER_CONSTRUCT,
                        &args![block, tread_count, tread_sum_word],
                    )
                    .u32();
                if made != 0 {
                    add_ref(e, made);
                    tread_controller = made;
                }
            }
            e.vcall(tread_controller, SLOT_SET_TARGET, &args![target]);
            let flags = e.mem.u16(tread_controller.wrapping_add(8));
            e.mem
                .set_u16(tread_controller.wrapping_add(8), flags | 0x20);
            created = true;
            let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
            if target == e.mem.u32(owner.wrapping_add(0x2c)) {
                insert_controller_after_owner(e, this, target, tread_controller);
            }
        }
    }
    let mut counter = 0u32;
    bip01_name(e);
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut position = 0u32;
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let item = items.wrapping_add(item_offset);
            let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            let tag = tags.wrapping_add(tag_offset);
            let empty = e.global::<u32>(EMPTY_FIXED_STRING);
            let handle = e.mem.u32(tag.wrapping_add(8));
            if handle != empty {
                if names_transform_controller(e, handle) {
                    let object = e.vcall(palette, SLOT_GET_AV_OBJECT, &args![tag]).u32();
                    if object != 0 {
                        let accum_root = e.get(this, NiControllerSequence::m_pkAccumRoot).addr();
                        let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
                        if accum_root != object || e.mem.u8(owner.wrapping_add(0x68)) == 0 {
                            link_transform_item(e, transform_controller, object, item);
                        }
                    }
                } else {
                    let name = tread_controller_name(e);
                    if name == e.mem.u32(tag.wrapping_add(8)) {
                        link_tread_item(e, tread_controller, palette, item, counter);
                        counter = counter.wrapping_add(1);
                    }
                }
            }
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            position = position.wrapping_add(1);
            if position >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    if tread_controller != 0 {
        release(e, tread_controller);
    }
    if transform_controller != 0 {
        release(e, transform_controller);
    }
    created
}

/// The transform-controller case of [`fn_00a31910`]'s item loop: `object`'s own transform
/// controller (`GetController`, `011f36ec`) is looked up first; then `object` is searched for in
/// the controller's target table (`+0x38`, the 16-bit count at `+0x3c`) and, when it is not
/// there (or is found at the invalid index), the first empty slot is taken. A slot gets
/// `object`, whose flags (`+0x30`) get bit 0x80. With a valid slot the object's transform
/// controller is removed from it unless the object is named `"Bip01"` (the text at `0101e460`),
/// the item's controller (`+4`) is assigned `transform_controller` and its blend interpolator
/// (`+8`) is the slot's 0x30-byte interpolator of the controller's array (`+0x34`), flag 1 of its
/// `+0xc` set.
fn link_transform_item(e: &mut Engine, transform_controller: u32, object: u32, item: u32) {
    let old_controller = e
        .call(
            OBJECT_NET_GET_CONTROLLER,
            &args![object, NI_TRANSFORM_CONTROLLER_RTTI],
        )
        .u32();
    let slot_count = e.mem.u16(transform_controller.wrapping_add(0x3c));
    let invalid = e.mem.u16(INVALID_INDEX);
    let mut slot: Option<u16> = None;
    let mut position = 0u16;
    if slot_count != 0 {
        let table = e.mem.u32(transform_controller.wrapping_add(0x38));
        loop {
            if e.mem
                .u32(table.wrapping_add(u32::from(position).wrapping_mul(4)))
                == object
            {
                if position != invalid {
                    e.mem.set_u32(
                        table.wrapping_add(u32::from(position).wrapping_mul(4)),
                        object,
                    );
                    let flags = e.mem.u32(object.wrapping_add(0x30));
                    e.mem.set_u32(object.wrapping_add(0x30), flags | 0x80);
                    slot = Some(position);
                }
                break;
            }
            position = position.wrapping_add(1);
            if position >= e.mem.u16(transform_controller.wrapping_add(0x3c)) {
                break;
            }
        }
    }
    if slot.is_none() {
        if slot_count == 0 {
            return;
        }
        let table = e.mem.u32(transform_controller.wrapping_add(0x38));
        let mut position = 0u16;
        loop {
            if e.mem
                .u32(table.wrapping_add(u32::from(position).wrapping_mul(4)))
                == 0
            {
                e.mem.set_u32(
                    table.wrapping_add(u32::from(position).wrapping_mul(4)),
                    object,
                );
                let flags = e.mem.u32(object.wrapping_add(0x30));
                e.mem.set_u32(object.wrapping_add(0x30), flags | 0x80);
                if position == invalid {
                    return;
                }
                slot = Some(position);
                break;
            }
            position = position.wrapping_add(1);
            if position >= e.mem.u16(transform_controller.wrapping_add(0x3c)) {
                return;
            }
        }
    }
    let slot = u32::from(slot.unwrap_or(0));
    let object_name = e.mem.u32(object.wrapping_add(8));
    if object_name != e.mem.u32(BIP01_NAME_STATIC) {
        e.call(OBJECT_NET_REMOVE_CONTROLLER, &args![object, old_controller]);
    }
    assign_pointer(e, item.wrapping_add(4), transform_controller);
    let interpolators = e.mem.u32(transform_controller.wrapping_add(0x34));
    let blend = slot.wrapping_mul(0x30).wrapping_add(interpolators);
    e.mem.set_u32(item.wrapping_add(8), blend);
    let flags = e.mem.u8(blend.wrapping_add(0xc));
    e.mem.set_u8(blend.wrapping_add(0xc), flags | 1);
}

/// The tread-controller case of [`fn_00a31910`]'s item loop for the interpolator at `item`: each
/// of its records (the count at `+0x10`, 0x44 bytes each from `+0xc`) is looked for in the tread
/// controller by the palette's object for the record's name (virtual slot 0x8c of `palette`,
/// `record + 0x40`): `00a35910` answers the index or the invalid index; the record is added
/// (`00a35fe0`, `(object, counter, record)`) or set (`00a35f70`, `(index, object, counter,
/// record)`). Then the item's controller (`+4`) is assigned the tread controller and its blend
/// interpolator (`+8`) is the controller's interpolator for `counter` (`00a358a0`), flag 1 of its
/// `+0xc` set.
fn link_tread_item(e: &mut Engine, tread_controller: u32, palette: u32, item: u32, counter: u32) {
    let interpolator = e.mem.u32(item);
    let invalid = e.mem.u16(INVALID_INDEX);
    if e.mem.u32(interpolator.wrapping_add(0x10)) != 0 {
        let mut record_offset = 0u32;
        let mut record_index = 0u32;
        loop {
            let records = e.mem.u32(interpolator.wrapping_add(0xc));
            let record = records.wrapping_add(record_offset);
            let object = e
                .vcall(
                    palette,
                    SLOT_GET_AV_OBJECT,
                    &args![record.wrapping_add(0x40)],
                )
                .u32();
            let index = e
                .call(
                    TREAD_CONTROLLER_FIND_INDEX,
                    &args![tread_controller, object],
                )
                .u16();
            if index == invalid {
                e.call(
                    TREAD_CONTROLLER_ADD,
                    &args![tread_controller, object, counter, record],
                );
            } else {
                e.call(
                    TREAD_CONTROLLER_SET,
                    &args![tread_controller, index, object, counter, record],
                );
            }
            record_index = record_index.wrapping_add(1);
            record_offset = record_offset.wrapping_add(0x44);
            if record_index >= e.mem.u32(interpolator.wrapping_add(0x10)) {
                break;
            }
        }
    }
    assign_pointer(e, item.wrapping_add(4), tread_controller);
    let blend = e
        .call(
            TREAD_CONTROLLER_GET_INTERPOLATOR,
            &args![tread_controller, counter],
        )
        .u32();
    e.mem.set_u32(item.wrapping_add(8), blend);
    let flags = e.mem.u8(blend.wrapping_add(0xc));
    e.mem.set_u8(blend.wrapping_add(0xc), flags | 1);
}

// Typed from 00a32010
/// `NiControllerSequence::FindCorrespondingMorphFrame` (Xbox PDB; `thiscall`, `RET 8`): the time
/// in this sequence that matches `time` of `other`, by their morph text keys (each key an 8-byte
/// entry, the time first, the text at `+4`, in the object at `+0x20`: count `+0xc`, array
/// `+0x10`). `other`'s scaled time (`ComputeScaledTime`, without updating) is placed among its
/// keys whose text starts with the morph tag: `before` is the last such key with a time below it,
/// `after` the first with a time at or after it (a NaN counts as at or after), `first` and `last`
/// the first and the last of them. Without an `after` the time wraps: `after` is `first`, the
/// time of `after` is moved by `other`'s length and the wrap is noted; without a `before` it is
/// `last`, moved back by the length. The ratio from `before` to `after` is stored as a float.
/// Then this sequence's keys are searched (`NiStricmp`) for the keys with the same text as
/// `before` and `after`; the two times are taken (0.0 for one that is not found), moved by this
/// sequence's length in the way the wrap needs (and when both are the same key, when the wrap is
/// noted the second is moved forward, otherwise the first back; for different keys the second is
/// moved forward when it is below the first) and the answer is the first plus the ratio times
/// their difference, stored as a float, then brought into this sequence's `[begin, end]` by
/// adding or subtracting its length. Every operation is the x87's (loads, stores to floats and
/// the flag tests included).
pub fn ni_controller_sequence_find_corresponding_morph_frame(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
    time: f32,
) -> f32 {
    let base = this.addr();
    let other_base = other.addr();
    let scaled = typed_call!(
        FAMILY,
        0x00a3_0970,
        sequence::compute_scaled_time(e, other.cast(), time, false)
    );
    let scaled_bits = x87_store32(f64::from(scaled));
    let scaled = x87_load32(scaled_bits);
    let other_keys = e.get(other, NiControllerSequence::m_spTextKeys).addr();
    let count = e.mem.u32(other_keys.wrapping_add(0xc));
    let array = e.mem.u32(other_keys.wrapping_add(0x10));
    let mut after = 0u32;
    let mut first = 0u32;
    let mut last = 0u32;
    let mut before = 0u32;
    for position in 0..count {
        let key = array.wrapping_add(position.wrapping_mul(8));
        let text = e.mem.u32(key.wrapping_add(4));
        if text != 0 && is_morph_text(e, text) {
            last = key;
            if first == 0 {
                first = key;
            }
            if scaled > x87_load32(e.mem.u32(key)) {
                before = key;
            } else if after == 0 {
                after = key;
            }
        }
    }
    let mut wrapped = false;
    let other_end = load_float(e, other_base.wrapping_add(0x30));
    let other_begin = x87_m32(e.mem.u32(other_base.wrapping_add(0x2c)));
    let before_time_bits;
    if after == 0 {
        before_time_bits = quiet_word(e, before);
        wrapped = true;
        after = first;
    } else if before != 0 {
        before_time_bits = quiet_word(e, before);
    } else {
        before = last;
        let shifted = x87_add(
            x87_sub(
                load_float(e, other_base.wrapping_add(0x2c)),
                x87_m32(e.mem.u32(other_base.wrapping_add(0x30))),
            ),
            x87_m32(e.mem.u32(last)),
        );
        before_time_bits = x87_store32(shifted);
    }
    let before_time = x87_load32(before_time_bits);
    let numerator = x87_sub(scaled, before_time);
    let denominator = if wrapped {
        let next_bits = x87_store32(x87_add(
            x87_sub(other_end, other_begin),
            x87_m32(e.mem.u32(first)),
        ));
        x87_sub(x87_m32(next_bits), before_time)
    } else {
        x87_sub(x87_m32(e.mem.u32(after)), before_time)
    };
    let ratio_bits = x87_store32(x87_div(numerator, denominator));
    let mut before_done = before == 0;
    let mut after_done = after == 0;
    let keys = e.get(this, NiControllerSequence::m_spTextKeys).addr();
    let count = e.mem.u32(keys.wrapping_add(0xc));
    let array = e.mem.u32(keys.wrapping_add(0x10));
    let mut found_before = 0u32;
    let mut found_after = 0u32;
    for position in 0..count {
        let key = array.wrapping_add(position.wrapping_mul(8));
        let text = e.mem.u32(key.wrapping_add(4));
        let search_after = if before_done {
            if after_done {
                break;
            }
            true
        } else {
            let before_text = e.mem.u32(before.wrapping_add(4));
            if typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, text, before_text)
            ) == 0
            {
                found_before = key;
                before_done = true;
            }
            !after_done
        };
        if search_after {
            let after_text = e.mem.u32(after.wrapping_add(4));
            if typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, text, after_text)
            ) == 0
            {
                found_after = key;
                after_done = true;
            }
        }
    }
    let length = x87_sub(
        load_float(e, base.wrapping_add(0x30)),
        x87_m32(e.mem.u32(base.wrapping_add(0x2c))),
    );
    let mut from_bits = 0.0f32.to_bits();
    let mut to_bits = 0.0f32.to_bits();
    if found_before == found_after {
        from_bits = quiet_word(e, found_before);
        to_bits = quiet_word(e, found_after);
        if wrapped {
            to_bits = x87_store32(x87_add(length, x87_m32(to_bits)));
        } else {
            from_bits = x87_store32(x87_sub(x87_load32(from_bits), length));
        }
    } else {
        if found_after != 0 {
            to_bits = quiet_word(e, found_after);
        }
        if found_before != 0 {
            from_bits = quiet_word(e, found_before);
        }
        let to_value = x87_load32(to_bits);
        if to_value < x87_load32(from_bits) {
            to_bits = x87_store32(x87_add(length, to_value));
        }
    }
    let from_value = x87_load32(from_bits);
    let difference = x87_sub(x87_load32(to_bits), from_value);
    let value_bits = x87_store32(x87_add(
        x87_mul(difference, x87_load32(ratio_bits)),
        from_value,
    ));
    let value = x87_load32(value_bits);
    let begin = load_float(e, base.wrapping_add(0x2c));
    let end = load_float(e, base.wrapping_add(0x30));
    let result_bits = if begin > value {
        x87_store32(x87_add(
            value,
            x87_sub(end, x87_m32(e.mem.u32(base.wrapping_add(0x2c)))),
        ))
    } else if end < value {
        x87_store32(x87_sub(
            value,
            x87_sub(end, x87_m32(e.mem.u32(base.wrapping_add(0x2c)))),
        ))
    } else {
        value_bits
    };
    f32::from_bits(result_bits)
}

// Typed from 00a32330
/// Unnamed in the engine map (`fastcall`): grows the item and ID-tag arrays by their growth
/// (`+0x10`). False when the growth is 0. Otherwise makes two arrays of the old size (`+0xc`)
/// plus the growth (`InterpArrayItem`s and `IDTag`s, constructed), assigns the old items and tags
/// into them (`00a31880`, `00a31400`), deletes the old arrays (`00a31500`, `00a315b0` with flags
/// 3, when set), stores the new size and arrays and answers true.
pub fn fn_00a32330(e: &mut Engine, this: Ptr<NiControllerSequence>) -> bool {
    let growth = e.get(this, NiControllerSequence::m_uiArrayGrowBy);
    if growth == 0 {
        return false;
    }
    let size = e
        .get(this, NiControllerSequence::m_uiArraySize)
        .wrapping_add(growth);
    let items = new_element_array(e, size, INTERP_ITEM_SIZE, INTERP_ITEM_CONSTRUCTOR);
    let tags = new_element_array(e, size, ID_TAG_SIZE, ID_TAG_CONSTRUCTOR);
    let mut index = 0u32;
    let mut item_offset = 0u32;
    let mut tag_offset = 0u32;
    while index < size {
        if index < e.get(this, NiControllerSequence::m_uiArraySize) {
            let old_items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            typed_call!(
                FAMILY,
                0x00a3_1880,
                fn_00a31880(
                    e,
                    Ptr::new(items.wrapping_add(item_offset)),
                    Ptr::new(old_items.wrapping_add(item_offset))
                )
            );
            let old_tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
            typed_call!(
                FAMILY,
                0x00a3_1400,
                fn_00a31400(
                    e,
                    Ptr::new(tags.wrapping_add(tag_offset)),
                    Ptr::new(old_tags.wrapping_add(tag_offset))
                )
            );
        }
        index = index.wrapping_add(1);
        item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
        tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
    }
    let old_items = e.get(this, NiControllerSequence::m_pkInterpArray);
    if !old_items.is_null() {
        typed_call!(FAMILY, 0x00a3_1500, fn_00a31500(e, old_items, 3));
    }
    let old_tags = e.get(this, NiControllerSequence::m_pkIDTagArray);
    if !old_tags.is_null() {
        typed_call!(FAMILY, 0x00a3_15b0, fn_00a315b0(e, old_tags, 3));
    }
    e.set(this, NiControllerSequence::m_uiArraySize, size);
    e.set(this, NiControllerSequence::m_pkIDTagArray, Ptr::new(tags));
    e.set(this, NiControllerSequence::m_pkInterpArray, Ptr::new(items));
    true
}

// Typed from 00a32470
/// `NiControllerSequence::ProcessClone` (Xbox PDB): runs `NiObject::ProcessClone` (`00a5d430`),
/// then fixes up the clone (the map of the cloning process, `process`' first word, gives the
/// clone of an object: `00a53c30` with `(object, &clone)`, answering whether there is one; the
/// clone of this sequence is looked up first). For each item with an interpolator: without an
/// owner (`+0x40`) the interpolator's and the interpolator controller's `ProcessClone` (virtual
/// slot 0x68) run; with an owner, in the state 0 (`+0x44`) only the interpolator's does, in
/// another state the clone item's interpolator is set from the clone of the interpolator
/// (`00a5f860`) or, when it has none, from the original item (`00c663d0`); then the clone item's
/// controller is assigned the clone of the original's, or the original, and its blend
/// interpolator is stored as the clone of the original's, or the original. At the end the
/// clone's owner (`+0x40`), partner (`+0x58`) and accum root (`+0x60`) are stored the same way.
pub fn ni_controller_sequence_process_clone(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    process: Ptr,
) {
    e.call(OBJECT_PROCESS_CLONE, &args![this, process]);
    e.with_stack(4, |e, local| {
        let map = e.mem.u32(process.addr());
        let lookup = |e: &mut Engine, key: u32| -> Option<u32> {
            e.call(CLONE_MAP_GET_AT, &args![map, key, local])
                .bool()
                .then(|| e.mem.u32(local.addr()))
        };
        lookup(e, this.addr());
        let clone = e.mem.u32(local.addr());
        let mut index = 0u32;
        let mut offset = 0u32;
        if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
            loop {
                let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                let item = items.wrapping_add(offset);
                let interpolator = e.mem.u32(item);
                if interpolator != 0 {
                    if e.get(this, NiControllerSequence::m_pkOwner).is_null() {
                        e.vcall(interpolator, SLOT_PROCESS_CLONE, &args![process]);
                        let controller = e.mem.u32(items.wrapping_add(offset).wrapping_add(4));
                        if controller != 0 {
                            e.vcall(controller, SLOT_PROCESS_CLONE, &args![process]);
                        }
                    } else {
                        let clone_items = e.mem.u32(clone.wrapping_add(0x14));
                        let clone_item = clone_items.wrapping_add(offset);
                        if e.get(this, NiControllerSequence::m_eState) == 0 {
                            e.vcall(interpolator, SLOT_PROCESS_CLONE, &args![process]);
                        } else if let Some(found) = lookup(e, interpolator) {
                            e.call(POINTER_ASSIGN, &args![clone_item, found]);
                        } else {
                            let source = e
                                .get(this, NiControllerSequence::m_pkInterpArray)
                                .addr()
                                .wrapping_add(offset);
                            e.call(POINTER_ASSIGN_FROM_REFERENCE, &args![clone_item, source]);
                        }
                        let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                        let controller = e.mem.u32(items.wrapping_add(offset).wrapping_add(4));
                        if let Some(found) = lookup(e, controller) {
                            let clone_items = e.mem.u32(clone.wrapping_add(0x14));
                            assign_pointer(
                                e,
                                clone_items.wrapping_add(offset).wrapping_add(4),
                                found,
                            );
                        } else {
                            let clone_items = e.mem.u32(clone.wrapping_add(0x14));
                            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                            assign_pointer_from(
                                e,
                                clone_items.wrapping_add(offset).wrapping_add(4),
                                items.wrapping_add(offset).wrapping_add(4),
                            );
                        }
                        let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                        let blend = e.mem.u32(items.wrapping_add(offset).wrapping_add(8));
                        let clone_items = e.mem.u32(clone.wrapping_add(0x14));
                        if let Some(found) = lookup(e, blend) {
                            e.mem
                                .set_u32(clone_items.wrapping_add(offset).wrapping_add(8), found);
                        } else {
                            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                            let blend = e.mem.u32(items.wrapping_add(offset).wrapping_add(8));
                            e.mem
                                .set_u32(clone_items.wrapping_add(offset).wrapping_add(8), blend);
                        }
                    }
                }
                index = index.wrapping_add(1);
                offset = offset.wrapping_add(INTERP_ITEM_SIZE);
                if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                    break;
                }
            }
        }
        for field in [0x40u32, 0x58, 0x60] {
            let source = e.mem.u32(this.addr().wrapping_add(field));
            let value = lookup(e, source).unwrap_or(source);
            e.mem.set_u32(clone.wrapping_add(field), value);
        }
    });
}

// Typed from 00a326c0
/// Unnamed in the engine map (a function Ghidra did not create; by its body the creation
/// function of `NiControllerSequence`): allocates 0x74 bytes (`operator new`) and, when that
/// succeeds, runs the empty-sequence constructor `00a316a0` on them and answers its result;
/// null otherwise.
pub fn fn_00a326c0(e: &mut Engine) -> Ptr<NiControllerSequence> {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(SEQUENCE_CONSTRUCT_EMPTY, &args![block]).ptr()
}

// Typed from 00a326e0
/// `NiControllerSequence::LinkObject` (Xbox PDB): runs the `NiObject` one (`00a89af0`), then
/// takes the next link ids of `stream` (`NiStream::GetObjectFromLinkID`, `00a63430`). For a NIF
/// version below `0x0a010068` the text keys (`+0x20`) and then the interpolator controller
/// (`+4`) of each item are assigned as `NiPointer`s. From that version on the text keys are
/// assigned, the owner (`+0x40`) is stored without counting it, for a BS stream version above
/// 0x15 and below 0x1d one more link is taken and the notes are cleared (`+0x6c` and the count
/// `+0x70`), and for a BS stream version above 0x1c each of the `+0x70` notes (`+0x6c`) is
/// assigned.
pub fn ni_controller_sequence_link_object(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    stream: Ptr,
) {
    e.call(OBJECT_STREAM_HOOK, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < 0x0a01_0068 {
        let keys = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        assign_pointer(e, this.addr().wrapping_add(0x20), keys);
        let mut index = 0u32;
        if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
            let mut offset = 0u32;
            loop {
                let controller = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
                let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                assign_pointer(e, items.wrapping_add(offset).wrapping_add(4), controller);
                offset = offset.wrapping_add(INTERP_ITEM_SIZE);
                index = index.wrapping_add(1);
                if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                    break;
                }
            }
        }
        return;
    }
    let keys = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_pointer(e, this.addr().wrapping_add(0x20), keys);
    let owner = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    e.set(this, NiControllerSequence::m_pkOwner, Ptr::new(owner));
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_BS_HEADER));
    if version > 0x15 && version < 0x1d {
        e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]);
        e.set(this, NiControllerSequence::spAnimNotesA, Ptr::NULL);
        e.set(this, NiControllerSequence::usNumNotes, 0);
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_BS_HEADER)) > 0x1c
        && e.get(this, NiControllerSequence::usNumNotes) != 0
    {
        let mut note = 0u16;
        loop {
            let object = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            let notes = e.get(this, NiControllerSequence::spAnimNotesA).addr();
            assign_pointer(e, notes.wrapping_add(u32::from(note) * 4), object);
            note = note.wrapping_add(1);
            if note >= e.get(this, NiControllerSequence::usNumNotes) {
                break;
            }
        }
    }
}

// Typed from 00a32940
/// Unnamed in the engine map (`thiscall`, `RET 8`; `this` is an array of `NiPointer`s: the
/// element pointer at `+4`, the 16-bit size at `+0xa`, the count of set elements at `+0xc`):
/// `SetAt(index, &element)`. Makes the function-local static null pointer (`011f36d4`) on first
/// use. An `index` at or beyond the size sets the size to `index + 1` and counts the element when
/// it is set; below it the count goes up when a set element replaces an unset one and down when
/// an unset one replaces a set one. Then the pointer is assigned as the `NiPointer` assignment
/// does (the old one released when different, the new one counted).
pub fn fn_00a32940(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: Ptr) {
    if e.mem.u8(NULL_POINTER_GUARD) & 1 == 0 {
        let guard = e.mem.u32(NULL_POINTER_GUARD);
        e.mem.set_u32(NULL_POINTER_GUARD, guard | 1);
        e.mem.set_u32(NULL_POINTER_STATIC, 0);
        e.call(ATEXIT, &args![NULL_POINTER_ATEXIT]);
    }
    let size = u32::from(e.get(this, NiTArray::m_usSize));
    let count = e.get(this, NiTArray::m_usESize);
    if index >= size {
        e.set(
            this,
            NiTArray::m_usSize,
            (index.wrapping_add(1) & 0xffff) as u16,
        );
        if e.mem.u32(element.addr()) != e.mem.u32(NULL_POINTER_STATIC) {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else {
        let null = e.mem.u32(NULL_POINTER_STATIC);
        let base = e.get(this, NiTArray::m_pBase);
        let current = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if e.mem.u32(element.addr()) == null {
            if current != null {
                e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
            }
        } else if current == null {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    }
    let base = e.get(this, NiTArray::m_pBase);
    assign_pointer_from(e, base.wrapping_add(index.wrapping_mul(4)), element.addr());
}

// Typed from 00a32a10
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): `NiControllerSequence`'s constructor from a
/// name (`name` points at the `NiFixedString` handle), the number of items and the growth. Runs
/// the `NiObject` constructor (`00a5d3a0`), stores the vtable (`01096584`) and the initial values
/// (weight 1.0, cycle type 0, frequency 1.0, begin `FLT_MAX`, end and every time `-FLT_MAX`, no
/// owner, state 0, no partner or accum root, an empty accum root name, curAnimNIdx 0xffff, no
/// notes), takes the name as the `NiFixedString` assignment does and, for a size above 0, makes
/// the item array and the tag array of that size (0 when an allocation answers 0). Answers
/// `this`.
pub fn fn_00a32a10(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    name: Ptr,
    size: u32,
    grow_by: u32,
) -> Ptr<NiControllerSequence> {
    e.call(OBJECT_CONSTRUCT, &args![this]);
    let one = x87_quiet(1.0f32).to_bits();
    let base = this.addr();
    e.mem.set_u32(base, NI_CONTROLLER_SEQUENCE_VTABLE);
    let empty = e.global::<u32>(EMPTY_FIXED_STRING);
    e.mem.set_u32(base.wrapping_add(8), empty);
    e.mem.set_u32(base.wrapping_add(0x1c), one);
    e.mem.set_u32(base.wrapping_add(0xc), size);
    e.mem.set_u32(base.wrapping_add(0x10), grow_by);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u32(base.wrapping_add(0x20), 0);
    e.mem.set_u32(base.wrapping_add(0x28), one);
    let positive_max = quiet_word(e, FLT_MAX_FLOAT);
    e.mem.set_u32(base.wrapping_add(0x24), 0);
    e.mem.set_u32(base.wrapping_add(0x2c), positive_max);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    e.mem.set_u32(base.wrapping_add(0x44), 0);
    for field in [0x30u32, 0x34] {
        e.mem.set_u32(base.wrapping_add(field), negative_max);
    }
    e.mem.set_u32(base.wrapping_add(0x58), 0);
    for field in [0x38u32, 0x3c, 0x48, 0x4c, 0x50, 0x54] {
        e.mem.set_u32(base.wrapping_add(field), negative_max);
    }
    let empty = e.global::<u32>(EMPTY_FIXED_STRING);
    e.mem.set_u32(base.wrapping_add(0x5c), empty);
    e.mem.set_u32(base.wrapping_add(0x60), 0);
    e.mem.set_u32(base.wrapping_add(0x64), 0);
    e.mem.set_u16(base.wrapping_add(0x68), 0xffff);
    e.mem.set_u32(base.wrapping_add(0x6c), 0);
    e.mem.set_u16(base.wrapping_add(0x70), 0);
    e.mem.set_u8(base.wrapping_add(0x72), 0);
    let handle = e.mem.u32(name.addr());
    assign_fixed_string(e, base.wrapping_add(8), handle);
    let size = e.mem.u32(base.wrapping_add(0xc));
    if size != 0 {
        let items = new_element_array(e, size, INTERP_ITEM_SIZE, INTERP_ITEM_CONSTRUCTOR);
        let size = e.mem.u32(base.wrapping_add(0xc));
        e.mem.set_u32(base.wrapping_add(0x14), items);
        let tags = new_element_array(e, size, ID_TAG_SIZE, ID_TAG_CONSTRUCTOR);
        e.mem.set_u32(base.wrapping_add(0x18), tags);
    }
    this
}

// Typed from 00a32b80
/// Unnamed in the engine map (`thiscall`, `RET 4`): takes the interpolator at `index` out of the
/// sequence (`00a317e0`) into a temporary pointer and releases it, so that the item and tag are
/// cleared.
pub fn fn_00a32b80(e: &mut Engine, this: Ptr<NiControllerSequence>, index: u32) {
    e.with_stack(4, |e, local| {
        typed_call!(FAMILY, 0x00a3_17e0, fn_00a317e0(e, this, index, local));
        let object = e.mem.u32(local.addr());
        if object != 0 {
            release(e, object);
        }
    });
}

// Typed from 00a32bc0
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): puts `interpolator` into the first item
/// without one and answers its index, or 0xffffffff when every item is used and `00a32330`
/// cannot grow the arrays. The item's interpolator is assigned as the `NiPointer` assignment
/// does, the tag at that index is assigned `tag` (`00a31400`) and the item's priority (`+0xd`) is
/// set to `priority`.
pub fn fn_00a32bc0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    interpolator: Ptr,
    tag: Ptr<IDTag>,
    priority: u8,
) -> u32 {
    let count = e.get(this, NiControllerSequence::m_uiArraySize);
    let mut index = 0u32;
    if count != 0 {
        let mut item = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
        loop {
            if e.mem.u32(item) == 0 {
                break;
            }
            index = index.wrapping_add(1);
            item = item.wrapping_add(INTERP_ITEM_SIZE);
            if index >= count {
                break;
            }
        }
    }
    if index == count && !typed_call!(FAMILY, 0x00a3_2330, fn_00a32330(e, this)) {
        return 0xffff_ffff;
    }
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    let offset = index.wrapping_shl(4);
    assign_pointer(e, items.wrapping_add(offset), interpolator.addr());
    let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
    typed_call!(
        FAMILY,
        0x00a3_1400,
        fn_00a31400(
            e,
            Ptr::new(tags.wrapping_add(index.wrapping_mul(ID_TAG_SIZE))),
            tag
        )
    );
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    e.mem
        .set_u8(offset.wrapping_add(items).wrapping_add(0xd), priority);
    index
}

/// The per-item part of [`fn_00a32c70`] for the item whose interpolator accepted the palette and
/// has no blend interpolator yet, `tag` being its ID tag (the object name `+0`, property type
/// `+4`, controller type `+8`, controller ID `+0xc`, interpolator ID `+0x10`). Answers whether
/// the "controller made" flag got set. The object is the palette's (virtual slot 0x8c with the
/// tag); without one a name that starts with `##` marks the sequence as having removable objects
/// (`+0x72`). With a property type the object's property list (the head at `+0x24`, each node's
/// next pointer first and the property at `+8`) is searched for a property whose class name is
/// it, and the rest uses that property. The controller whose class name is the controller type
/// and whose ID (virtual slot 0xd0) is the tag's (both null counts) is looked for in the object's
/// controller chain (`+0xc`, next at `+0x30`); with none the item's own controller (`+4`) takes
/// the object as its target (virtual slot 0x98) and, when the object is the owner's target, is
/// put at the head of the owner's chain (`RemoveController`, then the next-controller links by
/// `00a67260`). That controller's interpolator index for the interpolator ID (virtual slot 0xbc)
/// is looked up; unless it is the invalid index its interpolator (virtual slot 0xc4) is cast to
/// `NiBlendInterpolator` (`00653290`) or, without one, a blend interpolator is made (virtual slot
/// 0xdc with `(index, 1, whether the object is a cumulative owner's accum root, 0.0, 2)`) and set
/// (virtual slot 0xc8); the controller gets flag 0x20, the item's controller (`+4`, through
/// `0066b0d0`) and blend interpolator (`+8`).
fn attach_item(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    palette: u32,
    item_offset: u32,
    tag: u32,
) -> bool {
    let mut made = false;
    let object = e.vcall(palette, SLOT_GET_AV_OBJECT, &args![tag]).u32();
    if object == 0 {
        let name = e.mem.u32(tag);
        if e.mem.u16(name) == 0x2323 {
            e.mem.set_u8(this.addr().wrapping_add(0x72), 1);
        }
        return made;
    }
    let mut found = object;
    if e.mem.u32(tag.wrapping_add(4)) != 0 {
        let mut node = e.mem.u32(object.wrapping_add(0x24));
        while node != 0 {
            let property = e.mem.u32(node.wrapping_add(8));
            let property_type = e.mem.u32(tag.wrapping_add(4));
            let next = e.mem.u32(node);
            let rtti = e.vcall(property, SLOT_GET_RTTI, &args![]).u32();
            let class_name = e.mem.u32(rtti);
            if same_text(e, class_name, property_type) {
                found = property;
                break;
            }
            node = next;
        }
    }
    let mut controller = e.mem.u32(found.wrapping_add(0xc));
    let mut matched = 0u32;
    while controller != 0 {
        let controller_type = e.mem.u32(tag.wrapping_add(8));
        let rtti = e.vcall(controller, SLOT_GET_RTTI, &args![]).u32();
        let class_name = e.mem.u32(rtti);
        if same_text(e, class_name, controller_type) {
            let id = e.vcall(controller, SLOT_GET_CTLR_ID, &args![]).u32();
            let tag_id = e.mem.u32(tag.wrapping_add(0xc));
            let equal = if id == 0 {
                tag_id == 0
            } else {
                tag_id != 0 && same_text(e, id, tag_id)
            };
            if equal {
                matched = controller;
                break;
            }
        }
        controller = e.mem.u32(controller.wrapping_add(0x30));
    }
    if matched == 0 {
        let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
        let own = e.mem.u32(items.wrapping_add(item_offset).wrapping_add(4));
        if own == 0 {
            return made;
        }
        e.vcall(own, SLOT_SET_TARGET, &args![found]);
        made = true;
        let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
        if found == e.mem.u32(owner.wrapping_add(0x2c)) {
            e.call(OBJECT_NET_REMOVE_CONTROLLER, &args![found, own]);
            let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
            let owner_next = e.mem.u32(owner.wrapping_add(0x30));
            e.call(CONTROLLER_SET_NEXT, &args![own, owner_next]);
            let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
            e.call(CONTROLLER_SET_NEXT, &args![owner, own]);
        }
        matched = own;
    }
    let controller = matched;
    let interpolator_id = e.mem.u32(tag.wrapping_add(0x10));
    let index = e
        .vcall(
            controller,
            SLOT_GET_INTERPOLATOR_INDEX,
            &args![interpolator_id],
        )
        .u16();
    if index == e.mem.u16(INVALID_INDEX) {
        return made;
    }
    let interpolator = e
        .vcall(controller, SLOT_GET_INTERPOLATOR, &args![index])
        .u32();
    let mut blend = if interpolator == 0 {
        0
    } else {
        e.call(
            OBJECT_CAST,
            &args![interpolator, NI_BLEND_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    let accum_root = e.get(this, NiControllerSequence::m_pkAccumRoot).addr() == found
        && e.mem.u8(owner.wrapping_add(0x68)) != 0;
    if blend == 0 {
        blend = e
            .vcall(
                controller,
                SLOT_CREATE_BLEND_INTERPOLATOR,
                &args![index, 1u32, u32::from(accum_root), 0u32, 2u32],
            )
            .u32();
        e.vcall(controller, SLOT_SET_INTERPOLATOR, &args![blend, index]);
        if blend == 0 {
            return made;
        }
    }
    let flags = e.mem.u16(controller.wrapping_add(8));
    e.mem.set_u16(controller.wrapping_add(8), flags | 0x20);
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    e.call(
        POINTER_SLOT_ASSIGN,
        &args![items.wrapping_add(item_offset).wrapping_add(4), controller],
    );
    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
    e.mem
        .set_u32(items.wrapping_add(item_offset).wrapping_add(8), blend);
    made
}

// Typed from 00a32c70
/// Unnamed in the engine map (`thiscall`, `RET 4`): attaches the sequence to `target`, through
/// the owner's palette (`+0x78` of the owner). When the accum root name (`+0x5c`) is not empty
/// the accum root (`+0x60`) is the palette's object for it (virtual slot 0x8c). Runs `00a31910`
/// for `target` and the palette; then for each item whose interpolator accepts the palette
/// (virtual slot 0xcc) and that has no blend interpolator, `attach_item`. When a controller was
/// made (by `00a31910` or by an item) the owner's target gets virtual slot 0xa0
/// (`SetSelectiveUpdateFlags`-shaped: a byte out parameter, 1 and a word whose low byte is the
/// made flag and whose other bytes are `target`'s). Answers true.
pub fn fn_00a32c70(e: &mut Engine, this: Ptr<NiControllerSequence>, target: Ptr) -> bool {
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    let palette = e.mem.u32(owner.wrapping_add(0x78));
    if e.get(this, NiControllerSequence::m_kAccumRootName) != e.global::<u32>(EMPTY_FIXED_STRING) {
        let object = e
            .vcall(
                palette,
                SLOT_GET_AV_OBJECT,
                &args![this.addr().wrapping_add(0x5c)],
            )
            .u32();
        e.set(this, NiControllerSequence::m_pkAccumRoot, Ptr::new(object));
    }
    let mut created = typed_call!(
        FAMILY,
        0x00a3_1910,
        fn_00a31910(e, this, target, Ptr::new(palette), 0)
    );
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let interpolator = e.mem.u32(items.wrapping_add(item_offset));
            if interpolator != 0 {
                let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
                let tag = tags.wrapping_add(tag_offset);
                if e.vcall(
                    interpolator,
                    SLOT_INTERPOLATOR_ACCEPTS_PALETTE,
                    &args![palette],
                )
                .bool()
                {
                    let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
                    if e.mem.u32(items.wrapping_add(item_offset).wrapping_add(8)) == 0
                        && attach_item(e, this, palette, item_offset, tag)
                    {
                        created = true;
                    }
                }
            }
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            index = index.wrapping_add(1);
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    if created {
        let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
        let owner_target = e.mem.u32(owner.wrapping_add(0x2c));
        e.with_stack(8, |e, scratch| {
            let flag_slot = scratch.addr().wrapping_add(4);
            e.mem.set_u32(flag_slot, (target.addr() & 0xffff_ff00) | 1);
            e.vcall(
                owner_target,
                SLOT_SELECTIVE_UPDATE_FLAGS,
                &args![scratch, 1u32, flag_slot],
            );
        });
    }
    true
}

// Typed from 00a32fa0
/// Unnamed in the engine map (`thiscall`, `RET 0x10`; the second and third words are unused):
/// copies this sequence's interpolators into `destination` as pose interpolators. When
/// `clear_destination` is not 0 every item of `destination` is first taken out (`00a317e0` into
/// a temporary pointer that is released). The destination's cycle type (`+0x24`) is copied when
/// this one's is 0 or 2, and its frequency, begin and end times (`+0x28`, `+0x2c`, `+0x30`) are
/// copied through the x87 stack. For each item of this sequence with an interpolator and an
/// interpolator controller, the controller's virtual slot 0xc0 is asked for the index of this
/// sequence's tag; unless it is the invalid index, the controller's virtual slot 0xd4 makes a
/// pose interpolator for it, which is added to `destination` (`00a32bc0`, with an `IDTag` built
/// by `00a312d0` from the static at `011f49e0` five times, and priority 0xff; the tag is then
/// destroyed with `00a30750`); the new item takes this item's blend interpolator (`+8`), its
/// controller (`+4`, assigned as `NiPointer`) and its priority (`+0xd`).
#[allow(clippy::too_many_arguments)]
pub fn fn_00a32fa0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    destination: Ptr<NiControllerSequence>,
    _unused_1: u32,
    _unused_2: u32,
    clear_destination: u8,
) {
    if clear_destination != 0 {
        let mut index = 0u32;
        if e.get(destination, NiControllerSequence::m_uiArraySize) != 0 {
            loop {
                e.with_stack(4, |e, local| {
                    typed_call!(
                        FAMILY,
                        0x00a3_17e0,
                        fn_00a317e0(e, destination, index, local)
                    );
                    let object = e.mem.u32(local.addr());
                    if object != 0 {
                        release(e, object);
                    }
                });
                index = index.wrapping_add(1);
                if index >= e.get(destination, NiControllerSequence::m_uiArraySize) {
                    break;
                }
            }
        }
    }
    let cycle_type = e.get(this, NiControllerSequence::m_eCycleType);
    if cycle_type == 2 || cycle_type == 0 {
        e.set(destination, NiControllerSequence::m_eCycleType, cycle_type);
    }
    for field in [0x28u32, 0x2c, 0x30] {
        let value = quiet_word(e, this.addr().wrapping_add(field));
        e.mem.set_u32(destination.addr().wrapping_add(field), value);
    }
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let item = items.wrapping_add(item_offset);
            let controller = e.mem.u32(item.wrapping_add(4));
            if e.mem.u32(item) != 0 && controller != 0 {
                let tags = e.get(this, NiControllerSequence::m_pkIDTagArray).addr();
                let source_index = e
                    .vcall(
                        controller,
                        SLOT_GET_INTERPOLATOR_INDEX_FX,
                        &args![tags.wrapping_add(tag_offset)],
                    )
                    .u16();
                if source_index != e.mem.u16(INVALID_INDEX) {
                    let pose = e
                        .vcall(
                            controller,
                            SLOT_CREATE_POSE_INTERPOLATOR,
                            &args![source_index],
                        )
                        .u32();
                    let new_index = e.with_stack(ID_TAG_SIZE, |e, tag| {
                        typed_call!(
                            FAMILY,
                            0x00a3_12d0,
                            fn_00a312d0(
                                e,
                                Ptr::new(tag.addr()),
                                Ptr::new(NO_NAME),
                                Ptr::new(NO_NAME),
                                Ptr::new(NO_NAME),
                                Ptr::new(NO_NAME),
                                Ptr::new(NO_NAME),
                            )
                        );
                        let new_index = typed_call!(
                            FAMILY,
                            0x00a3_2bc0,
                            fn_00a32bc0(e, destination, Ptr::new(pose), Ptr::new(tag.addr()), 0xff)
                        );
                        e.call(ID_TAG_DESTRUCT, &args![tag]);
                        new_index
                    });
                    let new_items = e
                        .get(destination, NiControllerSequence::m_pkInterpArray)
                        .addr();
                    let new_item = new_index.wrapping_shl(4).wrapping_add(new_items);
                    let blend = e.mem.u32(item.wrapping_add(8));
                    e.mem.set_u32(new_item.wrapping_add(8), blend);
                    assign_pointer_from(e, new_item.wrapping_add(4), item.wrapping_add(4));
                    let priority = e.mem.u8(item.wrapping_add(0xd));
                    e.mem.set_u8(new_item.wrapping_add(0xd), priority);
                }
            }
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            index = index.wrapping_add(1);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
}

/// The five handles of the temporary `IDTag` at `tag` released by the inline destructor of the
/// functions that build one on the stack (the last handle first, an empty-string handle skipped).
fn release_temporary_tag(e: &mut Engine, tag: u32) {
    for word in (0..5u32).rev() {
        let handle = e.mem.u32(tag.wrapping_add(4 * word));
        fixed_string_release(e, handle);
    }
}

/// The `NiFixedString` for the text at `text` (`00a5b690`), or the empty string's handle when it
/// is null, as the inline code of the functions that build a temporary tag does it.
fn fixed_string_or_empty(e: &mut Engine, text: u32) -> u32 {
    if text == 0 {
        e.global::<u32>(EMPTY_FIXED_STRING)
    } else {
        e.call(FIXED_STRING_FROM_CHARS, &args![text]).u32()
    }
}

// Typed from 00a33130
/// Unnamed in the engine map (`thiscall`, `RET 8`): adds the interpolators of `controller` to
/// this sequence for the object `text` names: `"name"`, or the name, `"PROP"` and the
/// property type on separate lines as
/// `GetObjectNameAt` makes it (`_strcpy_s` into three 0x104-byte buffers and `_strchr` for the
/// line ends). For each of the controller's interpolators (the count by its virtual slot 0xb4,
/// the loop as 16-bit numbers) an `IDTag` is built on the stack (`00a312d0` from the static at
/// `011f49e0`) with the name, the property type when the second line is `PROP` (`01096614`), the
/// controller's class name (`GetRTTI`, virtual slot 8, the name word of the `NiRTTI`), its ID
/// (virtual slot 0xd0) and the interpolator's ID (virtual slot 0xb8), each made a `NiFixedString`
/// (`00a5b690`, the empty string for a null text) and taken as `NiFixedString`'s assignment does;
/// the interpolator (virtual slot 0xc4) is added with priority 0xff (`00a32bc0`) and the new
/// item's controller (`+4`) is assigned `controller`. A full array that cannot grow ends it with
/// false (after releasing the tag's handles); true otherwise. Both ways release the temporary
/// tag's five handles.
pub fn fn_00a33130(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    text: Ptr,
    controller: Ptr,
) -> bool {
    let controller = controller.addr();
    e.with_stack(0x104 * 3 + ID_TAG_SIZE, |e, block| {
        let first = block.addr();
        let second = first.wrapping_add(0x104);
        let third = second.wrapping_add(0x104);
        let tag = third.wrapping_add(0x104);
        e.call(STRING_COPY_SECURE, &args![first, 0x104u32, text]);
        e.mem.set_u8(second, 0);
        e.mem.set_u8(third, 0);
        let line_end = e.call(STRCHR, &args![first, 0x0au32]).u32();
        if line_end != 0 {
            e.call(
                STRING_COPY_SECURE,
                &args![second, 0x104u32, line_end.wrapping_add(1)],
            );
            e.mem.set_u8(line_end, 0);
            let line_end = e.call(STRCHR, &args![second, 0x0au32]).u32();
            e.call(
                STRING_COPY_SECURE,
                &args![third, 0x104u32, line_end.wrapping_add(1)],
            );
            e.mem.set_u8(line_end, 0);
        }
        let mut index = 0u32;
        let count = e
            .vcall(controller, SLOT_GET_INTERPOLATOR_COUNT, &args![])
            .u16();
        if count == 0 {
            return true;
        }
        loop {
            typed_call!(
                FAMILY,
                0x00a3_12d0,
                fn_00a312d0(
                    e,
                    Ptr::new(tag),
                    Ptr::new(NO_NAME),
                    Ptr::new(NO_NAME),
                    Ptr::new(NO_NAME),
                    Ptr::new(NO_NAME),
                    Ptr::new(NO_NAME),
                )
            );
            let handle = e.call(FIXED_STRING_FROM_CHARS, &args![first]).u32();
            assign_fixed_string_temporary(e, tag, handle);
            if same_text(e, second, TEXT_PROP_MARKER) {
                let handle = e.call(FIXED_STRING_FROM_CHARS, &args![third]).u32();
                assign_fixed_string_temporary(e, tag.wrapping_add(4), handle);
            }
            let rtti = e.vcall(controller, SLOT_GET_RTTI, &args![]).u32();
            let class_name = e.mem.u32(rtti);
            let handle = fixed_string_or_empty(e, class_name);
            assign_fixed_string_temporary(e, tag.wrapping_add(8), handle);
            let id = e.vcall(controller, SLOT_GET_CTLR_ID, &args![]).u32();
            let handle = fixed_string_or_empty(e, id);
            assign_fixed_string_temporary(e, tag.wrapping_add(0xc), handle);
            let interpolator_id = e
                .vcall(controller, SLOT_GET_INTERPOLATOR_ID, &args![index])
                .u32();
            let handle = fixed_string_or_empty(e, interpolator_id);
            assign_fixed_string_temporary(e, tag.wrapping_add(0x10), handle);
            let interpolator = e
                .vcall(controller, SLOT_GET_INTERPOLATOR, &args![index])
                .u32();
            let added = typed_call!(
                FAMILY,
                0x00a3_2bc0,
                fn_00a32bc0(e, this, Ptr::new(interpolator), Ptr::new(tag), 0xff)
            );
            if added == 0xffff_ffff {
                release_temporary_tag(e, tag);
                return false;
            }
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            assign_pointer(
                e,
                items.wrapping_add(added.wrapping_shl(4)).wrapping_add(4),
                controller,
            );
            release_temporary_tag(e, tag);
            index = index.wrapping_add(1);
            let count = e
                .vcall(controller, SLOT_GET_INTERPOLATOR_COUNT, &args![])
                .u16();
            if (index & 0xffff) as u16 >= count {
                break;
            }
        }
        true
    })
}

// Typed from 00a33570
/// Unnamed in the engine map (`thiscall`, `RET 8`; `this` is the source): copies this sequence
/// into `destination` for a clone made by `process`. Runs the `NiObject` member copy
/// (`00a5d450`, `this` = the source, `(destination, process)`), assigns the name (`NiFixedString`
/// assignment), copies the size and growth (`+0xc`, `+0x10`) and makes the destination's item and
/// tag arrays of that size. For each item with an interpolator: without an owner (`+0x40`) the
/// interpolator (and, when it has one, the interpolator controller) is cloned with virtual slot
/// 0x48 and the clone assigned into the destination's item; with an owner the interpolator is
/// cloned by `00a5d3f0` and the item's blend index (`+0xc`) is copied. The priority (`+0xd`) and
/// the tag (`00a31400`) are copied for every item. Then the weight (`+0x1c`) is copied through
/// the x87 stack, the text keys (`+0x20`) assigned as a `NiPointer`, the cycle type (`+0x24`)
/// copied and the frequency, begin and end times (`+0x28`, `+0x2c`, `+0x30`) through the x87
/// stack, the accum root name (`+0x5c`) assigned as a `NiFixedString`, curAnimNIdx (`+0x68`) and
/// the note count (`+0x70`) copied; with notes the destination gets an array of that many
/// (cleared) pointers (`+0x6c`) to which each note is assigned.
pub fn fn_00a33570(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    destination: Ptr<NiControllerSequence>,
    process: Ptr,
) {
    let base = this.addr();
    let dest = destination.addr();
    e.call(OBJECT_COPY_MEMBERS, &args![this, destination, process]);
    let name = e.mem.u32(base.wrapping_add(8));
    assign_fixed_string(e, dest.wrapping_add(8), name);
    let size = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(dest.wrapping_add(0xc), size);
    let grow_by = e.mem.u32(base.wrapping_add(0x10));
    e.mem.set_u32(dest.wrapping_add(0x10), grow_by);
    let size = e.mem.u32(base.wrapping_add(0xc));
    let items = new_element_array(e, size, INTERP_ITEM_SIZE, INTERP_ITEM_CONSTRUCTOR);
    e.mem.set_u32(dest.wrapping_add(0x14), items);
    let size = e.mem.u32(base.wrapping_add(0xc));
    let tags = new_element_array(e, size, ID_TAG_SIZE, ID_TAG_CONSTRUCTOR);
    e.mem.set_u32(dest.wrapping_add(0x18), tags);
    let mut index = 0u32;
    if e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let items = e.mem.u32(base.wrapping_add(0x14));
            let item = items.wrapping_add(item_offset);
            let interpolator = e.mem.u32(item);
            if interpolator != 0 {
                if e.mem.u32(base.wrapping_add(0x40)) == 0 {
                    let clone = e
                        .vcall(interpolator, SLOT_CREATE_CLONE, &args![process])
                        .u32();
                    let dest_items = e.mem.u32(dest.wrapping_add(0x14));
                    assign_pointer(e, dest_items.wrapping_add(item_offset), clone);
                    let controller = e.mem.u32(
                        item_offset
                            .wrapping_add(e.mem.u32(base.wrapping_add(0x14)))
                            .wrapping_add(4),
                    );
                    if controller != 0 {
                        let clone = e
                            .vcall(controller, SLOT_CREATE_CLONE, &args![process])
                            .u32();
                        let dest_items = e.mem.u32(dest.wrapping_add(0x14));
                        assign_pointer(
                            e,
                            item_offset.wrapping_add(dest_items).wrapping_add(4),
                            clone,
                        );
                    }
                } else {
                    let clone = e
                        .call(OBJECT_CLONE_NEW, &args![interpolator, process])
                        .u32();
                    let dest_items = e.mem.u32(dest.wrapping_add(0x14));
                    assign_pointer(e, dest_items.wrapping_add(item_offset), clone);
                    let items = e.mem.u32(base.wrapping_add(0x14));
                    let blend_index = e.mem.u8(item_offset.wrapping_add(items).wrapping_add(0xc));
                    let dest_items = e.mem.u32(dest.wrapping_add(0x14));
                    e.mem.set_u8(
                        item_offset.wrapping_add(dest_items).wrapping_add(0xc),
                        blend_index,
                    );
                }
            }
            let items = e.mem.u32(base.wrapping_add(0x14));
            let priority = e.mem.u8(item_offset.wrapping_add(items).wrapping_add(0xd));
            let dest_items = e.mem.u32(dest.wrapping_add(0x14));
            e.mem.set_u8(
                item_offset.wrapping_add(dest_items).wrapping_add(0xd),
                priority,
            );
            let source_tags = e.mem.u32(base.wrapping_add(0x18));
            let dest_tags = e.mem.u32(dest.wrapping_add(0x18));
            typed_call!(
                FAMILY,
                0x00a3_1400,
                fn_00a31400(
                    e,
                    Ptr::new(dest_tags.wrapping_add(tag_offset)),
                    Ptr::new(source_tags.wrapping_add(tag_offset))
                )
            );
            index = index.wrapping_add(1);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            if index >= e.mem.u32(base.wrapping_add(0xc)) {
                break;
            }
        }
    }
    let weight = quiet_word(e, base.wrapping_add(0x1c));
    e.mem.set_u32(dest.wrapping_add(0x1c), weight);
    let text_keys = e.mem.u32(base.wrapping_add(0x20));
    assign_pointer(e, dest.wrapping_add(0x20), text_keys);
    let cycle_type = e.mem.u32(base.wrapping_add(0x24));
    e.mem.set_u32(dest.wrapping_add(0x24), cycle_type);
    for field in [0x28u32, 0x2c, 0x30] {
        let value = quiet_word(e, base.wrapping_add(field));
        e.mem.set_u32(dest.wrapping_add(field), value);
    }
    let root_name = e.mem.u32(base.wrapping_add(0x5c));
    assign_fixed_string(e, dest.wrapping_add(0x5c), root_name);
    let cur_index = e.mem.u16(base.wrapping_add(0x68));
    e.mem.set_u16(dest.wrapping_add(0x68), cur_index);
    let notes = e.mem.u16(base.wrapping_add(0x70));
    e.mem.set_u16(dest.wrapping_add(0x70), notes);
    if e.mem.u16(base.wrapping_add(0x70)) != 0 {
        let count = u32::from(e.mem.u16(base.wrapping_add(0x70)));
        let array = new_pointer_array(e, count);
        e.mem.set_u32(dest.wrapping_add(0x6c), array);
    }
    let mut note = 0u16;
    if e.mem.u16(base.wrapping_add(0x70)) != 0 {
        loop {
            let dest_notes = e.mem.u32(dest.wrapping_add(0x6c));
            let source_notes = e.mem.u32(base.wrapping_add(0x6c));
            assign_pointer_from(
                e,
                dest_notes.wrapping_add(u32::from(note) * 4),
                source_notes.wrapping_add(u32::from(note) * 4),
            );
            note = note.wrapping_add(1);
            if note >= e.mem.u16(base.wrapping_add(0x70)) {
                break;
            }
        }
    }
}

// Typed from 00a33950
/// Unnamed in the engine map (`thiscall`, `RET 4`; `this` is an `InterpArrayItem`): loads the
/// item from `stream`. The interpolator and the interpolator controller (first and second word)
/// are assigned the objects of the next two link ids (`NiStream::ResolveLinkID`, `00a64620`) as
/// `NiPointer`s. For a NIF version below `0x0a01006f` one more link id is read and then 2 bytes
/// are read and dropped. For a nonzero BS stream version the priority (`+0xd`) is read as one
/// byte.
pub fn fn_00a33950(e: &mut Engine, this: Ptr<InterpArrayItem>, stream: Ptr) {
    let interpolator = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    assign_pointer(e, this.addr(), interpolator);
    let controller = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    assign_pointer(e, this.addr().wrapping_add(4), controller);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < 0x0a01_006f {
        e.call(STREAM_RESOLVE_LINK_ID, &args![stream]);
        let input = input_of(e, stream.addr());
        e.with_stack(4, |e, scratch| read_stream(e, input, scratch.addr(), 2));
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_BS_HEADER)) != 0 {
        let input = input_of(e, stream.addr());
        read_stream(e, input, this.addr().wrapping_add(0xd), 1);
    }
}

// Typed from 00a33a50
/// `NiControllerSequence::IDTag::LoadBinary` (Xbox PDB; `thiscall`, `RET 8`): loads the five
/// strings of the tag from `stream`; `interpolator` is where the link id's object goes for the
/// middle format. Below NIF version `0x0a010071` each is `NiStream::LoadCStringAsFixedString`
/// (`00a64ea0`, `(&handle)`). From `0x14010001` on each is `NiStream::LoadFixedString`
/// (`00a64df0`, `(&handle)`). In between the next link id's object is stored through
/// `interpolator` (`00a64620`), then five 4-byte values are read, the first to the last, and
/// stored as the five words of the tag.
pub fn ni_controller_sequence_id_tag_load_binary(
    e: &mut Engine,
    this: Ptr<IDTag>,
    stream: Ptr,
    interpolator: Ptr,
) {
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION));
    if version < 0x0a01_0071 {
        for word in 0..5u32 {
            e.call(
                STREAM_LOAD_C_STRING,
                &args![stream, this.addr().wrapping_add(4 * word)],
            );
        }
        return;
    }
    if version < 0x1401_0001 {
        let object = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
        e.mem.set_u32(interpolator.addr(), object);
        e.with_stack(0x14, |e, values| {
            for word in 0..5u32 {
                let input = input_of(e, stream.addr());
                read_stream(e, input, values.addr().wrapping_add(4 * word), 4);
            }
            for word in 0..5u32 {
                let value = e.mem.u32(values.addr().wrapping_add(4 * word));
                e.mem.set_u32(this.addr().wrapping_add(4 * word), value);
            }
        });
        return;
    }
    for word in 0..5u32 {
        e.call(
            STREAM_LOAD_FIXED_STRING,
            &args![stream, this.addr().wrapping_add(4 * word)],
        );
    }
}

// Typed from 00a33bf0
/// `NiControllerSequence::SaveBinary` (Xbox PDB): runs the `NiObject` one (`00a89af0`), then
/// writes to `stream`'s output (`+0x250`; each write through its write function at `+0xc`, which
/// adds the byte count it answers to the position): the name (`NiStream::SaveFixedString`,
/// `00a641f0`), the size and the growth (4 bytes each) and, for each item, the link ids of its
/// interpolator and interpolator controller (the stream's virtual slot 0x30), the priority (1
/// byte) and the five strings of its tag; then the weight (4 bytes), the text keys' link id, the
/// cycle type, frequency, begin and end (4 bytes each), the owner's link id, the accum root
/// name, the note count (2 bytes) and each note's link id.
pub fn ni_controller_sequence_save_binary(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    stream: Ptr,
) {
    let base = this.addr();
    e.call(OBJECT_STREAM_HOOK, &args![this, stream]);
    e.call(
        STREAM_SAVE_FIXED_STRING,
        &args![stream, base.wrapping_add(8)],
    );
    let output = output_of(e, stream.addr());
    write_stream(e, output, base.wrapping_add(0xc), 4);
    let output = output_of(e, stream.addr());
    write_stream(e, output, base.wrapping_add(0x10), 4);
    let mut index = 0u32;
    if e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        loop {
            let item = e.mem.u32(base.wrapping_add(0x14)).wrapping_add(item_offset);
            let interpolator = e.mem.u32(item);
            e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![interpolator]);
            let controller = e.mem.u32(item.wrapping_add(4));
            e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![controller]);
            let output = output_of(e, stream.addr());
            write_stream(e, output, item.wrapping_add(0xd), 1);
            let tag = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(tag_offset);
            for word in 0..5u32 {
                e.call(
                    STREAM_SAVE_FIXED_STRING,
                    &args![stream, tag.wrapping_add(4 * word)],
                );
            }
            item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
            index = index.wrapping_add(1);
            tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
            if index >= e.mem.u32(base.wrapping_add(0xc)) {
                break;
            }
        }
    }
    let output = output_of(e, stream.addr());
    write_stream(e, output, base.wrapping_add(0x1c), 4);
    let text_keys = e.mem.u32(base.wrapping_add(0x20));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![text_keys]);
    for field in [0x24u32, 0x28, 0x2c, 0x30] {
        let output = output_of(e, stream.addr());
        write_stream(e, output, base.wrapping_add(field), 4);
    }
    let owner = e.mem.u32(base.wrapping_add(0x40));
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![owner]);
    e.call(
        STREAM_SAVE_FIXED_STRING,
        &args![stream, base.wrapping_add(0x5c)],
    );
    let output = output_of(e, stream.addr());
    write_stream(e, output, base.wrapping_add(0x70), 2);
    let mut note = 0u16;
    if e.mem.u16(base.wrapping_add(0x70)) != 0 {
        loop {
            let notes = e.mem.u32(base.wrapping_add(0x6c));
            let object = e.mem.u32(notes.wrapping_add(u32::from(note) * 4));
            e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![object]);
            note = note.wrapping_add(1);
            if note >= e.mem.u16(base.wrapping_add(0x70)) {
                break;
            }
        }
    }
}

// Typed from 00a33e40
/// `NiControllerSequence::LoadBinary` (Xbox PDB): runs `NiObject::LoadBinary` (`00a5d610`), then
/// reads from `stream`'s input (`+0x24c`; each read through its read function at `+8`, which adds
/// the byte count it answers to the position; `ReadLinkID` is `00a645b0`). Below NIF version
/// `0x0a010068`: the name and the accum root name as C strings (`00a64ea0`), a link id, the size
/// (4 bytes), the growth set to 12, the arrays made, and for each item a C string taken as the
/// tag's object name and a link id. From that version on: the name (a C string below `0x14010001`,
/// `00a64df0` from then on), the size and growth (4 bytes each), the arrays made, each item
/// (`00a33950`) and tag (`00a33a50`), the weight, a link id, the cycle type, the frequency, a
/// dropped 4 bytes below `0x0a030001`, the begin and end, a dropped byte below `0x0a01006b`, a
/// link id, the accum root name (as for the name), the string palette (`+0x64`: the next link
/// id's object for `0x0a010071` up to `0x14010001`, otherwise released and cleared), for a BS
/// stream version above 0x15 and below 0x1d a link id, and above 0x1c the note count (2 bytes),
/// an array of that many pointers (constructed by `00b54620`) and a link id each.
pub fn ni_controller_sequence_load_binary(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    stream: Ptr,
) {
    let base = this.addr();
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION));
    if version < 0x0a01_0068 {
        e.call(STREAM_LOAD_C_STRING, &args![stream, base.wrapping_add(8)]);
        e.call(
            STREAM_LOAD_C_STRING,
            &args![stream, base.wrapping_add(0x5c)],
        );
        e.call(STREAM_READ_LINK_ID, &args![stream]);
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0xc), 4);
        let size = e.mem.u32(base.wrapping_add(0xc));
        e.mem.set_u32(base.wrapping_add(0x10), 0xc);
        let items = new_element_array(e, size, INTERP_ITEM_SIZE, INTERP_ITEM_CONSTRUCTOR);
        let size = e.mem.u32(base.wrapping_add(0xc));
        e.mem.set_u32(base.wrapping_add(0x14), items);
        let tags = new_element_array(e, size, ID_TAG_SIZE, ID_TAG_CONSTRUCTOR);
        e.mem.set_u32(base.wrapping_add(0x18), tags);
        let mut index = 0u32;
        if e.mem.u32(base.wrapping_add(0xc)) != 0 {
            e.with_stack(4, |e, local| loop {
                let empty = e.global::<u32>(EMPTY_FIXED_STRING);
                e.mem.set_u32(local.addr(), empty);
                e.call(STREAM_LOAD_C_STRING, &args![stream, local]);
                let tag = e
                    .mem
                    .u32(base.wrapping_add(0x18))
                    .wrapping_add(index.wrapping_mul(ID_TAG_SIZE));
                let handle = e.mem.u32(local.addr());
                assign_fixed_string(e, tag, handle);
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                let handle = e.mem.u32(local.addr());
                fixed_string_release(e, handle);
                index = index.wrapping_add(1);
                if index >= e.mem.u32(base.wrapping_add(0xc)) {
                    break;
                }
            });
        }
        return;
    }
    if version < 0x1401_0001 {
        e.call(STREAM_LOAD_C_STRING, &args![stream, base.wrapping_add(8)]);
    } else {
        e.call(
            STREAM_LOAD_FIXED_STRING,
            &args![stream, base.wrapping_add(8)],
        );
    }
    let input = input_of(e, stream.addr());
    read_stream(e, input, base.wrapping_add(0xc), 4);
    let input = input_of(e, stream.addr());
    read_stream(e, input, base.wrapping_add(0x10), 4);
    let size = e.mem.u32(base.wrapping_add(0xc));
    let items = new_element_array(e, size, INTERP_ITEM_SIZE, INTERP_ITEM_CONSTRUCTOR);
    let size = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(base.wrapping_add(0x14), items);
    let tags = new_element_array(e, size, ID_TAG_SIZE, ID_TAG_CONSTRUCTOR);
    e.mem.set_u32(base.wrapping_add(0x18), tags);
    e.with_stack(8, |e, scratch| {
        let word = scratch.addr();
        let mut index = 0u32;
        if e.mem.u32(base.wrapping_add(0xc)) != 0 {
            let mut item_offset = 0u32;
            let mut tag_offset = 0u32;
            loop {
                let item = e.mem.u32(base.wrapping_add(0x14)).wrapping_add(item_offset);
                typed_call!(FAMILY, 0x00a3_3950, fn_00a33950(e, Ptr::new(item), stream));
                let tag = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(tag_offset);
                typed_call!(
                    FAMILY,
                    0x00a3_3a50,
                    ni_controller_sequence_id_tag_load_binary(e, Ptr::new(tag), stream, scratch)
                );
                item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
                tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
                index = index.wrapping_add(1);
                if index >= e.mem.u32(base.wrapping_add(0xc)) {
                    break;
                }
            }
        }
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0x1c), 4);
        e.call(STREAM_READ_LINK_ID, &args![stream]);
        let input = input_of(e, stream.addr());
        read_stream(e, input, word, 4);
        let cycle_type = e.mem.u32(word);
        e.mem.set_u32(base.wrapping_add(0x24), cycle_type);
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0x28), 4);
        if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < 0x0a03_0001 {
            let input = input_of(e, stream.addr());
            read_stream(e, input, word, 4);
        }
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0x2c), 4);
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0x30), 4);
        if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < 0x0a01_006b {
            let input = input_of(e, stream.addr());
            read_stream(e, input, word, 1);
        }
    });
    e.call(STREAM_READ_LINK_ID, &args![stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < 0x1401_0001 {
        e.call(
            STREAM_LOAD_C_STRING,
            &args![stream, base.wrapping_add(0x5c)],
        );
    } else {
        e.call(
            STREAM_LOAD_FIXED_STRING,
            &args![stream, base.wrapping_add(0x5c)],
        );
    }
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION));
    if (0x0a01_0071..0x1401_0001).contains(&version) {
        let palette = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
        assign_pointer(e, base.wrapping_add(0x64), palette);
    } else {
        let palette = e.mem.u32(base.wrapping_add(0x64));
        if palette != 0 {
            release(e, palette);
            e.mem.set_u32(base.wrapping_add(0x64), 0);
        }
    }
    let stream_version = e.mem.u32(stream.addr().wrapping_add(STREAM_BS_HEADER));
    if stream_version > 0x15 && stream_version < 0x1d {
        e.call(STREAM_READ_LINK_ID, &args![stream]);
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_BS_HEADER)) > 0x1c {
        let input = input_of(e, stream.addr());
        read_stream(e, input, base.wrapping_add(0x70), 2);
        let notes = u32::from(e.mem.u16(base.wrapping_add(0x70)));
        if notes != 0 {
            let array = new_element_array(e, notes, 4, POINTER_CONSTRUCTOR);
            e.mem.set_u32(base.wrapping_add(0x6c), array);
        }
        let mut note = 0u16;
        if e.mem.u16(base.wrapping_add(0x70)) != 0 {
            loop {
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                note = note.wrapping_add(1);
                if note >= e.mem.u16(base.wrapping_add(0x70)) {
                    break;
                }
            }
        }
    }
}

// Typed from 00a343c0
/// Unnamed in the engine map (`thiscall`, `RET 8`): copies this sequence into `destination` over
/// what it has. Every item of `destination` is taken out (`00a317e0` into a temporary pointer that
/// is released), its item and tag arrays are deleted (`00a31500`, `00a315b0` with flags 3, when
/// set; the pointers are not cleared), then the member copy `00a33570` runs for `process`.
pub fn fn_00a343c0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    destination: Ptr<NiControllerSequence>,
    process: Ptr,
) {
    let mut index = 0u32;
    if e.get(destination, NiControllerSequence::m_uiArraySize) != 0 {
        loop {
            e.with_stack(4, |e, local| {
                typed_call!(
                    FAMILY,
                    0x00a3_17e0,
                    fn_00a317e0(e, destination, index, local)
                );
                let object = e.mem.u32(local.addr());
                if object != 0 {
                    release(e, object);
                }
            });
            index = index.wrapping_add(1);
            if index >= e.get(destination, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
    let items = e.get(destination, NiControllerSequence::m_pkInterpArray);
    if !items.is_null() {
        typed_call!(FAMILY, 0x00a3_1500, fn_00a31500(e, items, 3));
    }
    let tags = e.get(destination, NiControllerSequence::m_pkIDTagArray);
    if !tags.is_null() {
        typed_call!(FAMILY, 0x00a3_15b0, fn_00a315b0(e, tags, 3));
    }
    typed_call!(
        FAMILY,
        0x00a3_3570,
        fn_00a33570(e, this, destination, process)
    );
}

// Typed from 00a34450
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor of a
/// `NiTArray<NiPointer<NiInterpController>>` (`this` = the array): stores its vtable
/// (`01096620`), frees the array of pointers at `+4` (`00a47600`, `cdecl`: releases each element
/// from the last to the first and deallocates the block), and frees `this` with the memory
/// manager's `Deallocate` when bit 0 of `flags` is set. Answers `this`.
pub fn fn_00a34450(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), INTERP_CONTROLLER_ARRAY_VTABLE);
    let elements = e.mem.u32(this.addr().wrapping_add(4));
    e.call(POINTER_ARRAY_FREE, &args![elements]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a34480
/// Unnamed in the engine map (`thiscall`, `RET 8`): false unless `text` and `controller` are both
/// set and `controller`'s class chain (its `GetRTTI`, virtual slot 8, the parent links at `+4`)
/// contains `NiInterpController` (`011f36b4`). Then the controller's flags (`+8`) get this
/// sequence's cycle type (the low word, doubled) in bits 1 and 2 and lose bit 4, its frequency
/// (`+0xc`) is this sequence's (`+0x28`, through the x87 stack) and the answer is `00a33130` for
/// `text` and the controller.
pub fn fn_00a34480(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    text: Ptr,
    controller: Ptr,
) -> bool {
    if text.is_null() || controller.is_null() {
        return false;
    }
    let mut rtti = e.vcall(controller.addr(), SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_INTERP_CONTROLLER_RTTI {
            let cycle_type = e.mem.u16(this.addr().wrapping_add(0x24));
            let flags = e.mem.u16(controller.addr().wrapping_add(8));
            e.mem.set_u16(
                controller.addr().wrapping_add(8),
                cycle_type.wrapping_add(cycle_type) | (flags & 0xfff9),
            );
            let frequency = quiet_word(e, this.addr().wrapping_add(0x28));
            e.mem
                .set_u32(controller.addr().wrapping_add(0xc), frequency);
            let flags = e.mem.u16(controller.addr().wrapping_add(8));
            e.mem
                .set_u16(controller.addr().wrapping_add(8), flags & 0xffef);
            return typed_call!(FAMILY, 0x00a3_3130, fn_00a33130(e, this, text, controller));
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

// Typed from 00a344f0
/// `NiControllerSequence::CreateClone` (Xbox PDB; `thiscall`, `RET 4`): makes a sequence
/// (`operator new` of 0x74 bytes, constructed empty by `00a316a0`) and copies this one into it
/// with `00a33570` for `process`. When the allocation answers 0 the copy still runs, into address
/// 0. Answers the new sequence.
pub fn ni_controller_sequence_create_clone(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    process: Ptr,
) -> Ptr<NiControllerSequence> {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74u32)
    );
    let mut clone = 0u32;
    if block != 0 {
        clone = e.call(SEQUENCE_CONSTRUCT_EMPTY, &args![block]).u32();
    }
    typed_call!(
        FAMILY,
        0x00a3_3570,
        fn_00a33570(e, this, Ptr::new(clone), process)
    );
    Ptr::new(clone)
}

/// The names `GetViewerStrings` prints: `"State"`, `"ArraySize"`, `"Weight"`, `"CycleType"`,
/// `"Freq"`, `"Begin"`, `"End"` (the one string for the end time and for the end of the active
/// range), `"Last"`, `"Offset"`, `"Start"`, `"WeightLast"`, `"LastScaled"`, and the formats
/// `"Target %d, "` and `"%s, %s, %d"` of the per-item line.
const TEXT_STATE: u32 = 0x0104_4a7c;
const TEXT_ARRAY_SIZE: u32 = 0x0109_6678;
const TEXT_WEIGHT: u32 = 0x0105_ac84;
const TEXT_CYCLE_TYPE: u32 = 0x0109_666c;
const TEXT_FREQ: u32 = 0x0109_6664;
const TEXT_BEGIN: u32 = 0x0104_4c94;
const TEXT_END: u32 = 0x0104_4c90;
const TEXT_LAST: u32 = 0x0109_665c;
const TEXT_OFFSET: u32 = 0x0109_6654;
const TEXT_START: u32 = 0x0104_77f4;
const TEXT_WEIGHT_LAST: u32 = 0x0109_6648;
const TEXT_LAST_SCALED: u32 = 0x0109_663c;
const TEXT_FORMAT_TARGET: u32 = 0x0109_6630;
const TEXT_FORMAT_TARGET_LINE: u32 = 0x0109_6624;

// Typed from 00a34540
/// `NiControllerSequence::GetViewerStrings` (Xbox PDB; `thiscall`, `RET 4`): `NiObject`'s
/// (`00a5d6e0`), then appends to the viewer-string array `strings` (the 16-bit capacity `+8`, size
/// `+0xa`, count `+0xc`, growth `+0xe`; growing it with `0096ad30` and storing with `0096ae90`)
/// the class name, `"State"` (this unit's `GetViewerString` of the state), `"ArraySize"`
/// (`NiGetViewerString_ov8`), then `NiGetViewerString_ov9` of the weight (`+0x1c`), the cycle
/// type (`NiTimeController::GetViewerString_ov2`, `00a6d190`), the frequency (`+0x28`), begin
/// (`+0x2c`), end (`+0x30`), last time (`+0x34`), offset (`+0x48`), start (`+0x4c`), end time
/// (`+0x50`), weighted last time (`+0x38`) and last scaled time (`+0x3c`), each float through the
/// x87 stack. Then for each item the line `NiGetViewerString_ov11` makes of `"Target %d, "`
/// (`NiSprintf` into 0x80 bytes) and `"%s, %s, %d"` (the tag's object name and controller type and
/// the item's priority, `NiSprintf` into 0x100 bytes), stored with the array's `SetAt` inlined
/// (the size becomes the index plus one when the index is at or past it, the count follows the
/// string being set or not, the pointer is stored without counting).
pub fn ni_controller_sequence_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    strings: Ptr,
) {
    let base = this.addr();
    let array = strings.addr();
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(NI_CONTROLLER_SEQUENCE_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, array, text);
    let state = e.mem.u32(base.wrapping_add(0x44));
    let text = typed_call!(
        FAMILY,
        0x00a3_1140,
        ni_controller_sequence_get_viewer_string(e, TEXT_STATE, state)
    );
    append_viewer_string(e, array, text);
    let size = e.mem.u32(base.wrapping_add(0xc));
    let text = e
        .call(GET_VIEWER_STRING_OV8, &args![TEXT_ARRAY_SIZE, size])
        .u32();
    append_viewer_string(e, array, text);
    let weight = quiet_word(e, base.wrapping_add(0x1c));
    let text = e
        .call(GET_VIEWER_STRING_OV9, &args![TEXT_WEIGHT, weight])
        .u32();
    append_viewer_string(e, array, text);
    let cycle_type = e.mem.u32(base.wrapping_add(0x24));
    let text = e
        .call(
            TIME_CONTROLLER_GET_VIEWER_STRING,
            &args![TEXT_CYCLE_TYPE, cycle_type],
        )
        .u32();
    append_viewer_string(e, array, text);
    for (name, field) in [
        (TEXT_FREQ, 0x28u32),
        (TEXT_BEGIN, 0x2c),
        (TEXT_END, 0x30),
        (TEXT_LAST, 0x34),
        (TEXT_OFFSET, 0x48),
        (TEXT_START, 0x4c),
        (TEXT_END, 0x50),
        (TEXT_WEIGHT_LAST, 0x38),
        (TEXT_LAST_SCALED, 0x3c),
    ] {
        let value = quiet_word(e, base.wrapping_add(field));
        let text = e.call(GET_VIEWER_STRING_OV9, &args![name, value]).u32();
        append_viewer_string(e, array, text);
    }
    let mut index = 0u32;
    if e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let mut item_offset = 0u32;
        let mut tag_offset = 0u32;
        e.with_stack(0x80 + 0x100, |e, buffers| {
            let short_buffer = buffers.addr();
            let long_buffer = short_buffer.wrapping_add(0x80);
            loop {
                let tag = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(tag_offset);
                let item = e.mem.u32(base.wrapping_add(0x14)).wrapping_add(item_offset);
                e.call(
                    NI_SPRINTF,
                    &args![short_buffer, 0x80u32, TEXT_FORMAT_TARGET, index],
                );
                let priority = u32::from(e.mem.u8(item.wrapping_add(0xd)));
                let object_name = e.mem.u32(tag);
                let controller_type = e.mem.u32(tag.wrapping_add(8));
                e.call(
                    NI_SPRINTF,
                    &args![
                        long_buffer,
                        0x100u32,
                        TEXT_FORMAT_TARGET_LINE,
                        object_name,
                        controller_type,
                        priority
                    ],
                );
                let text = e
                    .call(GET_VIEWER_STRING_OV11, &args![short_buffer, long_buffer])
                    .u32();
                let slot = u32::from(e.mem.u16(array.wrapping_add(0xa)));
                if slot >= u32::from(e.mem.u16(array.wrapping_add(8))) {
                    let step = u32::from(e.mem.u16(array.wrapping_add(0xe)));
                    e.call(VIEWER_STRINGS_GROW, &args![array, step.wrapping_add(slot)]);
                }
                let count = e.mem.u16(array.wrapping_add(0xc));
                let elements = e.mem.u32(array.wrapping_add(4));
                if slot >= u32::from(e.mem.u16(array.wrapping_add(0xa))) {
                    e.mem.set_u16(
                        array.wrapping_add(0xa),
                        (slot.wrapping_add(1) & 0xffff) as u16,
                    );
                    if text != 0 {
                        e.mem
                            .set_u16(array.wrapping_add(0xc), count.wrapping_add(1));
                    }
                } else if text != 0 {
                    if e.mem.u32(elements.wrapping_add(slot.wrapping_mul(4))) == 0 {
                        e.mem
                            .set_u16(array.wrapping_add(0xc), count.wrapping_add(1));
                    }
                } else if e.mem.u32(elements.wrapping_add(slot.wrapping_mul(4))) != 0 {
                    e.mem
                        .set_u16(array.wrapping_add(0xc), count.wrapping_sub(1));
                }
                let elements = e.mem.u32(array.wrapping_add(4));
                e.mem
                    .set_u32(elements.wrapping_add(slot.wrapping_mul(4)), text);
                tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
                item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
                index = index.wrapping_add(1);
                if index >= e.mem.u32(base.wrapping_add(0xc)) {
                    break;
                }
            }
        });
    }
}

// Typed from 00a349e0
/// Unnamed in the engine map (`cdecl`, two stack words, no `this`): makes a
/// `NiControllerSequence` from the object `source` (its name handle at `+8`, a 16-bit count at
/// `+0x16`, an array of texts at `+0x10`, an array of controllers at `+0x20` and a text-key
/// object at `+0x2c`) and assigns it to the `NiPointer` at `out`. The sequence is made like
/// `00a32a10` does (0x74 bytes, the name from the text, the count as size and growth) and
/// counted. For each index with both a text and a controller: for the first one the cycle type
/// (`+0x24`) is taken from bits 1 and 2 of the controller's flags (`+8`; only 0 and 2 are kept, 1
/// and 3 become 0) and the frequency, begin and end (`+0x28`, `+0x2c`, `+0x30`) from the
/// controller's `+0xc`, `+0x14` and `+0x18` through the x87 stack; `00a34480` then adds the
/// controller for the text. Then the text keys (`+0x20`) are assigned as a `NiPointer`, the
/// accum root name (`+0x5c`) is assigned the static name `011f49e0` as a `NiFixedString`, `out`
/// is assigned the sequence and the creation count is released.
pub fn fn_00a349e0(e: &mut Engine, source: Ptr, out: Ptr) {
    let source = source.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74u32)
    );
    let mut sequence = 0u32;
    if block != 0 {
        let name = e.mem.u32(source.wrapping_add(8));
        let count = u32::from(e.mem.u16(source.wrapping_add(0x16)));
        let handle = fixed_string_or_empty(e, name);
        sequence = e.with_stack(4, |e, name_slot| {
            e.mem.set_u32(name_slot.addr(), handle);
            typed_call!(
                FAMILY,
                0x00a3_2a10,
                fn_00a32a10(e, Ptr::new(block), name_slot, count, count)
            )
            .addr()
        });
        if sequence != 0 {
            add_ref(e, sequence);
        }
        fixed_string_release(e, handle);
    }
    let this = Ptr::<NiControllerSequence>::new(sequence);
    let mut first = true;
    let mut index = 0u32;
    if e.mem.u16(source.wrapping_add(0x16)) != 0 {
        loop {
            let texts = e.mem.u32(source.wrapping_add(0x10));
            let text = e.mem.u32(texts.wrapping_add(index.wrapping_mul(4)));
            let controllers = e.mem.u32(source.wrapping_add(0x20));
            let controller = e.mem.u32(controllers.wrapping_add(index.wrapping_mul(4)));
            if text != 0 && controller != 0 {
                if first {
                    let flags = u32::from(e.mem.u16(controller.wrapping_add(8)));
                    let mut cycle_type = (flags >> 1) & 3;
                    if cycle_type != 2 && cycle_type != 0 {
                        cycle_type = 0;
                    }
                    e.mem.set_u32(sequence.wrapping_add(0x24), cycle_type);
                    let frequency = quiet_word(e, controller.wrapping_add(0xc));
                    e.mem.set_u32(sequence.wrapping_add(0x28), frequency);
                    first = false;
                    let begin = quiet_word(e, controller.wrapping_add(0x14));
                    e.mem.set_u32(sequence.wrapping_add(0x2c), begin);
                    let end = quiet_word(e, controller.wrapping_add(0x18));
                    e.mem.set_u32(sequence.wrapping_add(0x30), end);
                }
                typed_call!(
                    FAMILY,
                    0x00a3_4480,
                    fn_00a34480(e, this, Ptr::new(text), Ptr::new(controller))
                );
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.mem.u16(source.wrapping_add(0x16))) {
                break;
            }
        }
    }
    let text_keys = e.mem.u32(source.wrapping_add(0x2c));
    assign_pointer(e, sequence.wrapping_add(0x20), text_keys);
    let root_name = e.mem.u32(NO_NAME);
    assign_fixed_string(e, sequence.wrapping_add(0x5c), root_name);
    assign_pointer(e, out.addr(), sequence);
    if sequence != 0 {
        release(e, sequence);
    }
}

/// `NiTPrimitiveSet<NiControllerSequence *>::AddUnique` (`00e7ec00`) of this sequence into the
/// active set of its owner (the set at `+0x44` of the owner at `+0x40`), the element passed by
/// address.
fn add_to_active_set(e: &mut Engine, this: Ptr<NiControllerSequence>) {
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), this.addr());
        typed_call!(
            FAMILY,
            0x00e7_ec00,
            sequence_update::add_unique(e, Ptr::new(owner.wrapping_add(0x44)), local)
        );
    });
}

// Typed from 00a350d0
/// Unnamed in the engine map (`thiscall`, `RET 0x1c`): cross-fades this sequence to `other`. Runs
/// this sequence's virtual slot 0x8c (`Deactivate`) with `(0.0, 1)`; a `duration` that is not
/// positive (a NaN is kept) becomes the float at `010141cc`. False unless both sequences are
/// then in the state 0. Then this sequence takes `weight` (`+0x1c`, through the x87 stack), no
/// partner, `00a30900` with `priority`, the state 1 (adding itself to the owner's active set),
/// the start time 0.0 and the last time `-FLT_MAX`; `other` is activated with `00a34f20`
/// (`priority`, no start over, `other_weight`, `duration`, `time_sync`, transition set) and
/// false is the answer if that fails. Otherwise this sequence's `Deactivate(duration, 1)` runs,
/// this sequence's destination frame (`+0x54`) becomes its last scaled time (`+0x3c`) divided by
/// its frequency and `other`'s becomes `other_frame` divided by its frequency. True.
#[allow(clippy::too_many_arguments)]
pub fn fn_00a350d0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
    duration: f32,
    other_frame: f32,
    priority: u32,
    weight: f32,
    other_weight: f32,
    time_sync: Ptr<NiControllerSequence>,
) -> bool {
    let base = this.addr();
    e.vcall(base, SLOT_DEACTIVATE, &args![0u32, 1u32]);
    let mut duration = duration;
    if !(0.0 < x87_load32(duration.to_bits()) || duration.is_nan()) {
        duration = f32::from_bits(quiet_word(e, SMALL_TIME));
    }
    if e.get(other, NiControllerSequence::m_eState) != 0
        || e.get(this, NiControllerSequence::m_eState) != 0
    {
        return false;
    }
    e.mem
        .set_u32(base.wrapping_add(0x1c), x87_quiet_bits(weight.to_bits()));
    e.set(this, NiControllerSequence::m_pkPartnerSequence, Ptr::NULL);
    e.call(0x00a3_0900, &args![this, priority]);
    let old_state = e.get(this, NiControllerSequence::m_eState);
    e.set(this, NiControllerSequence::m_eState, 1);
    if old_state == 0 {
        add_to_active_set(e, this);
    }
    e.mem.set_u32(base.wrapping_add(0x4c), 0);
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    e.mem.set_u32(base.wrapping_add(0x34), negative_max);
    if !e
        .call(
            0x00a3_4f20,
            &args![
                other,
                priority,
                0u32,
                x87_quiet(other_weight).to_bits(),
                x87_quiet(duration).to_bits(),
                time_sync,
                1u32
            ],
        )
        .bool()
    {
        return false;
    }
    e.vcall(
        base,
        SLOT_DEACTIVATE,
        &args![x87_quiet_bits(duration.to_bits()), 1u32],
    );
    let own_frame = x87_div(
        load_float(e, base.wrapping_add(0x3c)),
        x87_m32(e.mem.u32(base.wrapping_add(0x28))),
    );
    e.mem
        .set_u32(base.wrapping_add(0x54), x87_store32(own_frame));
    let other_frame = x87_div(
        x87_load32(other_frame.to_bits()),
        x87_m32(e.mem.u32(other.addr().wrapping_add(0x28))),
    );
    e.mem
        .set_u32(other.addr().wrapping_add(0x54), x87_store32(other_frame));
    true
}

// Typed from 00a351d0
/// Unnamed in the engine map (`thiscall`, `RET 0x14`): morphs this sequence into `other`. Runs
/// this sequence's virtual slot 0x8c (`Deactivate`) with `(0.0, 1)`, then activates this sequence
/// with `00a34f20` (`priority`, no start over, `weight`, `ease_in`, `other` as the time sync
/// sequence, transition set). False if that fails or `other` is not in the state 0. Otherwise
/// `other` takes `other_weight` (`+0x1c`, through the x87 stack), no partner, `00a30900` with
/// `priority`, the state 5 (a positive `ease_in`: start time `-FLT_MAX`, end time `ease_in`) or 1
/// (start time 0.0), adding itself to the owner's active set when it was 0, and the offset
/// (`+0x48`) and last time (`+0x34`) `-FLT_MAX`; this sequence goes to the state 6 (adding itself
/// to its owner's active set when it was 0). True.
pub fn fn_00a351d0(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
    ease_in: f32,
    priority: u32,
    weight: f32,
    other_weight: f32,
) -> bool {
    e.vcall(this.addr(), SLOT_DEACTIVATE, &args![0u32, 1u32]);
    if !e
        .call(
            0x00a3_4f20,
            &args![
                this,
                priority,
                0u32,
                x87_quiet(weight).to_bits(),
                x87_quiet(ease_in).to_bits(),
                other,
                1u32
            ],
        )
        .bool()
    {
        return false;
    }
    if e.get(other, NiControllerSequence::m_eState) != 0 {
        return false;
    }
    let other_base = other.addr();
    e.mem.set_u32(
        other_base.wrapping_add(0x1c),
        x87_quiet_bits(other_weight.to_bits()),
    );
    e.set(other, NiControllerSequence::m_pkPartnerSequence, Ptr::NULL);
    e.call(0x00a3_0900, &args![other, priority]);
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    if 0.0 < x87_load32(ease_in.to_bits()) {
        let old_state = e.get(other, NiControllerSequence::m_eState);
        e.set(other, NiControllerSequence::m_eState, 5);
        if old_state == 0 {
            add_to_active_set(e, other);
        }
        e.mem.set_u32(other_base.wrapping_add(0x4c), negative_max);
        e.mem.set_u32(
            other_base.wrapping_add(0x50),
            x87_quiet_bits(ease_in.to_bits()),
        );
    } else {
        let old_state = e.get(other, NiControllerSequence::m_eState);
        e.set(other, NiControllerSequence::m_eState, 1);
        if old_state == 0 {
            add_to_active_set(e, other);
        }
        e.mem.set_u32(other_base.wrapping_add(0x4c), 0);
    }
    e.mem.set_u32(other_base.wrapping_add(0x48), negative_max);
    e.mem.set_u32(other_base.wrapping_add(0x34), negative_max);
    let old_state = e.get(this, NiControllerSequence::m_eState);
    e.set(this, NiControllerSequence::m_eState, 6);
    if old_state == 0 {
        add_to_active_set(e, this);
    }
    true
}

// Typed from 00a352f0
/// `NiControllerSequence::PostLinkObject` (Xbox PDB): runs the `NiObject` one (`00a89af0`). A
/// string palette (`+0x64`) turns each tag's five offsets into strings (`00a30d40`) and is
/// released and cleared. For a NIF version below `0x0a010068` (the format that kept its
/// controllers apart) the begin and end times (`+0x2c`, `+0x30`) start as `FLT_MAX` and
/// `-FLT_MAX` and become the lowest `+0x14` and highest `+0x18` of the items' controllers (strict
/// comparisons on the x87 flags; both left unchanged become 0.0). A temporary array of `count`
/// pointers (an `NiTArray` on the stack: vtable `01096688`, size 0, growth 1) takes each item's
/// controller by `00a32940` and a table of copies of the tag names (`00aa1070`, `strcpy_s`) is
/// made, the tag is reset (`00a30640`) and the item is cleared (interpolator and controller
/// released, blend interpolator and blend index reset, priority 0xff). Then for each stored
/// controller in turn the first sets the cycle type (bits 1 and 2 of its flags `+8`, 1 and 3
/// becoming 0) and the frequency (`+0x28` from its `+0xc`, through the x87 stack), and
/// `00a34480` adds it for the saved name. The name copies are freed (`00aa10f0`), the pointer
/// array is freed (`00a47600`) and the name table too.
pub fn ni_controller_sequence_post_link_object(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    stream: Ptr,
) {
    let base = this.addr();
    e.call(OBJECT_STREAM_HOOK, &args![this, stream]);
    let palette = e.mem.u32(base.wrapping_add(0x64));
    if palette != 0 {
        let mut index = 0u32;
        if e.mem.u32(base.wrapping_add(0xc)) != 0 {
            let mut offset = 0u32;
            loop {
                let palette = e.mem.u32(base.wrapping_add(0x64));
                let tag = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(offset);
                typed_call!(
                    FAMILY,
                    0x00a3_0d40,
                    fn_00a30d40(e, Ptr::new(tag), Ptr::new(palette), stream.addr())
                );
                index = index.wrapping_add(1);
                offset = offset.wrapping_add(ID_TAG_SIZE);
                if index >= e.mem.u32(base.wrapping_add(0xc)) {
                    break;
                }
            }
        }
        let palette = e.mem.u32(base.wrapping_add(0x64));
        if palette != 0 {
            release(e, palette);
            e.mem.set_u32(base.wrapping_add(0x64), 0);
        }
    }
    if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) >= 0x0a01_0068 {
        return;
    }
    let count = e.mem.u32(base.wrapping_add(0xc));
    let positive_max = quiet_word(e, FLT_MAX_FLOAT);
    e.mem.set_u32(base.wrapping_add(0x2c), positive_max);
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    e.mem.set_u32(base.wrapping_add(0x30), negative_max);
    if count != 0 {
        let mut index = 0u32;
        let mut slot = e.mem.u32(base.wrapping_add(0x14)).wrapping_add(4);
        loop {
            let controller = e.mem.u32(slot);
            let controller_begin = load_float(e, controller.wrapping_add(0x14));
            if load_float(e, base.wrapping_add(0x2c)) > controller_begin {
                let value = quiet_word(e, controller.wrapping_add(0x14));
                e.mem.set_u32(base.wrapping_add(0x2c), value);
            }
            let controller_end = load_float(e, controller.wrapping_add(0x18));
            if load_float(e, base.wrapping_add(0x30)) < controller_end {
                let value = quiet_word(e, controller.wrapping_add(0x18));
                e.mem.set_u32(base.wrapping_add(0x30), value);
            }
            index = index.wrapping_add(1);
            slot = slot.wrapping_add(INTERP_ITEM_SIZE);
            if index >= count {
                break;
            }
        }
    }
    if load_float(e, base.wrapping_add(0x2c)) == e.global::<f64>(FLT_MAX_DOUBLE)
        && load_float(e, base.wrapping_add(0x30)) == e.global::<f64>(NEGATIVE_FLT_MAX_DOUBLE)
    {
        e.mem.set_u32(base.wrapping_add(0x30), 0);
        e.mem.set_u32(base.wrapping_add(0x2c), 0);
    }
    let count16 = e.mem.u16(base.wrapping_add(0xc));
    let names = if count16 != 0 {
        e.call(TABLE_ALLOCATE, &args![u32::from(count16).wrapping_mul(4)])
            .u32()
    } else {
        0
    };
    let mut name_count = 0u16;
    e.with_stack(0x10, |e, array| {
        let array_base = array.addr();
        e.mem.set_u16(array_base.wrapping_add(0xe), 1);
        e.mem.set_u16(array_base.wrapping_add(8), count16);
        e.mem.set_u16(array_base.wrapping_add(0xa), 0);
        e.mem.set_u16(array_base.wrapping_add(0xc), 0);
        let pointers = if count16 != 0 {
            new_pointer_array(e, u32::from(count16))
        } else {
            0
        };
        e.mem.set_u32(array_base.wrapping_add(4), pointers);
        e.mem.set_u32(array_base, SEQUENCE_CONTROLLER_ARRAY_VTABLE);
        let mut index = 0u32;
        if e.mem.u32(base.wrapping_add(0xc)) != 0 {
            let mut item_offset = 0u32;
            let mut tag_offset = 0u32;
            loop {
                let source = e
                    .mem
                    .u32(e.mem.u32(base.wrapping_add(0x18)).wrapping_add(tag_offset));
                let length = string_length(e, source).wrapping_add(1);
                let copy = e.call(TABLE_ALLOCATE, &args![length]).u32();
                e.call(STRING_COPY_SECURE, &args![copy, length, source]);
                if index >= u32::from(name_count) {
                    name_count = (index.wrapping_add(1) & 0xffff) as u16;
                }
                e.mem
                    .set_u32(names.wrapping_add(index.wrapping_mul(4)), copy);
                let tag = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(tag_offset);
                e.call(ID_TAG_RESET, &args![tag]);
                let items = e.mem.u32(base.wrapping_add(0x14));
                let controller = e.mem.u32(items.wrapping_add(item_offset).wrapping_add(4));
                if controller != 0 {
                    add_ref(e, controller);
                }
                e.with_stack(4, |e, element| {
                    e.mem.set_u32(element.addr(), controller);
                    typed_call!(
                        FAMILY,
                        0x00a3_2940,
                        fn_00a32940(e, Ptr::new(array_base), index, element)
                    );
                });
                if controller != 0 {
                    release(e, controller);
                }
                let item = e.mem.u32(base.wrapping_add(0x14)).wrapping_add(item_offset);
                let interpolator = e.mem.u32(item);
                if interpolator != 0 {
                    release(e, interpolator);
                    e.mem.set_u32(item, 0);
                }
                let controller = e.mem.u32(item.wrapping_add(4));
                if controller != 0 {
                    release(e, controller);
                    e.mem.set_u32(item.wrapping_add(4), 0);
                }
                tag_offset = tag_offset.wrapping_add(ID_TAG_SIZE);
                item_offset = item_offset.wrapping_add(INTERP_ITEM_SIZE);
                e.mem.set_u32(item.wrapping_add(8), 0);
                let blend_index = e.mem.u8(INVALID_BLEND_INDEX);
                index = index.wrapping_add(1);
                e.mem.set_u8(item.wrapping_add(0xc), blend_index);
                e.mem.set_u8(item.wrapping_add(0xd), 0xff);
                if index >= e.mem.u32(base.wrapping_add(0xc)) {
                    break;
                }
            }
        }
        let stored = u32::from(e.mem.u16(array_base.wrapping_add(0xa)));
        let mut position = 0u32;
        while position < stored {
            let controllers = e.mem.u32(array_base.wrapping_add(4));
            let controller = e
                .mem
                .u32(controllers.wrapping_add(position.wrapping_mul(4)));
            if position == 0 {
                let flags = u32::from(e.mem.u16(controller.wrapping_add(8)));
                let cycle_type = (flags >> 1) & 3;
                e.mem.set_u32(base.wrapping_add(0x24), cycle_type);
                if cycle_type != 2 && cycle_type != 0 {
                    e.mem.set_u32(base.wrapping_add(0x24), position);
                }
                let frequency = quiet_word(e, controller.wrapping_add(0xc));
                e.mem.set_u32(base.wrapping_add(0x28), frequency);
            }
            let text = e.mem.u32(names.wrapping_add(position.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00a3_4480,
                fn_00a34480(e, this, Ptr::new(text), Ptr::new(controller))
            );
            position = position.wrapping_add(1);
        }
        for position in 0..u32::from(name_count) {
            let copy = e.mem.u32(names.wrapping_add(position.wrapping_mul(4)));
            e.call(TABLE_FREE, &args![copy]);
        }
        let controllers = e.mem.u32(array_base.wrapping_add(4));
        e.call(POINTER_ARRAY_FREE, &args![controllers]);
        e.call(TABLE_FREE, &args![names]);
    });
}

// Typed from 00a35640
/// `NiControllerSequence::~NiControllerSequence` (Xbox PDB; `fastcall`): stores the vtable
/// (`01096584`); a state other than 0 runs `Deactivate(0.0, 0)` (`00a35030`); the item array, the
/// tag array (flags 3 of `00a31500`, `00a315b0`, when set) and the note array (`00a31740`, when it
/// is set and the count `+0x70` is not 0) are deleted; the string palette (`+0x64`), the text
/// keys (`+0x20`) are released and the accum root name (`+0x5c`) and name (`+8`) handles lose a
/// count (unless they are the empty string); then `NiObject`'s destructor body (`00a5d3d0`) is
/// jumped to.
pub fn ni_controller_sequence_destructor(e: &mut Engine, this: Ptr<NiControllerSequence>) {
    let base = this.addr();
    e.mem.set_u32(base, NI_CONTROLLER_SEQUENCE_VTABLE);
    if e.get(this, NiControllerSequence::m_eState) != 0 {
        e.call(0x00a3_5030, &args![this, 0.0f32, 0u32]);
    }
    let items = e.get(this, NiControllerSequence::m_pkInterpArray);
    if !items.is_null() {
        typed_call!(FAMILY, 0x00a3_1500, fn_00a31500(e, items, 3));
    }
    let tags = e.get(this, NiControllerSequence::m_pkIDTagArray);
    if !tags.is_null() {
        typed_call!(FAMILY, 0x00a3_15b0, fn_00a315b0(e, tags, 3));
    }
    if e.get(this, NiControllerSequence::usNumNotes) != 0 {
        let notes = e.get(this, NiControllerSequence::spAnimNotesA);
        if !notes.is_null() {
            typed_call!(FAMILY, 0x00a3_1740, fn_00a31740(e, notes, 3));
        }
    }
    let palette = e.mem.u32(base.wrapping_add(0x64));
    if palette != 0 {
        release(e, palette);
    }
    let root_name = e.mem.u32(base.wrapping_add(0x5c));
    fixed_string_release(e, root_name);
    let text_keys = e.mem.u32(base.wrapping_add(0x20));
    if text_keys != 0 {
        release(e, text_keys);
    }
    let name = e.mem.u32(base.wrapping_add(8));
    fixed_string_release(e, name);
    e.call(OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00a35700
/// Unnamed in the engine map (`cdecl`, three stack words, no `this`): `NiPointer`-assigns to
/// `out` the sequence stored as top object `index` of `stream` (the array at `+0x21c`: elements
/// `+0x220`, size `+0x228`). An index at or beyond the size releases and clears `out`. Below NIF
/// version `0x05000000` the object is fetched by `00a47f40` (`(stream, index, &object, 0)`), a
/// sequence is made from it by `00a349e0` and the fetched object released; from that version on
/// the top object is cast to `NiControllerSequence` (`00653290`, answering 0 for an empty slot)
/// and taken through `0066b0d0`. `out` is then assigned the result as the `NiPointer` assignment
/// does and the temporary count released.
pub fn fn_00a35700(e: &mut Engine, stream: Ptr, index: u32, out: Ptr) {
    let stream_base = stream.addr();
    if index >= e.mem.u32(stream_base.wrapping_add(STREAM_TOP_SIZE)) {
        let old = e.mem.u32(out.addr());
        if old != 0 {
            release(e, old);
            e.mem.set_u32(out.addr(), 0);
        }
        return;
    }
    let mut result = 0u32;
    e.with_stack(8, |e, scratch| {
        let result_slot = scratch.addr();
        let object_slot = result_slot.wrapping_add(4);
        e.mem.set_u32(result_slot, 0);
        if e.mem.u32(stream_base.wrapping_add(STREAM_NIF_VERSION)) < 0x0500_0000 {
            e.mem.set_u32(object_slot, 0);
            e.call(
                STREAM_GET_OBJECT_AT,
                &args![stream, index, object_slot, 0u32],
            );
            let object = e.mem.u32(object_slot);
            typed_call!(
                FAMILY,
                0x00a3_49e0,
                fn_00a349e0(e, Ptr::new(object), Ptr::new(result_slot))
            );
            let object = e.mem.u32(object_slot);
            if object != 0 {
                release(e, object);
            }
        } else {
            let objects = e.mem.u32(stream_base.wrapping_add(STREAM_TOP_ELEMENTS));
            let top_object = e.mem.u32(objects.wrapping_add(index.wrapping_mul(4)));
            let sequence = if top_object == 0 {
                0
            } else {
                e.call(OBJECT_CAST, &args![top_object, NI_CONTROLLER_SEQUENCE_RTTI])
                    .u32()
            };
            e.call(POINTER_SLOT_ASSIGN, &args![result_slot, sequence]);
        }
        result = e.mem.u32(result_slot);
    });
    assign_pointer(e, out.addr(), result);
    if result != 0 {
        release(e, result);
    }
}

// Typed from 00a35820
/// `NiControllerSequence::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a35640`, then the sized delete (`00aa1460`, `(this, size)`) of 0x74 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn ni_controller_sequence_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a3_5640,
        ni_controller_sequence_destructor(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x74u32)
        );
    }
    this
}
