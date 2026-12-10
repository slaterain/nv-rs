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

/// The arrow's other fields this part reads: the two saved flags, the record's collidee and
/// closest object, and the record's size.
const SHOOTER: u32 = 0xa4;
const ENCHANTMENT: u32 = 0xa8;
const POISON: u32 = 0xb0;
const NEEDS_FINISH_INIT_LOAD_GAME: u32 = 0xc0;
const COLLISION_TYPE: u32 = 0x00;
const COLLISION_COLLIDEE: u32 = 0x28;
const COLLISION_CLOSEST_OBJECT: u32 = 0x2c;

/// `004839c0` (the form with an id) and `__RTDynamicCast` with the descriptors of `TESForm`,
/// `Actor`, `EnchantmentItem`, `AlchemyItem` and `TESObjectREFR`.
const LOOKUP_FORM: u32 = 0x0048_39c0;
const FORM_TYPE: u32 = 0x0118_3028;
const ACTOR_TYPE: u32 = 0x0118_46d4;
const ENCHANTMENT_TYPE: u32 = 0x0118_3594;
const ALCHEMY_TYPE: u32 = 0x0118_30cc;
const REFERENCE_TYPE: u32 = 0x0118_41cc;

/// `MobileObject::InitLoadGame` (`00932490`) and `FinishInitLoadGame` (`00932520`).
const MOBILE_OBJECT_INIT_LOAD_GAME: u32 = 0x0093_2490;
const MOBILE_OBJECT_FINISH_INIT_LOAD_GAME: u32 = 0x0093_2520;
/// `MobileObject::GetCurrentProcessType` (`00931850`, native in [`super::mobile_object`]).
/// `008df040` (the save's version byte on the save/load game) and `0085f710`.
const SAVE_VERSION: u32 = 0x008d_f040;
const AFTER_FINISH: u32 = 0x0085_f710;
/// `0046a010` (a node setup) and `0043fcd0` (a reference's 3D).
const NODE_SETUP: u32 = 0x0046_a010;
const REFERENCE_3D: u32 = 0x0043_fcd0;
/// `004b66d0` and `004b6980`: a node's collision object count and object.
const COLLISION_OBJECT_COUNT: u32 = 0x004b_66d0;
const COLLISION_OBJECT: u32 = 0x004b_6980;
/// `004aae30` (a saved name lookup).
const LOOKUP_SAVED_NAME: u32 = 0x004a_ae30;
/// `005b5e40` (a message) and the message at `01085d9c`.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const MESSAGE_COUNT_CHANGED: u32 = 0x0108_5d9c;

/// The save's version byte (`008df040`).
fn save_version(e: &mut Engine) -> u32 {
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    u32::from(e.call(SAVE_VERSION, &args![save_load_game]).u8())
}

/// The form of `id` (`004839c0`) cast from `TESForm` to `target`.
fn resolve(e: &mut Engine, id: u32, target: u32) -> u32 {
    let form = e.call(LOOKUP_FORM, &args![id]).u32();
    e.call(RT_DYNAMIC_CAST, &args![form, 0u32, FORM_TYPE, target, 0u32])
        .u32()
}

// Typed from 008cf2c0
/// `InitLoadGame` of an arrow: the `MobileObject` part (`00932490`), then the loaded ids
/// resolved (`004839c0`, `__RTDynamicCast` from `TESForm`): the shooter to an `Actor`, the
/// enchantment to an `EnchantmentItem`, the poison to an `AlchemyItem` and, for a record of type
/// 0 or 1, the collidee to a `TESObjectREFR`. The arrow is moved out of and back into the
/// process lists at its process type (`RemoveReference`, `AddReference`).
pub fn init_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let at = this.addr();
    e.call(MOBILE_OBJECT_INIT_LOAD_GAME, &args![this, first, second]);
    for (field, target) in [
        (SHOOTER, ACTOR_TYPE),
        (ENCHANTMENT, ENCHANTMENT_TYPE),
        (POISON, ALCHEMY_TYPE),
    ] {
        let id = e.mem.u32(at + field);
        if id != 0 {
            let resolved = resolve(e, id, target);
            e.mem.set_u32(at + field, resolved);
        }
    }
    let record = e.mem.u32(at + COLLISION);
    if record != 0 {
        let kind = e.mem.u32(record + COLLISION_TYPE);
        if kind == 1 || kind == 0 {
            let id = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
            if id != 0 {
                let resolved = resolve(e, id, REFERENCE_TYPE);
                let record = e.mem.u32(at + COLLISION);
                e.mem.set_u32(record + COLLISION_COLLIDEE, resolved);
            }
        }
    }
    let kind = typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, this)
    );
    e.call(REMOVE_REFERENCE, &args![PROCESS_LISTS, this, kind]);
    let kind = typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, this)
    );
    e.call(
        ADD_REFERENCE,
        &args![PROCESS_LISTS, this, kind, 0u32, 0u32, 0u32],
    );
}

// Typed from 008cf440
/// `FinishInitLoadGame` of an arrow (`a`, `b`: the two words the base
/// `MobileObject::FinishInitLoadGame` takes). After `0046a010(0)`: without 3D, an arrow whose
/// collidee passes `00440da0` and `00440d80` is dropped (slot 0xC4 with 1, the closest object
/// cleared); otherwise the finish is left for later (`bNeedsFinishInitLoadGame`,
/// `iLoadGameFlags` = `a`). With 3D: the controller ([`super::run_008caa70::place_controller`]
/// with the shooter and 1.0), the base part (`00932520`), and for a record of type 0 or 1 the
/// closest object resolved: from version 0x20 the saved halves, when the collidee's collision
/// object count still equals the high half, pick the object (`004b6980`, its `0044ddc0`) unless
/// the word was -1, else the message `"AI: Collision object count has changed on object %s
/// %08"`; before 0x20 the saved name is looked up (`004aae30`) and freed. A record left without
/// one becomes type 3. Last `0085f710` on the save/load game.
pub fn finish_init_load_game(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let at = this.addr();
    e.call(NODE_SETUP, &args![this, 0u32]);
    e.call(REFERENCE_3D, &args![this]);
    if e.call(REFERENCE_3D, &args![this]).u32() == 0 {
        if e.mem.u32(at + COLLISION) != 0
            && e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE) != 0
        {
            let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
            if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, collidee)) {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, collidee)) {
                    e.vcall(at, 0xc4, &args![1u32]);
                    let record = e.mem.u32(at + COLLISION);
                    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
                    return;
                }
            }
        }
        e.mem.set_u8(at + NEEDS_FINISH_INIT_LOAD_GAME, 1);
        e.mem.set_u32(at + 0xc4, a);
        return;
    }
    let shooter = e.mem.u32(at + SHOOTER);
    typed_call!(
        FAMILY,
        0x008c_aea0,
        super::run_008caa70::place_controller(e, this, Ptr::new(shooter), 1.0)
    );
    e.call(MOBILE_OBJECT_FINISH_INIT_LOAD_GAME, &args![this, a, b]);
    if e.mem.u32(at + COLLISION) != 0 {
        let kind = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE);
        if kind == 1 || kind == 0 {
            if save_version(e) >= 0x20 {
                let actor = u32::from(e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE) == 0);
                let word = e
                    .mem
                    .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
                let high = word >> 16;
                let target = e.mem.u32(at + COLLISION);
                e.mem.set_u32(target + COLLISION_CLOSEST_OBJECT, 0);
                if e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE) != 0 {
                    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                    let node = e.call(REFERENCE_3D, &args![collidee]).u32();
                    let count = e
                        .call(COLLISION_OBJECT_COUNT, &args![node, actor, actor, 1u32])
                        .u16();
                    if high != u32::from(count) {
                        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                        let id =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, collidee));
                        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                        let name = e.vcall(collidee, 0x130, &[]).u32();
                        e.call(PRINT_MESSAGE, &args![MESSAGE_COUNT_CHANGED, name, id]);
                    } else if word != 0xffff_ffff {
                        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                        let node = e.call(REFERENCE_3D, &args![collidee]).u32();
                        let object = e
                            .call(COLLISION_OBJECT, &args![node, word, actor, actor, 1u32])
                            .u32();
                        if object != 0 {
                            let closest =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
                            let target = e.mem.u32(at + COLLISION);
                            e.mem.set_u32(target + COLLISION_CLOSEST_OBJECT, closest);
                        }
                    }
                }
            }
            if save_version(e) < 0x20 {
                let name = e
                    .mem
                    .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
                if e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE) != 0 {
                    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                    let node = e.call(REFERENCE_3D, &args![collidee]).u32();
                    let closest = e.call(LOOKUP_SAVED_NAME, &args![node, name]).u32();
                    let target = e.mem.u32(at + COLLISION);
                    e.mem.set_u32(target + COLLISION_CLOSEST_OBJECT, closest);
                } else {
                    let target = e.mem.u32(at + COLLISION);
                    e.mem.set_u32(target + COLLISION_CLOSEST_OBJECT, 0);
                }
                e.call(OPERATOR_DELETE, &args![name]);
            }
            if e.mem
                .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT)
                == 0
            {
                let target = e.mem.u32(at + COLLISION);
                e.mem.set_u32(target + COLLISION_TYPE, 3);
            }
        }
    }
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    e.call(AFTER_FINISH, &args![save_load_game, this]);
}

/// `TESSaveLoadGame::UseSaveGameBlocks` (`00862110`), the save buffer's position
/// (`00825c00`), the raw write/read (`008579b0`, `008579e0`), the form's save/load of data and
// numeric ids (`00484ce0`, `00484d00`, `00484d20`, `00484d40`) and the debug setting `011de4e8`
/// with `00408d60`.
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const SAVE_POSITION: u32 = 0x0082_5c00;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
const SAVE_DATA: u32 = 0x0048_4ce0;
const LOAD_DATA: u32 = 0x0048_4d00;
const SAVE_NUMERIC_ID: u32 = 0x0048_4d20;
const LOAD_NUMERIC_ID: u32 = 0x0048_4d40;
const SAVE_DEBUG_SETTING: u32 = 0x011d_e4e8;
const SETTING_ADDRESS: u32 = 0x0040_8d60;
/// `004fd3e0` / `004fd3c0` (the record of the form being saved / loaded) and `0040fbe0`
/// (`Error`).
const SAVING_FORM: u32 = 0x004f_d3e0;
const LOADING_FORM: u32 = 0x004f_d3c0;
const ERROR: u32 = 0x0040_fbe0;
/// The arrow projectile's source file name, as the save messages print it.
const SOURCE_FILE: u32 = 0x0108_5d58;
/// The block tag `'BLOK'`.
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// The collision record's constructor (`008cc6f0`) and its size, `MobileObject`'s save size and
/// save (`00931ff0`, `00932070`), its load (`009320e0`) and `00857bd0` (skip bytes in the save
/// buffer), `00403d30` (fill memory).
const COLLISION_CONSTRUCT: u32 = 0x008c_c6f0;
const COLLISION_SIZE: u32 = 0x54;
const MOBILE_OBJECT_SAVE_SIZE: u32 = 0x0093_1ff0;
const MOBILE_OBJECT_SAVE: u32 = 0x0093_2070;
const MOBILE_OBJECT_LOAD: u32 = 0x0093_20e0;
const SKIP_BYTES: u32 = 0x0085_7bd0;
const FILL_MEMORY: u32 = 0x0040_3d30;
/// `00a6df40` (a matrix as a quaternion) and `004f0180` (a quaternion as a matrix).
const MATRIX_QUATERNION: u32 = 0x00a6_df40;
const QUATERNION_MATRIX: u32 = 0x004f_0180;
/// `004b6810` (a node's collision object index) and `004a8b00` (an object's shape).
const COLLISION_OBJECT_INDEX: u32 = 0x004b_6810;
const OBJECT_SHAPE: u32 = 0x004a_8b00;

/// Whether the save code's debug byte (`00408d60` on `011de4e8`) is set.
fn save_debug(e: &mut Engine) -> bool {
    let setting = e.call(SETTING_ADDRESS, &args![SAVE_DEBUG_SETTING]).u32();
    e.mem.u8(setting) != 0
}

/// Whether the save uses blocks (`TESSaveLoadGame::UseSaveGameBlocks`).
fn uses_blocks(e: &mut Engine) -> bool {
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    e.call(USE_SAVE_GAME_BLOCKS, &args![save_load_game]).bool()
}

/// The record of the form being saved and the size the debug messages of the save functions
/// print: `Error(long, size, form id, name, flags, line, file)` with the form (`004839c0`, its
/// name from slot 0x130), else `Error(short, size, line, file)`.
fn report_save_size(e: &mut Engine, size: u32, line: u32, long: u32, short: u32) {
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    let record = e.call(SAVING_FORM, &args![save_load_game]).u32();
    if record == 0 {
        e.call(ERROR, &args![short, size, line, SOURCE_FILE]);
        return;
    }
    let id = e.mem.u32(record);
    let form = e.call(LOOKUP_FORM, &args![id]).u32();
    let flags = e.mem.u32(record + 5);
    let name = e.vcall(form, 0x130, &[]).u32();
    let id = e.mem.u32(record);
    e.call(
        ERROR,
        &args![long, size, id, name, flags, line, SOURCE_FILE],
    );
}

// Typed from 008ce3b0
/// `GetSaveSize` of an arrow (the exe's messages name it): the `MobileObject` size (`00931ff0`
/// with `flags`), 6 more with save blocks, 0x31 for the fields, and with a collision record 0x28
/// more, 0x10 for the rotation from version 0x50 and 8 for a record of type 0 or 1; one byte
/// each from versions 0x54 and 0x55. With the debug byte set the size is printed (`Error`, line
/// 0x87E).
pub fn get_save_size(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    let at = this.addr();
    let base = e.call(MOBILE_OBJECT_SAVE_SIZE, &args![this, flags]).u16();
    let mut size = base;
    if uses_blocks(e) {
        size = size.wrapping_add(4).wrapping_add(2);
    }
    // `eState`, five floats, `DeltaS`, three form ids, the record flag.
    size = size.wrapping_add(4 + 4 * 5 + 0xc + 4 * 3 + 1);
    if e.mem.u32(at + COLLISION) != 0 {
        size = size.wrapping_add(4 + 0xc * 3);
        if save_version(e) >= 0x50 {
            size = size.wrapping_add(0x10);
        }
        let kind = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE);
        if kind == 1 || kind == 0 {
            size = size.wrapping_add(4 + 2 + 2);
        }
    }
    if save_version(e) >= 0x54 {
        size = size.wrapping_add(1);
    }
    if save_version(e) >= 0x55 {
        size = size.wrapping_add(1);
    }
    if save_debug(e) {
        let printed = u32::from(size).wrapping_sub(u32::from(base));
        report_save_size(e, printed, 0x87e, 0x0101_2cb0, 0x0101_2c78);
    }
    size
}

/// `ArrowProjectile` fields the save writes: state, the five floats from +0x90 (fade, age,
/// speed, damage, water speed), DeltaS, shooter, enchantment, poison, the pending load byte and
/// the two saved flags; the record's point, normal, velocity, rotation, collidee and closest
/// object.
const STATE: u32 = 0x8c;
const DELTA: u32 = 0xb4;
const ADDED_TO_INVENTORY: u32 = 0xc1;
const BOW_IGNORES_WEAPONS_RESIST: u32 = 0xc2;
const COLLISION_POINT: u32 = 0x04;
const COLLISION_NORMAL: u32 = 0x10;
const COLLISION_VELOCITY: u32 = 0x1c;
const COLLISION_ROTATION: u32 = 0x30;
/// The identity rotation at `011a9448`.
const IDENTITY_ROTATION: u32 = 0x011a_9448;

// Typed from 008ce610
/// `SaveGame` of an arrow (the exe's messages name it): the `MobileObject` part (`00932070`
/// with `flags`), then (in a `'BLOK'` block with a 16-bit size when the save uses blocks)
/// `eState`, the five floats from +0x90, `DeltaS`, the ids of shooter, enchantment and poison,
/// whether there is a collision record and, with one, its type, point, normal and velocity, its
/// rotation as a quaternion (`00a6df40`) from version 0x50, and for types 0 and 1 the collidee's
/// id and the closest object as two 16-bit halves (the collision object counts
/// `004b66d0`/`004b6810` of the collidee's 3D, or the stored halves while a load is pending);
/// `bAddedToInventory` from version 0x54 and `bBowIgnoresWeaponsResist` from 0x55. The debug byte
/// prints the size (`Error`, line 0x8EA); a block over 0xFFFF bytes is reported (`005b5e40`).
pub fn save_game(e: &mut Engine, this: Ptr, flags: u32) {
    let at = this.addr();
    e.call(MOBILE_OBJECT_SAVE, &args![this, flags]);
    e.with_stack(0x28, |e, frame| {
        let block_size = frame.addr();
        let tag = block_size + 4;
        let id = block_size + 8;
        let flag = block_size + 0xc;
        let quaternion = block_size + 0x10;
        let halves = block_size + 0x20;
        e.mem.set_u16(block_size, 0);
        let mut block = 0u32;
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        let mut start = e.call(SAVE_POSITION, &args![save_load_game]).u32();
        if save_debug(e) {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            start = e.call(SAVE_POSITION, &args![save_load_game]).u32();
        }
        if uses_blocks(e) {
            e.mem.set_u32(tag, BLOCK_TAG);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SAVE_WRITE, &args![save_load_game, tag, 4u32]);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            block = e.call(SAVE_POSITION, &args![save_load_game]).u32();
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SAVE_WRITE, &args![save_load_game, block_size, 2u32]);
        }
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        e.call(SAVE_WRITE, &args![save_load_game, at + STATE, 4u32]);
        for offset in [0x90, 0x94, 0x98, 0x9c, 0xa0] {
            e.call(SAVE_DATA, &args![this, at + offset, 4u32]);
        }
        e.call(SAVE_DATA, &args![this, at + DELTA, 0xcu32]);
        for field in [SHOOTER, ENCHANTMENT, POISON] {
            e.mem.set_u32(id, 0);
            let form = e.mem.u32(at + field);
            if form != 0 {
                let saved = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.mem.set_u32(id, saved);
            }
            e.call(SAVE_NUMERIC_ID, &args![this, id, 4u32]);
        }
        let has_record = e.mem.u32(at + COLLISION) != 0;
        e.mem.set_u8(flag, u8::from(has_record));
        e.call(SAVE_DATA, &args![this, flag, 1u32]);
        if e.mem.u8(flag) != 0 {
            let record = e.mem.u32(at + COLLISION);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SAVE_WRITE, &args![save_load_game, record, 4u32]);
            for offset in [COLLISION_POINT, COLLISION_NORMAL, COLLISION_VELOCITY] {
                let record = e.mem.u32(at + COLLISION);
                e.call(SAVE_DATA, &args![this, record + offset, 0xcu32]);
            }
            if save_version(e) >= 0x50 {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
                let record = e.mem.u32(at + COLLISION);
                e.call(
                    MATRIX_QUATERNION,
                    &args![quaternion, record + COLLISION_ROTATION],
                );
                let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
                e.call(SAVE_WRITE, &args![save_load_game, quaternion, 0x10u32]);
            }
            let kind = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE);
            if kind == 1 || kind == 0 {
                save_collidee(e, this, id, halves);
            }
        }
        if save_version(e) >= 0x54 {
            e.call(SAVE_DATA, &args![this, at + ADDED_TO_INVENTORY, 1u32]);
        }
        if save_version(e) >= 0x55 {
            e.call(
                SAVE_DATA,
                &args![this, at + BOW_IGNORES_WEAPONS_RESIST, 1u32],
            );
        }
        if save_debug(e) {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            let now = e.call(SAVE_POSITION, &args![save_load_game]).u32();
            report_save_size(e, now.wrapping_sub(start), 0x8ea, 0x0101_53a0, 0x0101_536c);
        }
        if uses_blocks(e) {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            let now = e.call(SAVE_POSITION, &args![save_load_game]).u32();
            if now > block.wrapping_add(0xffff) {
                e.call(PRINT_MESSAGE, &args![0x0101_5318, SOURCE_FILE, 0x8ea]);
            }
            let size = now.wrapping_sub(block);
            e.mem.set_u16(block, u16::try_from(size & 0xffff).unwrap());
        }
    });
}

/// The type 0/1 part of [`save_game`]: the collidee's id and the closest object's two halves,
/// in the locals at `id` and `halves` (two words).
fn save_collidee(e: &mut Engine, this: Ptr, id: u32, halves: u32) {
    let at = this.addr();
    let record = |e: &Engine| e.mem.u32(at + COLLISION);
    e.mem.set_u32(id, 0);
    let collidee = e.mem.u32(record(e) + COLLISION_COLLIDEE);
    if collidee != 0 {
        let saved = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, collidee));
        e.mem.set_u32(id, saved);
    }
    e.call(SAVE_NUMERIC_ID, &args![this, id, 4u32]);
    let high = halves;
    let low = halves + 4;
    e.mem.set_u16(high, 0);
    e.mem.set_u16(low, 0xffff);
    if e.mem.u32(record(e) + COLLISION_COLLIDEE) != 0
        && e.mem.u32(record(e) + COLLISION_CLOSEST_OBJECT) != 0
    {
        if e.mem.u8(at + NEEDS_FINISH_INIT_LOAD_GAME) == 0 {
            let actor = u32::from(e.mem.u32(record(e) + COLLISION_TYPE) == 0);
            let collidee = e.mem.u32(record(e) + COLLISION_COLLIDEE);
            let node = e.call(REFERENCE_3D, &args![collidee]).u32();
            let count = e
                .call(COLLISION_OBJECT_COUNT, &args![node, actor, actor, 1u32])
                .u16();
            e.mem.set_u16(high, count);
            let closest = e.mem.u32(record(e) + COLLISION_CLOSEST_OBJECT);
            let object = e.call(OBJECT_SHAPE, &args![closest]).u32();
            let collidee = e.mem.u32(record(e) + COLLISION_COLLIDEE);
            let node = e.call(REFERENCE_3D, &args![collidee]).u32();
            let index = e
                .call(
                    COLLISION_OBJECT_INDEX,
                    &args![node, object, actor, actor, 1u32],
                )
                .u16();
            e.mem.set_u16(low, index);
        } else {
            let word = e.mem.u32(record(e) + COLLISION_CLOSEST_OBJECT);
            e.mem.set_u16(high, u16::try_from(word >> 16).unwrap());
            e.mem.set_u16(low, u16::try_from(word & 0xffff).unwrap());
        }
    }
    e.call(SAVE_DATA, &args![this, high, 2u32]);
    e.call(SAVE_DATA, &args![this, low, 2u32]);
}

/// A load message with the form being loaded: `005b5e40(long, file, line, form id, name,
/// version, flags)` with the form, else `005b5e40(short, file, line, version)`; `value` (when
/// given) goes after the format.
fn report_load(e: &mut Engine, value: Option<u32>, line: u32, long: u32, short: u32) {
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    let record = e.call(LOADING_FORM, &args![save_load_game]).u32();
    let mut words = vec![];
    if record == 0 {
        let version = save_version(e);
        words.push(short);
        words.extend(value);
        words.extend([SOURCE_FILE, line, version]);
    } else {
        let id = e.mem.u32(record);
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        let flags = e.mem.u32(record + 5);
        let version = u32::from(e.mem.u8(record + 9));
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        words.push(long);
        words.extend(value);
        words.extend([SOURCE_FILE, line, id, name, version, flags]);
    }
    e.call(PRINT_MESSAGE, &words);
}

// Typed from 008ceb50
/// `LoadGame` of an arrow, the reverse of [`save_game`]: the `MobileObject` part
/// (`009320e0`), the block header (a wrong tag is reported, line 0x8F5), the fields and ids
/// (stored unresolved), 8 bytes skipped (`00857bd0`) before version 0x20, the record flag (from
/// version 0x20; before it, states 1 and 2 have a record), and with a record a new one
/// (identity rotation) with type, point, normal, velocity, the rotation from its quaternion
/// (`004f0180`) from version 0x50, and for types 0 and 1 the collidee id and the closest
/// object (two 16-bit halves from version 0x20, the low one sign-extended; before it a length
/// byte and that many bytes of a zeroed `operator new` block, kept as the pointer). Versions
/// 0x54/0x55 add the two flags. A block whose end does not match the position is reported (line
/// 0x965).
pub fn load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let at = this.addr();
    e.call(MOBILE_OBJECT_LOAD, &args![this, first, second]);
    e.with_stack(0x60, |e, frame| {
        let block_size = frame.addr();
        let tag = block_size + 4;
        let id = block_size + 8;
        let flag = block_size + 0xc;
        let quaternion = block_size + 0x10;
        let matrix = block_size + 0x20;
        let halves = block_size + 0x44;
        let length = block_size + 0x58;
        e.mem.set_u16(block_size, 0);
        let mut block = 0u32;
        if uses_blocks(e) {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SAVE_READ, &args![save_load_game, tag, 4u32]);
            if e.mem.u32(tag) != BLOCK_TAG {
                report_load(e, None, 0x8f5, 0x0101_5718, 0x0101_56a8);
            }
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            block = e.call(SAVE_POSITION, &args![save_load_game]).u32();
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SAVE_READ, &args![save_load_game, block_size, 2u32]);
        }
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        e.call(SAVE_READ, &args![save_load_game, at + STATE, 4u32]);
        for offset in [0x90, 0x94, 0x98, 0x9c, 0xa0] {
            e.call(LOAD_DATA, &args![this, at + offset, 4u32]);
        }
        e.call(LOAD_DATA, &args![this, at + DELTA, 0xcu32]);
        for field in [SHOOTER, ENCHANTMENT, POISON] {
            e.call(LOAD_NUMERIC_ID, &args![this, id, 4u32]);
            let loaded = e.mem.u32(id);
            e.mem.set_u32(at + field, loaded);
        }
        if save_version(e) < 0x20 {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            e.call(SKIP_BYTES, &args![save_load_game, 8u32]);
        }
        e.mem.set_u8(flag, 0);
        if save_version(e) >= 0x20 {
            e.call(LOAD_DATA, &args![this, flag, 1u32]);
        }
        if save_version(e) < 0x20 {
            let state = e.mem.u32(at + STATE);
            e.mem.set_u8(flag, u8::from(state == 1 || state == 2));
        }
        if e.mem.u8(flag) != 0 {
            load_record(e, this, quaternion, matrix, halves, length);
        }
        if save_version(e) >= 0x54 {
            e.call(LOAD_DATA, &args![this, at + ADDED_TO_INVENTORY, 1u32]);
        }
        if save_version(e) >= 0x55 {
            e.call(
                LOAD_DATA,
                &args![this, at + BOW_IGNORES_WEAPONS_RESIST, 1u32],
            );
        }
        if uses_blocks(e) {
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            let now = e.call(SAVE_POSITION, &args![save_load_game]).u32();
            let end = u32::from(e.mem.u16(block_size)).wrapping_add(block);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            let record = e.call(LOADING_FORM, &args![save_load_game]).u32();
            if record != 0 {
                let form_id = e.mem.u32(record);
                let form = e.call(LOOKUP_FORM, &args![form_id]).u32();
                let message = if now > end {
                    Some((0x0101_5588, now.wrapping_sub(end)))
                } else if now < end {
                    Some((0x0101_5500, end.wrapping_sub(now)))
                } else {
                    None
                };
                if let Some((format, difference)) = message {
                    let flags = e.mem.u32(record + 5);
                    let version = u32::from(e.mem.u8(record + 9));
                    let name = e.vcall(form, 0x130, &[]).u32();
                    let form_id = e.mem.u32(record);
                    e.call(
                        PRINT_MESSAGE,
                        &[
                            format,
                            difference,
                            SOURCE_FILE,
                            0x965,
                            form_id,
                            name,
                            version,
                            flags,
                        ],
                    );
                }
            } else if now > end {
                let version = save_version(e);
                let difference = now.wrapping_sub(end);
                e.call(
                    PRINT_MESSAGE,
                    &[0x0101_54a0, difference, SOURCE_FILE, 0x965, version],
                );
            } else if now < end {
                let version = save_version(e);
                let difference = end.wrapping_sub(now);
                e.call(
                    PRINT_MESSAGE,
                    &[0x0101_5440, difference, SOURCE_FILE, 0x965, version],
                );
            }
        }
    });
}

/// The record part of [`load_game`].
fn load_record(e: &mut Engine, this: Ptr, quaternion: u32, matrix: u32, halves: u32, length: u32) {
    let at = this.addr();
    let record = |e: &Engine| e.mem.u32(at + COLLISION);
    let block = e.call(OPERATOR_NEW, &args![COLLISION_SIZE]).u32();
    let created = if block == 0 {
        0
    } else {
        e.call(COLLISION_CONSTRUCT, &args![block]).u32()
    };
    e.mem.set_u32(at + COLLISION, created);
    e.mem.set_u32(record(e) + COLLISION_CLOSEST_OBJECT, 0);
    e.mem.set_u32(record(e) + COLLISION_COLLIDEE, 0);
    for i in 0..9 {
        let word = e.mem.u32(IDENTITY_ROTATION + 4 * i);
        e.mem.set_u32(record(e) + COLLISION_ROTATION + 4 * i, word);
    }
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    let destination = record(e);
    e.call(SAVE_READ, &args![save_load_game, destination, 4u32]);
    for offset in [COLLISION_POINT, COLLISION_NORMAL, COLLISION_VELOCITY] {
        let destination = record(e) + offset;
        e.call(LOAD_DATA, &args![this, destination, 0xcu32]);
    }
    if save_version(e) >= 0x50 {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        e.call(SAVE_READ, &args![save_load_game, quaternion, 0x10u32]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let destination = record(e) + COLLISION_ROTATION;
        e.call(QUATERNION_MATRIX, &args![quaternion, destination]);
    }
    let kind = e.mem.u32(record(e) + COLLISION_TYPE);
    if kind != 1 && kind != 0 {
        return;
    }
    let collidee = halves + 0x10;
    e.call(LOAD_NUMERIC_ID, &args![this, collidee, 4u32]);
    let loaded = e.mem.u32(collidee);
    e.mem.set_u32(record(e) + COLLISION_COLLIDEE, loaded);
    if save_version(e) >= 0x20 {
        let high = halves;
        let low = halves + 4;
        e.call(LOAD_DATA, &args![this, high, 2u32]);
        e.call(LOAD_DATA, &args![this, low, 2u32]);
        let value =
            (u32::from(e.mem.u16(high)) << 16).wrapping_add(e.mem.u16(low) as i16 as i32 as u32);
        e.mem.set_u32(record(e) + COLLISION_CLOSEST_OBJECT, value);
    }
    if save_version(e) < 0x20 {
        e.call(LOAD_DATA, &args![this, length, 1u32]);
        let size = u32::from(e.mem.u8(length)) + 1;
        let name = e.call(OPERATOR_NEW, &args![size]).u32();
        e.call(FILL_MEMORY, &args![name, 0u32, size]);
        let count = u32::from(e.mem.u8(length));
        e.call(LOAD_DATA, &args![this, name, count]);
        e.mem.set_u32(record(e) + COLLISION_CLOSEST_OBJECT, name);
    }
}
