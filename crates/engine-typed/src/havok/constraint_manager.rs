//! `bhkConstraintManager` (`bhkconstraintmanager.obj`): the constraint type's name and the
//! Cinfo constructor of type 3, and the manager's Cinfo allocation (`GetInfo`), data clone and
//! binary load.
//!
//! The manager maps the constraint type numbers 0 to 13 (the type of an `hkpConstraintData`,
//! virtual `+0x20`) to the 0x14-byte Cinfo object that wraps data of that type: the Cinfo keeps
//! its `hkpConstraintData` at `+4`. The numbers 4, 5 and 11 have no Cinfo.
//!
//! **Threads.** Constraints are cloned and streamed on the main thread and on the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** None: every value is a word.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The memory manager (`011f6238`), allocating through `00aa3e40` (thiscall, size).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// `hkConstraintCinfo::SetData` (`00c89ac0`, thiscall, one argument: the data).
const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
/// Reference count increment of a Havok object (`00c90510`, thiscall).
const ADD_REFERENCE: u32 = 0x00c9_0510;
/// Per-thread word the functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// Size of every Cinfo object.
const CINFO_SIZE: u32 = 0x14;
/// The vtable `00cf4820` stores.
const TYPE_3_CINFO_VTABLE: u32 = 0x010c_c2e0;
/// The name of a constraint type with no name of its own (`0106f148`).
const UNKNOWN_TYPE_NAME: u32 = 0x0106_f148;

/// The constructor of the Cinfo object of a constraint type (thiscall, no stack arguments,
/// each answers the object): the compiler's switch of `GetInfo`; the types 4, 5 and 11 and the
/// numbers above 13 have none. The type 3 one is `00cf4820`.
fn cinfo_constructor(constraint_type: u32) -> Option<u32> {
    Some(match constraint_type {
        0 => 0x00cb_9c30,
        1 => 0x009b_a550,
        2 => 0x00c8_8430,
        3 => 0x00cf_4820,
        6 => 0x00cc_7590,
        7 => 0x00cb_9c50,
        8 => 0x00c7_fb20,
        9 => 0x00cc_51c0,
        10 => 0x00cc_7f10,
        12 => 0x00cc_4990,
        13 => 0x00ca_9a80,
        _ => return None,
    })
}

/// The address of the name of a constraint type: the compiler's switch of `GetTypeName`; the
/// other numbers (4, 5, 11 and above 13) get [`UNKNOWN_TYPE_NAME`].
fn type_name(constraint_type: u32) -> Option<u32> {
    Some(match constraint_type {
        0 => 0x010c_c2c0,
        1 => 0x010c_c2ac,
        2 => 0x010c_c290,
        3 => 0x010c_c278,
        6 => 0x010c_c260,
        7 => 0x010c_c24c,
        8 => 0x010c_c230,
        9 => 0x010c_c21c,
        10 => 0x010c_c208,
        12 => 0x010c_c1f0,
        13 => 0x010c_c1d8,
        _ => return None,
    })
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

// Typed from 00cf4790
/// `bhkConstraintManager::GetTypeName`, `(constraint_type)`: the address of the name string for
/// the constraint types 0 to 13, `0106f148` for the types 4, 5 and 11 and every number above 13.
pub fn bhk_constraint_manager_get_type_name(_e: &mut Engine, constraint_type: u32) -> u32 {
    type_name(constraint_type).unwrap_or(UNKNOWN_TYPE_NAME)
}

// Typed from 00cf4820
/// The constructor of the Cinfo object for constraint type 3 (unconfirmed identity; the exe
/// shares this shape with the other Cinfo constructors): clears `+4`, sets `+8` to 1, clears
/// `+0xc` and `+0x10` and stores the vtable `010cc2e0`. Answers the object.
pub fn fn_00cf4820(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object + 4, 0);
    e.mem.set_u32(object + 8, 1);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    e.mem.set_u32(object, TYPE_3_CINFO_VTABLE);
    this
}

// Typed from 00cf4840
/// `bhkConstraintManager::GetInfo`, `(constraint_type)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, allocates a 0x14-byte block from the memory manager and constructs the Cinfo object
/// of that constraint type in it. Answers the object; 0 for the types 4, 5 and 11, for numbers
/// above 13, and when the allocation fails.
pub fn bhk_constraint_manager_get_info(e: &mut Engine, constraint_type: u32) -> Ptr {
    let scope = enter_scope(e);
    let mut info = Ptr::new(0);
    if let Some(constructor) = cinfo_constructor(constraint_type) {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, CINFO_SIZE])
            .u32();
        if block != 0 {
            info = if constructor == 0x00cf_4820 {
                typed_call!(FAMILY, 0x00cf_4820, fn_00cf4820(e, Ptr::new(block)))
            } else {
                e.call(constructor, &args![block]).ptr()
            };
        }
    }
    leave_scope(e, scope);
    info
}

// Typed from 00cf4a30
/// `bhkConstraintManager::Clone`, `(data, process)`: inside the `TLS + 0x2b4 = 0x10` scope,
/// takes the Cinfo for the type of the constraint data (virtual `+0x20`), binds it to the data
/// (`00c89ac0`) and has it clone the data (virtual `+4`, with 0 and the process). Answers the
/// clone (the Cinfo's `+4`) with a reference added, after releasing the Cinfo (the scalar
/// deleting destructor, virtual `+0`, flag 1). Answers 0 when the type has no Cinfo.
pub fn bhk_constraint_manager_clone(e: &mut Engine, data: Ptr, process: Ptr) -> Ptr {
    let scope = enter_scope(e);
    let constraint_type = e.vcall(data.addr(), 0x20, &args![]).u32();
    let info = typed_call!(
        FAMILY,
        0x00cf_4840,
        bhk_constraint_manager_get_info(e, constraint_type)
    )
    .addr();
    let mut clone = 0;
    if info != 0 {
        typed_call!(
            FAMILY,
            0x00c8_9ac0,
            super::bhk_constraint::hk_constraint_cinfo_set_data(e, Ptr::new(info), data)
        );
        e.vcall(info, 4, &args![0u32, process]);
        clone = e.mem.u32(info + 4);
        e.call(ADD_REFERENCE, &args![clone]);
        e.vcall(info, 0, &args![1u32]);
    }
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00cf4af0
/// `bhkConstraintManager::LoadBinary`, `(stream)`: inside the `TLS + 0x2b4 = 0x10` scope,
/// reads the constraint type (4 bytes through the stream's input object, `stream + 0x24c`,
/// function pointer at `+8` called as `(input, buffer, size, &size, 1)`, advancing the object's
/// position at `+4`), takes the Cinfo for it, has it load (virtual `+8`, with the stream) and
/// answers its data (`+4`) with a reference added, after releasing the Cinfo as
/// [`bhk_constraint_manager_clone`] does. Answers 0 when the type has no Cinfo.
pub fn bhk_constraint_manager_load_binary(e: &mut Engine, stream: Ptr) -> Ptr {
    let scope = enter_scope(e);
    let input = e.mem.u32(stream.addr() + 0x24c);
    let reader = e.mem.u32(input + 8);
    // The stack holds the size cell (the stream parameter's slot, overwritten with 4) and the
    // type the read fills.
    let constraint_type = e.with_stack(8, |e, cells| {
        let size_slot = cells.addr();
        let type_slot = size_slot + 4;
        e.mem.set_u32(size_slot, 4);
        let read = e
            .call(reader, &args![input, type_slot, 4u32, size_slot, 1u32])
            .u32();
        let position = e.mem.u32(input + 4);
        e.mem.set_u32(input + 4, position.wrapping_add(read));
        e.mem.u32(type_slot)
    });
    let info = typed_call!(
        FAMILY,
        0x00cf_4840,
        bhk_constraint_manager_get_info(e, constraint_type)
    )
    .addr();
    let mut data = 0;
    if info != 0 {
        e.vcall(info, 8, &args![stream]);
        data = e.mem.u32(info + 4);
        e.call(ADD_REFERENCE, &args![data]);
        e.vcall(info, 0, &args![1u32]);
    }
    leave_scope(e, scope);
    Ptr::new(data)
}
