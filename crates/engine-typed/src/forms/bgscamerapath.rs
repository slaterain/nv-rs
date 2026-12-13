//! The camera path unit of `fallout shared` (batch forms-002): `BGSCameraPath`'s constructor,
//! destructor, start values, clear, load, `InitItem`, parent and next-path fixing, child array,
//! copy, compare, duplicate and save, each as the exe does it.
//!
//! `BGSCameraPath` is 0x38 bytes: the form at +0, the conditions at +0x18, the shot list at
//! +0x20, the data byte at +0x28, the child array at +0x2C, the parent path at +0x30 and the
//! previous path at +0x34. The root path array is at `011ca700`.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the allocator, the string and list functions, the form array's operations, the
//! form lookup and cast, the file's chunk readers, the warning printer and the virtual slots
//! (every virtual call goes through its slot).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use super::FAMILY;
use engine_core::abi::RetVal;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `00401000` (`cdecl`, one word): allocates a block.
const ALLOCATE: u32 = 0x0040_1000;
/// `00500940` (`thiscall`): the path's `TESCondition` (+0x18).
const CONDITIONS_OF: u32 = 0x0050_0940;
/// The root camera path array (`011ca700`).
const ROOT_PATHS: u32 = 0x011c_a700;
/// `NiFormArray::GetIndexForForm` (engine map), `004d6100` (`RET 4`).
const ARRAY_INDEX_OF: u32 = 0x004d_6100;
/// `NiFormArray::GetFormAt` (engine map), `004d6170` (`RET 4`).
const ARRAY_FORM_AT: u32 = 0x004d_6170;
/// `00486b80` (`thiscall`, `RET 4`): removes the entry at an index.
const ARRAY_REMOVE_AT: u32 = 0x0048_6b80;
/// `0061bdc0` (`thiscall`): compacts a form array.
const ARRAY_COMPACT: u32 = 0x0061_bdc0;
/// `0061bc10` (`thiscall`, `RET 8`): inserts a form at an index.
const ARRAY_INSERT: u32 = 0x0061_bc10;
/// `0061bd20` (`thiscall`, `RET 8`): removes the entry at an index into an out word.
const ARRAY_TAKE: u32 = 0x0061_bd20;
/// `005f36f0` (`thiscall`; the engine map's `ActorMover::GetPreferredMoveMode` is folded code):
/// `pPrevPath` (+0x34).
const PREVIOUS_PATH_OF: u32 = 0x005f_36f0;
/// `008d7dc0` (`thiscall`, `RET 4`; folded code named `LowProcess::SetItemBeingUsed`): stores
/// `pPrevPath` (+0x34).
const SET_PREVIOUS_PATH: u32 = 0x008d_7dc0;
/// `005f4bb0` (`thiscall`, `RET 4`): stores `pParentPath` (+0x30).
const SET_PARENT_PATH: u32 = 0x005f_4bb0;
/// `TESForm::GetFile` (engine map), `00484e60` (`RET 4`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (engine map), `00485d50` (`cdecl`: `&id`, file).
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// `004839c0` (`cdecl`): the form with a form ID.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (engine map), `00ec43fb`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors: `TESForm`, `BGSCameraPath`, `BGSCameraShot`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_CAMERA_PATH: u32 = 0x0118_c268;
const TYPE_CAMERA_SHOT: u32 = 0x0118_6334;
/// `005b5e40` (`cdecl`, variadic): writes a warning.
const WARN: u32 = 0x005b_5e40;
/// `BSStringT` constructor, characters and destructor (`004037b0`, `00559450`, `004037d0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
/// The `TESFile` reading functions: form type, `TESForm::LoadForm`, chunk type, chunk size,
/// chunk data (`RET 8`), chunk data (`RET 4`), next chunk, byte order.
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FORM_LOAD_FORM: u32 = 0x0048_5110;
const FILE_CHUNK: u32 = 0x0047_26b0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_CHUNK_VALUE: u32 = 0x0047_27f0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_BIG_ENDIAN: u32 = 0x0040_1680;
/// Chunk words.
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_SNAM: u32 = 0x4d41_4e53;

/// `TESForm::CopyAllComponents` (decompiler name of `004851b0`; `RET 4`, the other form).
const FORM_COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
/// `TESForm::CompareAllComponents` (decompiler name of `00485270`; `RET 4`, `AL` true when
/// different).
const FORM_COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
/// `00680a70` (`ECX` = conditions, `RET 8`: the other conditions, 0): copies conditions.
const CONDITIONS_COPY: u32 = 0x0068_0a70;
/// `00680b70` (`ECX` = conditions, `RET 4`, `AL` true when different): compares conditions.
const CONDITIONS_COMPARE: u32 = 0x0068_0b70;
/// `TESCondition::Save` (decompiler name of `00680910`, `ECX` = conditions).
const CONDITIONS_SAVE: u32 = 0x0068_0910;
/// `00401460` (`cdecl`: destination, source, size): copies memory.
const MEMCPY: u32 = 0x0040_1460;
/// `memcmp` (`00ec4835`, `cdecl`: first, second, size).
const MEMCMP: u32 = 0x00ec_4835;
/// `00891170` (`ECX` = path): the address of its shot list (+0x20).
const SHOT_LIST_OF: u32 = 0x0089_1170;
/// `00470470` (`ECX` = list): removes every item.
const LIST_REMOVE_ALL: u32 = 0x0047_0470;
/// `00905820` (`ECX` = list, `RET 4`): appends the item a pointer points at.
const LIST_ADD_TAIL: u32 = 0x0090_5820;
/// `004867a0` (`ECX` = form, `RET 8`: a byte, the references map): the form's duplicate.
const FORM_DUPLICATE: u32 = 0x0048_67a0;
/// `00853130` (`ECX` = references map, `RET 8`: a form, the address of the answer; `AL`): looks
/// a form up in the map.
const MAP_GET_AT: u32 = 0x0085_3130;
/// `00864280` (`ECX` = form array, `RET 4`): sizes the array to a count.
const ARRAY_SET_SIZE: u32 = 0x0086_4280;
/// The child's virtual slot that duplicates it (`RET 8`: the byte and the map).
const SLOT_DUPLICATE: u32 = 0x40;
/// `00403d30` (`cdecl`: address, byte, count): fills memory.
const FILL_MEMORY: u32 = 0x0040_3d30;
/// `00401500` (`cdecl`, no arguments, `AL`): whether saved data is byte-swapped.
const SWAP_ON_SAVE: u32 = 0x0040_1500;
/// `00462230` (`ECX` = the two `ANAM` words): swaps their byte order.
const SWAP_ANAM: u32 = 0x0046_2230;
/// `00483710` (`ECX` = the data byte): the byte's swap, which does nothing.
const SWAP_DATA_BYTE: u32 = 0x0048_3710;
/// `TESForm::__AddChunkData` (`00485990`, `cdecl`: chunk signature, address, size).
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
/// `TESForm::__SaveData` (`00485e20`, `RET 8`: address, size).
const FORM_SAVE_DATA: u32 = 0x0048_5e20;
/// `00485910` (`cdecl`: chunk signature, word): saves a chunk holding one word.
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
/// `TESForm::StartForm` and `TESForm::CloseForm` (`004855a0`, `00485680`, `thiscall`).
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
/// `0058b680` (`ECX` = path, `RET 4`): the index of a child in the child array.
const CHILD_INDEX_OF: u32 = 0x0058_b680;
/// `0058b6c0` (`ECX` = path, `RET 4`): removes the child at an index.
const REMOVE_CHILD_AT: u32 = 0x0058_b6c0;
/// The path's data byte (+0x28) and child array (+0x2C).
const DATA_OFFSET: u32 = 0x28;
const CHILDREN_OFFSET: u32 = 0x2c;
/// `pParentPath` (+0x30) and `pPrevPath` (+0x34).
const PARENT_OFFSET: u32 = 0x30;
const PREVIOUS_OFFSET: u32 = 0x34;
/// The path's vtable.
const PATH_VTABLE: u32 = 0x0103_245c;

/// `__RTDynamicCast(form, 0, TESForm, target, 0)`.
fn cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![form, 0u32, TYPE_TES_FORM, target, 0u32],
    )
    .u32()
}

/// The form a stored form ID names, as the path's file sees it:
/// `TESForm::AddCompileIndex(&id, GetFile(-1))` on a local, then the form (`004839c0`) cast to
/// `target`. Answers the cast and the adjusted ID.
fn resolve(e: &mut Engine, this: Ptr, id: u32, target: u32) -> (u32, u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        let file = e.call(FORM_GET_FILE, &args![this, 0xffff_ffffu32]).u32();
        e.call(FORM_ADD_COMPILE_INDEX, &args![slot, file]);
        let id = e.mem.u32(slot.addr());
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        (cast(e, form, target), id)
    })
}

/// A warning with the path's name: a local `BSStringT` filled by virtual slot 0x90,
/// `005b5e40(format, words..., characters)`, then the string destroyed.
fn warn_with_name(e: &mut Engine, this: Ptr, format: u32, id: Option<u32>) {
    e.with_stack(8, |e, name| {
        e.call(STRING_CONSTRUCT, &args![name]);
        e.vcall(this.addr(), 0x90, &args![name]);
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        match id {
            Some(id) => e.call(WARN, &args![format, id, chars]),
            None => e.call(WARN, &args![format, chars]),
        };
        e.call(STRING_DESTROY, &args![name]);
    });
}

// Typed from 0058a380
/// Constructor of the form `CreateFormOfType` (`00465110`) makes for form type 0x5c (0x38
/// bytes); `ECX` is the object. The engine map names it `BGSCameraPath::BGSCameraPath` (Xbox
/// PDB); the RTTI name of the vtable it stores at `+0` (`0x0103_245c`) is `BGSCameraPath`, which
/// agrees. It runs the base and component constructors by address, stores the vtable pointers
/// and sets the fields to their start values.
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie bookkeeping are not
/// translated.
pub fn fn_0058a380(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(0x0048_3370, &args![this]);
    e.mem.set_u32(base, PATH_VTABLE);
    e.call(0x0068_0890, &args![base + 0x18]);
    e.call(0x0096_a2d0, &args![base + 0x20]);
    e.call(0x004f_15a0, &args![this, 0x5cu32]);
    e.mem.set_u32(base + 0x2c, 0x0);
    typed_call!(FAMILY, 0x0058_a620, fn_0058a620(e, this));
    this
}

// Typed from 0058a420
/// Scalar deleting destructor shape (the engine map gives it no name; the class is unconfirmed):
/// runs the destructor body `0058a450` on `this`, then frees `this` with `00401030` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn fn_0058a420(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_a450, &args![this]);
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0058a450
/// `BGSCameraPath`'s destructor (no Xbox PDB name; the vtable `0103245c`): clears the path
/// (`0058a650`); unless `004226e0` on the object at `011c3f2c` says so, unlinks it: from its
/// parent (`00671d10`, then `0058b730` on the parent) or, without one, from the root array
/// (`011ca700`): the next root path's previous path becomes this one's, the entry is removed and
/// the array compacted. Every child (`0058b600` of them, `0058b630`) loses its parent and is
/// deleted (virtual slot 0x10 with 1), then the child array (+0x2C, slot 0 with 1). Then the shot
/// list (+0x20, `0046ffb0`), the conditions (+0x18, `006808b0`) and `TESForm::~TESForm`.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef800e`) are not translated.
pub fn fn_0058a450(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PATH_VTABLE);
    typed_call!(FAMILY, 0x0058_a650, fn_0058a650(e, this));
    let guard = e.mem.u32(0x011c_3f2c);
    if !e.call(0x0042_26e0, &args![guard]).bool() {
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this)) != 0 {
            let parent = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
            e.call(0x0058_b730, &args![parent, this]);
        } else {
            let roots = e.mem.u32(ROOT_PATHS);
            let roots = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots));
            if roots != 0 {
                let index = e.call(ARRAY_INDEX_OF, &args![roots, this]).u32();
                if index != 0xffff_ffff {
                    let next = e
                        .call(ARRAY_FORM_AT, &args![roots, index.wrapping_add(1)])
                        .u32();
                    if next != 0 {
                        let previous = e.call(PREVIOUS_PATH_OF, &args![this]).u32();
                        e.call(SET_PREVIOUS_PATH, &args![next, previous]);
                    }
                    e.call(ARRAY_REMOVE_AT, &args![roots, index]);
                    e.call(ARRAY_COMPACT, &args![roots]);
                }
            }
        }
    }
    if e.mem.u32(base + 0x2c) != 0 {
        let count = e.call(0x0058_b600, &args![this]).u32();
        if count != 0 {
            let mut i = 0u32;
            while i < count {
                let child = e.call(0x0058_b630, &args![this, i]).u32();
                e.call(SET_PARENT_PATH, &args![child, 0u32]);
                if child != 0 {
                    e.vcall(child, 0x10, &args![1u32]);
                }
                i += 1;
            }
        }
        let children = e.mem.u32(base + 0x2c);
        if children != 0 {
            e.vcall(children, 0, &args![1u32]);
        }
    }
    e.call(0x0046_ffb0, &args![base + 0x20]);
    e.call(0x0068_08b0, &args![base + 0x18]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 0058a620
/// Start values of a camera path (no Xbox PDB name): `data` (+0x28) byte 0, `pParentPath` (+0x30)
/// and `pPrevPath` (+0x34) null.
pub fn fn_0058a620(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + DATA_OFFSET, 0);
    e.mem.set_u32(this.addr() + PARENT_OFFSET, 0);
    e.mem.set_u32(this.addr() + PREVIOUS_OFFSET, 0);
}

// Typed from 0058a650
/// Clears a camera path (no Xbox PDB name): its conditions (`00680fe0` on what `00500940`
/// answers) and its shot list (+0x20, `00470470`).
pub fn fn_0058a650(e: &mut Engine, this: Ptr) {
    let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
    e.call(0x0068_0fe0, &args![conditions]);
    e.call(0x0047_0470, &args![this.addr() + 0x20]);
}

// Typed from 0058a9e0
/// `BGSCameraPath::Load` (Xbox PDB, matched by the engine map): false unless the record's form
/// type is 0x5C. The default path (`0058b960`) is first taken out of the root array
/// (`011ca700`); then `TESForm::LoadForm` and the chunks: `OBND` (virtual slot 0xE0), `CTDA`
/// (`TESCondition::Load`), `DATA` (`TESForm::LoadData` into +0x28, 1 byte), `EDID` (a stack
/// buffer of the chunk's size, at most 0x200 bytes, to slot 0x134), `ANAM` (8 bytes,
/// byte-swapped for a big-endian file, to `pParentPath`/`pPrevPath` as form IDs, then
/// `005ffbf0` adds the path to the root array), `SNAM` (a shot ID added to the shot list,
/// `00905820`). True at the end.
///
/// The `/GS` cookie check (`00ec408c`) of its frame is not translated.
pub fn bgs_camera_path_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if e.call(FILE_FORM_TYPE, &args![file]).u32() != 0x5c {
        return false;
    }
    if base == e.call(0x0058_b960, &args![]).u32() {
        let roots = e.mem.u32(ROOT_PATHS);
        let roots = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots));
        let index = e.call(ARRAY_INDEX_OF, &args![roots, this]).u32();
        if index != 0xffff_ffff {
            e.call(ARRAY_REMOVE_AT, &args![roots, index]);
            e.call(ARRAY_COMPACT, &args![roots]);
        }
    }
    e.call(FORM_LOAD_FORM, &args![this, file]);
    loop {
        let chunk = e.call(FILE_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_CTDA => {
                let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
                e.call(0x0068_0960, &args![conditions, file]);
            }
            CHUNK_DATA => {
                e.call(0x0048_61f0, &args![this, file, base + DATA_OFFSET, 1u32]);
            }
            CHUNK_EDID => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    e.call(FILE_CHUNK_DATA, &args![file, text, 0x200u32]);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            CHUNK_ANAM => {
                e.with_stack(8, |e, ids| {
                    e.call(0x0040_3d30, &args![ids, 0u32, 8u32]);
                    e.call(FILE_CHUNK_DATA, &args![file, ids, 8u32]);
                    if e.call(FILE_BIG_ENDIAN, &args![file]).bool() {
                        e.call(0x0046_2230, &args![ids]);
                    }
                    let parent = e.mem.u32(ids.addr());
                    let previous = e.mem.u32(ids.addr() + 4);
                    e.mem.set_u32(base + PARENT_OFFSET, parent);
                    e.mem.set_u32(base + PREVIOUS_OFFSET, previous);
                });
                let roots = e.mem.u32(ROOT_PATHS);
                e.call(0x005f_fbf0, &args![roots, this]);
            }
            CHUNK_SNAM => {
                e.with_stack(8, |e, words| {
                    e.mem.set_u32(words.addr(), 0);
                    e.call(FILE_CHUNK_VALUE, &args![file, words]);
                    let shot = e.mem.u32(words.addr());
                    e.mem.set_u32(words.addr() + 4, shot);
                    e.call(0x0090_5820, &args![base + 0x20, words.addr() + 4]);
                });
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 0058ad90
/// `BGSCameraPath::InitItem` (Xbox PDB, matched by the engine map): unless `004013e0` says so,
/// initializes the conditions (`TESCondition::InitItem`) and resolves each shot ID of the shot
/// list (from `00891170`, until `008256d0` says the list is empty) to a `BGSCameraShot`; a node
/// whose shot is not found is removed (the head by `0063f7b0`, a later one by `00905330` on the
/// node before it) with a `MASTERFILE` warning naming the path by editor ID (slot 0x130, when
/// `00474cb0` has one) or form ID (`0084e3a0`); found shots are stored in their node
/// (`00726c60`). Then `00484ab0(1)`.
pub fn bgs_camera_path_init_item(e: &mut Engine, this: Ptr) {
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
    e.call(0x0068_0a20, &args![conditions, this]);
    let mut node = e.call(0x0089_1170, &args![this]).u32();
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(item);
        let (shot, id) = resolve(e, this, id, TYPE_CAMERA_SHOT);
        if shot == 0 {
            if previous != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.call(0x0090_5330, &args![previous, item]);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                e.call(0x0063_f7b0, &args![node]);
            }
            if e.call(0x0047_4cb0, &args![this]).u32() != 0 {
                let name = e.vcall(this.addr(), 0x130, &args![]).u32();
                e.call(WARN, &args![0x0103_25e8u32, id, name]);
            } else {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                e.call(WARN, &args![0x0103_2598u32, id, form_id]);
            }
        } else {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), shot);
                e.call(0x0072_6c60, &args![node, slot]);
            });
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0058aef0
/// `BGSCameraPath::InitParents` (Xbox PDB, matched by the engine map): resolves `pParentPath`
/// (+0x30) and `pPrevPath` (+0x34) from their form IDs (a `DEFAULT` warning and a false answer
/// for one not found; the pointer is stored either way), then inserts the path into its parent's
/// child array (`0058b350`) or the root array (`011ca700`): right after its previous path, or at
/// the end (count + 1) without one or when `00440d80` says so, and fixes the order
/// (`0058b190`). Without an array: a warning and false.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef8048`) are not translated.
pub fn bgs_camera_path_init_parents(e: &mut Engine, this: Ptr) -> bool {
    let mut ok = true;
    let mut parent = 0u32;
    let id = e.mem.u32(this.addr() + PARENT_OFFSET);
    if id != 0 {
        let (found, id) = resolve(e, this, id, TYPE_CAMERA_PATH);
        parent = found;
        if parent == 0 {
            warn_with_name(e, this, 0x0103_269c, Some(id));
            ok = false;
        }
        e.call(SET_PARENT_PATH, &args![this, parent]);
    }
    let mut previous = 0u32;
    let id = e.mem.u32(this.addr() + PREVIOUS_OFFSET);
    if id != 0 {
        let (found, id) = resolve(e, this, id, TYPE_CAMERA_PATH);
        previous = found;
        if previous == 0 {
            warn_with_name(e, this, 0x0103_2664, Some(id));
            ok = false;
        }
        e.call(SET_PREVIOUS_PATH, &args![this, previous]);
    }
    let mut index = 0u32;
    let array = if parent != 0 {
        typed_call!(FAMILY, 0x0058_b350, fn_0058b350(e, Ptr::new(parent)))
    } else {
        let roots = e.mem.u32(ROOT_PATHS);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots))
    };
    if array == 0 {
        warn_with_name(e, this, 0x0103_2634, None);
        return false;
    }
    if previous != 0 {
        let mut at = e.call(ARRAY_INDEX_OF, &args![array, previous]).u32();
        if at != 0xffff_ffff {
            at = at.wrapping_add(1);
        }
        index = at;
    }
    if index == 0xffff_ffff || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        index = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array)).wrapping_add(1);
    }
    e.call(ARRAY_INSERT, &args![array, index, this]);
    typed_call!(
        FAMILY,
        0x0058_b190,
        bgs_camera_path_fix_next_paths(e, this, array)
    );
    ok
}

// Typed from 0058b190
/// `BGSCameraPath::FixNextPaths` (Xbox PDB, matched by the engine map): in `array`, finds this
/// path, the paths that are not camera paths (counted) and the one path whose previous path is
/// this one (a second one gives a `DEFAULT` warning); when that next path is not right after
/// this one, it is taken out and inserted after it (the index corrected for the non-paths before
/// it) and the order fixed again from it.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef8078`) are not translated.
pub fn bgs_camera_path_fix_next_paths(e: &mut Engine, this: Ptr, array: u32) {
    if array == 0 {
        return;
    }
    let mut skipped = 0u32;
    let mut self_index = 0xffff_ffffu32;
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    let mut next_index = 0xffff_ffffu32;
    let mut next = 0u32;
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, array, i));
        let form = e.mem.u32(entry);
        let path = cast(e, form, TYPE_CAMERA_PATH);
        if path == 0 {
            skipped = skipped.wrapping_add(1);
        } else if path == this.addr() {
            self_index = i;
        } else if e.call(PREVIOUS_PATH_OF, &args![path]).u32() == this.addr() {
            if next == 0 {
                next = path;
                next_index = i;
            } else {
                warn_with_name(e, this, 0x0103_26d0, None);
            }
        }
        i += 1;
    }
    if self_index == 0xffff_ffff
        || next_index == 0xffff_ffff
        || next_index == self_index.wrapping_add(1)
    {
        return;
    }
    e.with_stack(4, |e, taken| {
        e.mem.set_u32(taken.addr(), 0);
        e.call(ARRAY_TAKE, &args![array, next_index, taken]);
    });
    e.call(ARRAY_COMPACT, &args![array]);
    if next_index < self_index {
        skipped = skipped.wrapping_add(1);
    }
    self_index = self_index.wrapping_sub(skipped);
    e.call(
        ARRAY_INSERT,
        &args![array, self_index.wrapping_add(1), next],
    );
    e.call(ARRAY_COMPACT, &args![array]);
    typed_call!(
        FAMILY,
        0x0058_b190,
        bgs_camera_path_fix_next_paths(e, Ptr::new(next), array)
    );
}

// Typed from 0058b350
/// The child array (`pChildPaths`, +0x2C), made on first use (no Xbox PDB name): a 0x18-byte
/// block constructed by `0058b3f0` (null when the allocation fails).
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef80ab`) are not translated.
pub fn fn_0058b350(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + CHILDREN_OFFSET) != 0 {
        return e.mem.u32(this.addr() + CHILDREN_OFFSET);
    }
    let block = e.call(ALLOCATE, &args![0x18u32]).u32();
    let array = if block == 0 {
        0
    } else {
        e.call(0x0058_b3f0, &args![block]).u32()
    };
    e.mem.set_u32(this.addr() + CHILDREN_OFFSET, array);
    array
}

// Typed from 0058a680
/// Copies another camera path into this one (`thiscall`, `RET 4`; unnamed in the engine map).
/// When `other` casts from `TESForm` to `BGSCameraPath`: every component (`004851b0`), the
/// conditions (`00680a70` with 0), the data byte (+0x28), and the shot list: this list is
/// emptied (`00470470`) and every item of the other's list is appended (`00905820`) until a null
/// or empty node.
pub fn fn_0058a680(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = cast(e, other.addr(), TYPE_CAMERA_PATH);
    if source == 0 {
        return;
    }
    e.call(FORM_COPY_ALL_COMPONENTS, &args![this, source]);
    let their_conditions = e.call(CONDITIONS_OF, &args![source]).u32();
    let our_conditions = e.call(CONDITIONS_OF, &args![this]).u32();
    e.call(
        CONDITIONS_COPY,
        &args![our_conditions, their_conditions, 0u32],
    );
    e.call(
        MEMCPY,
        &args![this.addr() + DATA_OFFSET, source + DATA_OFFSET, 1u32],
    );
    let shots = this.addr() + 0x20;
    e.call(LIST_REMOVE_ALL, &args![shots]);
    let mut node = e.call(SHOT_LIST_OF, &args![source]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            e.call(LIST_ADD_TAIL, &args![shots, local]);
        });
    }
}

// Typed from 0058a750
/// Compares another camera path with this one (`thiscall`, `RET 4`, `AL`; unnamed in the engine
/// map): true ("differs") when `other` is not a `BGSCameraPath`, the components (`00485270`) or
/// the conditions (`00680b70`) differ, the data byte differs (`memcmp`), or the shot lists differ
/// item by item (walking the other's list while its node is set and not empty; this list ending
/// first differs, and this list having a non-empty node left afterwards differs).
pub fn fn_0058a750(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = cast(e, other.addr(), TYPE_CAMERA_PATH);
    if source == 0 {
        return true;
    }
    if e.call(FORM_COMPARE_ALL_COMPONENTS, &args![this, source])
        .u8()
        != 0
    {
        return true;
    }
    let their_conditions = e.call(CONDITIONS_OF, &args![source]).u32();
    let our_conditions = e.call(CONDITIONS_OF, &args![this]).u32();
    if e.call(CONDITIONS_COMPARE, &args![our_conditions, their_conditions])
        .u8()
        != 0
    {
        return true;
    }
    if e.call(
        MEMCMP,
        &args![this.addr() + DATA_OFFSET, source + DATA_OFFSET, 1u32],
    )
    .u32()
        != 0
    {
        return true;
    }
    let mut ours = e.call(SHOT_LIST_OF, &args![this]).u32();
    let mut theirs = e.call(SHOT_LIST_OF, &args![source]).u32();
    while theirs != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs)) {
        if ours == 0 {
            return true;
        }
        let our_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ours));
        let their_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        if e.mem.u32(our_slot) != e.mem.u32(their_slot) {
            return true;
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        ours = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ours));
    }
    ours != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, ours))
}

/// The form `map` gives for `form` (`00853130` into a cleared local), or `form` itself when the
/// lookup fails or answers null.
fn mapped_form(e: &mut Engine, map: u32, form: u32) -> u32 {
    e.with_stack(4, |e, answer| {
        e.mem.set_u32(answer.addr(), 0);
        let found = e.call(MAP_GET_AT, &args![map, form, answer]).u8() != 0;
        let mapped = e.mem.u32(answer.addr());
        if !found || mapped == 0 {
            form
        } else {
            mapped
        }
    })
}

// Typed from 0058a870
/// Duplicates the camera path (`thiscall`, `RET 8`: a byte and a references map; unnamed in the
/// engine map): the form's duplicate (`004867a0`) cast to `BGSCameraPath`; its parent and
/// previous paths are this one's, mapped through `map` (`00853130`) when the map has them; with
/// a child array, it is compacted, the duplicate's array (`0058b350`) sized to the count
/// (`00864280`) and each child's duplicate (virtual slot `0x40`, same byte and map) stored at its
/// index (`0061bd20`). Answers the duplicate.
pub fn fn_0058a870(e: &mut Engine, this: Ptr, flag: u8, map: u32) -> u32 {
    let form = e
        .call(FORM_DUPLICATE, &args![this, u32::from(flag), map])
        .u32();
    let duplicate = cast(e, form, TYPE_CAMERA_PATH);
    let parent = e.mem.u32(this.addr() + PARENT_OFFSET);
    let parent = mapped_form(e, map, parent);
    e.call(SET_PARENT_PATH, &args![duplicate, parent]);
    let previous = e.mem.u32(this.addr() + PREVIOUS_OFFSET);
    let previous = mapped_form(e, map, previous);
    e.call(SET_PREVIOUS_PATH, &args![duplicate, previous]);
    if e.mem.u32(this.addr() + CHILDREN_OFFSET) != 0 {
        let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
        e.call(ARRAY_COMPACT, &args![children]);
        let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, children));
        let array = typed_call!(FAMILY, 0x0058_b350, fn_0058b350(e, Ptr::new(duplicate)));
        e.call(ARRAY_SET_SIZE, &args![array, count]);
        let mut index = 0u32;
        while index < count {
            let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, children, index)
            );
            let child = e.mem.u32(slot);
            let copy = e
                .vcall(child, SLOT_DUPLICATE, &args![u32::from(flag), map])
                .u32();
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), copy);
                e.call(ARRAY_TAKE, &args![array, index, local]);
            });
            index += 1;
        }
    }
    duplicate
}

// Typed from 0058ac10
/// Saves the camera path (`thiscall`, no stack word; unnamed in the engine map): starts the form
/// record, saves the conditions (`00680910`), then an `ANAM` chunk of two words (cleared by
/// `00403d30`): the parent's form id (when there is a parent, `00671d10`) and the form id of the
/// first previous path (`005f36f0`, walking past those with form flag 0x20) unless this path has
/// flag 0x20 itself, byte swapped (`00462230`) around the save when `00401500` says so; then the
/// data byte (+0x28, `TESForm::__SaveData`, its no-op swap `00483710` around it), one `SNAM`
/// chunk per shot's form id, and closes the record.
pub fn fn_0058ac10(e: &mut Engine, this: Ptr) {
    e.call(FORM_START_FORM, &args![this]);
    let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
    e.call(CONDITIONS_SAVE, &args![conditions]);
    e.with_stack(8, |e, ids| {
        e.call(FILL_MEMORY, &args![ids, 0u32, 8u32]);
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this)) != 0 {
            let parent = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
            e.mem.set_u32(ids.addr(), id);
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
            .into_ret()
            .u8()
            == 0
        {
            let mut previous = e.call(PREVIOUS_PATH_OF, &args![this]).u32();
            while previous != 0
                && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, previous))
                    .into_ret()
                    .u8()
                    != 0
            {
                previous = e.call(PREVIOUS_PATH_OF, &args![previous]).u32();
            }
            if previous != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, previous));
                e.mem.set_u32(ids.addr() + 4, id);
            }
        }
        if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
            e.call(SWAP_ANAM, &args![ids]);
        }
        e.call(ADD_CHUNK_DATA, &args![CHUNK_ANAM, ids, 8u32]);
        if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
            e.call(SWAP_ANAM, &args![ids]);
        }
    });
    let data = this.addr() + DATA_OFFSET;
    if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
        e.call(SWAP_DATA_BYTE, &args![data]);
    }
    e.call(FORM_SAVE_DATA, &args![this, data, 1u32]);
    if e.call(SWAP_ON_SAVE, &[]).u8() != 0 {
        e.call(SWAP_DATA_BYTE, &args![data]);
    }
    let mut node = e.call(SHOT_LIST_OF, &args![this]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let shot = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shot));
        e.call(ADD_CHUNK_WORD, &args![CHUNK_SNAM, id]);
    }
    e.call(FORM_CLOSE_FORM, &args![this]);
}

// Typed from 0058b730
/// Removes `child` from the path's children (`thiscall`, `RET 4`; unnamed in the engine map):
/// when `child` is set and there is a child array, removes the entry at the child's index
/// (`0058b680`, then `0058b6c0`).
pub fn fn_0058b730(e: &mut Engine, this: Ptr, child: u32) {
    if child == 0 || e.mem.u32(this.addr() + CHILDREN_OFFSET) == 0 {
        return;
    }
    let index = e.call(CHILD_INDEX_OF, &args![this, child]).u32();
    e.call(REMOVE_CHILD_AT, &args![this, index]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_a380, fn_0058a380(Ptr) -> Ptr),
        entry!(0x0058_a420, fn_0058a420(Ptr, u32) -> Ptr),
        entry!(0x0058_a450, fn_0058a450(Ptr)),
        entry!(0x0058_a620, fn_0058a620(Ptr)),
        entry!(0x0058_a650, fn_0058a650(Ptr)),
        entry!(0x0058_a9e0, bgs_camera_path_load(Ptr, Ptr) -> bool),
        entry!(0x0058_ad90, bgs_camera_path_init_item(Ptr)),
        entry!(0x0058_aef0, bgs_camera_path_init_parents(Ptr) -> bool),
        entry!(0x0058_b190, bgs_camera_path_fix_next_paths(Ptr, u32)),
        entry!(0x0058_b350, fn_0058b350(Ptr) -> u32),
        entry!(0x0058_a680, fn_0058a680(Ptr, Ptr)),
        entry!(0x0058_a750, fn_0058a750(Ptr, Ptr) -> bool),
        entry!(0x0058_a870, fn_0058a870(Ptr, u8, u32) -> u32),
        entry!(0x0058_ac10, fn_0058ac10(Ptr)),
        entry!(0x0058_b730, fn_0058b730(Ptr, u32)),
    ]
}
