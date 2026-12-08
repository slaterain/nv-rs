//! The tasklet manager the archive loaders and pathing queue work on (`BSTaskletManager`): its
//! instance (`00b00a00`), task groups made, started, signalled, flushed and destroyed through the
//! manager's virtual slots, the enter and leave hook arrays the worker threads run, and the
//! destructors of the manager, a group and a hook. Integers, pointers and calls only.

use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The manager's function-local static: its guard word (`011f8ae8`, bit 0), the object
/// (`011f8270`), its constructor (`00b01d50`, `thiscall`, the thread count), its destructor
/// (`00fdc400`) and `_atexit` (`00ec658f`, `cdecl`).
const GUARD: u32 = 0x011f_8ae8;
const MANAGER: u32 = 0x011f_8270;
const MANAGER_CONSTRUCT: u32 = 0x00b0_1d50;
const MANAGER_DESTRUCTOR: u32 = 0x00fd_c400;
/// `MemoryManager` (`011f6238`), its `Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The vtables: the base manager (`010a48ac`), the base group (`010a48e8`), the group
/// (`010a48d8`) and the hook (`BSTaskletManagerCallback`, `010a47b8`).
const MANAGER_BASE_VTABLE: u32 = 0x010a_48ac;
const GROUP_BASE_VTABLE: u32 = 0x010a_48e8;
const GROUP_VTABLE: u32 = 0x010a_48d8;
const CALLBACK_VTABLE: u32 = 0x010a_47b8;
/// KERNEL32 import slots.
const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
/// The hook arrays' counts (`011f8af0` enter, `011f8af4` leave) and 16 slots each
/// (`011f8af8`, `011f8b38`).
const ENTER_COUNT: u32 = 0x011f_8af0;
const LEAVE_COUNT: u32 = 0x011f_8af4;
const ENTER_HOOKS: u32 = 0x011f_8af8;
const LEAVE_HOOKS: u32 = 0x011f_8b38;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b0_0a00, q_instance() -> u32),
        entry!(0x00b0_0a80, create_task_group(Ptr, u32) -> u8),
        entry!(0x00b0_0ae0, group_slot_14(Ptr, u32) -> u8),
        entry!(0x00b0_0b40, group_slot_18(Ptr, u32, u32, u8) -> u8),
        entry!(0x00b0_0bc0, group_slot_1c(Ptr, u32) -> u8),
        entry!(0x00b0_0c20, destroy_task_group(Ptr, u32)),
        entry!(0x00b0_0c90, run_enter_hooks(Ptr)),
        entry!(0x00b0_0cf0, run_leave_hooks(Ptr)),
        entry!(0x00b0_0d50, add_enter_hook(u32) -> u8),
        entry!(0x00b0_0da0, add_leave_hook(u32) -> u8),
        entry!(0x00b0_0df0, signal_group(Ptr)),
        entry!(0x00b0_0e40, callback_construct(u32, u32) -> u32),
        entry!(0x00b0_0e90, callback_deleting_destructor(u32, u32) -> u32),
        entry!(0x00b0_2010, make_group(Ptr, u32) -> u8),
        entry!(0x00b0_20a0, start_group(Ptr, u32) -> u8),
        entry!(0x00b0_2780, manager_deleting_destructor(u32, u32) -> u32),
        entry!(0x00b0_27c0, group_construct(Ptr) -> Ptr),
        entry!(0x00b0_29c0, group_data_deleting_destructor(u32, u32) -> u32),
    ]
}

// Typed from 00b00a00
/// `BSTaskletManager::QInstance` (`cdecl`, no arguments): the first time (guard bit 0 clear) the
/// manager at `011f8270` is built with 6 threads and its destructor given to `_atexit`. Answers
/// `011f8270`.
pub fn q_instance(e: &mut Engine) -> u32 {
    if e.mem.u32(GUARD) & 1 == 0 {
        let guard = e.mem.u32(GUARD);
        e.mem.set_u32(GUARD, guard | 1);
        e.call(MANAGER_CONSTRUCT, &args![MANAGER, 6u32]);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(MANAGER_DESTRUCTOR))
        );
    }
    MANAGER
}

// Typed from 00b00a80
/// `BSTaskletManager::CreateTaskGroup` (`thiscall`, `RET 4`: where to put the group). While the
/// manager runs (byte `+4`), its slot `+0x10` makes the group into a local, copied to `*out`;
/// otherwise `*out` is 0. Answers slot `+0x10`'s byte, or 0.
pub fn create_task_group(e: &mut Engine, this: Ptr, out: u32) -> u8 {
    if e.mem.u8(this.addr() + 4) == 0 {
        e.mem.set_u32(out, 0);
        return 0;
    }
    e.with_stack(4, |e, group| {
        let made = e.vcall(this.addr(), 0x10, &args![group]).u8();
        let value = e.mem.u32(group.addr());
        e.mem.set_u32(out, value);
        made
    })
}

/// Whether the manager runs (byte `+4`) and `*group` is set: the group then.
fn running_group(e: &mut Engine, this: Ptr, group: u32) -> Option<u32> {
    if e.mem.u8(this.addr() + 4) == 0 || e.mem.u32(group) == 0 {
        return None;
    }
    Some(e.mem.u32(group))
}

// Typed from 00b00ae0
/// `thiscall`, `RET 4` (the address of a group pointer): the manager's slot `+0x14` with the
/// group while it runs and the group is set; otherwise 0.
pub fn group_slot_14(e: &mut Engine, this: Ptr, group: u32) -> u8 {
    match running_group(e, this, group) {
        Some(g) => e.vcall(this.addr(), 0x14, &args![g]).u8(),
        None => 0,
    }
}

// Typed from 00b00b40
/// `thiscall`, `RET 0xc` (the address of a group pointer, an object whose word `+4` is the task,
/// a byte): the manager's slot `+0x18` with (group, task, the byte zero-extended) while it runs
/// and both are set; otherwise 0.
pub fn group_slot_18(e: &mut Engine, this: Ptr, group: u32, holder: u32, flag: u8) -> u8 {
    if running_group(e, this, group).is_none() || e.mem.u32(holder.wrapping_add(4)) == 0 {
        return 0;
    }
    let task = e.mem.u32(holder.wrapping_add(4));
    let g = e.mem.u32(group);
    e.vcall(this.addr(), 0x18, &args![g, task, u32::from(flag)])
        .u8()
}

// Typed from 00b00bc0
/// `thiscall`, `RET 4` (the address of a group pointer): the manager's slot `+0x1c` with the
/// group while it runs and the group is set; otherwise 0.
pub fn group_slot_1c(e: &mut Engine, this: Ptr, group: u32) -> u8 {
    match running_group(e, this, group) {
        Some(g) => e.vcall(this.addr(), 0x1c, &args![g]).u8(),
        None => 0,
    }
}

// Typed from 00b00c20
/// `BSTaskletManager::DestroyTaskGroup` (`thiscall`, `RET 4`: the address of a group pointer).
/// A set group whose byte `+4` is clear gets its own slot `+4` with 0; then the manager's slot
/// `+0x20` takes it and the pointer is cleared.
pub fn destroy_task_group(e: &mut Engine, this: Ptr, group: u32) {
    if e.mem.u32(group) == 0 {
        return;
    }
    let g = e.mem.u32(group);
    if g != 0 && e.mem.u8(g + 4) == 0 {
        e.vcall(g, 4, &args![0u32]);
    }
    let g = e.mem.u32(group);
    e.vcall(this.addr(), 0x20, &args![g]);
    e.mem.set_u32(group, 0);
}

/// Slot `+4` of each set hook among the first `[count]` (re-read and compared signed each pass).
fn run_hooks(e: &mut Engine, count: u32, hooks: u32) {
    let mut i: i32 = 0;
    while i < e.mem.i32(count) {
        let hook = e.mem.u32(hooks.wrapping_add((i as u32).wrapping_mul(4)));
        if hook != 0 {
            e.vcall(hook, 4, &args![]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00b00c90
/// `thiscall` (`ECX` unused), plain `RET`: the enter hooks, as a worker thread starts.
pub fn run_enter_hooks(e: &mut Engine, _this: Ptr) {
    run_hooks(e, ENTER_COUNT, ENTER_HOOKS);
}

// Typed from 00b00cf0
/// `thiscall` (`ECX` unused), plain `RET`: the leave hooks, as a worker thread ends.
pub fn run_leave_hooks(e: &mut Engine, _this: Ptr) {
    run_hooks(e, LEAVE_COUNT, LEAVE_HOOKS);
}

/// Adds `hook` while the manager's word `+8` is 0 and the array holds fewer than 16 (signed).
fn add_hook(e: &mut Engine, count: u32, hooks: u32, hook: u32) -> u8 {
    let manager = typed_call!(FAMILY, 0x00b0_0a00, q_instance(e));
    if e.mem.u32(manager.wrapping_add(8)) != 0 || e.mem.i32(count) >= 0x10 {
        return 0;
    }
    let n = e.mem.u32(count);
    e.mem.set_u32(hooks.wrapping_add(n.wrapping_mul(4)), hook);
    let n = e.mem.u32(count).wrapping_add(1);
    e.mem.set_u32(count, n);
    1
}

// Typed from 00b00d50
/// `cdecl(hook)`: into the enter-hook array; answers whether it went in.
pub fn add_enter_hook(e: &mut Engine, hook: u32) -> u8 {
    add_hook(e, ENTER_COUNT, ENTER_HOOKS, hook)
}

// Typed from 00b00da0
/// `cdecl(hook)`: into the leave-hook array; answers whether it went in.
pub fn add_leave_hook(e: &mut Engine, hook: u32) -> u8 {
    add_hook(e, LEAVE_COUNT, LEAVE_HOOKS, hook)
}

// Typed from 00b00df0
/// `thiscall`, plain `RET` (a group, its semaphore block at `+8`: count, handle `+0xc`):
/// releases the semaphore once, counts the block up, sets byte `+5`, then its own slot `+0x24`.
pub fn signal_group(e: &mut Engine, this: Ptr) {
    let block = this.addr() + 8;
    let handle = e.mem.u32(block + 4);
    e.call(RELEASE_SEMAPHORE, &args![handle, 1u32, 0u32]);
    e.call(INTERLOCKED_INCREMENT, &args![block]);
    e.mem.set_u8(this.addr() + 5, 1);
    e.vcall(this.addr(), 0x24, &args![]);
}

// Typed from 00b00e40
/// `BSTaskletManagerCallback`'s constructor (`thiscall`, `RET 4`: 0 for an enter hook, else a
/// leave hook): its vtable, then into that hook array. Answers `this`.
pub fn callback_construct(e: &mut Engine, this: u32, leave: u32) -> u32 {
    e.mem.set_u32(this, CALLBACK_VTABLE);
    if leave == 0 {
        typed_call!(FAMILY, 0x00b0_0d50, add_enter_hook(e, this));
    } else {
        typed_call!(FAMILY, 0x00b0_0da0, add_leave_hook(e, this));
    }
    this
}

/// Stores `vtable`, then frees `this` with bit 0 of `flags`. Answers `this`.
fn deleting_destructor(e: &mut Engine, this: u32, flags: u32, vtable: u32) -> u32 {
    e.mem.set_u32(this, vtable);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b00e90
/// `BSTaskletManagerCallback`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags).
pub fn callback_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, CALLBACK_VTABLE)
}

// Typed from 00b02010
/// The manager's slot `+0x10` (`thiscall`, `RET 4`: where to put the group; `this` unread): a
/// 0x3c-byte block from `MemoryManager`, built as a group when there is one; stores the group (or
/// null) and answers whether there is one.
pub fn make_group(e: &mut Engine, _this: Ptr, out: u32) -> u8 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x3cu32]).u32();
    let group = if block == 0 {
        0
    } else {
        let built: Ptr = typed_call!(FAMILY, 0x00b0_27c0, group_construct(e, Ptr::new(block)));
        built.addr()
    };
    e.mem.set_u32(out, group);
    u8::from(group != 0)
}

// Typed from 00b020a0
/// `thiscall`, `RET 4` (a group; `this` unread): under the group's lock (`+0x14`), a group not yet
/// started (byte `+0x2c` clear) polls its semaphore (`+0xc`, no wait), is marked started, its
/// byte `+4` cleared, `+0x2d` set, `+0x2e` cleared and words `+0x34`, `+0x38` cleared: answers 1;
/// a started group answers 0.
pub fn start_group(e: &mut Engine, _this: Ptr, group: u32) -> u8 {
    e.call(ENTER_CRITICAL_SECTION, &args![group + 0x14]);
    let started = if e.mem.u8(group + 0x2c) == 0 {
        let semaphore = e.mem.u32(group + 0xc);
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![semaphore, 0u32]);
        e.mem.set_u8(group + 0x2c, 1);
        e.mem.set_u8(group + 4, 0);
        e.mem.set_u8(group + 0x2d, 1);
        e.mem.set_u8(group + 0x2e, 0);
        e.mem.set_u32(group + 0x34, 0);
        e.mem.set_u32(group + 0x38, 0);
        1
    } else {
        0
    };
    e.call(LEAVE_CRITICAL_SECTION, &args![group + 0x14]);
    started
}

// Typed from 00b02780
/// `BSTaskletManager`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags): the base
/// vtable, `CloseHandle` of the handle at `+0xc`, then freed with bit 0.
pub fn manager_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.mem.set_u32(this, MANAGER_BASE_VTABLE);
    let handle = e.mem.u32(this.wrapping_add(0xc));
    e.call(CLOSE_HANDLE, &args![handle]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b027c0
/// A task group's constructor (`thiscall`, plain `RET`; answers `this`): base vtable and byte
/// `+4` = 1, its own vtable; the semaphore block at `+8` (count 0, limit `+0x10` = 1, handle
/// `+0xc` from `CreateSemaphoreA(NULL, 0, 1, NULL)`); the lock at `+0x14`; bytes `+0x2c..+0x2e`
/// and words `+0x30..+0x38` cleared.
pub fn group_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, GROUP_BASE_VTABLE);
    e.mem.set_u8(t + 4, 1);
    e.mem.set_u32(t, GROUP_VTABLE);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0x10, 1);
    let semaphore = e
        .call(CREATE_SEMAPHORE_A, &args![0u32, 0u32, 1u32, 0u32])
        .u32();
    e.mem.set_u32(t + 0xc, semaphore);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![t + 0x14]);
    e.mem.set_u8(t + 0x2c, 0);
    e.mem.set_u8(t + 0x2d, 0);
    e.mem.set_u8(t + 0x2e, 0);
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t + 0x34, 0);
    e.mem.set_u32(t + 0x38, 0);
    this
}

// Typed from 00b029c0
/// `BSTaskletGroupData`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags).
pub fn group_data_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, GROUP_BASE_VTABLE)
}
