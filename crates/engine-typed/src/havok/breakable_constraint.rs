//! `bhkBreakableConstraint`, its Cinfo and the breakable constraint data: the constraint's
//! binary load, destructor, RTTI and link, the deleting destructors, object and Cinfo
//! constructors, the data's child setter and constructor, the Cinfo's data clone and
//! creation, the constraint's clone and Cinfo creation, the Cinfo's binary load and save and
//! viewer strings, and the data destructor.
//!
//! **Threads.** Constraints are built and streamed on the thread that owns the world and
//! solved on the Havok threads: [`Threads::Both`] as the family. **Floats.** The threshold
//! copies go through the x87 ([`x87_quiet_bits`]); no arithmetic is done on them.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator the block is freed
/// through.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `operator new` (`00aa13e0`, cdecl size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The memory manager (`011f6238`), allocating through `00aa3e40` and freeing through
/// `00aa4060`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
/// `bhkSerializable::Kill` (`00c876a0`) and `~bhkConstraint` (`00c89640`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
/// `bhkConstraint::LoadBinary` (`00c896b0`), `LinkObject` (`00c89860`), `CopyMembers`
/// (`00c89730`) and `CopyCinfo` (`00c89c80`).
const CONSTRAINT_LOAD_BINARY: u32 = 0x00c8_96b0;
const CONSTRAINT_LINK_OBJECT: u32 = 0x00c8_9860;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
/// The base constructor of the 0x10-byte serializable object (`00c87c30`).
const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable::CloneCritLock` / `CloneCritUnlock`.
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `hkConstraintCinfo`: `CloneData` (`00c8a1b0`), `LoadBinary` (`00c8a230`), `SaveBinary`
/// (`00c8a280`), `GetViewerStrings` (`00c8a560`) and `SetData` (`00c89ac0`).
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
/// `bhkConstraintManager`: `Clone` (`00cf4a30`), `GetInfo` (`00cf4840`), `LoadBinary`
/// (`00cf4af0`) and the constraint-data writer (`00cf4bc0`).
const MANAGER_CLONE: u32 = 0x00cf_4a30;
const MANAGER_GET_INFO: u32 = 0x00cf_4840;
const MANAGER_LOAD_BINARY: u32 = 0x00cf_4af0;
const MANAGER_SAVE_BINARY: u32 = 0x00cf_4bc0;
/// Reference count increment and decrement of a Havok object (`00c90510`, `00c905b0`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `hkpBridgeConstraintAtom::init` (`00d21ce0`).
const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
/// `NiStream::GetNumberOfLinkIDs` (`00a63460`) and `GetObjectFromLinkID` (`00a63430`).
const STREAM_STEP_LINK_ARRAY: u32 = 0x00a6_3460;
const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
/// `NiGetViewerString` with a float and with a bool; the string array's resize and store.
const GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// `"Threshold"` and `"RemIfBroke"`.
const THRESHOLD_LABEL: u32 = 0x010c_9a04;
const REMOVE_IF_BROKEN_LABEL: u32 = 0x010c_99f8;
/// The threshold the data starts with: a `float` (10.0) loaded through the x87.
const DEFAULT_THRESHOLD: u32 = 0x0101_7b78;
/// Vtables: the constraint, its serializable base, the Cinfo and its base, the data and its
/// two bases.
const CONSTRAINT_VTABLE: u32 = 0x010c_98bc;
const SERIALIZABLE_VTABLE: u32 = 0x0108_febc;
const CINFO_VTABLE: u32 = 0x010c_99e0;
const CINFO_BASE_VTABLE: u32 = 0x0108_ffb4;
const DATA_VTABLE: u32 = 0x010c_999c;
const DATA_BASE_VTABLE: u32 = 0x010d_0a1c;
const DATA_ROOT_VTABLE: u32 = 0x0102_e388;
/// Object counters: the serializable base's and the constraint's.
const SERIALIZABLE_COUNT: u32 = 0x0126_8188;
const CONSTRAINT_COUNT: u32 = 0x0126_85dc;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

layout! {
    /// `bhkBreakableConstraint` (0x10 bytes) as a `bhkConstraint` (Xbox PDB field names).
    pub struct BhkBreakableConstraint: 0x10 {
        /// `phkObject` (Xbox PDB): the Havok constraint.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB): the Cinfo, stored as the address 4 bytes into its block.
        0x0C pInfo: Ptr,
    }

    /// `hkBreakableConstraintCinfo` (0x14 bytes, an `hkConstraintCinfo`, Xbox PDB).
    pub struct HkBreakableConstraintCinfo: 0x14 {
        /// `pData` (Xbox PDB): the `hkpConstraintData*`.
        0x04 pData: Ptr,
    }

    /// `ahkpBreakableConstraintData` (0x28 bytes, an `hkpConstraintData`). The fields after
    /// `m_userData` have unconfirmed names.
    pub struct AhkpBreakableConstraintData: 0x28 {
        /// `m_referenceCount` (Xbox PDB).
        0x06 m_referenceCount: u16,
        /// `m_userData` (Xbox PDB, `hkpConstraintData`).
        0x08 m_userData: u32,
        /// Unconfirmed: the first member of the embedded bridge atom (a 16-bit type, set to 1).
        0x0C atomType: u16,
        /// Unconfirmed: the wrapped child `hkpConstraintData*`.
        0x18 childData: Ptr,
        /// Unconfirmed: the first 16-bit value of the child's runtime info.
        0x1C runtimeInfoA: u16,
        /// Unconfirmed: the second 16-bit value of the child's runtime info.
        0x1E runtimeInfoB: u16,
        /// Unconfirmed: the break threshold.
        0x20 threshold: f32,
        /// Unconfirmed: the remove-when-broken flag.
        0x24 removeWhenBroken: u8,
        /// Unconfirmed: a second flag byte, cleared with the first.
        0x25 flagB: u8,
    }
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old
/// value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// `FLD dword` / `FSTP dword` copy of one float.
fn copy_float(e: &mut Engine, destination: u32, source: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}

/// One read through the stream's input object (`stream + 0x24c`, function pointer at `+8`
/// called as `(input, buffer, size, &size, 1)`), advancing the object's position (`+4`).
fn read_from_stream(e: &mut Engine, stream: u32, destination: u32, size: u32) {
    let input = e.mem.u32(stream + 0x24c);
    let reader = e.mem.u32(input + 8);
    e.with_stack(4, |e, size_slot| {
        e.mem.set_u32(size_slot.addr(), size);
        let read = e
            .call(reader, &args![input, destination, size, size_slot, 1u32])
            .u32();
        let position = e.mem.u32(input + 4);
        e.mem.set_u32(input + 4, position.wrapping_add(read));
    });
}

/// One write through the stream's output object (`stream + 0x250`, function pointer at
/// `+0xc`, the same argument shape).
fn write_to_stream(e: &mut Engine, stream: u32, source: u32, size: u32) {
    let output = e.mem.u32(stream + 0x250);
    let writer = e.mem.u32(output + 0xc);
    e.with_stack(4, |e, size_slot| {
        e.mem.set_u32(size_slot.addr(), size);
        let written = e
            .call(writer, &args![output, source, size, size_slot, 1u32])
            .u32();
        let position = e.mem.u32(output + 4);
        e.mem.set_u32(output + 4, position.wrapping_add(written));
    });
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

/// The inline construction of an `ahkpBreakableConstraintData` that `CloneData` and
/// `CreateData` share: a 0x28-byte block from the memory router's allocator (virtual slot 4)
/// with its 16-bit size stored at `+4`, the base constructor (`00d4df30`, no child), the
/// threshold set to the `float` at `01017b78`, the data vtable and both flag bytes cleared.
fn new_breakable_data(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let data = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(data + 4, 0x28);
    typed_call!(
        FAMILY,
        0x00d4_df30,
        ahkp_breakable_constraint_data_constructor(e, Ptr::new(data), Ptr::new(0))
    );
    copy_float(e, data + 0x20, DEFAULT_THRESHOLD);
    e.mem.set_u32(data, DATA_VTABLE);
    e.mem.set_u8(data + 0x24, 0);
    e.mem.set_u8(data + 0x25, 0);
    data
}

/// Allocates and constructs a `bhkBreakableConstraint`: 0x10 bytes, the base constructor, the
/// serializable vtable, `+0xc` cleared and both object counters raised, then the constraint
/// vtable. Answers 0 when the allocation fails.
fn new_breakable_constraint(e: &mut Engine) -> u32 {
    let object = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    e.call(OBJECT_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, SERIALIZABLE_VTABLE);
    e.mem.set_u32(object + 0xc, 0);
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(object, CONSTRAINT_VTABLE);
    let count = e.mem.u32(CONSTRAINT_COUNT);
    e.mem.set_u32(CONSTRAINT_COUNT, count.wrapping_add(1));
    object
}

// Typed from 00ca98d0
/// `bhkBreakableConstraint::LoadBinary` (Xbox PDB): a jump to `bhkConstraint::LoadBinary`
/// (`00c896b0`) with the same `(this, stream)`.
pub fn bhk_breakable_constraint_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONSTRAINT_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00cc47f0
/// `bhkBreakableConstraint::~bhkBreakableConstraint` (Xbox PDB): sets the constraint vtable,
/// runs `Kill` (`00c876a0`), lowers the constraint object counter (`012685dc`) and runs
/// `~bhkConstraint` (`00c89640`).
pub fn bhk_breakable_constraint_destructor(e: &mut Engine, this: Ptr<BhkBreakableConstraint>) {
    e.mem.set_u32(this.addr(), CONSTRAINT_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(CONSTRAINT_COUNT);
    e.mem.set_u32(CONSTRAINT_COUNT, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00cc4860
/// `bhkBreakableConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_85e0.
pub fn bhk_breakable_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85e0
}

// Typed from 00cc4870
/// `bhkBreakableConstraint::LinkObject` (Xbox PDB): calls `CreateCinfo` (virtual `+0xb4`,
/// with the address of a scratch bool), `bhkConstraint::LinkObject` (`00c89860`), then steps
/// the stream's link cursors (`00a63460`, `00a63430` twice); their results are not used.
pub fn bhk_breakable_constraint_link_object(
    e: &mut Engine,
    this: Ptr<BhkBreakableConstraint>,
    stream: Ptr,
) {
    e.with_stack(4, |e, scratch| {
        e.vcall(this.addr(), 0xb4, &args![scratch.addr() + 3]);
    });
    e.call(CONSTRAINT_LINK_OBJECT, &args![this, stream]);
    e.call(STREAM_STEP_LINK_ARRAY, &args![stream]);
    e.call(STREAM_GET_LINK_OBJECT, &args![stream]);
    e.call(STREAM_GET_LINK_OBJECT, &args![stream]);
}

// Typed from 00cc48b0
/// Deleting destructor: runs the base destructor (`0x00d4_e000`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`.
pub fn ahkp_breakable_constraint_data_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(FAMILY, 0x00d4_e000, fn_00d4e000(e, this.cast()));
    if flags & 1 != 0 {
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00cc48e0
/// `bhkBreakableConstraint::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// body at `00cc47f0`, then the sized delete (`00aa1460`, `(this, 0x10)`) when bit 0 of
/// `flags` is set. Answers `this`.
pub fn bhk_breakable_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_47f0,
        bhk_breakable_constraint_destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00cc4900
/// Allocates and constructs a `bhkBreakableConstraint` (unconfirmed name). Answers the
/// object, or 0 when the allocation failed.
pub fn fn_00cc4900(e: &mut Engine) -> Ptr {
    Ptr::new(new_breakable_constraint(e))
}

// Typed from 00cc4990
/// Constructor of the Cinfo block (unconfirmed name): clears `+4` (the data), sets `+8` to 1
/// and clears `+0xc` and `+0x10`, then stores the Cinfo vtable. Answers `this`.
pub fn fn_00cc4990(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, 1);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me, CINFO_VTABLE);
    this
}

// Typed from 00cc49b0
/// `ahkpBreakableConstraintData::SetChild` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, adds a reference to the new child (when not null), drops the old child's, stores
/// the child at `+0x18`, asks it for its runtime info through virtual `+0x24` (arguments:
/// the byte 1 and the address of an 8-byte result), keeps the low 16 bits of the two result
/// words at `+0x1c` and `+0x1e` and re-initialises the bridge atom at `+0xc`. The child is
/// used without a null check.
pub fn ahkp_breakable_constraint_data_set_child(
    e: &mut Engine,
    this: Ptr<AhkpBreakableConstraintData>,
    child: Ptr,
) {
    let scope = enter_scope(e);
    if child.addr() != 0 {
        e.call(ADD_REFERENCE, &args![child]);
    }
    let old = e.get(this, AhkpBreakableConstraintData::childData);
    if old.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.set(this, AhkpBreakableConstraintData::childData, child);
    // The pushed word is the byte 1 followed by whatever the register held; only the byte is
    // read.
    let (first, second) = e.with_stack(8, |e, info| {
        e.vcall(child.addr(), 0x24, &args![1u32, info]);
        (e.mem.u16(info.addr()), e.mem.u16(info.addr() + 4))
    });
    e.set(this, AhkpBreakableConstraintData::runtimeInfoB, second);
    e.set(this, AhkpBreakableConstraintData::runtimeInfoA, first);
    e.call(BRIDGE_ATOM_INIT, &args![this.addr() + 0xc, this]);
    leave_scope(e, scope);
}

// Typed from 00cc4a80
/// `hkBreakableConstraintCinfo::CloneData` (Xbox PDB), `(data, process)`: inside the
/// `TLS + 0x2b4 = 0x10` scope, takes the Cinfo's own data as the source and, when `data` is
/// null, builds a new one. Clones the source's child through the constraint manager
/// (`00cf4a30`) and sets it as the new data's child (releasing the clone's reference); copies
/// the threshold (x87 copy) and the remove-when-broken byte; then runs
/// `hkConstraintCinfo::CloneData` (`00c8a1b0`) with the new data.
pub fn hk_breakable_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr<HkBreakableConstraintCinfo>,
    data: Ptr,
    process: Ptr,
) {
    let scope = enter_scope(e);
    let source = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let mut data = data.addr();
    if data == 0 {
        data = new_breakable_data(e);
    }
    let child = e.mem.u32(source + 0x18);
    if child != 0 {
        let cloned = e.call(MANAGER_CLONE, &args![child, process]).u32();
        if cloned != 0 {
            typed_call!(
                FAMILY,
                0x00cc_49b0,
                ahkp_breakable_constraint_data_set_child(e, Ptr::new(data), Ptr::new(cloned))
            );
            e.call(REMOVE_REFERENCE, &args![cloned]);
        }
    }
    copy_float(e, data + 0x20, source + 0x20);
    let flag = e.mem.u8(source + 0x24);
    e.mem.set_u8(data + 0x24, flag);
    e.call(CINFO_CLONE_DATA, &args![this, data, process]);
    leave_scope(e, scope);
}

// Typed from 00cc4b90
/// `hkBreakableConstraintCinfo::CreateData` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, builds the data (as `CloneData` does) when the Cinfo has none. Answers 0x28, the
/// size of the data.
pub fn hk_breakable_constraint_cinfo_create_data(
    e: &mut Engine,
    this: Ptr<HkBreakableConstraintCinfo>,
) -> u32 {
    let scope = enter_scope(e);
    if e.get(this, HkBreakableConstraintCinfo::pData).addr() == 0 {
        let data = new_breakable_data(e);
        e.set(this, HkBreakableConstraintCinfo::pData, Ptr::new(data));
    }
    leave_scope(e, scope);
    0x28
}

// Typed from 00cc4c60
/// `bhkBreakableConstraint::CreateClone` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10` scope
/// and the clone lock (`00c876f0`, `00c87700`), constructs a new constraint (as `00cc4900`)
/// and runs `bhkConstraint::CopyMembers` (`00c89730`, `(this, clone, process)`) on it.
/// Answers the clone (0 when the allocation failed; the copy still runs).
pub fn bhk_breakable_constraint_create_clone(
    e: &mut Engine,
    this: Ptr<BhkBreakableConstraint>,
    process: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = new_breakable_constraint(e);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00cc4d40
/// `bhkBreakableConstraint::CreateCinfo` (Xbox PDB), `(created)`: inside the
/// `TLS + 0x2b4 = 0x10` scope, writes whether there was no Cinfo yet to the byte at
/// `created`; if so, allocates a 0x14-byte Cinfo block from the memory manager
/// (`00aa3e40`), initialises it as `00cc4990` does and stores the address 4 bytes into the
/// block at `+0xc`; then, when the constraint has its Havok constraint (`+8`), runs
/// `CopyCinfo` (`00c89c80`) with the block's address (0 for none). Answers the stored Cinfo
/// pointer.
pub fn bhk_breakable_constraint_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkBreakableConstraint>,
    created: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let is_new = e.get(this, BhkBreakableConstraint::pInfo).addr() == 0;
    e.mem.set_u8(created.addr(), u8::from(is_new));
    if is_new {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let info = if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, CINFO_VTABLE);
            e.mem.set_u32(block + 4, 0);
            block + 4
        } else {
            0
        };
        e.set(this, BhkBreakableConstraint::pInfo, Ptr::new(info));
        if e.get(this, BhkBreakableConstraint::phkObject).addr() != 0 {
            let base = if info != 0 { info - 4 } else { 0 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, base]);
        }
    }
    let info = e.get(this, BhkBreakableConstraint::pInfo);
    leave_scope(e, scope);
    info
}

// Typed from 00cc4e10
/// `hkBreakableConstraintCinfo::LoadBinary` (Xbox PDB): the base `LoadBinary` (`00c8a230`),
/// then the child data read by the constraint manager (`00cf4af0`) becomes the data's child
/// (`00cc49b0`; the manager's reference is released), then the threshold (4 bytes at
/// `data + 0x20`) and the remove-when-broken byte (`data + 0x24`) are read through the
/// stream's input object (`stream + 0x24c`).
pub fn hk_breakable_constraint_cinfo_load_binary(
    e: &mut Engine,
    this: Ptr<HkBreakableConstraintCinfo>,
    stream: Ptr,
) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let child = e.call(MANAGER_LOAD_BINARY, &args![stream]).u32();
    typed_call!(
        FAMILY,
        0x00cc_49b0,
        ahkp_breakable_constraint_data_set_child(e, Ptr::new(data), Ptr::new(child))
    );
    e.call(REMOVE_REFERENCE, &args![child]);
    read_from_stream(e, stream.addr(), data + 0x20, 4);
    read_from_stream(e, stream.addr(), data + 0x24, 1);
}

// Typed from 00cc4e90
/// `hkBreakableConstraintCinfo::SaveBinary` (Xbox PDB): the base `SaveBinary` (`00c8a280`),
/// the child data written by the constraint manager (`00cf4bc0`, `(stream, child)`), then the
/// threshold (4 bytes) and the remove-when-broken byte written through the stream's output
/// object (`stream + 0x250`).
pub fn hk_breakable_constraint_cinfo_save_binary(
    e: &mut Engine,
    this: Ptr<HkBreakableConstraintCinfo>,
    stream: Ptr,
) {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let child = e.mem.u32(data + 0x18);
    e.call(MANAGER_SAVE_BINARY, &args![stream, child]);
    write_to_stream(e, stream.addr(), data + 0x20, 4);
    write_to_stream(e, stream.addr(), data + 0x24, 1);
}

// Typed from 00cc4f00
/// `hkBreakableConstraintCinfo::GetViewerStrings` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, the base strings (`00c8a560`), `"Threshold"` with the data's threshold (0.0 without
/// data; x87 copy) and `"RemIfBroke"` with the flag are stored in the string array; then, if
/// the data has a child, the constraint manager's info for the child's type (virtual `+0x20`,
/// `00cf4840`) is bound to the child (`00c89ac0`), asked for its strings (virtual `+0x14`) and
/// deleted (virtual `+0`, flag 1).
pub fn hk_breakable_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<HkBreakableConstraintCinfo>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let threshold = if data != 0 {
        x87_quiet_bits(e.mem.u32(data + 0x20))
    } else {
        0
    };
    let text = e
        .call(GET_VIEWER_STRING_FLOAT, &args![THRESHOLD_LABEL, threshold])
        .u32();
    store_text(e, strings.addr(), text);
    let data = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let flag = data != 0 && e.mem.u8(data + 0x24) != 0;
    let text = e
        .call(
            GET_VIEWER_STRING_BOOL,
            &args![REMOVE_IF_BROKEN_LABEL, u32::from(flag)],
        )
        .u32();
    store_text(e, strings.addr(), text);
    let data = e.get(this, HkBreakableConstraintCinfo::pData).addr();
    let child = if data != 0 { e.mem.u32(data + 0x18) } else { 0 };
    if child != 0 {
        let kind = e.vcall(child, 0x20, &args![]).u32();
        let info = e.call(MANAGER_GET_INFO, &args![kind]).u32();
        if info != 0 {
            e.call(CINFO_SET_DATA, &args![info, child]);
            e.vcall(info, 0x14, &args![strings]);
            e.vcall(info, 0, &args![1u32]);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00cc8920
/// Scalar deleting destructor of the Cinfo (slot 0 of the vtable at `010c99e0`): stores the
/// base Cinfo vtable, drops the data (`00c89ac0` with null) and, when bit 0 of `flags` is
/// set, frees the block through the memory manager (`00aa4060`). Answers `this`.
pub fn hk_breakable_constraint_cinfo_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), CINFO_BASE_VTABLE);
    e.call(CINFO_SET_DATA, &args![this, 0u32]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00d4df30
/// `ahkpBreakableConstraintData::ahkpBreakableConstraintData` (Xbox PDB), `(child)`: sets
/// the 16-bit reference count and atom type to 1, the user data to 0, the vtable
/// `010d0a1c`, the threshold to the `float` at `01017b78` (x87 copy) and both flag bytes to
/// 0, stores `child` at `+0x18`, and for a non-null child adds a reference to it and reads
/// its runtime info (virtual `+0x24`, arguments the byte 1 and the address of an 8-byte
/// result), keeping the low 16 bits of both words at `+0x1c` and `+0x1e`. Always initialises
/// the bridge atom at `+0xc` (`00d21ce0`). Answers `this`.
pub fn ahkp_breakable_constraint_data_constructor(
    e: &mut Engine,
    this: Ptr<AhkpBreakableConstraintData>,
    child: Ptr,
) -> Ptr {
    let threshold = x87_quiet_bits(e.mem.u32(DEFAULT_THRESHOLD));
    e.set(this, AhkpBreakableConstraintData::m_referenceCount, 1);
    e.set(this, AhkpBreakableConstraintData::m_userData, 0);
    e.mem.set_u32(this.addr(), DATA_BASE_VTABLE);
    e.set(this, AhkpBreakableConstraintData::atomType, 1);
    e.mem.set_u32(this.addr() + 0x20, threshold);
    e.set(this, AhkpBreakableConstraintData::childData, child);
    e.set(this, AhkpBreakableConstraintData::removeWhenBroken, 0);
    e.set(this, AhkpBreakableConstraintData::flagB, 0);
    if child.addr() != 0 {
        e.call(ADD_REFERENCE, &args![child]);
        let (first, second) = e.with_stack(8, |e, info| {
            e.vcall(child.addr(), 0x24, &args![1u32, info]);
            (e.mem.u16(info.addr()), e.mem.u16(info.addr() + 4))
        });
        e.set(this, AhkpBreakableConstraintData::runtimeInfoA, first);
        e.set(this, AhkpBreakableConstraintData::runtimeInfoB, second);
    }
    e.call(BRIDGE_ATOM_INIT, &args![this.addr() + 0xc, this]);
    this.cast()
}

// Typed from 00d4e000
/// Destructor body of the breakable constraint data (unconfirmed name): stores the data base
/// vtable (`010d0a1c`), drops the child (`00c905b0`, called even for null) and stores the
/// root vtable (`0102e388`).
pub fn fn_00d4e000(e: &mut Engine, this: Ptr<AhkpBreakableConstraintData>) {
    let child = e.get(this, AhkpBreakableConstraintData::childData);
    e.mem.set_u32(this.addr(), DATA_BASE_VTABLE);
    e.call(REMOVE_REFERENCE, &args![child]);
    e.mem.set_u32(this.addr(), DATA_ROOT_VTABLE);
}
