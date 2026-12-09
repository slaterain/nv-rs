//! `BSFaceGenManager`: its core, the face model map, the face generation lock and the string map (fgH1).
//!
//! - The manager: its construction (`00650ea0`, the control file read, the coordinate matrices
//!   sized from the statistics, the two default textures), its parts' constructors and destructors,
//!   the singleton (`InitializeSystem`, `GetInstance`, the delete), the model cache getter and the
//!   two "already loaded" tests (`00651f70` mesh, `00652040` texture).
//! - The face generation lock (`011d5a9c`) and its depth counter (`011d59dc`): the depth getter
//!   (`00652130`), the take (`00652140`), the try (`00652160`) and the release (`00652190`). Loading
//!   threads and main take it, so the native versions make the exe's calls in the exe's order: the
//!   lock's own calls by address first, the depth counted after (up after a take, or after a try
//!   that answers exactly 1; down after the release), as a plain read and write of the word.
//! - The face model map (`BSFaceGenModelMap`): its constructor and destructors, its entries, the
//!   set (`0064ffd0`), the look-up (`00650200`) and the two touches by name (`00650480`,
//!   `00650630`), each under the lock on the same paths as the exe, the walk of its models and the
//!   dump of its contents.
//! - The map under it: `BSTCaseInsensitiveStringMap` / `NiTStringTemplateMap` / `NiTMap` /
//!   `NiTMapBase` over `NiPointer<BSFaceGenModelMap::Entry>`: the constructors, destructors and
//!   scalar deleting destructors, `SetAt`, `SetValue`, the key free, the case-insensitive hash and
//!   compare (folded bodies other maps reach too).
//! - The manager's vector of 0x88-byte parts (four coordinate matrices after two words): its
//!   constructor, reserve, release and destructor, the allocator's helpers and the element's
//!   destroy chain.
//! - The static semaphore (`00659500`, `00659540`).
//!
//! What stays by address: the lock's take, try and release, the `NiPointer` helpers, the map's
//! look-up, clean-up and removal, the frame counter, the model's calls, the memory-context scope,
//! the allocations, the other face-gen units' functions; every virtual call. `00651b50` (find or
//! make a model) stays a translation (#1482 makes it overridable). The scratch frames are the
//! translations', so every stack word a callee gets is the same local.
//!
//! No float maths.

use crate::ai;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The manager singleton (`011d59e8`) and the flag its constructor sets at the end (`011d59e0`).
const MANAGER: u32 = 0x011d_59e8;
const MANAGER_BUILT: u32 = 0x011d_59e0;
/// The manager's model map (+0x1194).
const MODEL_MAP: u32 = 0x1194;

/// The face generation lock (`011d5a9c`): its take (`004538e0`, `thiscall`, one word), try
/// (`0044b130`, `thiscall`; answers a byte) and release (`0082f1f0`, `thiscall`); its depth
/// counter (`011d59dc`).
const LOCK: u32 = 0x011d_5a9c;
const LOCK_DEPTH: u32 = 0x011d_59dc;
const LOCK_TAKE: u32 = 0x0045_38e0;
const LOCK_TRY: u32 = 0x0044_b130;
const LOCK_RELEASE: u32 = 0x0082_f1f0;

/// `tolower` and the `__stricmp` wrapper (cdecl).
const TOLOWER: u32 = 0x00ec_67aa;
const STRICMP: u32 = 0x0040_4dc0;

/// `NiPointer` (`thiscall` on the pointer): from a raw pointer (one word), the destructor, the
/// assignment from a raw pointer (one word), the copy constructor and the assignment from another
/// (one word each: its address).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_COPY: u32 = 0x0055_9a40;
const POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;

/// The model map's virtual table and its entry's.
const MODEL_MAP_VTABLE: u32 = 0x0106_5678;
const MODEL_MAP_ENTRY_VTABLE: u32 = 0x0106_569c;
/// The model map's own map (+4, `thiscall`): constructor (bucket count, flag), clean-up,
/// `RemoveAt` (the key), look-up (the key, an `NiPointer` slot), the first position and `GetNext`
/// (position, key and `NiPointer` out).
const MAP_CONSTRUCT: u32 = 0x0065_8aa0;
const MAP_CLEAN_UP: u32 = 0x0043_8af0;
const MAP_LOOKUP: u32 = 0x006c_62d0;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x0055_9120;
/// The frame counter (no words) and the model map's touch (`thiscall`, one word: an entry or 0).
const FRAME_COUNTER: u32 = 0x0045_7fe0;
const MODEL_MAP_TOUCH: u32 = 0x0065_0ba0;
/// A model's calls (`thiscall`, no stack words): the two attachments and the walk's step.
const MODEL_ATTACH_BF80: u32 = 0x0065_bf80;
const MODEL_ATTACH_C2C0: u32 = 0x0065_c2c0;
const MODEL_WALK_STEP: u32 = 0x0065_c3a0;
/// The model sizes the dump prints (`thiscall`, no stack words).
const MODEL_EGT_SIZE: u32 = 0x0065_c490;
const MODEL_EGM_SIZE: u32 = 0x0065_c110;
/// The name source's two names (`thiscall`) and `strlen`-like `0044a670` (cdecl).
const NAME_FIRST: u32 = 0x0065_05d0;
const NAME_SECOND: u32 = 0x0065_0600;
const STRING_LENGTH: u32 = 0x0044_a670;
/// The game's allocation (cdecl: size), its sized free (block, size); `operator new` and
/// `operator delete`; `00aa1070` and `00aa10f0`, the map's allocation and free.
const ALLOCATE: u32 = 0x00aa_13e0;
const FREE_SIZED: u32 = 0x00aa_1460;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MAP_ALLOCATE: u32 = 0x00aa_1070;
const MAP_FREE: u32 = 0x00aa_10f0;
/// The entry's base constructor and destructor (`thiscall`).
const ENTRY_BASE_CONSTRUCT: u32 = 0x0049_68b0;
const ENTRY_BASE_DESTRUCT: u32 = 0x0049_6910;
/// `` `eh vector constructor iterator' `` (array, element size, count, constructor, destructor)
/// and `` `eh vector destructor iterator' `` (array, element size, count, destructor).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
/// `FR2MatrixVTC<float>`'s constructor and destructor, the 0x20-byte element of the arrays.
const MATRIX_CONSTRUCT: u32 = 0x0044_9610;
const MATRIX_DESTRUCT: u32 = 0x0044_9680;

/// The memory-context scope (`thiscall` on a stack word: context, 1, file name, line; then the
/// close) and the manager's source file name.
const SCOPE_OPEN: u32 = 0x0040_4eb0;
const SCOPE_CLOSE: u32 = 0x0040_4ee0;
const SOURCE_FILE_NAME: u32 = 0x0106_5720;
/// The manager constructor's callees: the `std::string` from a C string and its destructor,
/// `fanReadCtlFile`, its file name, the message printer and the message when both reads fail.
const STD_STRING_CONSTRUCT: u32 = 0x0044_a4c0;
const STD_STRING_DESTRUCT: u32 = 0x0044_a540;
const FAN_READ_CTL_FILE: u32 = 0x00aa_a7d0;
const CTL_FILE_NAME: u32 = 0x0106_570c;
const PRINT: u32 = 0x005b_5e40;
const CTL_FAILED_MESSAGE: u32 = 0x0106_56ec;
/// The statistics vector's count and checked entry (`00657a30`, `00657a50`), an entry's two
/// dimensions (`009611e0`, `00441110`) and the matrix resize (`0060b340`: two words).
const STATISTICS_COUNT: u32 = 0x0065_7a30;
const STATISTICS_ENTRY: u32 = 0x0065_7a50;
const MATRIX_FIRST_DIMENSION: u32 = 0x0096_11e0;
const MATRIX_SECOND_DIMENSION: u32 = 0x0044_1110;
const MATRIX_RESIZE: u32 = 0x0060_b340;
/// The 0x1c-byte object at +0x1198 and its three setters; the pixel data, its format and pixels;
/// the fill; the pixel data's step; the fixed string, its destructor and text; the source
/// texture's `Create` and its preferences; the two texture names.
const OBJECT_CONSTRUCT: u32 = 0x0043_91c0;
const OBJECT_SET_93C0: u32 = 0x0043_93c0;
const OBJECT_SET_93E0: u32 = 0x0043_93e0;
const OBJECT_SET_DB80: u32 = 0x0094_db80;
const PIXEL_DATA_CONSTRUCT: u32 = 0x00a7_c190;
const PIXEL_FORMAT: u32 = 0x011a_a2a0;
const PIXEL_DATA_PIXELS: u32 = 0x0064_dac0;
const FILL: u32 = 0x0040_3d30;
const PIXEL_DATA_STEP: u32 = 0x004f_31b0;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
const SOURCE_TEXTURE_CREATE: u32 = 0x00a5_ff10;
const TEXTURE_PREFERENCES: u32 = 0x011a_9598;
const FIRST_TEXTURE_NAME: u32 = 0x0106_56cc;
const SECOND_TEXTURE_NAME: u32 = 0x0106_56ac;
/// The other parts' vectors: the byte vector's constructor (`00657b50`), the destructors of the
/// two vectors of the first part (`0065f060`, `0065cfb0`), the statistics vector's constructor
/// and destructor (`00657960`, `006579d0`).
const BYTE_VECTOR_CONSTRUCT: u32 = 0x0065_7b50;
const BYTE_VECTOR_DESTRUCT: u32 = 0x0065_f060;
const PART_VECTOR_BASE_DESTRUCT: u32 = 0x0065_cfb0;
const STATISTICS_CONSTRUCT: u32 = 0x0065_7960;
const STATISTICS_DESTRUCT: u32 = 0x0065_79d0;
/// The model map's teardown (`00650a30`, one word) and its debug update (`006503b0`).
const MODEL_MAP_TEARDOWN: u32 = 0x0065_0a30;
const MODEL_MAP_UPDATE: u32 = 0x0065_03b0;

/// The vector's allocator made on a stack word (`006815c0`), handed to `0065d3a0`; the length
/// error; the deallocation (allocator: block, count).
const VECTOR_ALLOCATOR_INIT: u32 = 0x0065_d3a0;
const LENGTH_ERROR: u32 = 0x0065_f640;
const VECTOR_DEALLOCATE: u32 = 0x0064_df10;
/// The iterator category tag (`ECX` first, then the stack words) and `std::bad_alloc`'s
/// constructor, `_CxxThrowException` and its type information.
const ITERATOR_TAG: u32 = 0x0065_e750;
const BAD_ALLOC_CONSTRUCT: u32 = 0x0044_d6c0;
const THROW: u32 = 0x00ec_7894;
const BAD_ALLOC_TYPE: u32 = 0x0114_0ef8;

/// The string map's item constructor (`006c63e0`) and the C string helpers its `SetValue` uses
/// (`strlen`, `strcpy_s`).
const ITEM_NEW: u32 = 0x006c_63e0;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x0040_4d80;
/// The string maps' virtual tables: `BSTCaseInsensitiveStringMap`, `NiTStringTemplateMap`,
/// `NiTMap`, `NiTMapBase` and `NiTStringMap`.
const CASE_INSENSITIVE_MAP_VTABLE: u32 = 0x0106_5870;
const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0106_5890;
const NI_T_MAP_VTABLE: u32 = 0x0106_58b0;
const MAP_BASE_VTABLE: u32 = 0x0106_58d0;
const STRING_MAP_VTABLE: u32 = 0x0106_58f0;

/// The dump's `BSStringT` (constructor, destructor), its format, the line's format.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
const MODEL_LINE_FORMAT: u32 = 0x0106_567c;

/// `CreateSemaphoreA` and `CloseHandle` (import slots, stdcall).
const CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;

// ---- The face generation lock ----------------------------------------------------------------

// Typed from 00652130
/// The face generation lock's depth counter (`011d59dc`). No arguments.
pub fn lock_depth(e: &mut Engine) -> u32 {
    e.mem.u32(LOCK_DEPTH)
}

// Typed from 00652140
/// Takes the face generation lock (`004538e0` on `011d5a9c` with 0), then counts the depth up.
/// No arguments.
pub fn lock(e: &mut Engine) {
    e.call(LOCK_TAKE, &args![LOCK, 0u32]);
    let depth = e.mem.u32(LOCK_DEPTH);
    e.mem.set_u32(LOCK_DEPTH, depth.wrapping_add(1));
}

// Typed from 00652160
/// Tries the face generation lock (`0044b130`); the depth counts up when that answers exactly 1.
/// Answers what the try answered. No arguments.
pub fn try_lock(e: &mut Engine) -> u8 {
    let taken = e.call(LOCK_TRY, &args![LOCK]).u8();
    if taken == 1 {
        let depth = e.mem.u32(LOCK_DEPTH);
        e.mem.set_u32(LOCK_DEPTH, depth.wrapping_add(1));
    }
    taken
}

// Typed from 00652190
/// Releases the face generation lock (`0082f1f0`), then counts the depth down. No arguments.
pub fn unlock(e: &mut Engine) {
    e.call(LOCK_RELEASE, &args![LOCK]);
    let depth = e.mem.u32(LOCK_DEPTH);
    e.mem.set_u32(LOCK_DEPTH, depth.wrapping_sub(1));
}

// ---- The case-insensitive string map's hash and compare ---------------------------------------

// Typed from 00486b50
/// `BSTCaseInsensitiveStringMap<..>::IsKeysEqual` (`thiscall`, two words; `this` unused): whether
/// the `__stricmp` wrapper answers 0.
pub fn is_keys_equal(e: &mut Engine, _this: Ptr, a: u32, b: u32) -> bool {
    e.call(STRICMP, &args![a, b]).u32() == 0
}

// Typed from 00600b20
/// `BSTCaseInsensitiveStringMap<..>::KeyToHashIndex` (`thiscall`, one word): each byte of the key
/// up to its terminator, sign-extended, lowered (`tolower`) and folded in by the hash step
/// (`00659210`); the hash modulo the map's bucket count (+4).
pub fn key_to_hash_index(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut hash = 0u32;
    let mut p = key;
    loop {
        let c = i32::from(e.mem.u8(p) as i8);
        if c == 0 {
            break;
        }
        let lowered = e.call(TOLOWER, &args![c as u32]).u8();
        hash = typed_call!(
            super::FAMILY,
            0x0065_9210,
            hash_step(e, this, lowered, hash)
        );
        p = p.wrapping_add(1);
    }
    hash % e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00659210
/// One step of the string hash (`thiscall`, two words; `this` unused): `hash * 33 + c`, the byte
/// sign-extended.
pub fn hash_step(_e: &mut Engine, _this: Ptr, c: u8, hash: u32) -> u32 {
    (hash << 5)
        .wrapping_add(hash)
        .wrapping_add(i32::from(c as i8) as u32)
}

// ---- Scratch locals the translations keep ------------------------------------------------------

/// Runs `body` with a stack `NiPointer` constructed null before and destroyed after.
fn with_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.call(POINTER_CONSTRUCT, &args![slot, 0u32]);
        let result = body(e, slot);
        e.call(POINTER_DESTRUCT, &args![slot]);
        result
    })
}

/// The object an `NiPointer` at `slot` holds (`00559450`).
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// Runs `body` inside the memory-context scope (`context`, 1, the source file name, `line`).
fn in_scope<R>(e: &mut Engine, context: u32, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_OPEN,
            &args![scope, context, 1u32, SOURCE_FILE_NAME, line],
        );
        let result = body(e);
        e.call(SCOPE_CLOSE, &args![scope]);
        result
    })
}

/// The word at `MANAGER + 0x1194` when there is a manager and it has a model map.
fn model_map_if_any(e: &Engine) -> Option<u32> {
    let manager = e.mem.u32(MANAGER);
    if manager == 0 || e.mem.u32(manager.wrapping_add(MODEL_MAP)) == 0 {
        return None;
    }
    let manager = e.mem.u32(MANAGER);
    Some(e.mem.u32(manager.wrapping_add(MODEL_MAP)))
}

// ---- The face model map ------------------------------------------------------------------------

// Typed from 0064fd80
/// The `BSFaceGenModelMap` constructor (`thiscall`): its virtual table, the map at +4 (0x25
/// buckets, 1), the two words +0x18 and +0x1c set to 0x10000000 and the byte +0x20 cleared.
/// Answers `this`.
pub fn model_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, MODEL_MAP_VTABLE);
    e.call(MAP_CONSTRUCT, &args![base.wrapping_add(4), 0x25u32, 1u32]);
    e.mem.set_u32(base.wrapping_add(0x18), 0x1000_0000);
    e.mem.set_u32(base.wrapping_add(0x1c), 0x1000_0000);
    e.mem.set_u8(base.wrapping_add(0x20), 0);
    this
}

// Typed from 0064fde0
/// `BSFaceGenModelMap`'s scalar deleting destructor (`thiscall`, the flags): the body
/// (`0064fe10`), then `operator delete` with flag bit 0. Answers `this`.
pub fn model_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0064_fe10, model_map_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0064fe10
/// The `BSFaceGenModelMap` destructor body (`thiscall`): its virtual table, the map at +4
/// cleaned up and destroyed (`00658bb0`).
pub fn model_map_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MODEL_MAP_VTABLE);
    e.call(MAP_CLEAN_UP, &args![base.wrapping_add(4)]);
    let map = Ptr::new(base.wrapping_add(4));
    typed_call!(
        super::FAMILY,
        0x0065_8bb0,
        case_insensitive_map_destruct(e, map)
    );
}

// Typed from 0064fe80
/// `BSFaceGenModelMap::OutputModelMapContents` (`RET 4`: an optional output): walks the map (+4)
/// through a stack `NiPointer`; each entry with one gets a line formatted with its model's +4
/// word minus 1, the key and the model's two sizes over 1024, printed and, with an output, handed
/// to its slot 0x38 with 1.
pub fn output_model_map_contents(e: &mut Engine, this: Ptr, output: u32) {
    let map = this.addr().wrapping_add(4);
    e.with_stack(0x14, |e, block| {
        let string = block.addr();
        let pointer = string + 8;
        let key = string + 0xc;
        let position = string + 0x10;
        let first = e.call(MAP_FIRST_POSITION, &args![map]).u32();
        e.mem.set_u32(position, first);
        e.call(POINTER_CONSTRUCT, &args![pointer, 0u32]);
        while e.mem.u32(position) != 0 {
            e.call(MAP_GET_NEXT, &args![map, position, key, pointer]);
            if pointer_get(e, pointer) == 0 {
                continue;
            }
            e.call(STRING_CONSTRUCT, &args![string]);
            let model = |e: &mut Engine| {
                let entry = pointer_get(e, pointer);
                pointer_get(e, entry.wrapping_add(8))
            };
            let egt = model(e);
            let egt = e.call(MODEL_EGT_SIZE, &args![egt]).u32() >> 10;
            let egm = model(e);
            let egm = e.call(MODEL_EGM_SIZE, &args![egm]).u32() >> 10;
            let name = e.mem.u32(key);
            let third = model(e);
            let count =
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, third)).wrapping_sub(1);
            e.call(
                STRING_FORMAT,
                &args![string, MODEL_LINE_FORMAT, count, name, egm, egt],
            );
            let text = pointer_get(e, string);
            e.call(PRINT, &args![text]);
            if output != 0 {
                e.vcall(output, 0x38, &args![string, 1u32]);
            }
            e.call(STRING_DESTRUCT, &args![string]);
        }
        e.call(POINTER_DESTRUCT, &args![pointer]);
    });
}

// Typed from 0064ffd0
/// Sets the model of `key` in the model map (`thiscall`, two words: the key and the model), under
/// the face generation lock, which is taken before the stack `NiPointer` is made and released
/// before it goes. Without a model the key is removed. With one, a new entry (`00650100` on a
/// 0x10-byte block) gets the model (+8) and the frame counter (+0xc), goes into the map
/// (`00658950`, an `NiPointer` copy by value) and is touched.
pub fn set_model(e: &mut Engine, this: Ptr, key: u32, model: u32) {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x0065_2140, lock(e));
    with_pointer(e, |e, entry| {
        if model == 0 {
            typed_call!(
                ai::FAMILY,
                0x0040_5430,
                ai::combat_threat_map::remove_at(e, Ptr::new(base.wrapping_add(4)), key)
            );
            typed_call!(super::FAMILY, 0x0065_2190, unlock(e));
            return;
        }
        let block = e.call(ALLOCATE, &args![0x10u32]).u32();
        let made = if block != 0 {
            let block = Ptr::new(block);
            typed_call!(super::FAMILY, 0x0065_0100, entry_construct(e, block)).addr()
        } else {
            0
        };
        e.call(POINTER_ASSIGN, &args![entry, made]);
        let held = pointer_get(e, entry);
        e.call(POINTER_ASSIGN, &args![held.wrapping_add(8), model]);
        let frame = e.call(FRAME_COUNTER, &args![]).u32();
        let held = pointer_get(e, entry);
        e.mem.set_u32(held.wrapping_add(0xc), frame);
        let copy = e.with_stack(4, |e, argument| {
            e.call(POINTER_COPY, &args![argument, entry]);
            e.mem.u32(argument.addr())
        });
        let map = Ptr::new(base.wrapping_add(4));
        typed_call!(
            super::FAMILY,
            0x0065_8950,
            string_map_set_at(e, map, key, copy)
        );
        let held = pointer_get(e, entry);
        e.call(MODEL_MAP_TOUCH, &args![this, held]);
        typed_call!(super::FAMILY, 0x0065_2190, unlock(e));
    });
}

// Typed from 00650100
/// The `BSFaceGenModelMap::Entry` constructor (`thiscall`): the base, the entry's virtual table
/// and its model `NiPointer` (+8) null. Answers `this`.
pub fn entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(ENTRY_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, MODEL_MAP_ENTRY_VTABLE);
    e.call(POINTER_CONSTRUCT, &args![base.wrapping_add(8), 0u32]);
    this
}

// Typed from 00650170
/// `BSFaceGenModelMap::Entry`'s scalar deleting destructor (`thiscall`, the flags): the body
/// (`006501a0`), then with flag bit 0 the 0x10-byte block freed. Answers `this`.
pub fn entry_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_01a0, entry_destruct(e, this));
    if flags & 1 != 0 {
        e.call(FREE_SIZED, &args![this, 0x10u32]);
    }
    this
}

// Typed from 006501a0
/// The `BSFaceGenModelMap::Entry` destructor body (`thiscall`): the model `NiPointer` (+8), then
/// the base.
pub fn entry_destruct(e: &mut Engine, this: Ptr) {
    e.call(POINTER_DESTRUCT, &args![this.addr().wrapping_add(8)]);
    e.call(ENTRY_BASE_DESTRUCT, &args![this]);
}

// Typed from 00650200
/// Looks `key` up in the model map (`thiscall`, two words: the key and the `NiPointer` that gets
/// the model), under the face generation lock, taken before the stack `NiPointer` is made and
/// released before it goes, found or not. A found entry gets the frame counter, its model goes
/// into `model`, it is touched, the model's two attachments run and the map's byte +0x20 is set.
/// Answers whether it was found.
pub fn find_model(e: &mut Engine, this: Ptr, key: u32, model: u32) -> bool {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x0065_2140, lock(e));
    with_pointer(e, |e, entry| {
        let mut found = false;
        if e.call(MAP_LOOKUP, &args![base.wrapping_add(4), key, entry])
            .bool()
        {
            let frame = e.call(FRAME_COUNTER, &args![]).u32();
            let held = pointer_get(e, entry);
            e.mem.set_u32(held.wrapping_add(0xc), frame);
            let held = pointer_get(e, entry);
            e.call(POINTER_ASSIGN_POINTER, &args![model, held.wrapping_add(8)]);
            let held = pointer_get(e, entry);
            e.call(MODEL_MAP_TOUCH, &args![this, held]);
            let object = pointer_get(e, model);
            e.call(MODEL_ATTACH_BF80, &args![object]);
            let object = pointer_get(e, model);
            e.call(MODEL_ATTACH_C2C0, &args![object]);
            e.mem.set_u8(base.wrapping_add(0x20), 1);
            found = true;
        }
        typed_call!(super::FAMILY, 0x0065_2190, unlock(e));
        found
    })
}

/// The body of `00650480` and `00650630`: nothing (false, the lock untouched) without a source or
/// a non-empty `first` name; otherwise, under the lock, the `first` name looked up, else the
/// `second` when there is one; a found entry gets the frame counter, is touched, its model gets
/// `attach`, and the map's byte +0x20 is set. The lock is released before the stack `NiPointer`
/// goes, found or not.
fn touch_named(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    first: u32,
    second: u32,
    attach: u32,
) -> bool {
    let base = this.addr();
    with_pointer(e, |e, entry| {
        if source == 0 || e.call(first, &args![source]).u32() == 0 {
            return false;
        }
        let name = e.call(first, &args![source]).u32();
        if e.call(STRING_LENGTH, &args![name]).u32() == 0 {
            return false;
        }
        let mut found = false;
        typed_call!(super::FAMILY, 0x0065_2140, lock(e));
        let name = e.call(first, &args![source]).u32();
        let mut hit = e
            .call(MAP_LOOKUP, &args![base.wrapping_add(4), name, entry])
            .bool();
        if !hit && e.call(second, &args![source]).u32() != 0 {
            let name = e.call(second, &args![source]).u32();
            hit = e
                .call(MAP_LOOKUP, &args![base.wrapping_add(4), name, entry])
                .bool();
        }
        if hit {
            let frame = e.call(FRAME_COUNTER, &args![]).u32();
            let held = pointer_get(e, entry);
            e.mem.set_u32(held.wrapping_add(0xc), frame);
            let held = pointer_get(e, entry);
            e.call(MODEL_MAP_TOUCH, &args![this, held]);
            let held = pointer_get(e, entry);
            let model = pointer_get(e, held.wrapping_add(8));
            e.call(attach, &args![model]);
            e.mem.set_u8(base.wrapping_add(0x20), 1);
            found = true;
        }
        typed_call!(super::FAMILY, 0x0065_2190, unlock(e));
        found
    })
}

// Typed from 00650480
/// Touches the model map's entry for the name source `source` (`thiscall`, one word): its first
/// name (`006505d0`), else its second (`00650600`); a found model gets `0065bf80`. Answers whether
/// it was found.
pub fn touch_by_first_name(e: &mut Engine, this: Ptr, source: u32) -> bool {
    touch_named(e, this, source, NAME_FIRST, NAME_SECOND, MODEL_ATTACH_BF80)
}

// Typed from 00650630
/// `00650480` with the names the other way round (`00650600` first) and `0065c2c0` for the found
/// model (`thiscall`, one word).
pub fn touch_by_second_name(e: &mut Engine, this: Ptr, source: u32) -> bool {
    touch_named(e, this, source, NAME_SECOND, NAME_FIRST, MODEL_ATTACH_C2C0)
}

// Typed from 006508e0
/// Sets the model map's word `index` (from +0x18) to `value`, then touches the map with no entry
/// (`thiscall`, two words).
pub fn set_limit(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let slot = this
        .addr()
        .wrapping_add(0x18)
        .wrapping_add(index.wrapping_mul(4));
    e.mem.set_u32(slot, value);
    e.call(MODEL_MAP_TOUCH, &args![this, 0u32]);
}

// Typed from 00651e70
/// Walks the model map (`thiscall`) under the face generation lock, taken before the first
/// position and released after the last entry: each entry fetched (`GetNext`) through a stack
/// `NiPointer` made and destroyed per entry, and an entry's model gets `0065c3a0`.
pub fn walk_model_map(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x0065_2140, lock(e));
    let first = e
        .call(MAP_FIRST_POSITION, &args![base.wrapping_add(4)])
        .u32();
    e.with_stack(8, |e, slots| {
        let position = slots.addr();
        let key = position + 4;
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            with_pointer(e, |e, entry| {
                e.call(
                    MAP_GET_NEXT,
                    &args![base.wrapping_add(4), position, key, entry],
                );
                if pointer_get(e, entry) != 0 {
                    let held = pointer_get(e, entry);
                    let model = pointer_get(e, held.wrapping_add(8));
                    if model != 0 {
                        e.call(MODEL_WALK_STEP, &args![model]);
                    }
                }
            });
        }
    });
    typed_call!(super::FAMILY, 0x0065_2190, unlock(e));
}

// ---- The manager -------------------------------------------------------------------------------

/// `fanReadCtlFile` on the control file name (a stack `std::string`) with the manager's parts;
/// answers whether it failed.
fn read_ctl_file(e: &mut Engine, base: u32) -> bool {
    e.with_stack(0x1c, |e, name| {
        e.call(STD_STRING_CONSTRUCT, &args![name, CTL_FILE_NAME]);
        let read = e
            .call(
                FAN_READ_CTL_FILE,
                &args![
                    name,
                    base,
                    base.wrapping_add(4),
                    base.wrapping_add(0x1184),
                    base.wrapping_add(0xb8),
                    base.wrapping_add(0x118)
                ],
            )
            .u8();
        e.call(STD_STRING_DESTRUCT, &args![name]);
        read == 0
    })
}

/// A 32 by 32 `NiPixelData` on a 0x74-byte block (or none) and its pixels.
fn new_pixel_data(e: &mut Engine) -> (u32, u32) {
    let block = e.call(ALLOCATE, &args![0x74u32]).u32();
    let data = if block != 0 {
        e.call(
            PIXEL_DATA_CONSTRUCT,
            &args![block, 0x20u32, 0x20u32, PIXEL_FORMAT, 1u32, 1u32],
        )
        .u32()
    } else {
        0
    };
    let pixels = e.call(PIXEL_DATA_PIXELS, &args![data, 0u32, 0u32]).u32();
    (data, pixels)
}

/// A source texture of `data` named `name`, kept in the `NiPointer` at `slot`.
fn keep_texture(e: &mut Engine, data: u32, name: u32, slot: u32) {
    e.call(PIXEL_DATA_STEP, &args![data]);
    let pixel_data = Ptr::new(data);
    typed_call!(super::FAMILY, 0x0065_16c0, set_byte_70(e, pixel_data, 1));
    e.with_stack(4, |e, text| {
        let string = e.call(FIXED_STRING_CONSTRUCT, &args![text, name]).u32();
        let chars = e.call(FIXED_STRING_TEXT, &args![string]).u32();
        let texture = e
            .call(
                SOURCE_TEXTURE_CREATE,
                &args![data, chars, TEXTURE_PREFERENCES],
            )
            .u32();
        e.call(POINTER_ASSIGN, &args![slot, texture]);
        e.call(FIXED_STRING_DESTRUCT, &args![text]);
    });
}

/// The second default texture's 32 by 32 pixels: the bytes 0x3e, 0x41, 0x3e, 0x40 each.
fn second_texture_pixels() -> Vec<u8> {
    [0x3e, 0x41, 0x3e, 0x40].repeat(0x400)
}

// Typed from 00650ea0
/// `BSFaceGenManager::BSFaceGenManager` (`thiscall`): its parts constructed (`006516e0` on `this`,
/// `006517e0` at +0xb8, `00651450` at +0x118, null `NiPointer`s at +0x1198, +0x119c, +0x11a0),
/// then inside the memory-context scope (0x37, line 0x2b4) the control file read, once more when
/// it fails, with a message when that fails too; each of the 2 x 2 coordinate matrices sized from
/// its statistics vector's first entry (nothing for a null entry, 0 by 0 for an empty vector);
/// the model map cleared; the 0x1c-byte object at +0x1198 with its setters (1, 4, 100); two 32 by
/// 32 textures, the first filled with 0x80, the second with the bytes 0x3e, 0x41, 0x3e, 0x40, kept
/// at +0x119c and +0x11a0; `011d59e0` set. Answers `this`.
pub fn manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x0065_16e0, first_part_construct(e, this));
    let statistics = Ptr::new(base.wrapping_add(0xb8));
    typed_call!(
        super::FAMILY,
        0x0065_17e0,
        statistics_construct(e, statistics)
    );
    let arrays = Ptr::new(base.wrapping_add(0x118));
    typed_call!(super::FAMILY, 0x0065_1450, arrays_construct(e, arrays));
    for offset in [0x1198u32, 0x119c, 0x11a0] {
        e.call(POINTER_CONSTRUCT, &args![base.wrapping_add(offset), 0u32]);
    }
    in_scope(e, 0x37, 0x2b4, |e| {
        if read_ctl_file(e, base) && read_ctl_file(e, base) {
            e.call(PRINT, &args![CTL_FAILED_MESSAGE]);
        }
        for row in 0..2u32 {
            for column in 0..2u32 {
                let entries = base.wrapping_add(0xb8 + row * 0x30 + column * 0x18);
                let matrix = base.wrapping_add(8 + row * 0x40 + column * 0x20);
                if e.call(STATISTICS_COUNT, &args![entries]).i32() != 0 {
                    let entry = e.call(STATISTICS_ENTRY, &args![entries, 0u32]).u32();
                    if entry != 0 {
                        let first = e.call(MATRIX_FIRST_DIMENSION, &args![entry]).u32();
                        let second = e.call(MATRIX_SECOND_DIMENSION, &args![entry]).u32();
                        e.call(MATRIX_RESIZE, &args![matrix, second, first]);
                    }
                } else {
                    e.call(MATRIX_RESIZE, &args![matrix, 0u32, 0u32]);
                }
            }
        }
        e.mem.set_u32(base.wrapping_add(MODEL_MAP), 0);
        let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
        let object = if block != 0 {
            e.call(OBJECT_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
        let slot = base.wrapping_add(0x1198);
        e.call(POINTER_ASSIGN, &args![slot, object]);
        for (setter, value) in [
            (OBJECT_SET_93C0, 1u32),
            (OBJECT_SET_93E0, 4),
            (OBJECT_SET_DB80, 0x64),
        ] {
            let object = pointer_get(e, slot);
            e.call(setter, &args![object, value]);
        }

        let (data, pixels) = new_pixel_data(e);
        e.call(FILL, &args![pixels, 0x80u32, 0x1000u32]);
        keep_texture(e, data, FIRST_TEXTURE_NAME, base.wrapping_add(0x119c));

        let (data, pixels) = new_pixel_data(e);
        e.mem.write(pixels, &second_texture_pixels());
        keep_texture(e, data, SECOND_TEXTURE_NAME, base.wrapping_add(0x11a0));
        e.mem.set_u8(MANAGER_BUILT, 1);
    });
    this
}

// Typed from 00651450
/// The constructor of the manager's arrays (`thiscall`): the byte +0 cleared, then five 0xa0-byte
/// elements at +4, twenty 0x28-byte ones at +0x324, twenty-five 0x48-byte ones at +0x644 and
/// twenty 0x20-byte matrices at +0xd4c, each by the vector constructor iterator. Answers `this`.
pub fn arrays_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for (offset, size, count, construct, destruct) in [
        (4u32, 0xa0u32, 5u32, 0x0065_1520u32, 0x0065_15b0u32),
        (0x324, 0x28, 0x14, 0x0065_1630, 0x0065_1650),
        (0x644, 0x48, 0x19, 0x0065_1670, 0x0065_16a0),
        (0xd4c, 0x20, 0x14, MATRIX_CONSTRUCT, MATRIX_DESTRUCT),
    ] {
        e.call(
            VECTOR_CONSTRUCT,
            &args![base.wrapping_add(offset), size, count, construct, destruct],
        );
    }
    this
}

/// Two matrices at `at` by the vector constructor iterator.
fn construct_matrix_pair(e: &mut Engine, at: u32) {
    e.call(
        VECTOR_CONSTRUCT,
        &args![at, 0x20u32, 2u32, MATRIX_CONSTRUCT, MATRIX_DESTRUCT],
    );
}

/// Two matrices at `at` by the vector destructor iterator.
fn destruct_matrix_pair(e: &mut Engine, at: u32) {
    e.call(VECTOR_DESTRUCT, &args![at, 0x20u32, 2u32, MATRIX_DESTRUCT]);
}

// Typed from 00651520
/// The 0xa0-byte element's constructor (`thiscall`): two matrices at +0, one at +0x40, two at
/// +0x60. Answers `this`.
pub fn element_a0_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    construct_matrix_pair(e, base);
    typed_call!(
        super::FAMILY,
        0x0044_9610,
        super::matrix::matrix_new(e, base.wrapping_add(0x40))
    );
    construct_matrix_pair(e, base.wrapping_add(0x60));
    this
}

// Typed from 006515b0
/// The 0xa0-byte element's destructor (`thiscall`): the two matrices at +0x60, the one at +0x40,
/// the two at +0.
pub fn element_a0_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    destruct_matrix_pair(e, base.wrapping_add(0x60));
    typed_call!(
        super::FAMILY,
        0x0044_9680,
        super::matrix::matrix_drop(e, base.wrapping_add(0x40))
    );
    destruct_matrix_pair(e, base);
}

// Typed from 00651630
/// The 0x28-byte element's constructor (`thiscall`): a matrix at +0. Answers `this`.
pub fn element_28_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0044_9610,
        super::matrix::matrix_new(e, this.addr())
    );
    this
}

// Typed from 00651650
/// The 0x28-byte element's destructor (`thiscall`): its matrix.
pub fn element_28_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0044_9680,
        super::matrix::matrix_drop(e, this.addr())
    );
}

// Typed from 00651670
/// The 0x48-byte element's constructor (`thiscall`): two matrices. Answers `this`.
pub fn element_48_construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_matrix_pair(e, this.addr());
    this
}

// Typed from 006516a0
/// The 0x48-byte element's destructor (`thiscall`): its two matrices.
pub fn element_48_destruct(e: &mut Engine, this: Ptr) {
    destruct_matrix_pair(e, this.addr());
}

// Typed from 006516c0
/// Sets the byte +0x70 (`thiscall`, one word, its low byte).
pub fn set_byte_70(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x70), value);
}

// Typed from 006516e0
/// The constructor of the manager's first part (`thiscall`): four coordinate matrices at +8, the
/// vector of parts at +0x88 (`00657a80`) and the byte vector at +0xa0 (`00657b50`). Answers
/// `this`.
pub fn first_part_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base.wrapping_add(8),
            0x20u32,
            4u32,
            MATRIX_CONSTRUCT,
            MATRIX_DESTRUCT
        ],
    );
    let parts = Ptr::new(base.wrapping_add(0x88));
    typed_call!(super::FAMILY, 0x0065_7a80, part_vector_construct(e, parts));
    e.call(BYTE_VECTOR_CONSTRUCT, &args![base.wrapping_add(0xa0)]);
    this
}

// Typed from 00651760
/// The destructor of the manager's first part (`thiscall`): the byte vector at +0xa0, the vector
/// of parts at +0x88 (`00657af0`), then the four coordinate matrices at +8.
pub fn first_part_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(BYTE_VECTOR_DESTRUCT, &args![base.wrapping_add(0xa0)]);
    let parts = Ptr::new(base.wrapping_add(0x88));
    typed_call!(super::FAMILY, 0x0065_7af0, part_vector_destruct(e, parts));
    e.call(
        VECTOR_DESTRUCT,
        &args![base.wrapping_add(8), 0x20u32, 4u32, MATRIX_DESTRUCT],
    );
}

// Typed from 006517e0
/// The constructor of the manager's statistics (`thiscall`): four 0x18-byte vectors. Answers
/// `this`.
pub fn statistics_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            this,
            0x18u32,
            4u32,
            STATISTICS_CONSTRUCT,
            STATISTICS_DESTRUCT
        ],
    );
    this
}

// Typed from 00651810
/// The destructor of the manager's statistics (`thiscall`): its four vectors.
pub fn statistics_destruct(e: &mut Engine, this: Ptr) {
    e.call(
        VECTOR_DESTRUCT,
        &args![this, 0x18u32, 4u32, STATISTICS_DESTRUCT],
    );
}

// Typed from 00651830
/// The destructor of the manager's arrays (`thiscall`): from the last down (+0xd4c, +0x644,
/// +0x324, +4) by the vector destructor iterator.
pub fn arrays_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, size, count, destruct) in [
        (0xd4cu32, 0x20u32, 0x14u32, MATRIX_DESTRUCT),
        (0x644, 0x48, 0x19, 0x0065_16a0),
        (0x324, 0x28, 0x14, 0x0065_1650),
        (4, 0xa0, 5, 0x0065_15b0),
    ] {
        e.call(
            VECTOR_DESTRUCT,
            &args![base.wrapping_add(offset), size, count, destruct],
        );
    }
}

// Typed from 006518e0
/// The `BSFaceGenManager` destructor body (`thiscall`): `00651e30`; the model map, when there is
/// one, gets `00650a30` with 0, is deleted (its slot 0 with 1) and cleared; the `NiPointer`s at
/// +0x11a0, +0x119c, +0x1198 destroyed, then the parts at +0x118, +0xb8 and +0.
pub fn manager_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x0065_1e30, update_model_map(e));
    let map = e.mem.u32(base.wrapping_add(MODEL_MAP));
    if map != 0 {
        e.call(MODEL_MAP_TEARDOWN, &args![map, 0u32]);
    }
    let map = e.mem.u32(base.wrapping_add(MODEL_MAP));
    if map != 0 {
        e.vcall(map, 0, &args![1u32]);
    }
    e.mem.set_u32(base.wrapping_add(MODEL_MAP), 0);
    for offset in [0x11a0u32, 0x119c, 0x1198] {
        e.call(POINTER_DESTRUCT, &args![base.wrapping_add(offset)]);
    }
    let arrays = Ptr::new(base.wrapping_add(0x118));
    typed_call!(super::FAMILY, 0x0065_1830, arrays_destruct(e, arrays));
    let statistics = Ptr::new(base.wrapping_add(0xb8));
    typed_call!(
        super::FAMILY,
        0x0065_1810,
        statistics_destruct(e, statistics)
    );
    typed_call!(super::FAMILY, 0x0065_1760, first_part_destruct(e, this));
}

// Typed from 006519f0
/// `BSFaceGenManager::InitializeSystem` (no arguments): inside the memory-context scope (0x37,
/// line 0x316), when there is no manager yet, a 0x11a4-byte block constructed (or null) and kept
/// as the manager.
pub fn initialize_system(e: &mut Engine) {
    in_scope(e, 0x37, 0x316, |e| {
        if e.mem.u32(MANAGER) != 0 {
            return;
        }
        let block = e.call(OPERATOR_NEW, &args![0x11a4u32]).u32();
        let manager = if block != 0 {
            let block = Ptr::new(block);
            typed_call!(super::FAMILY, 0x0065_0ea0, manager_construct(e, block)).addr()
        } else {
            0
        };
        e.mem.set_u32(MANAGER, manager);
    });
}

// Typed from 00651ab0
/// Deletes the manager when there is one (`00651b00` with 1) and clears it. No arguments.
pub fn shutdown_system(e: &mut Engine) {
    if e.mem.u32(MANAGER) == 0 {
        return;
    }
    let manager = e.mem.u32(MANAGER);
    if manager != 0 {
        let manager = Ptr::new(manager);
        typed_call!(
            super::FAMILY,
            0x0065_1b00,
            manager_scalar_deleting_destructor(e, manager, 1)
        );
    }
    e.mem.set_u32(MANAGER, 0);
}

// Typed from 00651b00
/// The manager's scalar deleting destructor (`thiscall`, the flags): the body, then
/// `operator delete` with flag bit 0. Answers `this`.
pub fn manager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_18e0, manager_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00651b30
/// `BSFaceGenManager::GetInstance` (no arguments): the manager, made first by `InitializeSystem`
/// when there is none.
pub fn get_instance(e: &mut Engine) -> u32 {
    if e.mem.u32(MANAGER) == 0 {
        typed_call!(super::FAMILY, 0x0065_19f0, initialize_system(e));
    }
    e.mem.u32(MANAGER)
}

// Typed from 00651e30
/// With a manager and a model map, the map's `006503b0` (`thiscall`). No arguments.
pub fn update_model_map(e: &mut Engine) {
    if let Some(map) = model_map_if_any(e) {
        e.call(MODEL_MAP_UPDATE, &args![map]);
    }
}

// Typed from 00651f40
/// With a manager and a model map, the walk of its models (`00651e70`). No arguments.
pub fn walk_models(e: &mut Engine) {
    if let Some(map) = model_map_if_any(e) {
        let map = Ptr::new(map);
        typed_call!(super::FAMILY, 0x0065_1e70, walk_model_map(e, map));
    }
}

// Typed from 00651f70
/// Inside the memory-context scope (0x38, line 0x44c), the model map's `00650480` with `source`
/// (cdecl, one word); false without a manager or a map.
pub fn mesh_loaded(e: &mut Engine, source: u32) -> bool {
    in_scope(e, 0x38, 0x44c, |e| match model_map_if_any(e) {
        Some(map) => {
            let map = Ptr::new(map);
            typed_call!(
                super::FAMILY,
                0x0065_0480,
                touch_by_first_name(e, map, source)
            )
        }
        None => false,
    })
}

// Typed from 00652040
/// Inside the memory-context scope (0x39, line 0x45a), the model map's `00650630` with `source`
/// (cdecl, one word); false without a manager or a map.
pub fn texture_loaded(e: &mut Engine, source: u32) -> bool {
    in_scope(e, 0x39, 0x45a, |e| match model_map_if_any(e) {
        Some(map) => {
            let map = Ptr::new(map);
            typed_call!(
                super::FAMILY,
                0x0065_0630,
                touch_by_second_name(e, map, source)
            )
        }
        None => false,
    })
}

// Typed from 00652110
/// `BSFaceGenManager::GetModelCache` (no arguments): the manager's model map, 0 without a manager.
pub fn get_model_cache(e: &mut Engine) -> u32 {
    let manager = e.mem.u32(MANAGER);
    if manager == 0 {
        return 0;
    }
    e.mem.u32(manager.wrapping_add(MODEL_MAP))
}

// ---- The vector of 0x88-byte parts ---------------------------------------------------------------

/// The vector's first, last and end words.
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;
/// A part's size and the allocator's `max_size` for it.
const PART: u32 = 0x88;
const PART_MAX: u32 = 0x01e1_e1e1;

fn clear_vector(e: &mut Engine, base: u32) {
    for offset in [FIRST, LAST, END] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
}

// Typed from 00657a80
/// The vector of parts' constructor (`thiscall`): the allocator made on a stack word (`006815c0`)
/// and handed to `0065d3a0`, then the reserve of 0 (`00657dd0`). Answers `this`.
pub fn part_vector_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let allocator = e.with_stack(4, |e, slot| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, slot));
        e.mem.u32(slot.addr())
    });
    e.call(VECTOR_ALLOCATOR_INIT, &args![this, allocator]);
    typed_call!(super::FAMILY, 0x0065_7dd0, part_vector_reserve(e, this, 0));
    this
}

// Typed from 00657af0
/// The vector of parts' destructor (`thiscall`): the release (`00657e60`), then `0065cfb0`.
pub fn part_vector_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0065_7e60, part_vector_release(e, this));
    e.call(PART_VECTOR_BASE_DESTRUCT, &args![this]);
}

// Typed from 00657dd0
/// The vector of parts' reserve (`thiscall`, the count): the three words cleared; nothing more
/// (0) for no count; else the maximum (`00658040`), the length error above it, or the allocation
/// (`00658090`) and the three words set. Answers 1.
pub fn part_vector_reserve(e: &mut Engine, this: Ptr, count: u32) -> u8 {
    let base = this.addr();
    clear_vector(e, base);
    if count == 0 {
        return 0;
    }
    let max_size = typed_call!(super::FAMILY, 0x0065_8040, part_vector_max_size(e, this));
    if max_size < count {
        e.call(LENGTH_ERROR, &args![]);
    } else {
        let allocator = Ptr::new(base.wrapping_add(8));
        let block = typed_call!(
            super::FAMILY,
            0x0065_8090,
            part_vector_allocate(e, allocator, count)
        );
        e.mem.set_u32(base.wrapping_add(FIRST), block);
        e.mem.set_u32(base.wrapping_add(LAST), block);
        let begin = e.mem.u32(base.wrapping_add(FIRST));
        e.mem.set_u32(
            base.wrapping_add(END),
            count.wrapping_mul(PART).wrapping_add(begin),
        );
    }
    1
}

// Typed from 00657e60
/// The vector of parts' release (`thiscall`): with storage, the parts destroyed (`00658060`) and
/// the capacity in parts deallocated; the three words cleared.
pub fn part_vector_release(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIRST)) != 0 {
        let last = e.mem.u32(base.wrapping_add(LAST));
        let first = e.mem.u32(base.wrapping_add(FIRST));
        typed_call!(
            super::FAMILY,
            0x0065_8060,
            part_vector_destroy_range(e, this, first, last)
        );
        let end = e.mem.i32(base.wrapping_add(END));
        let begin = e.mem.i32(base.wrapping_add(FIRST));
        let count = end.wrapping_sub(begin).wrapping_div(PART as i32);
        let block = e.mem.u32(base.wrapping_add(FIRST));
        e.call(
            VECTOR_DEALLOCATE,
            &args![base.wrapping_add(8), block, count as u32],
        );
    }
    clear_vector(e, base);
}

// Typed from 00658040
/// The vector of parts' maximum (`thiscall`): the allocator's (+8, `00658130`).
pub fn part_vector_max_size(e: &mut Engine, this: Ptr) -> u32 {
    let allocator = this.byte_add(8);
    typed_call!(
        super::FAMILY,
        0x0065_8130,
        part_allocator_max_size(e, allocator)
    )
}

// Typed from 00658060
/// The vector of parts' destroy of `first`..`last` (`thiscall`, two words): `00658c60` with the
/// allocator (+8).
pub fn part_vector_destroy_range(e: &mut Engine, this: Ptr, first: u32, last: u32) {
    let allocator = this.addr().wrapping_add(8);
    typed_call!(
        super::FAMILY,
        0x0065_8c60,
        part_destroy_range(e, first, last, allocator)
    );
}

// Typed from 00658090
/// The parts' allocator's `allocate` (`thiscall`, the count): `00658ca0`.
pub fn part_vector_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0065_8ca0, part_allocate(e, count))
}

// Typed from 00658130
/// The parts' allocator's `max_size()` (`thiscall`): 0x1e1e1e1.
pub fn part_allocator_max_size(_e: &mut Engine, _this: Ptr) -> u32 {
    PART_MAX
}

// Typed from 00658c60
/// `_Destroy_range` of parts (cdecl, three words): the iterator category (`0065e750` with the
/// first argument word's address in `ECX`, then the second's) and `00659290`.
pub fn part_destroy_range(e: &mut Engine, first: u32, last: u32, allocator: u32) {
    e.with_stack(8, |e, words| {
        let words = words.addr();
        e.mem.set_u32(words, first);
        e.mem.set_u32(words + 4, last);
        let category = e.call(ITERATOR_TAG, &args![words, words + 4]).u8();
        let first = e.mem.u32(words);
        let last = e.mem.u32(words + 4);
        typed_call!(
            super::FAMILY,
            0x0065_9290,
            part_destroy_each(e, first, last, allocator, u32::from(category))
        );
    });
}

// Typed from 00658ca0
/// Allocates `count` parts (`operator new`; cdecl, one word); a count whose size overflows throws
/// `std::bad_alloc` first.
pub fn part_allocate(e: &mut Engine, count: u32) -> u32 {
    if count != 0 && u32::MAX / count < PART {
        e.with_stack(0xc, |e, exception| {
            e.call(BAD_ALLOC_CONSTRUCT, &args![exception, 0u32]);
            e.call(THROW, &args![exception, BAD_ALLOC_TYPE]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(PART)]).u32()
}

// Typed from 00659290
/// `_Destroy_range` of parts (cdecl, four words; the category unread): each part from `first` to
/// `last` destroyed by the allocator (`00659310`).
pub fn part_destroy_each(e: &mut Engine, first: u32, last: u32, allocator: u32, _category: u32) {
    let mut element = first;
    while element != last {
        let (allocator, part) = (Ptr::new(allocator), Ptr::new(element));
        typed_call!(
            super::FAMILY,
            0x0065_9310,
            part_allocator_destroy(e, allocator, part)
        );
        element = element.wrapping_add(PART);
    }
}

// Typed from 00659310
/// The parts' allocator's `destroy` (`thiscall`, the part; `this` unread): `00659370`.
pub fn part_allocator_destroy(e: &mut Engine, _this: Ptr, element: Ptr) {
    typed_call!(super::FAMILY, 0x0065_9370, part_destroy(e, element));
}

// Typed from 00659370
/// A part's destroy (cdecl, one word): its scalar deleting destructor with 0.
pub fn part_destroy(e: &mut Engine, element: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_93b0,
        part_scalar_deleting_destructor(e, element, 0)
    );
}

// Typed from 006593b0
/// A part's scalar deleting destructor (`thiscall`, the flags): its destructor (`00659440`), then
/// `operator delete` with bit 0. Answers `this`.
pub fn part_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_9440, part_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00659440
/// A part's destructor (`thiscall`): its four matrices at +8.
pub fn part_destruct(e: &mut Engine, this: Ptr) {
    e.call(
        VECTOR_DESTRUCT,
        &args![this.addr().wrapping_add(8), 0x20u32, 4u32, MATRIX_DESTRUCT],
    );
}

// ---- The string map ------------------------------------------------------------------------------

// Typed from 00658950
/// The string map's `SetAt` (`thiscall`, two words: the key and an `NiPointer` by value, its word
/// kept in a stack word). The key's bucket (slot 4) is searched with the map's compare (slot 8):
/// a match takes the key (unless the map copies keys, +0x10) and the value. Otherwise a new item
/// (`006c63e0`) gets the key and a copy of the value (slot 0xc) and goes first in its bucket, and
/// the count (+0xc) grows. The by-value pointer is destroyed at the end.
pub fn string_map_set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let base = this.addr();
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, value);
        let bucket = e.vcall(base, 4, &args![key]).u32();
        let buckets = e.mem.u32(base.wrapping_add(8));
        let mut item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
        while item != 0 {
            let item_key = e.mem.u32(item.wrapping_add(4));
            if e.vcall(base, 8, &args![key, item_key]).bool() {
                if e.mem.u8(base.wrapping_add(0x10)) == 0 {
                    e.mem.set_u32(item.wrapping_add(4), key);
                }
                e.call(
                    POINTER_ASSIGN_POINTER,
                    &args![item.wrapping_add(8), argument],
                );
                e.call(POINTER_DESTRUCT, &args![argument]);
                return;
            }
            item = e.mem.u32(item);
        }
        let item = e.call(ITEM_NEW, &args![this]).u32();
        let copy = e.with_stack(4, |e, slot| {
            e.call(POINTER_COPY, &args![slot, argument]);
            e.mem.u32(slot.addr())
        });
        e.vcall(base, 0xc, &args![item, key, copy]);
        let buckets = e.mem.u32(base.wrapping_add(8));
        let head = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
        e.mem.set_u32(item, head);
        let buckets = e.mem.u32(base.wrapping_add(8));
        e.mem
            .set_u32(buckets.wrapping_add(bucket.wrapping_mul(4)), item);
        let count = e.mem.u32(base.wrapping_add(0xc));
        e.mem.set_u32(base.wrapping_add(0xc), count.wrapping_add(1));
        e.call(POINTER_DESTRUCT, &args![argument]);
    });
}

// Typed from 00658ad0
/// `NiTStringTemplateMap<..>::SetValue` (`thiscall`, three words: the item, the key and an
/// `NiPointer` by value). A map that copies keys (+0x10) keeps a copy of the key at the item's +4
/// (`strlen` + 1 bytes from `00aa1070`, `strcpy_s`), else the key itself; the value goes into the
/// item's +8 and the by-value pointer is destroyed.
pub fn string_map_set_value(e: &mut Engine, this: Ptr, item: u32, key: u32, value: u32) {
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, value);
        if e.mem.u8(this.addr().wrapping_add(0x10)) != 0 {
            let length = e.call(STRLEN, &args![key]).u32().wrapping_add(1);
            let copy = e.call(MAP_ALLOCATE, &args![length]).u32();
            e.mem.set_u32(item.wrapping_add(4), copy);
            let copy = e.mem.u32(item.wrapping_add(4));
            e.call(STRCPY_S, &args![copy, length, key]);
        } else {
            e.mem.set_u32(item.wrapping_add(4), key);
        }
        e.call(
            POINTER_ASSIGN_POINTER,
            &args![item.wrapping_add(8), argument],
        );
        e.call(POINTER_DESTRUCT, &args![argument]);
    });
}

// Typed from 00658b80
/// Frees an item's key (+4, `00aa10f0`) when the map copies keys (+0x10) (`thiscall`, the item).
pub fn string_map_free_key(e: &mut Engine, this: Ptr, item: u32) {
    if e.mem.u8(this.addr().wrapping_add(0x10)) != 0 {
        let key = e.mem.u32(item.wrapping_add(4));
        e.call(MAP_FREE, &args![key]);
    }
}

// Typed from 00658bb0
/// The `BSTCaseInsensitiveStringMap` destructor body (`thiscall`): its virtual table, then
/// `00658d30`.
pub fn case_insensitive_map_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CASE_INSENSITIVE_MAP_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0065_8d30,
        string_template_map_destruct_forward(e, this)
    );
}

// Typed from 00658d30
/// Forwards to the `NiTStringTemplateMap` destructor body (`00658d50`) (`thiscall`).
pub fn string_template_map_destruct_forward(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0065_8d50,
        string_template_map_destruct(e, this)
    );
}

// Typed from 00658d50
/// The `NiTStringTemplateMap` destructor body (`thiscall`): its virtual table; a map that copies
/// keys (+0x10) frees each item's key (+4) over all buckets (+4 count, +8 buckets, each bucket's
/// count read again); then the `NiTMap` destructor body (`00658e10`).
pub fn string_template_map_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, STRING_TEMPLATE_MAP_VTABLE);
    if e.mem.u8(base.wrapping_add(0x10)) != 0 {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(base.wrapping_add(4)) {
            let buckets = e.mem.u32(base.wrapping_add(8));
            let mut item = e.mem.u32(buckets.wrapping_add(bucket * 4));
            while item != 0 {
                let next = e.mem.u32(item);
                let key = e.mem.u32(item.wrapping_add(4));
                e.call(MAP_FREE, &args![key]);
                item = next;
            }
            bucket += 1;
        }
    }
    typed_call!(super::FAMILY, 0x0065_8e10, ni_t_map_destruct(e, this));
}

// Typed from 00658e10
/// The `NiTMap` destructor body (`thiscall`): its virtual table, the clean-up, then the
/// `NiTMapBase` destructor body (`00658e70`).
pub fn ni_t_map_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    e.call(MAP_CLEAN_UP, &args![this]);
    typed_call!(super::FAMILY, 0x0065_8e70, map_base_destruct(e, this));
}

// Typed from 00658e70
/// The `NiTMapBase` destructor body (`thiscall`): its virtual table, the clean-up, then the bucket
/// array (+8) freed.
pub fn map_base_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(MAP_CLEAN_UP, &args![this]);
    let buckets = e.mem.u32(this.addr().wrapping_add(8));
    e.call(MAP_FREE, &args![buckets]);
}

/// The free after a scalar deleting destructor's body, with bit 0 of the flags. Answers `this`.
fn delete_with_flag(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00658d00
/// `BSTCaseInsensitiveStringMap`'s scalar deleting destructor (`thiscall`, the flags): `00658bb0`,
/// then the free with bit 0. Answers `this`.
pub fn case_insensitive_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_8bb0,
        case_insensitive_map_destruct(e, this)
    );
    delete_with_flag(e, this, flags)
}

// Typed from 00658ea0
/// `NiTMapBase`'s scalar deleting destructor (`thiscall`, the flags): `00658e70`, then the free
/// with bit 0. Answers `this`.
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_8e70, map_base_destruct(e, this));
    delete_with_flag(e, this, flags)
}

// Typed from 00658ed0
/// `NiTMap`'s scalar deleting destructor (`thiscall`, the flags): `00658e10`, then the free with
/// bit 0. Answers `this`.
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0065_8e10, ni_t_map_destruct(e, this));
    delete_with_flag(e, this, flags)
}

// Typed from 00658f00
/// `NiTStringTemplateMap`'s scalar deleting destructor (`thiscall`, the flags): `00658d50`, then
/// the free with bit 0. Answers `this`.
pub fn string_template_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_8d50,
        string_template_map_destruct(e, this)
    );
    delete_with_flag(e, this, flags)
}

// Typed from 00659230
/// The `NiTStringMap<NiPointer<BSFaceGenModelMap::Entry>>` constructor (`thiscall`: the size and
/// the flag): the base (`00659330`), then its virtual table. Answers `this`.
pub fn string_map_construct(e: &mut Engine, this: Ptr, size: u32, flag: u8) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_9330,
        string_template_map_construct(e, this, size, flag)
    );
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    this
}

// Typed from 006592c0
/// The `NiTStringMap`'s scalar deleting destructor (`thiscall`, the flags): `00658d30`, then the
/// free with bit 0. Answers `this`.
pub fn string_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_8d30,
        string_template_map_destruct_forward(e, this)
    );
    delete_with_flag(e, this, flags)
}

// Typed from 00659330
/// The `NiTStringTemplateMap` constructor (`thiscall`: the hash size and the copy-keys byte): the
/// `NiTMap` (`00659460`), its virtual table, the byte at +0x10. Answers `this`.
pub fn string_template_map_construct(
    e: &mut Engine,
    this: Ptr,
    hash_size: u32,
    copy_keys: u8,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_9460,
        ni_t_map_construct(e, this, hash_size)
    );
    e.mem.set_u32(this.addr(), STRING_TEMPLATE_MAP_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(0x10), copy_keys);
    this
}

// Typed from 00659460
/// The `NiTMap` constructor (`thiscall`, the hash size): the `NiTMapBase` (`00659490`), then its
/// virtual table. Answers `this`.
pub fn ni_t_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0065_9490,
        map_base_construct(e, this, hash_size)
    );
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    this
}

// Typed from 00659490
/// The `NiTMapBase` constructor (`thiscall`, the hash size): its virtual table, the hash size
/// (+4), the count (+0xc) 0, the bucket array of `hash_size` words (`00aa1070`, +8) zeroed
/// (`00403d30`), both sizes read again from +4. Answers `this`.
pub fn map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), hash_size);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(base.wrapping_add(4)).wrapping_shl(2);
    let table = e.call(MAP_ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(base.wrapping_add(8), table);
    let bytes = e.mem.u32(base.wrapping_add(4)).wrapping_shl(2);
    let table = e.mem.u32(base.wrapping_add(8));
    e.call(FILL, &args![table, 0u32, bytes]);
    this
}

// ---- The static semaphore --------------------------------------------------------------------------

// Typed from 00659500
/// Keeps the two words at +0 and +4, then creates a semaphore (`CreateSemaphoreA(null, [+0], [+4],
/// null)`) and keeps its handle at +8. Answers `this`.
pub fn semaphore_construct(
    e: &mut Engine,
    this: Ptr,
    initial_count: u32,
    maximum_count: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, initial_count);
    e.mem.set_u32(base.wrapping_add(4), maximum_count);
    let initial = e.mem.u32(base);
    let maximum = e.mem.u32(base.wrapping_add(4));
    let handle = e
        .call(CREATE_SEMAPHORE, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(base.wrapping_add(8), handle);
    this
}

// Typed from 00659540
/// Closes the semaphore's handle (+8). Answers `CloseHandle`'s result.
pub fn semaphore_close(e: &mut Engine, this: Ptr) -> u32 {
    let handle = e.mem.u32(this.addr().wrapping_add(8));
    e.call(CLOSE_HANDLE, &args![handle]).u32()
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0065_2130, lock_depth() -> u32),
        entry!(0x0065_2140, lock()),
        entry!(0x0065_2160, try_lock() -> u8),
        entry!(0x0065_2190, unlock()),
        entry!(0x0048_6b50, is_keys_equal(Ptr, u32, u32) -> bool),
        entry!(0x0060_0b20, key_to_hash_index(Ptr, u32) -> u32),
        entry!(0x0065_9210, hash_step(Ptr, u8, u32) -> u32),
        entry!(0x0064_fd80, model_map_construct(Ptr) -> Ptr),
        entry!(0x0064_fde0, model_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0064_fe10, model_map_destruct(Ptr)),
        entry!(0x0064_fe80, output_model_map_contents(Ptr, u32)),
        entry!(0x0064_ffd0, set_model(Ptr, u32, u32)),
        entry!(0x0065_0100, entry_construct(Ptr) -> Ptr),
        entry!(0x0065_0170, entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_01a0, entry_destruct(Ptr)),
        entry!(0x0065_0200, find_model(Ptr, u32, u32) -> bool),
        entry!(0x0065_0480, touch_by_first_name(Ptr, u32) -> bool),
        entry!(0x0065_0630, touch_by_second_name(Ptr, u32) -> bool),
        entry!(0x0065_08e0, set_limit(Ptr, u32, u32)),
        entry!(0x0065_1e70, walk_model_map(Ptr)),
        entry!(0x0065_0ea0, manager_construct(Ptr) -> Ptr),
        entry!(0x0065_1450, arrays_construct(Ptr) -> Ptr),
        entry!(0x0065_1520, element_a0_construct(Ptr) -> Ptr),
        entry!(0x0065_15b0, element_a0_destruct(Ptr)),
        entry!(0x0065_1630, element_28_construct(Ptr) -> Ptr),
        entry!(0x0065_1650, element_28_destruct(Ptr)),
        entry!(0x0065_1670, element_48_construct(Ptr) -> Ptr),
        entry!(0x0065_16a0, element_48_destruct(Ptr)),
        entry!(0x0065_16c0, set_byte_70(Ptr, u8)),
        entry!(0x0065_16e0, first_part_construct(Ptr) -> Ptr),
        entry!(0x0065_1760, first_part_destruct(Ptr)),
        entry!(0x0065_17e0, statistics_construct(Ptr) -> Ptr),
        entry!(0x0065_1810, statistics_destruct(Ptr)),
        entry!(0x0065_1830, arrays_destruct(Ptr)),
        entry!(0x0065_18e0, manager_destruct(Ptr)),
        entry!(0x0065_19f0, initialize_system()),
        entry!(0x0065_1ab0, shutdown_system()),
        entry!(0x0065_1b00, manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_1b30, get_instance() -> u32),
        entry!(0x0065_1e30, update_model_map()),
        entry!(0x0065_1f40, walk_models()),
        entry!(0x0065_1f70, mesh_loaded(u32) -> bool),
        entry!(0x0065_2040, texture_loaded(u32) -> bool),
        entry!(0x0065_2110, get_model_cache() -> u32),
        entry!(0x0065_7a80, part_vector_construct(Ptr) -> Ptr),
        entry!(0x0065_7af0, part_vector_destruct(Ptr)),
        entry!(0x0065_7dd0, part_vector_reserve(Ptr, u32) -> u8),
        entry!(0x0065_7e60, part_vector_release(Ptr)),
        entry!(0x0065_8040, part_vector_max_size(Ptr) -> u32),
        entry!(0x0065_8060, part_vector_destroy_range(Ptr, u32, u32)),
        entry!(0x0065_8090, part_vector_allocate(Ptr, u32) -> u32),
        entry!(0x0065_8130, part_allocator_max_size(Ptr) -> u32),
        entry!(0x0065_8c60, part_destroy_range(u32, u32, u32)),
        entry!(0x0065_8ca0, part_allocate(u32) -> u32),
        entry!(0x0065_9290, part_destroy_each(u32, u32, u32, u32)),
        entry!(0x0065_9310, part_allocator_destroy(Ptr, Ptr)),
        entry!(0x0065_9370, part_destroy(Ptr)),
        entry!(0x0065_93b0, part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_9440, part_destruct(Ptr)),
        entry!(0x0065_8950, string_map_set_at(Ptr, u32, u32)),
        entry!(0x0065_8ad0, string_map_set_value(Ptr, u32, u32, u32)),
        entry!(0x0065_8b80, string_map_free_key(Ptr, u32)),
        entry!(0x0065_8bb0, case_insensitive_map_destruct(Ptr)),
        entry!(0x0065_8d30, string_template_map_destruct_forward(Ptr)),
        entry!(0x0065_8d50, string_template_map_destruct(Ptr)),
        entry!(0x0065_8e10, ni_t_map_destruct(Ptr)),
        entry!(0x0065_8e70, map_base_destruct(Ptr)),
        entry!(0x0065_8d00, case_insensitive_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_8ea0, map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_8ed0, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_8f00, string_template_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_9230, string_map_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0065_92c0, string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0065_9330, string_template_map_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0065_9460, ni_t_map_construct(Ptr, u32) -> Ptr),
        entry!(0x0065_9490, map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0065_9500, semaphore_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0065_9540, semaphore_close(Ptr) -> u32),
    ]
}
