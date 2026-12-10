//! `fallout/ai/run_008ce180` (the Xbox PDB's source unit), part 1: two one-load readers of
//! `ArrowProjectile` - the word at +0x8C and the `bAddedToInventory` byte at +0xC1. Runs on main
//! and on the AI threads like the rest of the family; neither reads a float.

use engine_core::ptr::Ptr;
use engine_core::Engine;

// Typed from 008ce390
/// The word at +0x8C (the arrow's state).
pub fn word_at_8c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x8c)
}

// Typed from 008ce370
/// `bAddedToInventory` (the byte at +0xC1).
pub fn added_to_inventory(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xc1)
}

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::{args, typed_call};

/// `ArrowProjectile` fields (PC offsets): process and collision record.
const PROCESS: u32 = 0x68;
const COLLISION: u32 = 0x88;

/// `ProcessLists` (`011e0e80`) and the save/load game object (`011de45c`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// `ProcessLists::RemoveReference` (`0096d470`) and `AddReference` (`0096d450`).
const REMOVE_REFERENCE: u32 = 0x0096_d470;
const ADD_REFERENCE: u32 = 0x0096_d450;

/// `operator new` / `operator delete`.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The process list object (`00717e50`), its length (`005be5c0`) and its reference at an index
/// (`00968670`).
const PROCESS_LIST_OBJECT: u32 = 0x0071_7e50;
const LIST_LENGTH: u32 = 0x005b_e5c0;
const LIST_AT: u32 = 0x0096_8670;
/// `__RTDynamicCast` and the descriptors of `MobileObject` and `ArrowProjectile`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const MOBILE_OBJECT_TYPE: u32 = 0x0118_4920;
const ARROW_PROJECTILE_TYPE: u32 = 0x011a_28e0;
/// `0085f810`: the reference an object is attached to.
const ATTACHED_REFERENCE: u32 = 0x0085_f810;

/// `MobileObject::Revert` (`00932750`) and the save/load game's test (`0055f5b0`).
const MOBILE_OBJECT_REVERT: u32 = 0x0093_2750;
const REVERT_TEST: u32 = 0x0055_f5b0;
/// `HighProcess::HighProcess` (`008d7510`) and the middle-high process constructor
/// (`00913fe0`).
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
const MIDDLE_HIGH_PROCESS_CONSTRUCT: u32 = 0x0091_3fe0;

/// `MobileObject::Load3D` (`009335b0`), the fixed string builder `00438170`/`004381b0` and the
/// node name setter `00a5b950`; `"Arrow"` at `0102031c`.
const LOAD_3D: u32 = 0x0093_35b0;
const STRING_BUILD: u32 = 0x0043_8170;
const STRING_FREE: u32 = 0x0043_81b0;
const SET_NODE_NAME: u32 = 0x00a5_b950;
const ARROW_NAME: u32 = 0x0102_031c;

// Typed from 008ce180
/// Removes up to `count` arrows of the item `item` attached to `reference` (`0085f810`) from
/// the process lists (`011e0e80`'s list object, `00717e50`): those with `bAddedToInventory` set
/// ([`added_to_inventory`]) only when `added_only`. In list 0 (from index 0) each is deleted
/// (slot 0x10 with 1) when `delete` is set, else made to drop (`008cc6d0(3)`); in list 1 the
/// loop starts at the list's end index (`005be5c0(1)`) and runs while below it, so it does
/// nothing unless that index changes between the calls.
pub fn remove_arrows(
    e: &mut Engine,
    item: u32,
    count: i32,
    reference: u32,
    delete: bool,
    added_only: bool,
) {
    let mut removed = 0i32;
    let list = e.call(PROCESS_LIST_OBJECT, &args![PROCESS_LISTS]).u32();
    let mut index = 0u32;
    while removed < count && index < e.call(LIST_LENGTH, &args![list, 0u32]).u32() {
        if let Some(arrow) = matching_arrow(e, list, index, item, reference, added_only) {
            if delete {
                // The cast result is never null here; the exe still tests it.
                if arrow != 0 {
                    e.vcall(arrow, 0x10, &args![1u32]);
                }
            } else {
                typed_call!(
                    FAMILY,
                    0x008c_c6d0,
                    super::run_008caa70::set_word_8c(e, Ptr::new(arrow), 3)
                );
            }
            removed += 1;
        }
        index += 1;
    }
    let mut index = e.call(LIST_LENGTH, &args![list, 1u32]).u32();
    while removed < count && index < e.call(LIST_LENGTH, &args![list, 1u32]).u32() {
        if let Some(arrow) = matching_arrow(e, list, index, item, reference, added_only) {
            if arrow != 0 {
                e.vcall(arrow, 0x10, &args![1u32]);
            }
            removed += 1;
        }
        index += 1;
    }
}

/// The reference at `index` of the list object (`00968670`) when it is an `ArrowProjectile`
/// (`__RTDynamicCast` from `MobileObject`) attached to `reference` (`0085f810`) whose item
/// (`007af430`) is `item` and, with `added_only`, whose `bAddedToInventory` is set.
fn matching_arrow(
    e: &mut Engine,
    list: u32,
    index: u32,
    item: u32,
    reference: u32,
    added_only: bool,
) -> Option<u32> {
    let object = e.call(LIST_AT, &args![list, index]).u32();
    let arrow = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                object,
                0u32,
                MOBILE_OBJECT_TYPE,
                ARROW_PROJECTILE_TYPE,
                0u32
            ],
        )
        .u32();
    if arrow == 0
        || e.call(ATTACHED_REFERENCE, &args![arrow]).u32() != reference
        || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, arrow)) != item
    {
        return None;
    }
    if added_only && typed_call!(FAMILY, 0x008c_e370, added_to_inventory(e, Ptr::new(arrow))) == 0 {
        return None;
    }
    Some(arrow)
}

// Typed from 008cf740
/// The `MobileObject` part of a revert (`00932750` with `flags`); when the save/load game's
/// test (`0055f5b0`) holds, the collision record is freed and cleared.
pub fn revert(e: &mut Engine, this: Ptr, flags: u32) {
    let at = this.addr();
    e.call(MOBILE_OBJECT_REVERT, &args![this, flags]);
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(REVERT_TEST, &args![save_load_game]).bool() {
        let record = e.mem.u32(at + COLLISION);
        if record != 0 {
            e.call(OPERATOR_DELETE, &args![record]);
        }
        e.mem.set_u32(at + COLLISION, 0);
    }
}

/// The level moves of [`move_to_high`] and [`move_to_middle_high`]: unless the arrow already
/// has a process at `level`, it leaves the process lists at its current level, gets a new
/// process of `size` bytes (`constructor`) that copies the old one (slot 0x4), the old one is
/// deleted (slot 0 with 1), the arrow joins the lists at `level` (`AddReference`), slot 0x1FC
/// with 0 runs and the new process's slot 0x48. Returns true.
fn move_to_process(e: &mut Engine, this: Ptr, level: u32, size: u32, constructor: u32) -> bool {
    let at = this.addr();
    let process = e.mem.u32(at + PROCESS);
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == level
    {
        return true;
    }
    let process = e.mem.u32(at + PROCESS);
    let current = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    e.call(REMOVE_REFERENCE, &args![PROCESS_LISTS, this, current]);
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    let created = if block == 0 {
        0
    } else {
        e.call(constructor, &args![block]).u32()
    };
    let old = e.mem.u32(at + PROCESS);
    e.vcall(created, 0x4, &args![old]);
    let old = e.mem.u32(at + PROCESS);
    if old != 0 {
        e.vcall(old, 0x0, &args![1u32]);
    }
    e.mem.set_u32(at + PROCESS, created);
    e.call(
        ADD_REFERENCE,
        &args![PROCESS_LISTS, this, level, 0u32, 0u32, 0u32],
    );
    e.vcall(at, 0x1fc, &args![0u32]);
    let process = e.mem.u32(at + PROCESS);
    e.vcall(process, 0x48, &[]);
    true
}

// Typed from 008cf7a0
/// Moves the arrow to high processing: a new `HighProcess` (0x46C bytes,
/// `HighProcess::HighProcess` `008d7510`) at level 0 (see [`move_to_process`]). Returns true.
pub fn move_to_high(e: &mut Engine, this: Ptr) -> bool {
    move_to_process(e, this, 0, 0x46c, HIGH_PROCESS_CONSTRUCT)
}

// Typed from 008cf8f0
/// Moves the arrow to middle-high processing: a new process of 0x25C bytes (`00913fe0`) at
/// level 1 (see [`move_to_process`]). Returns true.
pub fn move_to_middle_high(e: &mut Engine, this: Ptr) -> bool {
    move_to_process(e, this, 1, 0x25c, MIDDLE_HIGH_PROCESS_CONSTRUCT)
}

// Typed from 008cfa40
/// `Load3D` of an arrow: `MobileObject::Load3D` (`009335b0` with the low byte of `flag`); a
/// loaded node is named `"Arrow"` (`0102031c`, through the fixed string `00438170` ...
/// `004381b0` and `00a5b950`). Returns the node.
pub fn load_3d(e: &mut Engine, this: Ptr, flag: u32) -> u32 {
    let node = e.call(LOAD_3D, &args![this, flag & 0xff]).u32();
    if node != 0 {
        e.with_stack(4, |e, name| {
            let string = e.call(STRING_BUILD, &args![name, ARROW_NAME]).u32();
            e.call(SET_NODE_NAME, &args![node, string]);
            e.call(STRING_FREE, &args![name]);
        });
    }
    node
}
