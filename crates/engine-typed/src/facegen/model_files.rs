//! The face model file names and the statistics vector (fgH2): what `BSFaceGenManager` asks of a
//! head's files and parts when it loads or queues them.
//!
//! - The morph objects of a form (`006530e0`..`00653300`): the object behind `00607310`'s virtual
//!   slot 0x94, the one its `NiPointer` holds, and the two lists' class checks (`NiDynamicCast`,
//!   `00653270`, called by address: the families that would be named for a `typed_call!` are
//!   doubled by the face tests).
//! - The morph extra data (`00653430`, `00653460`), the cursor's store and step (`006533f0`,
//!   `00657be0`) and the weighted hair morph (`00653470`).
//! - The file names: `GetAsEGMFile`, `GetAsTRIFile`, the EGT file, `GetAsNearestDetailDDSFile`,
//!   `GetAsNIFFileLowLOD`, the `.nif` cut at a dot or an underscore and the hair's `"FaceGenHair"`
//!   name (`00653520`..`00653c40`, `00657820`); the kind table (`00653cf0`).
//! - `PrecacheFaceGeometry`, `ClearBodyTexturesFromPalette` and the queue of an NPC's face files
//!   with the model loader (`00657010`, `006570e0`, `00657150`).
//! - The statistics vector (the linear controls, 0x3c-byte elements: a `FR2MatrixVTC<float>` and a
//!   string): its constructor, destructor, count, checked element, reserve, release, `max_size`,
//!   allocation and the destroy chain down to each element's destructor (`00657960`..`006593e0`).
//!
//! Every call the translations make by address is made here in the same order with the same words,
//! on the same stack buffers; a call the translation made as a plain Rust call to a function now
//! native is a `typed_call!` (and an `e.call` in the translation). The `/GS` cookie checks and the
//! exception frames the translations leave out are left out here too.
//!
//! **Floats.** Only the hair morph's weight (compared with 0.0, passed on unchanged) and the age of
//! the face's detail texture (a control's value stored as a float, rounded by `00406ce0` and
//! `_ftol2`) are floats: the x87 helpers at the running thread's precision ([`Threads::Both`]).
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `00607310` (cdecl, one word): the object whose virtual slot 0x94 the getters read.
const OBJECT_OF: u32 = 0x0060_7310;
/// `NiDynamicCast` (`00653270`, cdecl: the class, the object) and the two classes the lists check
/// (`011d5bb8`, `011d5ba8`).
const DYNAMIC_CAST: u32 = 0x0065_3270;
const FIRST_LIST: u32 = 0x011d_5bb8;
const SECOND_LIST: u32 = 0x011d_5ba8;
/// The `NiPointer` constructor from a raw pointer (`thiscall`, one word) and destructor.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// The extra data's name (`011d5b8c`) and `NiObjectNET::GetExtraData` (`thiscall`, one word).
const EXTRA_DATA_NAME: u32 = 0x011d_5b8c;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// The geometry's data (`thiscall`), its lock (`thiscall`, one word), vertices (`thiscall`: the
/// cursor) and unlock (`thiscall`); `SetConsistency` (`thiscall`, one word); the cursor's
/// constructor (`thiscall`); the hair morph's apply (`thiscall`: geometry, base, weight).
const GEOMETRY_DATA: u32 = 0x0054_95f0;
const DATA_LOCK: u32 = 0x00a6_7360;
const DATA_VERTICES: u32 = 0x00a6_7410;
const DATA_UNLOCK: u32 = 0x00a6_73d0;
const SET_CONSISTENCY: u32 = 0x00a6_7050;
const CURSOR_CONSTRUCT: u32 = 0x0053_4550;
const HAIR_MORPH_APPLY: u32 = 0x0066_2460;
/// The `double` 0.0.
const ZERO: u32 = 0x0101_2060;
/// `strcpy_s` (cdecl: buffer, size, text), `strrchr`, `strchr`, `sprintf_s` (cdecl: buffer, size,
/// format, words), `strcat` (cdecl), the plain string copy `004046f0` (cdecl: buffer, text).
const STRRCHR: u32 = 0x0040_ab30;
const STRCHR: u32 = 0x0043_b9d0;
const SPRINTF_S: u32 = 0x0040_6d00;
const STRCAT: u32 = 0x00ec_6380;
const STRCPY: u32 = 0x0040_46f0;
/// `BSStringT`: its constructor, destructor, set (`thiscall`: text, 0) and format (cdecl: string,
/// format, words).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// The file name's split (cdecl: path, the two parts) and the archive look-up (cdecl: a flag, the
/// two parts, the path).
const SPLIT_PATH: u32 = 0x00af_d270;
const FILE_EXISTS: u32 = 0x00af_6540;
/// The "NoHat" / "Hat" suffixes (two words), `"FaceGenHair"` and the empty string.
const HAT_SUFFIXES: u32 = 0x0119_b734;
const HAIR_NAME: u32 = 0x0104_aad0;
const EMPTY: u32 = 0x0101_1584;
/// The formats: `"%s%s.egm"`, `"%s.egm"`, `"%s%s.tri"`, `"%s.tri"`, `"%s.egt"`, `"%s.nif"`,
/// `"%s_50.NIF"`, `"Meshes\%s"`, the detail texture's `.ddx` and `.dds`.
const EGM_WITH_HAT: u32 = 0x0106_5780;
const EGM_PLAIN: u32 = 0x0106_5778;
const TRI_WITH_HAT: u32 = 0x0106_579c;
const TRI_PLAIN: u32 = 0x0106_5794;
const EGT_PLAIN: u32 = 0x0106_57a8;
const NIF_FORMAT: u32 = 0x0106_578c;
const LOW_LOD_FORMAT: u32 = 0x0106_57d8;
const MESHES_FORMAT: u32 = 0x0101_9710;
const DETAIL_DDX: u32 = 0x0106_57c4;
const DETAIL_DDS: u32 = 0x0106_57b0;
/// The renderer (cdecl, none) and its finish (`thiscall`); the geometry's `0043fad0`, its
/// shader's `004030b0`, its property (`thiscall`: the index) and `004410f0` (`thiscall`, one word).
const RENDERER: u32 = 0x0043_c4b0;
const RENDERER_FINISH: u32 = 0x00e7_4120;
const GEOMETRY_DECLINES: u32 = 0x0043_fad0;
const GEOMETRY_SHADER: u32 = 0x0040_30b0;
const GEOMETRY_PROPERTY: u32 = 0x00a5_9d30;
/// The NPC's race (cdecl), the race's body texture name and file name (`thiscall`) and
/// `BSTexturePalette::RemoveTexture` (cdecl).
const NPC_RACE: u32 = 0x004a_c110;
const BODY_TEXTURE_NAME: u32 = 0x0061_47e0;
const BODY_TEXTURE_FILE: u32 = 0x0061_48f0;
const REMOVE_TEXTURE: u32 = 0x00a6_1fb0;
/// The memory-context scope (`thiscall` on a stack word: context, 1, the source file, the line)
/// and its close; the manager's source file name.
const SCOPE_OPEN: u32 = 0x0040_4eb0;
const SCOPE_CLOSE: u32 = 0x0040_4ee0;
const SOURCE_FILE_NAME: u32 = 0x0106_5720;
/// The face-gen data (0xf0 bytes): its constructor and destructor; the NPC's sex;
/// `TESRace::GetFaceGenData` (`thiscall`: NPC, data, sex, 1); the round (`00406ce0`, cdecl: a float,
/// `ST0`) and `_ftol2`.
const FACE_GEN_DATA_SIZE: u32 = 0xf0;
const DATA_CONSTRUCT: u32 = 0x005d_d590;
const DATA_DESTRUCT: u32 = 0x005d_d6f0;
const NPC_SEX: u32 = 0x005f_0cc0;
const RACE_FACE_GEN_DATA: u32 = 0x0061_41f0;
const FTOL2: u32 = 0x00ec_62c0;
/// The model loader's word and its queues: `QueueTexture` (file, two words), the model (seven
/// words), `QueueEGMFile` and `QueueTRIFile` (model, two words, the part).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const QUEUE_TEXTURE: u32 = 0x0044_36c0;
const QUEUE_MODEL: u32 = 0x0044_3d30;
const QUEUE_EGM_FILE: u32 = 0x0044_7bf0;
const QUEUE_TRI_FILE: u32 = 0x0044_8080;
/// `"Textures\"`, `strcat_s` (cdecl: buffer, size, text), a texture's file name (`thiscall`),
/// `"EyeDefault.dds"`, `TESNPC::GetHeadPartModTextureFileName` (`thiscall`: 0, buffer, size), a
/// model's check (`0048cee0`, `thiscall`), the part textures' two extra names (`0048e660`,
/// `0048e6c0`, cdecl: name, buffer).
const TEXTURES_FOLDER: u32 = 0x0101_d7fc;
const TEXTURE_NAME: u32 = 0x0040_8da0;
const DEFAULT_EYES: u32 = 0x0106_5804;
const HEAD_PART_TEXTURE: u32 = 0x0060_4310;
const MODEL_CHECK: u32 = 0x0048_cee0;
const FIRST_EXTRA_NAME: u32 = 0x0048_e660;
const SECOND_EXTRA_NAME: u32 = 0x0048_e6c0;
/// The vector's base constructor (`thiscall`: the allocator word) and destructor; the length
/// error (none); the allocator's deallocation (`thiscall`: block, count); the iterator category
/// (`thiscall` on the first word: the two words); `_invalid_parameter_noinfo`.
const VECTOR_BASE_CONSTRUCT: u32 = 0x0065_d3a0;
const VECTOR_BASE_DESTRUCT: u32 = 0x0065_cfb0;
const LENGTH_ERROR: u32 = 0x0065_f640;
const DEALLOCATE: u32 = 0x0064_df10;
const ITERATOR_CATEGORY: u32 = 0x0065_e750;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `operator new` and `operator delete` (cdecl, one word); `std::bad_alloc`'s constructor
/// (`thiscall`: 0), `_CxxThrowException` (stdcall: the object, its throw info `01140ef8`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const THROW: u32 = 0x00ec_7894;
const BAD_ALLOC_INFO: u32 = 0x0114_0ef8;
/// The element's string (+0x20) destructor (`thiscall`); its matrix's (`00449680`) is typed.
const STRING_DESTRUCT_STD: u32 = 0x0044_a540;
/// The statistics vector's words: the allocator (+8), first, last and end of storage; an element's
/// size and the largest count.
const ALLOCATOR: u32 = 8;
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;
const ELEMENT: u32 = 0x3c;
const MAX_COUNT: u32 = 0x0444_4444;

/// The word an `NiPointer` at `slot` holds (`00559450`).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006530e0
/// The virtual slot 0x94 of `00607310`'s object for `form` (cdecl, one word), 0 without the object.
pub fn slot_answer(e: &mut Engine, form: u32) -> u32 {
    let object = e.call(OBJECT_OF, &args![form]).u32();
    if object == 0 {
        return 0;
    }
    e.vcall(object, 0x94, &args![]).u32()
}

// Typed from 00653120
/// The object held for `form` (cdecl, one word): [`pointer_object`] of `00607310`'s object's slot
/// 0x94 answer (asked twice, as the exe asks it); 0 without the object or the answer.
pub fn held_object(e: &mut Engine, form: u32) -> u32 {
    let object = e.call(OBJECT_OF, &args![form]).u32();
    if object == 0 || e.vcall(object, 0x94, &args![]).u32() == 0 {
        return 0;
    }
    let inner = e.vcall(object, 0x94, &args![]).u32();
    typed_call!(
        super::FAMILY,
        0x0065_3180,
        pointer_object(e, Ptr::new(inner))
    )
}

// Typed from 00653180
/// The object the `NiPointer` at +0x1c of the object at +8 holds (`thiscall`, no stack words);
/// without that object, a null stack `NiPointer`'s (made and destroyed around the read).
pub fn pointer_object(e: &mut Engine, this: Ptr) -> u32 {
    let owner = e.mem.u32(this.addr().wrapping_add(8));
    if owner != 0 {
        return held(e, owner.wrapping_add(0x1c));
    }
    e.with_stack(4, |e, slot| {
        let pointer = e.call(POINTER_CONSTRUCT, &args![slot, 0u32]).u32();
        let object = held(e, pointer);
        e.call(POINTER_DESTRUCT, &args![slot]);
        object
    })
}

/// [`held_object`] for `form` cast to the class `list` (`NiDynamicCast`), 0 without one.
fn held_of_class(e: &mut Engine, form: u32, list: u32) -> u32 {
    let object = typed_call!(super::FAMILY, 0x0065_3120, held_object(e, form));
    if object == 0 {
        return 0;
    }
    e.call(DYNAMIC_CAST, &args![list, object]).u32()
}

// Typed from 00653230
/// [`held_object`] for `form` when it is of the class at `011d5bb8` (cdecl, one word), else 0.
pub fn in_first_list(e: &mut Engine, form: u32) -> u32 {
    held_of_class(e, form, FIRST_LIST)
}

// Typed from 00653300
/// [`held_object`] for `form` when it is of the class at `011d5ba8` (cdecl, one word), else 0.
pub fn in_second_list(e: &mut Engine, form: u32) -> u32 {
    held_of_class(e, form, SECOND_LIST)
}

// Typed from 006533f0
/// Copies the three words at `source` to where the cursor's first word points (`thiscall`, one
/// word).
pub fn cursor_store(e: &mut Engine, this: Ptr, source: u32) {
    let target = e.mem.u32(this.addr());
    for word in 0..3u32 {
        let value = e.mem.u32(source.wrapping_add(word * 4));
        e.mem.set_u32(target.wrapping_add(word * 4), value);
    }
}

// Typed from 00653430
/// `object`'s extra data named by the word at `011d5b8c` ([`extra_data_name`],
/// `NiObjectNET::GetExtraData`), 0 for a null object (cdecl, one word).
pub fn extra_data(e: &mut Engine, object: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    let name = typed_call!(super::FAMILY, 0x0065_3460, extra_data_name(e));
    e.call(GET_EXTRA_DATA, &args![object, name]).u32()
}

// Typed from 00653460
/// The extra data's name, the word at `011d5b8c` (no arguments).
pub fn extra_data_name(e: &mut Engine) -> u32 {
    e.mem.u32(EXTRA_DATA_NAME)
}

// Typed from 00653470
/// Applies [`in_second_list`]'s object to `geometry` with `weight` (cdecl, two words). Nothing for
/// a null geometry, a weight below 0.0 (a NaN goes on), no object, or a data that refuses its lock
/// (`00a67360` with 1). Otherwise a stack cursor (`00534550`) takes the data's vertices
/// (`00a67410`), the base copy runs (`00653340`), a cursor with vertices gets the object's hair
/// morph (`00662460`: geometry, 0, the weight), and the data is unlocked (`00a673d0`).
pub fn apply_weighted(e: &mut Engine, geometry: u32, weight: f32) {
    if geometry == 0 {
        return;
    }
    let zero: f64 = e.global(ZERO);
    if x87_load32(weight.to_bits()) < zero {
        return;
    }
    let object = typed_call!(super::FAMILY, 0x0065_3300, in_second_list(e, geometry));
    if object == 0 {
        return;
    }
    let data = e.call(GEOMETRY_DATA, &args![geometry]).u32();
    if e.call(DATA_LOCK, &args![data, 1u32]).u8() == 0 {
        return;
    }
    e.with_stack(0x10, |e, cursor| {
        let cursor = cursor.addr();
        e.call(CURSOR_CONSTRUCT, &args![cursor]);
        let data = e.call(GEOMETRY_DATA, &args![geometry]).u32();
        e.call(DATA_VERTICES, &args![data, cursor]);
        typed_call!(
            super::FAMILY,
            0x0065_3340,
            super::morph::copy_base(e, geometry, cursor)
        );
        if held(e, cursor) != 0 {
            let weight = x87_quiet_bits(weight.to_bits());
            e.call(HAIR_MORPH_APPLY, &args![object, geometry, 0u32, weight]);
        }
    });
    let data = e.call(GEOMETRY_DATA, &args![geometry]).u32();
    e.call(DATA_UNLOCK, &args![data]);
}

/// The `GetAs...File` body: the name without its extension (`strcpy_s`, `strrchr`, cut at the
/// dot) formatted into a second buffer with `with_hat` and the hat's suffix (for 0 and 1) or with
/// `plain`, set into the string `result`, whose text is answered; 0 for a null name or a name
/// without a dot.
fn file_for(
    e: &mut Engine,
    result: u32,
    name: u32,
    hat: Option<i32>,
    with_hat: u32,
    plain: u32,
) -> u32 {
    if name == 0 {
        return 0;
    }
    e.with_stack(0x104, |e, stem| {
        let stem = stem.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, Ptr::new(stem), 0x104u32, Ptr::new(name))
        );
        let dot = e.call(STRRCHR, &args![stem, 0x2eu32]).u32();
        if dot == 0 {
            return 0;
        }
        e.mem.set_u8(dot, 0);
        e.with_stack(0x104, |e, file| {
            let file = file.addr();
            match hat {
                Some(index) if (0..=1).contains(&index) => {
                    let suffix = e.mem.u32(HAT_SUFFIXES.wrapping_add((index as u32) * 4));
                    e.call(SPRINTF_S, &args![file, 0x104u32, with_hat, stem, suffix]);
                }
                _ => {
                    e.call(SPRINTF_S, &args![file, 0x104u32, plain, stem]);
                }
            }
            e.call(STRING_SET, &args![result, file, 0u32]);
            held(e, result)
        })
    })
}

// Typed from 00653520
/// `BSFaceGenManager::GetAsEGMFile` (cdecl: the result string, a file name, the hat index):
/// `"%s%s.egm"` with the "NoHat"/"Hat" suffix for 0 and 1, else `"%s.egm"`; the result's text, or 0.
pub fn egm_file(e: &mut Engine, result: u32, name: u32, hat: i32) -> u32 {
    file_for(e, result, name, Some(hat), EGM_WITH_HAT, EGM_PLAIN)
}

// Typed from 006536d0
/// `BSFaceGenManager::GetAsTRIFile` (cdecl: the result string, a file name, the hat index):
/// `"%s%s.tri"` or `"%s.tri"`, as [`egm_file`].
pub fn tri_file(e: &mut Engine, result: u32, name: u32, hat: i32) -> u32 {
    file_for(e, result, name, Some(hat), TRI_WITH_HAT, TRI_PLAIN)
}

// Typed from 006537d0
/// The `"%s.egt"` file for `name` (cdecl: the result string, a file name), as [`egm_file`] without
/// a hat.
pub fn egt_file(e: &mut Engine, result: u32, name: u32) -> u32 {
    file_for(e, result, name, None, 0, EGT_PLAIN)
}

// Typed from 00653880
/// `BSFaceGenManager::GetAsNearestDetailDDSFile` (cdecl: the result string, the sex, the age byte,
/// a file name). 0 for a null name, an age above 100, a sex of 2 or more, or a name without a dot.
/// The result is formatted `"Textures\%s%c%d.ddx"` (`M`, or `F` for sex 1, and the age); when the
/// archives do not hold it (`00afd270`, `00af6540`), the `.dds` files from the age rounded down to
/// tens are tried ten by ten down to 0, the first held answered (the result's text); else the
/// result is emptied and 0 answered.
pub fn nearest_detail_file(e: &mut Engine, result: u32, sex: i32, age: u8, name: u32) -> u32 {
    let mut age = i32::from(age);
    if name == 0 || age > 100 || sex >= 2 {
        return 0;
    }
    e.with_stack(0x104, |e, stem| {
        let stem = stem.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, Ptr::new(stem), 0x104u32, Ptr::new(name))
        );
        let dot = e.call(STRRCHR, &args![stem, 0x2eu32]).u32();
        if dot == 0 {
            return 0;
        }
        e.mem.set_u8(dot, 0);
        let letter = u32::from(if sex == 1 { b'F' } else { b'M' });
        e.call(STRING_FORMAT, &args![result, DETAIL_DDX, stem, letter, age]);
        e.with_stack(0x14, |e, parts| {
            let directory = parts.addr();
            let file = directory + 0xc;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, directory));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
            let text = held(e, result);
            e.call(SPLIT_PATH, &args![text, directory, file]);
            let text = held(e, result);
            if e.call(FILE_EXISTS, &args![1u32, directory, file, text])
                .u32()
                != 0
            {
                return held(e, result);
            }
            age = (age / 10) * 10;
            loop {
                e.call(STRING_FORMAT, &args![result, DETAIL_DDS, stem, letter, age]);
                let text = held(e, result);
                if e.call(FILE_EXISTS, &args![1u32, directory, file, text])
                    .u32()
                    != 0
                {
                    return held(e, result);
                }
                age -= 10;
                if age < 0 {
                    break;
                }
            }
            e.call(STRING_SET, &args![result, EMPTY, 0u32]);
            0
        })
    })
}

/// [`nif_file`] and [`nif_before_underscore`]: the name cut at its last `cut` character and
/// formatted `"%s.nif"` (a copy at the frame's start, the formatted name 0x108 bytes on), set into
/// `out`; `None` without that character.
fn cut_name(e: &mut Engine, out: u32, name: u32, cut: u32) -> Option<u32> {
    e.with_stack(0x210, |e, buffers| {
        let copy = buffers.addr();
        let formatted = copy + 0x108;
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, Ptr::new(copy), 0x104u32, Ptr::new(name))
        );
        let at = e.call(STRRCHR, &args![copy, cut]).u32();
        if at == 0 {
            return None;
        }
        e.mem.set_u8(at, 0);
        e.call(SPRINTF_S, &args![formatted, 0x104u32, NIF_FORMAT, copy]);
        e.call(STRING_SET, &args![out, formatted, 0u32]);
        Some(held(e, out))
    })
}

// Typed from 00653620
/// The model name with its extension made `.nif` (cdecl: the out string, the name): 0 without a
/// name or a `.`; otherwise the name cut at its last `.`, formatted `"%s.nif"` into the string,
/// whose text is answered.
pub fn nif_file(e: &mut Engine, out: u32, name: u32) -> u32 {
    if name == 0 {
        return 0;
    }
    cut_name(e, out, name, 0x2e).unwrap_or(0)
}

// Typed from 00653a10
/// `BSFaceGenManager::GetAsNIFFileLowLOD` (cdecl: the out string, the name), with a stack string
/// (made and destroyed around): 0 without a name; a name with a `_` set into the out string as it
/// is and answered; without a `.` the name answered; otherwise the name cut at its last `.` with
/// `"%s_50.NIF"` set into the out string, `"Meshes\%s"` of it formatted into the stack string and
/// looked up in the archives (`00afd270`, `00af6540` with 0): the out string's text when held, else 0.
pub fn low_lod_file(e: &mut Engine, out: u32, name: u32) -> u32 {
    e.with_stack(0x228, |e, block| {
        let string = block.addr();
        let second_word = string + 8;
        let first_word = string + 0x10;
        let copy = string + 0x18;
        let formatted = copy + 0x108;
        e.call(STRING_CONSTRUCT, &args![string]);
        let answer = if name == 0 {
            0
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(e, Ptr::new(copy), 0x104u32, Ptr::new(name))
            );
            if e.call(STRCHR, &args![copy, 0x5fu32]).u32() != 0 {
                e.call(STRING_SET, &args![out, copy, 0u32]);
                name
            } else {
                let dot = e.call(STRRCHR, &args![copy, 0x2eu32]).u32();
                if dot == 0 {
                    name
                } else {
                    e.mem.set_u8(dot, 0);
                    e.call(SPRINTF_S, &args![formatted, 0x104u32, LOW_LOD_FORMAT, copy]);
                    e.call(STRING_SET, &args![out, formatted, 0u32]);
                    let text = held(e, out);
                    e.call(STRING_FORMAT, &args![string, MESHES_FORMAT, text]);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first_word));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second_word));
                    let path = held(e, string);
                    e.call(SPLIT_PATH, &args![path, first_word, second_word]);
                    let path = held(e, string);
                    if e.call(FILE_EXISTS, &args![0u32, first_word, second_word, path])
                        .u32()
                        == 0
                    {
                        0
                    } else {
                        held(e, out)
                    }
                }
            }
        };
        e.call(STRING_DESTRUCT, &args![string]);
        answer
    })
}

// Typed from 00653c40
/// The model name without its `_` suffix (cdecl: the out string, the name): 0 without a name; the
/// name itself without a `_`; otherwise the name cut at its last `_`, formatted `"%s.nif"` into the
/// string, whose text is answered.
pub fn nif_before_underscore(e: &mut Engine, out: u32, name: u32) -> u32 {
    if name == 0 {
        return 0;
    }
    cut_name(e, out, name, 0x5f).unwrap_or(name)
}

// Typed from 00653cf0
/// Maps `kind` 1..7 to 0, 0, 1, 3, 2, 4, 13 (the exe's jump table), anything else to -1 (cdecl,
/// one word).
pub fn kind_index(_e: &mut Engine, kind: u32) -> i32 {
    match kind {
        1 | 2 => 0,
        3 => 1,
        4 => 3,
        5 => 2,
        6 => 4,
        7 => 0xd,
        _ => -1,
    }
}

// Typed from 00657010
/// `BSFaceGenManager::PrecacheFaceGeometry` (cdecl, three words, the second never read): the
/// object's geometry (virtual slot 0x1c) with data gets `004410f0` with `a3` on its data and
/// `SetConsistency(0)`; a geometry without `0043fad0` that has a shader (`004030b0`) is handed to
/// the renderer (slot 0xec: the geometry, 0, 0 and the shader's slot 0x118 answer for the
/// geometry's property 3), then the renderer's `00e74120` runs.
pub fn precache_geometry(e: &mut Engine, object: u32, _unused: u32, a3: u32) {
    if object == 0 {
        return;
    }
    let geometry = e.vcall(object, 0x1c, &args![]).u32();
    if geometry == 0 || e.call(GEOMETRY_DATA, &args![geometry]).u32() == 0 {
        return;
    }
    let data = e.call(GEOMETRY_DATA, &args![geometry]).u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_10f0,
        crate::cell_refs::queue::set_byte_39(e, data, crate::crt::low_byte(a3))
    );
    let data = e.call(GEOMETRY_DATA, &args![geometry]).u32();
    e.call(SET_CONSISTENCY, &args![data, 0u32]);
    if e.call(GEOMETRY_DECLINES, &args![geometry]).u32() != 0 {
        return;
    }
    let shader = e.call(GEOMETRY_SHADER, &args![geometry]).u32();
    if shader == 0 {
        return;
    }
    let renderer = e.call(RENDERER, &args![]).u32();
    let property = e.call(GEOMETRY_PROPERTY, &args![geometry, 3u32]).u32();
    let value = e.vcall(shader, 0x118, &args![geometry, property]).u32();
    e.vcall(renderer, 0xec, &args![geometry, 0u32, 0u32, value]);
    let renderer = e.call(RENDERER, &args![]).u32();
    e.call(RENDERER_FINISH, &args![renderer]);
}

// Typed from 006570e0
/// `BSFaceGenManager::ClearBodyTexturesFromPalette` (cdecl: the NPC): the race's body texture name
/// and file name into two stack buffers, then the file removed from the texture palette.
pub fn clear_body_textures(e: &mut Engine, npc: u32) {
    e.with_stack(0x208, |e, buffers| {
        let name = buffers.addr();
        let file = name + 0x104;
        let race = e.call(NPC_RACE, &args![npc]).u32();
        e.call(BODY_TEXTURE_NAME, &args![race, npc, name]);
        let race = e.call(NPC_RACE, &args![npc]).u32();
        e.call(BODY_TEXTURE_FILE, &args![race, npc, name, file]);
        e.call(REMOVE_TEXTURE, &args![file]);
    });
}

// Typed from 00657150
/// Queues an NPC's face textures and models with the model loader (cdecl: the NPC and two words
/// every queue gets), inside the memory-context scope (0x37, line 0xe38). The race's face-gen data
/// for the NPC's sex (in a stack copy, made and destroyed) gives the age byte (a control's value,
/// [`super::coords::control_value`], rounded), the eyes texture (or `EyeDefault.dds`), the hair's
/// model, texture and EGM file and the head part texture; each head part with a model and a
/// texture (but 6 and 7) its texture, for part 0 with a non-negative age its nearest detail
/// texture ([`nearest_detail_file`]), its `0048e660` texture and, for parts 0 and 1 with the
/// data's byte +0xd4, its `0048e6c0` texture; each head part model that passes `0048cee0` and each
/// extra part of the list at +0xe4 its model, EGM and TRI files.
pub fn queue_face(e: &mut Engine, npc: u32, a2: u32, a3: u32) {
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_OPEN,
            &args![scope, 0x37u32, 1u32, SOURCE_FILE_NAME, 0xe38u32],
        );
        e.with_stack(FACE_GEN_DATA_SIZE, |e, data| {
            let data = data.addr();
            e.call(DATA_CONSTRUCT, &args![data]);
            let sex = e.call(NPC_SEX, &args![npc]).u32();
            let race = e.call(NPC_RACE, &args![npc]).u32();
            e.call(RACE_FACE_GEN_DATA, &args![race, npc, data, sex, 1u32]);
            queue_from_data(e, npc, data, a2, a3);
            e.call(DATA_DESTRUCT, &args![data]);
        });
        e.call(SCOPE_CLOSE, &args![scope]);
    });
}

/// `ModelLoader::QueueTexture` of `file` on the model loader.
fn queue_texture(e: &mut Engine, file: u32, a2: u32, a3: u32) {
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(QUEUE_TEXTURE, &args![loader, file, a2, a3]);
}

/// `"Textures\"` and the texture's file name (`00408da0`) in `buffer`.
fn textures_path(e: &mut Engine, buffer: u32, texture: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            Ptr::new(buffer),
            0x104u32,
            Ptr::new(TEXTURES_FOLDER)
        )
    );
    let name = e.call(TEXTURE_NAME, &args![texture]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(e, Ptr::new(buffer), 0x104u32, Ptr::new(name))
    );
}

/// The model, EGM and TRI queues of the model at `model` with the part index `part`.
fn queue_model_files(e: &mut Engine, model: u32, a2: u32, a3: u32, part: u32) {
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(
        QUEUE_MODEL,
        &args![loader, model, a2, a3, 0u32, 0u32, 0u32, 1u32],
    );
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(QUEUE_EGM_FILE, &args![loader, model, a2, a3, part]);
    let loader = e.mem.u32(MODEL_LOADER);
    e.call(QUEUE_TRI_FILE, &args![loader, model, a2, a3, part]);
}

/// The model at +0x24 of `form`, 0 for a null form.
fn model_of(form: u32) -> u32 {
    if form != 0 {
        form.wrapping_add(0x24)
    } else {
        0
    }
}

/// The body of [`queue_face`] once the face-gen data is read.
fn queue_from_data(e: &mut Engine, npc: u32, data: u32, a2: u32, a3: u32) {
    let value = typed_call!(
        super::FAMILY,
        0x0065_2440,
        super::coords::control_value(e, data, 0, 0)
    );
    let value = x87_store32(value);
    let rounded = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, f32::from_bits(value))
    ));
    let age: u8 = e.call(FTOL2, &args![rounded]).u8();
    e.with_stack(0x104 * 6 + 8, |e, buffers| {
        let eyes_buffer = buffers.addr();
        let hair_buffer = eyes_buffer + 0x104;
        let part_buffer = hair_buffer + 0x104;
        let first_extra = part_buffer + 0x104;
        let second_extra = first_extra + 0x104;
        let head_buffer = second_extra + 0x104;
        let string = head_buffer + 0x104;

        let eyes = e.mem.u32(data + 0x8c);
        if eyes != 0 {
            textures_path(e, eyes_buffer, eyes.wrapping_add(0x24));
            queue_texture(e, eyes_buffer, a2, a3);
        } else {
            queue_texture(e, DEFAULT_EYES, a2, a3);
        }

        if e.mem.u32(data + 0x80) != 0 {
            let model = model_of(e.mem.u32(data + 0x80));
            let loader = e.mem.u32(MODEL_LOADER);
            e.call(
                QUEUE_MODEL,
                &args![loader, model, a2, a3, 0u32, 0u32, 0u32, 1u32],
            );
            let hair = e.mem.u32(data + 0x80);
            textures_path(e, hair_buffer, hair.wrapping_add(0x3c));
            queue_texture(e, hair_buffer, a2, a3);
            let model = model_of(e.mem.u32(data + 0x80));
            let loader = e.mem.u32(MODEL_LOADER);
            e.call(QUEUE_EGM_FILE, &args![loader, model, a2, a3, 9u32]);
        }

        if e.call(HEAD_PART_TEXTURE, &args![npc, 0u32, head_buffer, 0x104u32])
            .bool()
        {
            queue_texture(e, head_buffer, a2, a3);
        }

        let models = data + 0x94;
        let textures = data + 0xa4;
        let slot = |e: &mut Engine, array: u32, index: u32| {
            let at = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            e.mem.u32(at)
        };
        for index in 0..8u32 {
            if index == 6
                || index == 7
                || slot(e, models, index) == 0
                || slot(e, textures, index) == 0
            {
                continue;
            }
            e.call(STRING_CONSTRUCT, &args![string]);
            let texture = slot(e, textures, index);
            textures_path(e, part_buffer, texture);
            queue_texture(e, part_buffer, a2, a3);
            if index == 0 && (age as i8) >= 0 {
                let texture = slot(e, textures, index);
                let name = e.call(TEXTURE_NAME, &args![texture]).u32();
                let sex = e.mem.u32(data + 0x90) as i32;
                if typed_call!(
                    super::FAMILY,
                    0x0065_3880,
                    nearest_detail_file(e, string, sex, age, name)
                ) != 0
                {
                    let text = held(e, string);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(part_buffer),
                            0x104u32,
                            Ptr::new(text)
                        )
                    );
                    queue_texture(e, part_buffer, a2, a3);
                }
            }
            e.call(FIRST_EXTRA_NAME, &args![part_buffer, first_extra]);
            queue_texture(e, first_extra, a2, a3);
            if e.mem.u8(data + 0xd4) != 0 && index <= 1 {
                e.call(SECOND_EXTRA_NAME, &args![part_buffer, second_extra]);
                queue_texture(e, second_extra, a2, a3);
            }
            e.call(STRING_DESTRUCT, &args![string]);
        }

        for index in 0..8u32 {
            let part = slot(e, models, index);
            if part != 0 && e.call(MODEL_CHECK, &args![part]).u32() != 0 {
                queue_model_files(e, part, a2, a3, index);
            }
        }

        let mut link = data + 0xe4;
        while link != 0 {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, link));
            let part = e.mem.u32(at);
            if part != 0 && e.call(MODEL_CHECK, &args![part.wrapping_add(0x24)]).u32() != 0 {
                queue_model_files(e, model_of(part), a2, a3, 8);
            }
            link = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, link));
        }
    });
}

// Typed from 00657820
/// `"FaceGenHair"` and the "NoHat"/"Hat" suffix of `hat` (the first one outside 0 and 1) in
/// `buffer` (`004046f0`, `strcat`; cdecl, two words). Answers `buffer`.
pub fn hair_name(e: &mut Engine, buffer: u32, hat: i32) -> u32 {
    e.call(STRCPY, &args![buffer, HAIR_NAME]);
    let index = if (0..2).contains(&hat) { hat as u32 } else { 0 };
    let suffix = e.mem.u32(HAT_SUFFIXES.wrapping_add(index * 4));
    e.call(STRCAT, &args![buffer, suffix]);
    buffer
}

// Typed from 00657960
/// The statistics vector's constructor (`thiscall`, no stack words): the allocator word (a stack
/// word given to `006815c0`, then read) to the base constructor (`0065d3a0`), then
/// [`statistics_reserve`] of 0. Answers `this`.
pub fn statistics_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let allocator = e.with_stack(4, |e, slot| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, slot));
        e.mem.u32(slot.addr())
    });
    e.call(VECTOR_BASE_CONSTRUCT, &args![this, allocator]);
    typed_call!(super::FAMILY, 0x0065_7cd0, statistics_reserve(e, this, 0));
    this
}

// Typed from 006579d0
/// The statistics vector's destructor (`thiscall`, no stack words): [`statistics_release`], then
/// the base destructor (`0065cfb0`).
pub fn statistics_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0065_7d50, statistics_release(e, this));
    e.call(VECTOR_BASE_DESTRUCT, &args![this]);
}

// Typed from 00657a30
/// The number of 0x3c-byte elements (`thiscall`, no stack words): the bytes from first to last
/// over 0x3c, signed.
pub fn statistic_count(e: &mut Engine, this: Ptr) -> i32 {
    let last = e.mem.i32(this.addr().wrapping_add(LAST));
    let first = e.mem.i32(this.addr().wrapping_add(FIRST));
    last.wrapping_sub(first).wrapping_div(ELEMENT as i32)
}

// Typed from 00657a50
/// The address of element `index` (`thiscall`, one word); an index not below the count (unsigned)
/// first reports `_invalid_parameter_noinfo`.
pub fn statistic_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index >= typed_call!(super::FAMILY, 0x0065_7a30, statistic_count(e, this)) as u32 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    index
        .wrapping_mul(ELEMENT)
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(FIRST)))
}

// Typed from 00657be0
/// Moves a cursor (its word +0) on by its stride (+4) (`thiscall`, no stack words).
pub fn cursor_step(e: &mut Engine, this: Ptr) {
    let at = e.mem.u32(this.addr());
    let stride = e.mem.u32(this.addr().wrapping_add(4));
    e.mem.set_u32(this.addr(), at.wrapping_add(stride));
}

/// Clears the vector's first, last and end of storage.
fn clear(e: &mut Engine, this: Ptr) {
    for offset in [FIRST, LAST, END] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
}

// Typed from 00657cd0
/// The statistics vector's reserve (`thiscall`, one word: the count), its three words cleared
/// first: 0 for no count; else 1, after the length error (`0065f640`) for a count above
/// [`statistics_max_size`], or the storage from [`statistics_allocate`] with the vector's words set
/// to it (empty, the end of storage `count` elements on).
pub fn statistics_reserve(e: &mut Engine, this: Ptr, count: u32) -> u8 {
    clear(e, this);
    if count == 0 {
        return 0;
    }
    let base = this.addr();
    let max_size = typed_call!(super::FAMILY, 0x0065_7fd0, statistics_max_size(e, this));
    if max_size < count {
        e.call(LENGTH_ERROR, &args![]);
    } else {
        let allocator = Ptr::new(base.wrapping_add(ALLOCATOR));
        let block = typed_call!(
            super::FAMILY,
            0x0065_8020,
            statistics_allocate(e, allocator, count)
        );
        e.mem.set_u32(base.wrapping_add(FIRST), block);
        e.mem.set_u32(base.wrapping_add(LAST), block);
        e.mem.set_u32(
            base.wrapping_add(END),
            count.wrapping_mul(ELEMENT).wrapping_add(block),
        );
    }
    1
}

// Typed from 00657d50
/// Releases the statistics vector (`thiscall`, no stack words): with storage, its elements are
/// destroyed ([`statistics_destroy`]) and the storage given back to the allocator (`0064df10`:
/// the storage and its capacity in elements); the three words cleared.
pub fn statistics_release(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIRST)) != 0 {
        let last = e.mem.u32(base.wrapping_add(LAST));
        let first = e.mem.u32(base.wrapping_add(FIRST));
        typed_call!(
            super::FAMILY,
            0x0065_7ff0,
            statistics_destroy(e, this, first, last)
        );
        let end = e.mem.i32(base.wrapping_add(END));
        let begin = e.mem.i32(base.wrapping_add(FIRST));
        let count = end.wrapping_sub(begin).wrapping_div(ELEMENT as i32);
        let block = e.mem.u32(base.wrapping_add(FIRST));
        e.call(
            DEALLOCATE,
            &args![base.wrapping_add(ALLOCATOR), block, count],
        );
    }
    clear(e, this);
}

// Typed from 00657fd0
/// The statistics vector's `max_size` (`thiscall`, no stack words): its allocator's
/// ([`max_statistics`] on +8).
pub fn statistics_max_size(e: &mut Engine, this: Ptr) -> u32 {
    let allocator = this.byte_add(ALLOCATOR);
    typed_call!(super::FAMILY, 0x0065_8100, max_statistics(e, allocator))
}

// Typed from 00657ff0
/// Destroys the elements `first`..`last` with the vector's allocator (+8) ([`destroy_range`];
/// `thiscall`, two words).
pub fn statistics_destroy(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    let allocator = this.addr().wrapping_add(ALLOCATOR);
    typed_call!(
        super::FAMILY,
        0x0065_8bd0,
        destroy_range(e, first, last, allocator)
    );
}

// Typed from 00658020
/// The allocator's `allocate` (`thiscall`, one word: the count): [`allocate_statistics`].
pub fn statistics_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0065_8c10, allocate_statistics(e, count))
}

// Typed from 00658100
/// The allocator's `max_size` for 0x3c-byte elements (`thiscall`, no stack words): `0x4444444`.
pub fn max_statistics(_e: &mut Engine, _this: Ptr) -> u32 {
    MAX_COUNT
}

// Typed from 00658bd0
/// `_Destroy_range` of `first`..`last` with `allocator` (cdecl, three words): the iterator
/// category (`0065e750` on the two argument words, kept in a stack copy of them) and
/// [`destroy_each`] on the words as they are after it.
pub fn destroy_range(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    e.with_stack(8, |e, words| {
        let words = words.addr();
        e.mem.set_u32(words, first);
        e.mem.set_u32(words + 4, last);
        let category = e
            .call(ITERATOR_CATEGORY, &args![words, words, words + 4])
            .u8();
        let first = e.mem.u32(words);
        let last = e.mem.u32(words + 4);
        typed_call!(
            super::FAMILY,
            0x0065_9260,
            destroy_each(e, first, last, allocator, u32::from(category))
        );
    });
}

// Typed from 00658c10
/// Allocates `count` 0x3c-byte elements (`operator new`; cdecl, one word); a count whose size
/// overflows first throws `std::bad_alloc` (`0044d6c0`, `_CxxThrowException`).
pub fn allocate_statistics(e: &mut Engine, count: u32) -> u32 {
    if count != 0 && u32::MAX / count < ELEMENT {
        e.with_stack(0xc, |e, exception| {
            let _: Ptr = typed_call!(
                crate::lockfree::FAMILY,
                0x0044_d6c0,
                crate::lockfree::library::bad_alloc_construct(e, exception, 0)
            );
            e.call(THROW, &args![exception, BAD_ALLOC_INFO]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(ELEMENT)])
        .u32()
}

// Typed from 00659260
/// `_Destroy_range` for 0x3c-byte elements (cdecl, four words; the category is not read): each
/// element from `first` up to `last` destroyed by the allocator ([`allocator_destroy`]).
pub fn destroy_each(e: &mut Engine, first: u32, last: u32, allocator: u32, _category: u32) {
    let mut element = first;
    while element != last {
        typed_call!(
            super::FAMILY,
            0x0065_92f0,
            allocator_destroy(e, Ptr::new(allocator), Ptr::new(element))
        );
        element = element.wrapping_add(ELEMENT);
    }
}

// Typed from 006592f0
/// The allocator's `destroy` (`thiscall`, one word; `this` is not read): [`destroy_statistic`].
pub fn allocator_destroy(e: &mut Engine, _this: Ptr, element: Ptr) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_9360, destroy_statistic(e, element))
}

// Typed from 00659360
/// [`statistic_deleting_destructor`] on `element` with no free (cdecl, one word).
pub fn destroy_statistic(e: &mut Engine, element: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_9380,
        statistic_deleting_destructor(e, element, 0)
    )
}

// Typed from 00659380
/// An element's scalar deleting destructor (`thiscall`, the flags): [`statistic_destructor`],
/// then `operator delete` with bit 0 of `flags`. Answers `this`.
pub fn statistic_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_93e0, statistic_destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006593e0
/// An element's destructor (`thiscall`): its string (+0x20, `0044a540`), then its matrix
/// (`00449680`).
pub fn statistic_destructor(e: &mut Engine, this: Ptr) {
    e.call(STRING_DESTRUCT_STD, &args![this.addr().wrapping_add(0x20)]);
    typed_call!(
        super::FAMILY,
        0x0044_9680,
        super::matrix::matrix_drop(e, this.addr())
    );
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_30e0, slot_answer(u32) -> u32),
        entry!(0x0065_3120, held_object(u32) -> u32),
        entry!(0x0065_3180, pointer_object(Ptr) -> u32),
        entry!(0x0065_3230, in_first_list(u32) -> u32),
        entry!(0x0065_3300, in_second_list(u32) -> u32),
        entry!(0x0065_33f0, cursor_store(Ptr, u32)),
        entry!(0x0065_3430, extra_data(u32) -> u32),
        entry!(0x0065_3460, extra_data_name() -> u32),
        entry!(0x0065_3470, apply_weighted(u32, f32)),
        entry!(0x0065_3520, egm_file(u32, u32, i32) -> u32),
        entry!(0x0065_3620, nif_file(u32, u32) -> u32),
        entry!(0x0065_36d0, tri_file(u32, u32, i32) -> u32),
        entry!(0x0065_37d0, egt_file(u32, u32) -> u32),
        entry!(0x0065_3880, nearest_detail_file(u32, i32, u8, u32) -> u32),
        entry!(0x0065_3a10, low_lod_file(u32, u32) -> u32),
        entry!(0x0065_3c40, nif_before_underscore(u32, u32) -> u32),
        entry!(0x0065_3cf0, kind_index(u32) -> i32),
        entry!(0x0065_7010, precache_geometry(u32, u32, u32)),
        entry!(0x0065_70e0, clear_body_textures(u32)),
        entry!(0x0065_7150, queue_face(u32, u32, u32)),
        entry!(0x0065_7820, hair_name(u32, i32) -> u32),
        entry!(0x0065_7960, statistics_construct(Ptr) -> Ptr),
        entry!(0x0065_79d0, statistics_destruct(Ptr)),
        entry!(0x0065_7a30, statistic_count(Ptr) -> i32),
        entry!(0x0065_7a50, statistic_at(Ptr, u32) -> u32),
        entry!(0x0065_7be0, cursor_step(Ptr)),
        entry!(0x0065_7cd0, statistics_reserve(Ptr, u32) -> u8),
        entry!(0x0065_7d50, statistics_release(Ptr)),
        entry!(0x0065_7fd0, statistics_max_size(Ptr) -> u32),
        entry!(0x0065_7ff0, statistics_destroy(Ptr, u32, u32)),
        entry!(0x0065_8020, statistics_allocate(Ptr, u32) -> u32),
        entry!(0x0065_8100, max_statistics(Ptr) -> u32),
        entry!(0x0065_8bd0, destroy_range(u32, u32, u32)),
        entry!(0x0065_8c10, allocate_statistics(u32) -> u32),
        entry!(0x0065_9260, destroy_each(u32, u32, u32, u32)),
        entry!(0x0065_92f0, allocator_destroy(Ptr, Ptr) -> Ptr),
        entry!(0x0065_9360, destroy_statistic(Ptr) -> Ptr),
        entry!(0x0065_9380, statistic_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_93e0, statistic_destructor(Ptr)),
    ]
}
