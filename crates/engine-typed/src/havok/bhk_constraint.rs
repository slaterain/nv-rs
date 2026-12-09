//! `bhkConstraint`, its Cinfo and the constraint motors: the serializable constraint's
//! destructor, binary load and save, equality, copy members and Cinfo, link, streamable
//! registration, viewer strings, entity and world getters, add and remove; the Cinfo's data
//! setter, clone, binary load and save and viewer strings; the two entity setters; `SethkObject`,
//! `Init` and `ProcessEntityB`; and the motor loader and saver.
//!
//! **Threads.** Constraints are built, streamed and solved on the thread that owns the world and
//! on the Havok threads: [`Threads::Both`] as the family. **Floats.** The one float this unit
//! reads (the clone process's value at `+0x10`, compared with 1.0) is a 32-bit load compared
//! exactly: both values are exactly representable, so the x87's 24-bit and 53-bit precisions
//! answer the comparison alike and it stays a plain `f32`.

use engine_core::ptr::Ptr;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator whose slot `+4`
/// allocates `(size)`.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `hkReferencedObject::addReference` (`00c90510`) and `removeReference` (`00c905b0`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `bhkSerializable` base methods this unit's overrides call.
const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
/// `bhkRefObject::SethkObject` (`00c87c50`) and `bhkRefObject::Link` (`00c87c90`).
const REF_OBJECT_SET_HK_OBJECT: u32 = 0x00c8_7c50;
const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
/// `NiObject::IsEqual` (`00ba87d0`, a jump to `00a5d470`) and `NiObject::RegisterStreamables`
/// (`00a81fe0`).
const NI_OBJECT_IS_EQUAL: u32 = 0x00ba_87d0;
const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
/// `NiStream` helpers: `00a63430` answers the next linked object, `00a63460` is called first by
/// `LinkObject`, `00a64670` reads the link ids.
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_BEFORE_LINKS: u32 = 0x00a6_3460;
const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
/// The cloning process's map lookup `(key, &value)` (`00a53c30`, answers whether found).
const MAP_LOOKUP: u32 = 0x00a5_3c30;
/// `hkpConstraintInstance` constructor (`00cf3ea0`, four stack words).
const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;
/// `bhkWorld::Add_ov2` (`00c6b320`) and `bhkWorld::Remove_ov3` (`00c68d50`), one stack word.
const WORLD_ADD: u32 = 0x00c6_b320;
const WORLD_REMOVE: u32 = 0x00c6_8d50;
/// `00a29680`, called twice around a read of a field of `ESI->+8` by `ProcessEntityB`.
const PROCESS_ENTITY_GUARD: u32 = 0x00a2_9680;
/// `hkOstream::hkOstream` (`00cc0500`, `(buffer, size, flag)`), its `operator<<(const char*)`
/// (`00cc01c0`) and its destructor (`00cc00e0`).
const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
/// The global with the report sink whose slot `0xC` takes `(1, 0x234f24fc, text, file, line)`.
const REPORT_SINK: u32 = 0x0126_8360;
/// Motor classes read and written by the Cinfo: constructors, loaders and savers by motor type
/// 1, 2 and 3.
const MOTOR1_CONSTRUCT: u32 = 0x00cf_4190;
const MOTOR1_LOAD: u32 = 0x00cf_41c0;
const MOTOR1_SAVE: u32 = 0x00cf_4260;
const MOTOR2_CONSTRUCT: u32 = 0x00cf_43b0;
const MOTOR2_LOAD: u32 = 0x00cf_4400;
const MOTOR2_SAVE: u32 = 0x00cf_4490;
const MOTOR3_CONSTRUCT: u32 = 0x00cf_45d0;
const MOTOR3_LOAD: u32 = 0x00cf_4600;
const MOTOR3_SAVE: u32 = 0x00cf_4670;
/// `00cf4790`, the type-name text of a constraint data type (cdecl, one argument).
const CONSTRAINT_TYPE_NAME: u32 = 0x00cf_4790;
/// `NiGetViewerString` overloads (cdecl): `00a7d4d0` `(name, integer)`, `00a7d5e0`
/// `(name, text)`; both answer the new text.
const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
/// `sprintf_s` (`00406d00`, cdecl `(buffer, size, format, ...)`).
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// The `NiTArray` growth (`0096ad30`, one stack word) and store (`0096ae90`,
/// `(index, &value)`) the viewer-string list uses.
const ARRAY_GROW: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The count of live `bhkConstraint` objects (decremented by the destructor).
const CONSTRAINT_COUNT: u32 = 0x0126_8188;
/// The vtable of `bhkConstraint` (RTTI-confirmed: `.?AVbhkConstraint@@`).
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;

layout! {
    /// `bhkConstraint` (Xbox PDB), 0x10 bytes there.
    pub struct BhkConstraint: 0x10 {
        /// `phkObject` (Xbox PDB): the Havok constraint instance.
        0x08 phkObject: Ptr,
    }

    /// `hkConstraintCinfo` (Xbox PDB), offsets confirmed against the PC code.
    pub struct HkConstraintCinfo: 0x14 {
        /// `pData` (Xbox PDB): `hkpConstraintData*`.
        0x04 pData: Ptr,
        /// `ePriority` (Xbox PDB).
        0x08 ePriority: u32,
        /// `pEntityA` (Xbox PDB): `hkpEntity*`.
        0x0C pEntityA: Ptr,
        /// `pEntityB` (Xbox PDB): `hkpEntity*`.
        0x10 pEntityB: Ptr,
    }
}

/// Raises the per-thread allocation word to 0x10 and answers the old value.
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}

/// Puts the per-thread allocation word back.
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

/// Allocates `size` bytes from the Havok allocator (the memory router's allocator, virtual slot
/// `+4`) and stores the size as the block's 16-bit word at `+4`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the size's low 16 bits.
fn allocate_havok(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block + 4, size as u16);
    block
}

/// A transfer through a stream's reader or writer object: the cdecl function pointer in the
/// object's `slot` (`+8` reads, `+0xC` writes) is called as `(object, buffer, size, &size, 1)`,
/// and its result is added to the object's byte count at `+4`.
fn stream_transfer(e: &mut Engine, object: u32, slot: u32, buffer: u32, size: u32) {
    let function = e.mem.u32(object + slot);
    let done = e.with_stack(4, |e, size_word| {
        e.mem.set_u32(size_word.addr(), size);
        e.call(function, &args![object, buffer, size, size_word, 1u32])
            .u32()
    });
    let count = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, count.wrapping_add(done));
}

/// The Cinfo of a constraint: slot `0xB4` of the constraint answers a pointer 4 bytes into it,
/// or 0 (the code then keeps the null).
fn cinfo_of(e: &mut Engine, this: Ptr) -> Ptr<HkConstraintCinfo> {
    let inner = e
        .with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32();
    if inner == 0 {
        Ptr::NULL
    } else {
        Ptr::new(inner.wrapping_sub(4))
    }
}

/// Appends `text` (an address) to the viewer-string list the way the code does: when the list's
/// count (`+0xA`) has reached its capacity (`+8`) it grows by the grow-by (`+0xE`) plus the
/// count (`0096ad30`), then stores at the count's index (`0096ae90`).
fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    let index = u32::from(e.mem.u16(list + 0xa));
    let capacity = u32::from(e.mem.u16(list + 8));
    if index >= capacity {
        let grow_by = u32::from(e.mem.u16(list + 0xe));
        e.call(ARRAY_GROW, &args![list, grow_by + index]);
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        e.call(ARRAY_SET_AT, &args![list, index, value]);
    });
}

/// The report `ProcessEntityB` writes: an `hkOstream` over a 0x200-byte buffer holding the text
/// at `010c5e30`, sent to the sink at `01268360` (slot `0xC`) with the file name at `010c5df0`
/// and line 0x2ED, then destroyed.
fn write_error_report(e: &mut Engine) {
    e.with_stack(0x210, |e, block| {
        let stream = block.addr();
        let buffer = stream + 0xc;
        e.call(OSTREAM_CONSTRUCT, &args![stream, buffer, 0x200u32, 1u32]);
        e.call(OSTREAM_WRITE_TEXT, &args![stream, 0x010c_5e30u32]);
        let sink = e.global::<u32>(REPORT_SINK);
        e.vcall(
            sink,
            0xc,
            &args![1u32, 0x234f_24fcu32, buffer, 0x010c_5df0u32, 0x2edu32],
        );
        e.call(OSTREAM_DESTRUCT, &args![stream]);
    });
}

/// `bhkCharacterProxy::UnMarkRead` (map name, taken from a vtable; the body is only this jump).
/// A tail jump: `jmp [vtable + 0x94]` with `ECX` still `this`, so the caller's own stack words
/// reach the virtual function unchanged and its result is returned.
pub fn fn_00c89720(e: &mut Engine, this: Ptr, forwarded: &[u32]) -> engine_core::Ret {
    e.vcall(this.addr(), 0x94, forwarded)
}

// Typed from 00c89720
/// Uniform form of [`fn_00c89720`]: `this`, then the forwarded words.
pub fn unmark_read_entry(e: &mut Engine, words: &[u32]) -> engine_core::Ret {
    fn_00c89720(e, Ptr::new(words[0]), &words[1..])
}

// Typed from 00c89640
/// `bhkConstraint::~bhkConstraint` (Xbox PDB): sets the `bhkConstraint` vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `01268188` and runs the
/// `bhkSerializable` destructor.
pub fn bhk_constraint_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(CONSTRAINT_COUNT);
    e.set_global(CONSTRAINT_COUNT, count.wrapping_sub(1));
    e.call(SERIALIZABLE_DESTRUCT, &args![this]);
}

// Typed from 00c896b0
/// `bhkConstraint::LoadBinary` (Xbox PDB): a tail jump to `bhkSerializable::LoadBinary`
/// (`00c87650`) with the same stream.
pub fn bhk_constraint_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(SERIALIZABLE_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c896c0
/// `bhkConstraint::IsEqual` (Xbox PDB): the base comparison (`00ba87d0`) and then, when it
/// holds, whether virtual slots `0xCC` and `0xD0` answer the same on both objects (the other
/// object is asked first for each).
pub fn bhk_constraint_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let other_first = e.vcall(other.addr(), 0xcc, &args![]).u32();
    let this_first = e.vcall(this.addr(), 0xcc, &args![]).u32();
    let first_equal = this_first == other_first;
    let other_second = e.vcall(other.addr(), 0xd0, &args![]).u32();
    let this_second = e.vcall(this.addr(), 0xd0, &args![]).u32();
    first_equal & (this_second == other_second)
}

// Typed from 00c89730
/// `bhkConstraint::CopyMembers` (Xbox PDB), `(this, source, process)` with the cloning process
/// third: when the process's float at `+0x10` is not exactly 1.0 (NaN included) the Cinfo's
/// virtual slot 4 is called with `(0, process)`; then the Cinfo's two entities are replaced by
/// their clones found through the process's map (the second only when the first entity existed;
/// a miss on the second asks the entity's own virtual slot `0x48`, a miss on the first leaves
/// the slot empty); then `bhkSerializable::CopyMembers`.
pub fn bhk_constraint_copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.f32(process + 0x10) != 1.0 {
        e.vcall(cinfo.addr(), 4, &args![0u32, process]);
    }
    let owner_of = |e: &Engine, entity: u32| {
        if entity == 0 {
            0
        } else {
            e.mem.u32(entity + 0xc)
        }
    };
    let first = owner_of(e, e.get(cinfo, HkConstraintCinfo::pEntityA).addr());
    let second = owner_of(e, e.get(cinfo, HkConstraintCinfo::pEntityB).addr());
    e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::NULL);
    e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::NULL);
    if first != 0 {
        let map = e.mem.u32(process);
        let clone = e.with_stack(4, |e, found| {
            let hit = e.call(MAP_LOOKUP, &args![map, first, found]).bool();
            hit.then(|| e.mem.u32(found.addr()))
        });
        if let Some(clone) = clone {
            let stored = if clone == 0 { 0 } else { e.mem.u32(clone + 8) };
            e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::new(stored));
        }
        if second != 0 {
            let map = e.mem.u32(process);
            let clone = e.with_stack(4, |e, found| {
                let hit = e.call(MAP_LOOKUP, &args![map, second, found]).bool();
                if hit {
                    e.mem.u32(found.addr())
                } else {
                    e.vcall(second, 0x48, &args![process]).u32()
                }
            });
            let stored = if clone == 0 { 0 } else { e.mem.u32(clone + 8) };
            e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::new(stored));
        }
    }
    e.call(SERIALIZABLE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00c89810
/// `bhkConstraint::LoadCInfo` (Xbox PDB; an `int` there): asks the Cinfo's virtual slot 8 to
/// load from `source`, clears the word at `+8` of the object at Cinfo `+4`, then calls the
/// constraint's own virtual slot `0xA8` and answers its value.
pub fn bhk_constraint_load_c_info(e: &mut Engine, this: Ptr, source: u32) -> i32 {
    let cinfo = cinfo_of(e, this);
    e.vcall(cinfo.addr(), 8, &args![source]);
    let data = e.get(cinfo, HkConstraintCinfo::pData);
    e.mem.set_u32(data.addr() + 8, 0);
    e.vcall(this.addr(), 0xa8, &args![]).i32()
}

// Typed from 00c89860
/// `bhkConstraint::LinkObject` (Xbox PDB): reads two linked objects from the stream (after
/// `00a63460`); when the first exists its Havok object (`+8`) becomes the Cinfo's entity A and
/// the second's (or 0) its entity B; then `bhkSerializable::LinkObject`.
pub fn bhk_constraint_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_BEFORE_LINKS, &args![stream]);
    let first = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let second = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let cinfo = cinfo_of(e, this);
    if first != 0 {
        let entity_a = e.mem.u32(first + 8);
        e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::new(entity_a));
        let entity_b = if second != 0 {
            e.mem.u32(second + 8)
        } else {
            0
        };
        e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::new(entity_b));
    }
    e.call(SERIALIZABLE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c898e0
/// `bhkConstraint::RegisterStreamables` (Xbox PDB; a `bool` there): when virtual slot `0xD0`
/// answers an object whose `+0xC` is set, that one's virtual slot `0x54` registers with the
/// stream; then `NiObject::RegisterStreamables`, whose value it answers.
pub fn bhk_constraint_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    let first = e.vcall(this.addr(), 0xd0, &args![]).u32();
    if first != 0 {
        let owner = e.mem.u32(first + 0xc);
        if owner != 0 {
            e.vcall(owner, 0x54, &args![stream]);
        }
    }
    e.call(NI_OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00c89920
/// `bhkConstraint::SaveBinary` (Xbox PDB): the Cinfo's virtual slot 3 (`+0xC`) saves to the
/// stream. With no Cinfo the code calls through address 0 (reads unmapped memory).
pub fn bhk_constraint_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    e.vcall(cinfo.addr(), 0xc, &args![stream]);
}

// Typed from 00c89960
/// `bhkConstraint::GetViewerStrings` (Xbox PDB): `bhkSerializable::GetViewerStrings`, the
/// Cinfo's virtual slot 5 (`+0x14`) with the same list, then the constraint's virtual slot
/// `0xA4` with 1.
pub fn bhk_constraint_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(SERIALIZABLE_GET_VIEWER_STRINGS, &args![this, strings]);
    let cinfo = cinfo_of(e, this);
    e.vcall(cinfo.addr(), 0x14, &args![strings]);
    e.vcall(this.addr(), 0xa4, &args![1u32]);
}

// Typed from 00c899b0
/// `bhkConstraint::GethkEntityA` (Xbox PDB): the Havok constraint's entity A (`+0x14`), or 0
/// without a Havok constraint.
pub fn bhk_constraint_gethk_entity_a(e: &mut Engine, this: Ptr<BhkConstraint>) -> u32 {
    let instance = e.get(this, BhkConstraint::phkObject);
    if instance.is_null() {
        0
    } else {
        e.mem.u32(instance.addr() + 0x14)
    }
}

// Typed from 00c899c0
/// `bhkConstraint::GethkEntityB` (Xbox PDB): the Havok constraint's entity B (`+0x18`), or 0
/// without a Havok constraint.
pub fn bhk_constraint_gethk_entity_b(e: &mut Engine, this: Ptr<BhkConstraint>) -> u32 {
    let instance = e.get(this, BhkConstraint::phkObject);
    if instance.is_null() {
        0
    } else {
        e.mem.u32(instance.addr() + 0x18)
    }
}

// Typed from 00c899d0
/// `bhkConstraint::Link` (Xbox PDB): with a `this` and a Havok constraint, stores `this` (when
/// the low byte of `flag` is not 0) or 0 into the Havok constraint's word at `+0x2C`; then a
/// tail jump to `bhkRefObject::Link` (`00c87c90`) with the same word.
pub fn bhk_constraint_link(e: &mut Engine, this: Ptr, flag: u32) {
    if !this.is_null() {
        let instance = e.mem.u32(this.addr() + 8);
        if instance != 0 {
            let owner = if flag & 0xff != 0 { this.addr() } else { 0 };
            e.mem.set_u32(instance + 0x2c, owner);
        }
    }
    e.call(REF_OBJECT_LINK, &args![this, flag]);
}

// Typed from 00c89a00
/// `bhkConstraint::GethkWorld` (Xbox PDB): with a Havok constraint whose `+8` is set, virtual
/// slot `0xCC`'s answer's Havok object (`+8`), else 0.
pub fn bhk_constraint_gethk_world(e: &mut Engine, this: Ptr<BhkConstraint>) -> u32 {
    let instance = e.get(this, BhkConstraint::phkObject);
    if instance.is_null() || e.mem.u32(instance.addr() + 8) == 0 {
        return 0;
    }
    let owner = e.vcall(this.addr(), 0xcc, &args![]).u32();
    if owner == 0 {
        0
    } else {
        e.mem.u32(owner + 8)
    }
}

// Typed from 00c89a30
/// `bhkConstraint::Add` (Xbox PDB): false without a Havok constraint. With no world it calls
/// virtual slot `0xA0` and answers false. Otherwise, when the constraint's world (slot `0x94`)
/// differs from the target's: slot `0xA0`, slot `0xD4` with `(world, 1)`, `bhkWorld::Add` with
/// the Havok constraint, and true.
pub fn bhk_constraint_add(e: &mut Engine, this: Ptr, world: Ptr) -> bool {
    let instance = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if instance == 0 {
        return false;
    }
    if world.is_null() {
        e.vcall(this.addr(), 0xa0, &args![]);
        return false;
    }
    let current = e.vcall(this.addr(), 0x94, &args![]).u32();
    let target = e.vcall(world.addr(), 0x94, &args![]).u32();
    if current == target {
        return false;
    }
    e.vcall(this.addr(), 0xa0, &args![]);
    e.vcall(this.addr(), 0xd4, &args![world, 1u32]);
    e.call(WORLD_ADD, &args![world, instance]);
    true
}

// Typed from 00c89ac0
/// `hkConstraintCinfo::SetData` (Xbox PDB): in the Havok allocation scope, releases the current
/// data (clearing its word at `+8` first), references the new data and points its `+8` back at
/// the Cinfo, and stores it at `+4`.
pub fn hk_constraint_cinfo_set_data(e: &mut Engine, this: Ptr<HkConstraintCinfo>, data: Ptr) {
    let old = enter_scope(e);
    let previous = e.get(this, HkConstraintCinfo::pData);
    if !previous.is_null() {
        e.mem.set_u32(previous.addr() + 8, 0);
        let again = e.get(this, HkConstraintCinfo::pData);
        e.call(REMOVE_REFERENCE, &args![again]);
    }
    if !data.is_null() {
        e.call(ADD_REFERENCE, &args![data]);
        e.mem.set_u32(data.addr() + 8, this.addr());
    }
    e.set(this, HkConstraintCinfo::pData, data);
    leave_scope(e, old);
}

// Typed from 00c89b60
/// `ahkpConstraintInstance::setEntityA` (engine map name): in the Havok allocation scope,
/// references the new entity, releases the old one and stores the new one at `+0x14`.
pub fn ahkp_constraint_instance_set_entity_a(e: &mut Engine, this: Ptr, entity: Ptr) {
    let old = enter_scope(e);
    if !entity.is_null() {
        e.call(ADD_REFERENCE, &args![entity]);
    }
    let previous = e.mem.u32(this.addr() + 0x14);
    if previous != 0 {
        e.call(REMOVE_REFERENCE, &args![previous]);
    }
    e.mem.set_u32(this.addr() + 0x14, entity.addr());
    leave_scope(e, old);
}

// Typed from 00c89bf0
/// `ahkpConstraintInstance::setEntityB` (engine map name): as `setEntityA`, for the word at
/// `+0x18`.
pub fn ahkp_constraint_instance_set_entity_b(e: &mut Engine, this: Ptr, entity: Ptr) {
    let old = enter_scope(e);
    if !entity.is_null() {
        e.call(ADD_REFERENCE, &args![entity]);
    }
    let previous = e.mem.u32(this.addr() + 0x18);
    if previous != 0 {
        e.call(REMOVE_REFERENCE, &args![previous]);
    }
    e.mem.set_u32(this.addr() + 0x18, entity.addr());
    leave_scope(e, old);
}

// Typed from 00c89c80
/// `bhkConstraint::CopyCinfo` (Xbox PDB): with a Havok constraint, copies its data (`+0xC`)
/// into the Cinfo through `SetData`, its entities (`+0x14`, `+0x18`) into the Cinfo's `+0xC`,
/// `+0x10`, and its byte at `+0x1C` (zero-extended) into the Cinfo's priority; without one,
/// `SetData(0)` and both entities cleared.
pub fn bhk_constraint_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr<HkConstraintCinfo>) {
    let instance = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if instance != 0 {
        let data = e.mem.u32(instance + 0xc);
        typed_call!(
            FAMILY,
            0x00c8_9ac0,
            hk_constraint_cinfo_set_data(e, cinfo, Ptr::new(data))
        );
        let entity_a = e.mem.u32(instance + 0x14);
        e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::new(entity_a));
        let entity_b = e.mem.u32(instance + 0x18);
        e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::new(entity_b));
        let priority = e.mem.u8(instance + 0x1c);
        e.set(cinfo, HkConstraintCinfo::ePriority, u32::from(priority));
    } else {
        typed_call!(
            FAMILY,
            0x00c8_9ac0,
            hk_constraint_cinfo_set_data(e, cinfo, Ptr::NULL)
        );
        e.set(cinfo, HkConstraintCinfo::pEntityA, Ptr::NULL);
        e.set(cinfo, HkConstraintCinfo::pEntityB, Ptr::NULL);
    }
}

// Typed from 00c89cd0
/// `bhkConstraint::SetEntityA` (Xbox PDB): with a `this` whose Havok constraint exists, a tail
/// jump to `setEntityA` (`00c89b60`) on it with the same entity; otherwise nothing.
pub fn bhk_constraint_set_entity_a(e: &mut Engine, this: Ptr, entity: Ptr) {
    if this.is_null() {
        return;
    }
    let instance = e.mem.u32(this.addr() + 8);
    if instance != 0 {
        typed_call!(
            FAMILY,
            0x00c8_9b60,
            ahkp_constraint_instance_set_entity_a(e, Ptr::new(instance), entity)
        );
    }
}

// Typed from 00c89cf0
/// `bhkConstraint::SetEntityB` (Xbox PDB): as `SetEntityA`, through `setEntityB`
/// (`00c89bf0`).
pub fn bhk_constraint_set_entity_b(e: &mut Engine, this: Ptr, entity: Ptr) {
    if this.is_null() {
        return;
    }
    let instance = e.mem.u32(this.addr() + 8);
    if instance != 0 {
        typed_call!(
            FAMILY,
            0x00c8_9bf0,
            ahkp_constraint_instance_set_entity_b(e, Ptr::new(instance), entity)
        );
    }
}

// Typed from 00c89d10
/// `bhkConstraint::SethkObject` (Xbox PDB): in the Havok allocation scope, when the new object
/// differs from the current one and the current one has a Havok object at `+8`, raises the use
/// count (`+0x94`) of the entity at `+0x14`'s object `+8` (if any) around the Havok object's
/// virtual slot 4 call with the current object, then `bhkRefObject::SethkObject` stores the new
/// one.
pub fn bhk_constraint_sethk_object(e: &mut Engine, this: Ptr, object: Ptr) {
    let old = enter_scope(e);
    let current = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if object.addr() != current {
        if current != 0 {
            let hk = e.mem.u32(current + 8);
            if hk != 0 {
                let entity = e.mem.u32(current + 0x14);
                let holder = e.mem.u32(entity + 8);
                if holder != 0 {
                    let count = e.mem.u32(holder + 0x94);
                    e.mem.set_u32(holder + 0x94, count.wrapping_add(1));
                }
                e.vcall(hk, 0x10, &args![current]);
                if holder != 0 {
                    let count = e.mem.u32(holder + 0x94);
                    e.mem.set_u32(holder + 0x94, count.wrapping_sub(1));
                }
            }
        }
        e.call(REF_OBJECT_SET_HK_OBJECT, &args![this, object]);
    }
    leave_scope(e, old);
}

// Typed from 00c89dd0
/// `bhkConstraint::Init` (Xbox PDB), `cinfo_inner` being the address 4 bytes into the Cinfo
/// (or 0, which the code keeps): in the Havok allocation scope, builds a 0x38-byte
/// `hkpConstraintInstance` from the Cinfo's entities (`+0xC`, `+0x10`), data (`+4`) and
/// priority (`+8`), hands it to virtual slot `0x8C`, releases it, then calls virtual slot `0xBC`
/// with `cinfo_inner`.
pub fn bhk_constraint_init(e: &mut Engine, this: Ptr, cinfo_inner: u32) {
    let old = enter_scope(e);
    let cinfo = if cinfo_inner == 0 {
        0
    } else {
        cinfo_inner.wrapping_sub(4)
    };
    let block = allocate_havok(e, 0x38);
    let entity_a = e.mem.u32(cinfo.wrapping_add(0xc));
    let entity_b = e.mem.u32(cinfo.wrapping_add(0x10));
    let data = e.mem.u32(cinfo.wrapping_add(4));
    let priority = e.mem.u32(cinfo.wrapping_add(8));
    let instance = e
        .call(
            CONSTRAINT_INSTANCE_CONSTRUCT,
            &args![block, entity_a, entity_b, data, priority],
        )
        .u32();
    e.vcall(this.addr(), 0x8c, &args![instance]);
    e.call(REMOVE_REFERENCE, &args![instance]);
    e.vcall(this.addr(), 0xbc, &args![cinfo_inner]);
    leave_scope(e, old);
}

// Typed from 00c89ec0
/// `bhkConstraint::Remove` (Xbox PDB): in the Havok allocation scope, takes the world (slot
/// `0x94`) and its Havok world (`+0x350`); when that exists, removes the Havok constraint from
/// it (`bhkWorld::Remove`), calls virtual slot `0xD4` with `(world, 0)` and answers the
/// removal's result; otherwise false.
pub fn bhk_constraint_remove(e: &mut Engine, this: Ptr) -> u8 {
    let old = enter_scope(e);
    let world = e.vcall(this.addr(), 0x94, &args![]).u32();
    let hk_world = if world == 0 {
        0
    } else {
        e.mem.u32(world + 0x350)
    };
    let removed = if hk_world != 0 {
        let instance = e.mem.u32(this.addr() + 8);
        let removed = e.call(WORLD_REMOVE, &args![hk_world, instance]).u8();
        e.vcall(this.addr(), 0xd4, &args![hk_world, 0u32]);
        removed
    } else {
        0
    };
    leave_scope(e, old);
    removed
}

// Typed from 00c89f90
/// `bhkConstraint::ProcessEntityB` (Xbox PDB), `(this, entity, flag)`: in the Havok allocation
/// scope, takes the object of virtual slot `0xD0`. With `flag` clear, when that object is the
/// one the entity's world (slot `0x94`, `+0x24`) names, calls virtual slot `0xC8` with 0. With
/// `flag` set and no object (or no `+0xC` of it): answers true and calls slot `0xC8` with the
/// entity's world's `+0x24`. With `flag` set and an object, unless the Havok object at `+8` of
/// the linked one has a nonzero `+8`, rebuilds the object's `+0x2C` with its low half and the
/// high half of slot `0xCC`'s `+0x2C`; then when the entity's `+0x18` is 0: slot `0x9C` of the
/// linked one with the entity, and if its slot `0x94` is 0 and its byte at `+0x10` has neither
/// bit `0x30`, writes an error report and calls the linked one's slot `0xC8` with the entity.
pub fn bhk_constraint_process_entity_b(e: &mut Engine, this: Ptr, entity: Ptr, flag: bool) -> bool {
    let old = enter_scope(e);
    let mut result = false;
    let current = e.vcall(this.addr(), 0xd0, &args![]).u32();
    if !flag {
        let world = e.vcall(entity.addr(), 0x94, &args![]).u32();
        let name = if world == 0 {
            0
        } else {
            e.mem.u32(world + 0x24)
        };
        if current == name {
            e.vcall(this.addr(), 0xc8, &args![0u32]);
        }
    } else {
        let linked = if current == 0 {
            0
        } else {
            e.mem.u32(current + 0xc)
        };
        if linked == 0 {
            result = true;
            let world = e.vcall(entity.addr(), 0x94, &args![]).u32();
            let name = if world == 0 {
                0
            } else {
                e.mem.u32(world + 0x24)
            };
            e.vcall(this.addr(), 0xc8, &args![name]);
        } else {
            let hk_object = e.mem.u32(linked + 8);
            let mut keep_flags = false;
            if hk_object != 0 {
                e.call(PROCESS_ENTITY_GUARD, &args![linked]);
                keep_flags = e.mem.u32(hk_object + 8) != 0;
                e.call(PROCESS_ENTITY_GUARD, &args![linked]);
            }
            if !keep_flags {
                let other = e.vcall(this.addr(), 0xcc, &args![]).u32();
                let high = e.mem.u32(other + 0x2c) & 0xffff_0000;
                let low = u32::from(e.mem.u16(current + 0x2c));
                e.mem.set_u32(current + 0x2c, high | low);
            }
            if e.mem.u32(entity.addr() + 0x18) == 0 {
                e.vcall(linked, 0x9c, &args![entity]);
                let world = e.vcall(linked, 0x94, &args![]).u32();
                if world == 0 && e.mem.u8(linked + 0x10) & 0x30 == 0 {
                    write_error_report(e);
                    e.vcall(linked, 0xc8, &args![entity]);
                }
            }
        }
    }
    leave_scope(e, old);
    result
}

// Typed from 00c8a1b0
/// `hkConstraintCinfo::CloneData` (Xbox PDB), `(this, data, _unused_1)`: in the Havok allocation
/// scope, `SetData(data)` and then releases `data` once. The second stack word is never read.
pub fn hk_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
    data: Ptr,
    _unused_1: u32,
) {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_9ac0,
        hk_constraint_cinfo_set_data(e, this, data)
    );
    e.call(REMOVE_REFERENCE, &args![data]);
    leave_scope(e, old);
}

// Typed from 00c8a230
/// `hkConstraintCinfo::LoadBinary` (Xbox PDB): reads the link ids from the stream
/// (`00a64670`), calls virtual slot 4 (`+0x10`, the data builder), then reads the priority
/// (`+8`, 4 bytes) through the stream's reader at `+0x24C`.
pub fn hk_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr<HkConstraintCinfo>, stream: u32) {
    e.call(STREAM_READ_LINK_IDS, &args![stream]);
    e.vcall(this.addr(), 0x10, &args![]);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(
        e,
        reader,
        8,
        this.addr() + HkConstraintCinfo::ePriority.off,
        4,
    );
}

// Typed from 00c8a280
/// `hkConstraintCinfo::SaveBinary` (Xbox PDB): through the stream's writer (`+0x250`) writes
/// the dword 2 (a local), then entity A's and entity B's `+0xC` (or 0) through the stream's
/// virtual slot `0x30`, calls virtual slot 4 (`+0x10`) and writes the priority (`+8`, 4 bytes)
/// through the writer again.
pub fn hk_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr<HkConstraintCinfo>, stream: u32) {
    let writer = e.mem.u32(stream + 0x250);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 2);
        stream_transfer(e, writer, 0xc, local.addr(), 4);
    });
    for entity in [
        e.get(this, HkConstraintCinfo::pEntityA),
        e.get(this, HkConstraintCinfo::pEntityB),
    ] {
        let owner = if entity.is_null() {
            0
        } else {
            e.mem.u32(entity.addr() + 0xc)
        };
        e.vcall(stream, 0x30, &args![owner]);
    }
    e.vcall(this.addr(), 0x10, &args![]);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(
        e,
        writer,
        0xc,
        this.addr() + HkConstraintCinfo::ePriority.off,
        4,
    );
}

// Typed from 00c8a330
/// Constraint-motor loader (unnamed in the engine map): in the Havok allocation scope reads one
/// type byte (and its count) through the stream's reader (`+0x24C`), then builds the motor of
/// that type: type 1 a 0x24-byte object (constructor `00cf4190`, loaded by `00cf41c0`), type 2 a
/// 0x20-byte one (`00cf43b0`, `00cf4400`), type 3 a 0x1C-byte one (`00cf45d0`, `00cf4600`). Any
/// other byte answers 0. The constraint info in `ECX` is not read.
pub fn fn_00c8a330(e: &mut Engine, _this: u32, stream: u32) -> u32 {
    let old = enter_scope(e);
    let reader = e.mem.u32(stream + 0x24c);
    let kind = e.with_stack(4, |e, local| {
        stream_transfer(e, reader, 8, local.addr(), 1);
        e.mem.u8(local.addr())
    });
    let (size, construct, load) = match kind {
        1 => (0x24, MOTOR1_CONSTRUCT, MOTOR1_LOAD),
        2 => (0x20, MOTOR2_CONSTRUCT, MOTOR2_LOAD),
        3 => (0x1c, MOTOR3_CONSTRUCT, MOTOR3_LOAD),
        _ => {
            leave_scope(e, old);
            return 0;
        }
    };
    let block = allocate_havok(e, size);
    let motor = e.call(construct, &args![block]).u32();
    e.call(load, &args![motor, stream]);
    leave_scope(e, old);
    motor
}

// Typed from 00c8a4b0
/// `hkConstraintCinfo::SaveMotor` (Xbox PDB), `(motor, stream)` with no `this`: writes the
/// motor's type byte (`motor + 8`, or a 0 byte for no motor) through the stream's writer
/// (`+0x250`), then for type 1, 2 or 3 (the byte as signed) calls the motor's saver (`00cf4260`,
/// `00cf4490`, `00cf4670`) with the stream.
pub fn hk_constraint_cinfo_save_motor(e: &mut Engine, motor: Ptr, stream: u32) {
    let writer = e.mem.u32(stream + 0x250);
    if motor.is_null() {
        e.with_stack(4, |e, zero| {
            stream_transfer(e, writer, 0xc, zero.addr(), 1);
        });
        return;
    }
    stream_transfer(e, writer, 0xc, motor.addr() + 8, 1);
    match e.mem.i8(motor.addr() + 8) {
        1 => e.call(MOTOR1_SAVE, &args![motor, stream]),
        2 => e.call(MOTOR2_SAVE, &args![motor, stream]),
        3 => e.call(MOTOR3_SAVE, &args![motor, stream]),
        _ => engine_core::Ret::default(),
    };
}

// Typed from 00c8a560
/// `hkConstraintCinfo::GetViewerStrings` (Xbox PDB): in the Havok allocation scope appends to
/// the viewer-string list: when the data (`+4`) exists, its type name (virtual slot 8, `+0x20`,
/// through `00cf4790`) under the name at `01097e6c`; the entity A text (`%`-formatted by
/// `sprintf_s` with the format at `010c4430` into a 0x20-byte buffer) under the name at
/// `010c5ed4`; likewise entity B under `010c5ec8`; and the priority under `010c5ebc`.
pub fn hk_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<HkConstraintCinfo>,
    list: u32,
) {
    let old = enter_scope(e);
    let data = e.get(this, HkConstraintCinfo::pData);
    if !data.is_null() {
        let kind = e.vcall(data.addr(), 0x20, &args![]).u32();
        let name = e.call(CONSTRAINT_TYPE_NAME, &args![kind]).u32();
        let text = e
            .call(VIEWER_STRING_TEXT, &args![0x0109_7e6cu32, name])
            .u32();
        add_viewer_string(e, list, text);
    }
    for (entity, label) in [
        (e.get(this, HkConstraintCinfo::pEntityA), 0x010c_5ed4u32),
        (e.get(this, HkConstraintCinfo::pEntityB), 0x010c_5ec8u32),
    ] {
        let text = e.with_stack(0x20, |e, buffer| {
            e.call(FORMAT_TEXT, &args![buffer, 0x20u32, 0x010c_4430u32, entity]);
            e.call(VIEWER_STRING_TEXT, &args![label, buffer]).u32()
        });
        add_viewer_string(e, list, text);
    }
    let priority = e.get(this, HkConstraintCinfo::ePriority);
    let text = e
        .call(VIEWER_STRING_INT, &args![0x010c_5ebcu32, priority])
        .u32();
    add_viewer_string(e, list, text);
    leave_scope(e, old);
}
