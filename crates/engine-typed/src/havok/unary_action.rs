//! `bhkUnaryAction`: the destructor, the binary stream functions, the cinfo fill, the copy of
//! its members (the target looked up in the cloning process's map), the equality test, the
//! entity processing (with its warning), the add to the world, and the viewer strings.
//! A `bhkUnaryAction` is a `bhkAction`: its Havok action is at `+8` and keeps its target entity
//! at `+0x18`; the construction info (slot `0xB4`) keeps the target at `+4`.
//! Runs on the main and AI threads; no floats of its own.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `bhkAction` methods: destructor body (`ECX`), `CopyCinfo` `(cinfo)` (`00c879e0`) and
/// `GetViewerStrings` `(list)`.
const ACTION_DESTRUCT: u32 = 0x00c8_7970;
const ACTION_COPY_CINFO: u32 = 0x00c8_79e0;
const ACTION_GET_VIEWER_STRINGS: u32 = 0x00c8_7be0;
/// `bhkSerializable` methods: `Kill`, `CopyMembers` `(source, process)`, `LoadBinary`,
/// `LinkObject`, `SaveBinary`.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
/// `NiStream` methods (`this` is the stream): `00a645b0` (unnamed, no arguments, result unused
/// by `LoadBinary`) and `GetObjectFromLinkID` (`00a63430`).
const STREAM_UNNAMED_READ: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// The map lookup `CopyMembers` finds the copy of the target with (`00a53c30`, `ECX` = the
/// map, `(key, out)` with the found value stored at `out`; answers whether it was found).
const MAP_LOOKUP: u32 = 0x00a5_3c30;
/// The jump thunk at `00ba87d0` (to `00a5d470`) `IsEqual` starts with: `(this, other)`.
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
/// `bhkWorld::Add_ov3` (Xbox PDB, `00c6b3c0`, `ECX` = the world, one word).
const WORLD_ADD: u32 = 0x00c6_b3c0;
/// `hkOstream` (Xbox PDB name of `00cc0500`: `ECX` = the stream object, `(buffer, size,
/// flag)`), its append-text method (`00cc01c0`, one word) and destructor (`00cc00e0`), and
/// the global error handler object at `01268360` whose virtual slot `0xC` takes `(1, id,
/// text, file, line)`.
const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
const OSTREAM_APPEND: u32 = 0x00cc_01c0;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
const ERROR_HANDLER: u32 = 0x0126_8360;
/// The message text, the source file name and the error id of the warning `ProcessEntity` logs
/// (the line is 200).
const WARNING_TEXT: u32 = 0x010c_5aa0;
const WARNING_FILE: u32 = 0x010c_5a5c;
const WARNING_ID: u32 = 0x234f_24fc;
/// `NiGetViewerString` for a string (`00a7d5e0`, cdecl `(name, text)`) and for a float-like
/// word (`00a7d330`, cdecl `(text)`); `sprintf_s` (`00406d00`, cdecl).
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const VIEWER_STRING: u32 = 0x00a7_d330;
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// The vtable of `bhkUnaryAction` and its live-object count.
const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
/// The global holding the text `GetViewerStrings` starts with (read as a word), the format
/// of the target address and the name of its viewer string.
const CLASS_TEXT: u32 = 0x0126_811c;
const POINTER_FORMAT: u32 = 0x010c_54b0;
const TARGET_NAME: u32 = 0x010c_5ae8;

/// The construction info of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// The Havok action's target entity: `this`, its Havok action (`+8`), that action's `+0x18`;
/// 0 when `this` or the Havok action is missing.
fn target_entity(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let action = e.mem.u32(this.addr() + 8);
    if action == 0 {
        return 0;
    }
    e.mem.u32(action + 0x18)
}

// Typed from 00c86720
/// `bhkUnaryAction::~bhkUnaryAction` (Xbox PDB): sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `01268118` and runs the
/// `bhkAction` destructor body (`00c87970`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_UNARY_ACTION);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_UNARY_ACTION);
    e.set_global(COUNT_UNARY_ACTION, count.wrapping_sub(1));
    e.call(ACTION_DESTRUCT, &args![this]);
}

// Typed from 00c86790
/// `bhkUnaryAction::LoadBinary` (Xbox PDB): calls the stream's unnamed method `00a645b0`
/// (result unused), runs `bhkSerializable::LoadBinary`, takes the cinfo and clears its `+4`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_UNNAMED_READ, &args![stream]);
    e.call(SERIALIZABLE_LOAD_BINARY, &args![this, stream]);
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
}

// Typed from 00c867d0
/// Fills the construction info (unnamed in the engine map), `(this, cinfo)`: `bhkAction`'s
/// `00c879e0` with the cinfo, then the Havok action's target entity (0 without a Havok
/// action) into the cinfo's `+4`.
pub fn fill_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    e.call(ACTION_COPY_CINFO, &args![this, cinfo]);
    let entity = target_entity(e, this);
    e.mem.set_u32(cinfo + 4, entity);
}

// Typed from 00c86800
/// `bhkUnaryAction::CopyMembers` (Xbox PDB), `(this, source, process)`: takes the cinfo
/// (virtual slot `0xB4`) and its target entity's `bhk` object (`+0xC` of the entity at the
/// cinfo's `+4`, 0 without one), clears the cinfo's `+4`, and when there is such an object
/// looks it up in the map at the first word of `process` (`00a53c30`, with an out word that
/// holds `process` until the lookup writes it); when found, the found object's Havok object
/// (`+8`, 0 when the found object is null) becomes the cinfo's target. Then
/// `bhkSerializable::CopyMembers` with `(source, process)`.
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let entity = e.mem.u32(cinfo + 4);
    let object = if entity != 0 {
        e.mem.u32(entity + 0xc)
    } else {
        0
    };
    e.mem.set_u32(cinfo + 4, 0);
    if object != 0 {
        let map = e.mem.u32(process);
        let found = e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), process);
            let hit = e.call(MAP_LOOKUP, &args![map, object, out]).bool();
            (hit, e.mem.u32(out.addr()))
        });
        if found.0 {
            let target = if found.1 != 0 {
                e.mem.u32(found.1 + 8)
            } else {
                0
            };
            e.mem.set_u32(cinfo + 4, target);
        }
    }
    e.call(SERIALIZABLE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00c86870
/// `bhkUnaryAction::LinkObject` (Xbox PDB): takes the cinfo, the next linked object of the
/// stream (`00a63430`) and, when there is one, stores its Havok object (`+8`) at the cinfo's
/// `+4` (the cinfo keeps its value otherwise); then `bhkSerializable::LinkObject`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    if linked != 0 {
        let object = e.mem.u32(linked + 8);
        e.mem.set_u32(cinfo + 4, object);
    }
    e.call(SERIALIZABLE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c868b0
/// `bhkUnaryAction::SaveBinary` (Xbox PDB): hands the target entity's `bhk` object (`+0xC` of
/// the Havok action's target, 0 without one) to the stream's virtual slot `0x30`, then runs
/// `bhkSerializable::SaveBinary`.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let entity = target_entity(e, this);
    let object = if entity != 0 {
        e.mem.u32(entity + 0xc)
    } else {
        0
    };
    e.vcall(stream, 0x30, &args![object]);
    e.call(SERIALIZABLE_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00c868f0
/// `bhkUnaryAction::IsEqual` (Xbox PDB): false when the base comparison (`00ba87d0`) says no;
/// otherwise whether the two actions' target entities (the Havok action's `+0x18`, 0 when
/// the action or its Havok action is missing) are the same.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    target_entity(e, this) == target_entity(e, other)
}

// Typed from 00c86940
/// `bhkUnaryAction::ProcessEntity` (Xbox PDB), `(this, world)`: in the Havok allocation
/// scope, when the Havok action has a target entity with a `bhk` object `target` (the
/// entity's `+0xC`) whose virtual slot `0x94` answers 0 and the world's `+0x18` is 0: calls
/// `target`'s virtual slot `0x9c` with the world, and, when `target`'s flag byte `+0x10` has
/// neither bit 4 nor bit 5, logs a warning and calls `target`'s virtual slot `0xC8` with the
/// world. The warning is written to an `hkOstream` (`00cc0500`) of 0x200 bytes on the stack and
/// handed to the error handler object at `01268360` (virtual slot `0xC`).
pub fn process_entity(e: &mut Engine, this: Ptr, world: u32) {
    let saved = enter_scope(e);
    let entity = target_entity(e, this);
    if entity != 0 {
        let target = e.mem.u32(entity + 0xc);
        if target != 0 {
            let answer = e.vcall(target, 0x94, &args![]).u32();
            if answer == 0 && e.mem.u32(world + 0x18) == 0 {
                e.vcall(target, 0x9c, &args![world]);
                if e.mem.u8(target + 0x10) & 0x30 == 0 {
                    e.with_stack(0x210, |e, memory| {
                        let stream = memory.addr();
                        let buffer = stream + 0x10;
                        e.call(OSTREAM_CONSTRUCT, &args![stream, buffer, 0x200u32, 1u32]);
                        e.call(OSTREAM_APPEND, &args![stream, WARNING_TEXT]);
                        let handler = e.global::<u32>(ERROR_HANDLER);
                        e.vcall(
                            handler,
                            0xc,
                            &args![1u32, WARNING_ID, buffer, WARNING_FILE, 200u32],
                        );
                        e.call(OSTREAM_DESTRUCT, &args![stream]);
                    });
                    e.vcall(target, 0xc8, &args![world]);
                }
            }
        }
    }
    leave_scope(e, saved);
}

// Typed from 00c86ab0
/// `bhkUnaryAction::Add` (Xbox PDB), `(this, world)` (a `bhkWorld`, from the callee
/// `00c6b3c0`): in the Havok allocation scope, when `this` has a Havok action (`+8`): with no
/// world calls virtual slot `0xA0` and answers false; otherwise, unless virtual slot `0x94`
/// already answers the world's `+8`, calls virtual slot `0xA0`, [`process_entity`] with the
/// world and the world's `Add_ov3` (`00c6b3c0`) with the Havok action, and answers true.
pub fn add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let saved = enter_scope(e);
    let action = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let mut added = false;
    if action != 0 {
        if world.is_null() {
            e.vcall(this.addr(), 0xa0, &args![]);
        } else {
            let current = e.vcall(this.addr(), 0x94, &args![]).u32();
            if current != e.mem.u32(world.addr() + 8) {
                e.vcall(this.addr(), 0xa0, &args![]);
                process_entity(e, this, world.addr());
                e.call(WORLD_ADD, &args![world, action]);
                added = true;
            }
        }
    }
    leave_scope(e, saved);
    added
}

// Typed from 00c86b80
/// `bhkUnaryAction::GetViewerStrings` (Xbox PDB): in the Havok allocation scope runs
/// `bhkAction::GetViewerStrings` (`00c87be0`), appends the viewer string of the text in the
/// global at `0126811c`, then the target entity's address (0 without one) formatted by
/// `sprintf_s` with the format at `010c54b0` into a 0x20-byte buffer, as a viewer string
/// under the name at `010c5ae8`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    e.call(ACTION_GET_VIEWER_STRINGS, &args![this, list]);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    let entity = target_entity(e, this);
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x20u32, POINTER_FORMAT, entity]);
        e.call(VIEWER_STRING_TEXT, &args![TARGET_NAME, buffer])
            .u32()
    });
    add_viewer_string(e, list, text);
    leave_scope(e, saved);
}
