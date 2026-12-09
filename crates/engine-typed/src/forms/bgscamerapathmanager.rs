//! The camera path manager unit of `fallout shared` (batch forms-002): the default path's
//! creation, its getter, the paths' initialisation and their destruction, each as the exe does
//! it.
//!
//! The manager (`this`) is a form array of root camera paths (`NiFormArray` at +0) with a second
//! array of every path at +0x18.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the form lookup and cast, the allocator, the path's constructor and `InitParents`
//! (`0058aef0`, reached by address), the array operations and the form array's teardown.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The default camera path (`BGSCameraPath*`, `011ca704`).
const DEFAULT_PATH: u32 = 0x011c_a704;
/// `004839c0` (`cdecl`): the form with a form ID.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (engine map), `00ec43fb` (`cdecl`: object, 0, source type, target type, 0).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The RTTI type descriptor of `BGSCameraPath` (`.?AVBGSCameraPath@@`).
const TYPE_CAMERA_PATH: u32 = 0x0118_c268;
/// `00401000` (`cdecl`, one word): allocates a block.
const ALLOCATE: u32 = 0x0040_1000;
/// `BGSCameraPath::BGSCameraPath` (engine map), `0058a380`.
const CAMERA_PATH_CONSTRUCT: u32 = 0x0058_a380;
/// `"DefaultCameraPath"`.
const DEFAULT_PATH_NAME: u32 = 0x0103_2730;
/// `0061bc10` (`thiscall`, `RET 8`): inserts a form into a form array at an index.
const ARRAY_INSERT: u32 = 0x0061_bc10;
/// `NiFormArray::GetFormAt` (engine map), `004d6170`.
const ARRAY_FORM_AT: u32 = 0x004d_6170;
/// `00658930` (`thiscall`): the number of entries of the all-paths array.
const PATHS_COUNT: u32 = 0x0065_8930;
/// `0096ae90` (`thiscall`, `RET 8`): stores the word at an address into entry `i`.
const PATHS_SET: u32 = 0x0096_ae90;
/// `BGSCameraPath::InitParents` (engine map), `0058aef0`.
const CAMERA_PATH_INIT_PARENTS: u32 = 0x0058_aef0;

/// `__RTDynamicCast(form, 0, TESForm, BGSCameraPath, 0)`.
fn as_camera_path(e: &mut Engine, form: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![form, 0u32, TYPE_TES_FORM, TYPE_CAMERA_PATH, 0u32],
    )
    .u32()
}

// Typed from 0058b850
/// `BGSCameraPathManager::CreateDefaultPath` (Xbox PDB, matched by the engine map): without a
/// default path, the form 0x16 cast to a camera path becomes it; when there is none, a new
/// 0x38-byte path (`BGSCameraPath::BGSCameraPath`; null when the allocation fails) gets the form
/// ID 0x16 (virtual slot 0x128 with 1), the editor ID `"DefaultCameraPath"` (slot 0x134) and is
/// appended to the root array.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00eed64b`) are not translated.
pub fn bgs_camera_path_manager_create_default_path(e: &mut Engine, this: Ptr) {
    if e.mem.u32(DEFAULT_PATH) != 0 {
        return;
    }
    let form = e.call(LOOKUP_FORM, &args![0x16u32]).u32();
    let path = as_camera_path(e, form);
    e.mem.set_u32(DEFAULT_PATH, path);
    if e.mem.u32(DEFAULT_PATH) != 0 {
        return;
    }
    let block = e.call(ALLOCATE, &args![0x38u32]).u32();
    let path = if block == 0 {
        0
    } else {
        e.call(CAMERA_PATH_CONSTRUCT, &args![block]).u32()
    };
    e.mem.set_u32(DEFAULT_PATH, path);
    let path = e.mem.u32(DEFAULT_PATH);
    e.vcall(path, 0x128, &args![0x16u32, 1u32]);
    let path = e.mem.u32(DEFAULT_PATH);
    e.vcall(path, 0x134, &args![DEFAULT_PATH_NAME]);
    let path = e.mem.u32(DEFAULT_PATH);
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    e.call(ARRAY_INSERT, &args![this, count, path]);
}

// Typed from 0058b960
/// The default camera path (`011ca704`; no Xbox PDB name, no arguments).
pub fn fn_0058b960(e: &mut Engine) -> u32 {
    e.mem.u32(DEFAULT_PATH)
}

// Typed from 0058b970
/// Initializes every camera path of the array at +0x18 (no Xbox PDB name): a null entry or one
/// `004013e0` marks is cleared (`0096ae90` with a zero local); any other runs `InitItem`
/// (virtual slot 0x88) and `BGSCameraPath::InitParents` (`0058aef0`), and its entry is cleared
/// when that answers true. Then `00600bc0` on the array.
pub fn fn_0058b970(e: &mut Engine, this: Ptr) {
    let paths = this.addr() + 0x18;
    let count = e.call(PATHS_COUNT, &args![paths]).u32();
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, paths, i));
        let path = e.mem.u32(entry);
        let clear = if path == 0 || e.call(0x0040_13e0, &args![path]).bool() {
            true
        } else {
            e.vcall(path, 0x88, &args![]);
            e.call(CAMERA_PATH_INIT_PARENTS, &args![path]).bool()
        };
        if clear {
            e.with_stack(4, |e, zero| {
                e.mem.set_u32(zero.addr(), 0);
                e.call(PATHS_SET, &args![paths, i, zero]);
            });
        }
        i += 1;
    }
    e.call(0x0060_0bc0, &args![paths]);
}

// Typed from 0058ba40
/// `BGSCameraPathManager::DestroyRootPathArrayForms` (Xbox PDB, matched by the engine map):
/// deletes (virtual slot 0x10 with 1) every root entry that is a camera path and every non-null
/// entry of the array at +0x18, then `005e03d0` on that array, clears the default path and runs
/// `00863db0` on the root array.
pub fn bgs_camera_path_manager_destroy_root_path_array_forms(e: &mut Engine, this: Ptr) {
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let mut i = 0u32;
    while i < count {
        let form = e.call(ARRAY_FORM_AT, &args![this, i]).u32();
        let path = as_camera_path(e, form);
        if path != 0 {
            e.vcall(path, 0x10, &args![1u32]);
        }
        i += 1;
    }
    let paths = this.addr() + 0x18;
    let count = e.call(PATHS_COUNT, &args![paths]).u32();
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, paths, i));
        let path = e.mem.u32(entry);
        if path != 0 {
            e.vcall(path, 0x10, &args![1u32]);
        }
        i += 1;
    }
    e.call(0x005e_03d0, &args![paths]);
    e.mem.set_u32(DEFAULT_PATH, 0);
    e.call(0x0086_3db0, &args![this]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0058_b850,
            bgs_camera_path_manager_create_default_path(Ptr)
        ),
        entry!(0x0058_b960, fn_0058b960() -> u32),
        entry!(0x0058_b970, fn_0058b970(Ptr)),
        entry!(
            0x0058_ba40,
            bgs_camera_path_manager_destroy_root_path_array_forms(Ptr)
        ),
    ]
}
