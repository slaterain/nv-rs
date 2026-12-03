//! `hkpWorld`'s bookkeeping around the world's contents: the world construction info filled from
//! the world, the phantom remove, the multithreaded step's beginning, the constraint add and the
//! collision filter set.
//!
//! These read and write the world's raw fields (the layout lives with the translation) and call
//! everything outside this group by address. Floats copied through the x87 are quieted as
//! `FLD`/`FSTP` quiets them; the square root goes through the C runtime's helper.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// The reference-counted base's add / remove (`00c90510`, `00c905b0`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The calling thread's memory router (`00c85750`).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// The C runtime's square root (`_CIsqrt`, argument in `ST0`).
const X87_SQRT: u32 = 0x00ec_6040;
/// The pending operation queue's enqueue and flush (`00cf7690`, `00cf7c10`, `00cf7ae0`) and the
/// world lock calls (`00c90490`, `00c904e0`).
const LOCK_COUNT_UP: u32 = 0x00c9_1180;
const LOCK_COUNT_DOWN: u32 = 0x00c9_1190;
const FLUSH_PENDING: u32 = 0x00c9_1120;
const FLUSH_BODY_PENDING: u32 = 0x00c9_1140;
const ENQUEUE_OPERATION: u32 = 0x00c9_1160;
/// The phantom remove's steps (`00d00820`, `00d07b50`, `00cb5d00`).
const FIRE_PHANTOM_REMOVED: u32 = 0x00d0_0820;
const PHANTOM_BEFORE_REMOVE: u32 = 0x00d0_7b50;
const REMOVE_PHANTOM_BP: u32 = 0x00cb_5d00;
/// The step's beginning (`00d022b0`) and the heap watch (`00d01d20`).
const STEP_BEGIN_ST: u32 = 0x00d0_22b0;
const WATCH_HEAP_MEMORY: u32 = 0x00d0_1d20;
/// The constraint add's steps (`00cf3e60`, `00cb3ca0`) and the action add (`00c97370`).
const CONSTRAINT_PREPARE: u32 = 0x00cf_3e60;
const ADD_CONSTRAINT_SI: u32 = 0x00cb_3ca0;
const ADD_ACTION: u32 = 0x00c9_7370;
/// The collision filter's constructor (`00cbfba0`) and the filter update (`00c96ff0`).
const COLLISION_FILTER_CONSTRUCT: u32 = 0x00cb_fba0;
const UPDATE_COLLISION_FILTER_ON_WORLD: u32 = 0x00c9_6ff0;
/// The default filter's five vtables (`.rdata`), at +0, +8, +0xC, +0x10 and +0x14.
const NULL_FILTER_VTABLE_0: u32 = 0x010c_646c;
const NULL_FILTER_VTABLE_8: u32 = 0x010c_6460;
const NULL_FILTER_VTABLE_C: u32 = 0x010c_644c;
const NULL_FILTER_VTABLE_10: u32 = 0x010c_6440;
const NULL_FILTER_VTABLE_14: u32 = 0x010c_6434;

/// `hkpWorld` fields used here (the offsets of the translation's layout).
const SIMULATION: u32 = 0x08;
const WATCHDOG: u32 = 0x50;
const KD_TREE_MANAGER: u32 = 0x5c;
const COLLISION_INPUT: u32 = 0x78;
const COLLISION_FILTER: u32 = 0x7c;
const COLLISION_DISPATCHER: u32 = 0x80;
const CONVEX_LIST_FILTER: u32 = 0x84;
const PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const PHANTOM_OPERATIONS_LOCK_COUNT: u32 = 0x98;
const BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;
const LAST_CONSTRAINT_UID: u32 = 0x10c;
const PHANTOMS: u32 = 0x110;
const PHANTOMS_SIZE: u32 = 0x114;
const BROAD_PHASE_BORDER: u32 = 0x1bc;
const COLLISION_CALLBACK_UTIL: u32 = 0x1c0;

/// `MOVAPS` copy of a 16-byte vector.
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let mut bytes = [0; 16];
    e.mem.read(from, &mut bytes);
    e.mem.write(to, &bytes);
}

/// `FLD float` / `FSTP float` copy of a `float`.
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let value = x87_quiet(e.mem.f32(from));
    e.mem.set_f32(to, value);
}

fn copy_word(e: &mut Engine, from: u32, to: u32) {
    let value = e.mem.u32(from);
    e.mem.set_u32(to, value);
}

fn copy_byte(e: &mut Engine, from: u32, to: u32) {
    let value = e.mem.u8(from);
    e.mem.set_u8(to, value);
}

/// `replace_reference(slot, new)`: takes a reference on `new`, drops the slot's old one and stores
/// `new`.
fn replace_reference(e: &mut Engine, slot: u32, new: u32) {
    if new != 0 {
        e.call(ADD_REFERENCE, &args![new]);
    }
    let replaced = e.mem.u32(slot);
    if replaced != 0 {
        e.call(REMOVE_REFERENCE, &args![replaced]);
    }
    e.mem.set_u32(slot, new);
}

/// Allocates `size` bytes through the memory router's allocator (vtable slot 4).
fn router_alloc(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 4, &args![size]).u32()
}

/// The phantom functions queue when the two lock counts add up to non-zero.
fn phantom_operations_locked(e: &Engine, world: u32) -> bool {
    e.mem
        .i32(world.wrapping_add(PHANTOM_OPERATIONS_LOCK_COUNT))
        .wrapping_add(
            e.mem
                .i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT)),
        )
        != 0
}

/// `m_criticalOperationsLockCount != 0`.
fn operations_locked(e: &Engine, world: u32) -> bool {
    e.mem
        .i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT))
        != 0
}

/// Builds an operation record (kind byte first) on the stack and hands it to the queue.
fn queue_operation(e: &mut Engine, this: Ptr, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        let operation = operation.addr();
        e.mem.set_u8(operation, kind);
        fill(e, operation);
        e.call(ENQUEUE_OPERATION, &args![this, operation]);
    });
}

fn begin_critical_section(e: &mut Engine, world: u32) {
    let lock = e
        .mem
        .i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_add(1);
    e.mem
        .set_i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT), lock);
}

/// What the outermost critical section does when it ends: the flushes, unless blocked.
fn leave_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    if e.mem
        .u8(world.wrapping_add(BLOCK_EXECUTING_PENDING_OPERATIONS))
        != 0
    {
        return;
    }
    if e.mem.i32(world.wrapping_add(PENDING_OPERATIONS_COUNT)) != 0 {
        e.call(FLUSH_PENDING, &args![this]);
    }
    if e.mem.i32(world.wrapping_add(PENDING_OPERATION_QUEUE_COUNT)) == 1
        && e.mem.i32(world.wrapping_add(PENDING_BODY_OPERATIONS_COUNT)) != 0
    {
        e.call(FLUSH_BODY_PENDING, &args![this]);
    }
}

fn end_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    let lock = e
        .mem
        .i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_sub(1);
    e.mem
        .set_i32(world.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT), lock);
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

/// Takes `phantom` out of `m_phantoms`: its slot (-1 when absent, as the exe indexes) gets the
/// last entry, then the size is one less. Clears the phantom's world pointer first.
fn remove_phantom_from_list(e: &mut Engine, world: u32, phantom: u32) {
    e.mem.set_u32(phantom.wrapping_add(8), 0);
    let size = e.mem.i32(world.wrapping_add(PHANTOMS_SIZE));
    let data = e.mem.u32(world.wrapping_add(PHANTOMS));
    let mut index = -1i32;
    for candidate in 0..size.max(0) {
        if e.mem
            .u32(data.wrapping_add((candidate as u32).wrapping_mul(4)))
            == phantom
        {
            index = candidate;
            break;
        }
    }
    let new_size = size.wrapping_sub(1);
    e.mem.set_i32(world.wrapping_add(PHANTOMS_SIZE), new_size);
    if new_size != index {
        let data = e.mem.u32(world.wrapping_add(PHANTOMS));
        let last = e
            .mem
            .u32(data.wrapping_add((new_size as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), last);
    }
}

// Typed from 00c91c50
/// Unnamed. Fills the structure at `info` from the world's settings (the layout looks like the
/// world construction info; unconfirmed): vectors and words copied as they are, `float`s through
/// `FLD`/`FSTP`, the collision filter (+0x7c, into +0x58), the convex-list filter (+0x84, into
/// +0x5c) and the memory watch-dog (+0x50, into +0x6c) with a reference added to each new one and
/// removed from each one replaced, the border's two bytes (+0x30, +0x34; 3 and 0 without a
/// border), `info+0x50` = kd-tree manager present, and `info+0x88` = the square root
/// (`00ec6040`) of the step info float at +0x308 (the float at `info+0x90` is written twice, the
/// second value, from +0xd0, stays).
pub fn apply_cinfo(e: &mut Engine, this: Ptr, info: Ptr) {
    let world = this.addr();
    let info = info.addr();
    copy_vector(e, world.wrapping_add(0x10), info.wrapping_add(0x10));
    copy_word(e, world.wrapping_add(0x338), info.wrapping_add(0x20));
    copy_vector(e, world.wrapping_add(0x310), info.wrapping_add(0x30));
    copy_vector(e, world.wrapping_add(0x320), info.wrapping_add(0x40));
    let collision_input = e.mem.u32(world.wrapping_add(COLLISION_INPUT));
    copy_float(e, collision_input.wrapping_add(8), info.wrapping_add(0x54));
    let filter = e.mem.u32(world.wrapping_add(COLLISION_FILTER));
    replace_reference(e, info.wrapping_add(0x58), filter);
    let convex = e.mem.u32(world.wrapping_add(CONVEX_LIST_FILTER));
    replace_reference(e, info.wrapping_add(0x5c), convex);
    let border = e.mem.u32(world.wrapping_add(BROAD_PHASE_BORDER));
    let border_kind = if border == 0 {
        3
    } else {
        e.mem.u32(border.wrapping_add(0x30)).to_le_bytes()[0]
    };
    e.mem.set_u8(info.wrapping_add(0x28), border_kind);
    let border_flag = if border == 0 {
        0
    } else {
        e.mem.u8(border.wrapping_add(0x34))
    };
    e.mem.set_u8(info.wrapping_add(0x29), border_flag);
    let tree_present = e.mem.u32(world.wrapping_add(KD_TREE_MANAGER)) != 0;
    e.mem
        .set_u8(info.wrapping_add(0x50), u8::from(tree_present));
    copy_byte(e, world.wrapping_add(0x60), info.wrapping_add(0x53));
    let dispatcher = e.mem.u32(world.wrapping_add(COLLISION_DISPATCHER));
    copy_float(e, dispatcher.wrapping_add(0x1e40), info.wrapping_add(0x60));
    copy_float(e, dispatcher.wrapping_add(0x1e44), info.wrapping_add(0x68));
    copy_float(e, world.wrapping_add(0xcc), info.wrapping_add(0x90));
    copy_float(e, world.wrapping_add(0xd0), info.wrapping_add(0x90));
    copy_byte(e, world.wrapping_add(0xd4), info.wrapping_add(0x98));
    let watchdog = e.mem.u32(world.wrapping_add(WATCHDOG));
    replace_reference(e, info.wrapping_add(0x6c), watchdog);
    copy_word(e, world.wrapping_add(0x330), info.wrapping_add(0x70));
    copy_word(e, world.wrapping_add(0x334), info.wrapping_add(0x64));
    copy_byte(e, world.wrapping_add(0x340), info.wrapping_add(0x74));
    copy_byte(
        e,
        collision_input.wrapping_add(0x6d),
        info.wrapping_add(0x75),
    );
    copy_float(e, world.wrapping_add(0x240), info.wrapping_add(0x24));
    copy_float(e, world.wrapping_add(0x1e4), info.wrapping_add(0x78));
    copy_float(e, world.wrapping_add(0x1e8), info.wrapping_add(0x7c));
    copy_word(e, world.wrapping_add(0x2f4), info.wrapping_add(0x80));
    copy_word(e, world.wrapping_add(0x2f8), info.wrapping_add(0x84));
    let argument = x87_quiet(e.mem.f32(world.wrapping_add(0x308)));
    let root = e.call(X87_SQRT, &args![f64::from(argument)]).f32();
    e.mem.set_f32(info.wrapping_add(0x88), x87_quiet(root));
    copy_byte(e, world.wrapping_add(0x304), info.wrapping_add(0x8c));
    copy_byte(e, world.wrapping_add(0x305), info.wrapping_add(0xa4));
    copy_byte(e, world.wrapping_add(0x306), info.wrapping_add(0xa5));
    copy_byte(e, world.wrapping_add(0x307), info.wrapping_add(0xa6));
    // The collision input's pointer at +0x70 leads to a float and a word.
    let input_extra = e.mem.u32(collision_input.wrapping_add(0x70));
    copy_float(e, input_extra, info.wrapping_add(0x9c));
    copy_word(e, input_extra.wrapping_add(4), info.wrapping_add(0xa0));
    copy_byte(
        e,
        collision_input.wrapping_add(0x6c),
        info.wrapping_add(0x99),
    );
    copy_byte(e, world.wrapping_add(0xd6), info.wrapping_add(0xa7));
    copy_float(e, world.wrapping_add(0xdc), info.wrapping_add(0xac));
    copy_word(e, world.wrapping_add(0xe0), info.wrapping_add(0xb0));
    copy_byte(e, world.wrapping_add(0xe4), info.wrapping_add(0xb4));
    copy_word(e, world.wrapping_add(0xe8), info.wrapping_add(0xb8));
    copy_word(e, world.wrapping_add(0xec), info.wrapping_add(0xbc));
    copy_float(e, world.wrapping_add(0xd8), info.wrapping_add(0xa8));
    copy_float(e, world.wrapping_add(0xf4), info.wrapping_add(0xc0));
    copy_float(e, world.wrapping_add(0xf8), info.wrapping_add(0xc4));
    copy_float(e, world.wrapping_add(0xfc), info.wrapping_add(0xc8));
    copy_float(e, world.wrapping_add(0x100), info.wrapping_add(0xcc));
    copy_byte(e, world.wrapping_add(0xd5), info.wrapping_add(0xd0));
    copy_byte(e, world.wrapping_add(0xf0), info.wrapping_add(0xd1));
    let simulation = e.mem.u32(world.wrapping_add(SIMULATION));
    copy_float(e, simulation.wrapping_add(0x24), info.wrapping_add(0xdc));
    copy_byte(e, world.wrapping_add(0xc8), info.wrapping_add(0xd2));
    copy_byte(e, world.wrapping_add(0xb0), info.wrapping_add(0xd8));
    copy_byte(e, world.wrapping_add(0xb1), info.wrapping_add(0xd9));
    copy_word(e, world.wrapping_add(0xb4), info.wrapping_add(0xd4));
    let callbacks = e.mem.u32(world.wrapping_add(COLLISION_CALLBACK_UTIL)) != 0;
    e.mem.set_u8(info.wrapping_add(0xe0), u8::from(callbacks));
}

// Typed from 00c92c70
/// `hkpWorld::removePhantom` (Xbox PDB). Queued (operation 0xE, phantom at +4) while either lock
/// count (+0x94, +0x98) is non-zero. Otherwise: fires the phantom's "removed" callback
/// (`00d00820`), runs `00d07b50` on it, takes it out of the broad phase (`00cb5d00`), removes it
/// from `m_phantoms` (the last phantom moves into its place), clears its world pointer (+8),
/// deletes it through vtable slot 0x34 when its `m_memSizeAndFlags` is 0, removes the reference
/// and flushes the pending operations when the critical section ends.
pub fn remove_phantom(e: &mut Engine, this: Ptr, phantom: u32) {
    let world = this.addr();
    if phantom_operations_locked(e, world) {
        queue_operation(e, this, 0xe, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), phantom);
        });
        return;
    }
    begin_critical_section(e, world);
    e.call(FIRE_PHANTOM_REMOVED, &args![this, phantom]);
    e.call(PHANTOM_BEFORE_REMOVE, &args![phantom]);
    e.call(REMOVE_PHANTOM_BP, &args![this, phantom]);
    remove_phantom_from_list(e, world, phantom);
    if e.mem.u16(phantom.wrapping_add(4)) == 0 {
        e.vcall(phantom, 0x34, &args![]);
    }
    e.call(REMOVE_REFERENCE, &args![phantom]);
    end_critical_section(e, this);
}

// Typed from 00c92d70
/// `hkpWorld::initMtStep` (Xbox PDB). Two stack words (`RET 8`): `queue` and `time` (a float,
/// passed through the x87 stack). When the world has a memory watch dog (+0x50) it counts the
/// lock up (`00c91180`), runs `watchHeapMemory` (`00d01d20`) and counts it down (`00c91190`).
/// Then it tail-calls the simulation's (+8) `stepBeginSt` (`00d022b0`) and returns its `EAX`.
pub fn init_mt_step(e: &mut Engine, this: Ptr, queue: u32, time: f32) -> u32 {
    let world = this.addr();
    if e.mem.u32(world.wrapping_add(WATCHDOG)) != 0 {
        e.call(LOCK_COUNT_UP, &args![this]);
        e.call(WATCH_HEAP_MEMORY, &args![this]);
        e.call(LOCK_COUNT_DOWN, &args![this]);
    }
    let time = x87_quiet(time);
    let simulation = e.mem.u32(world.wrapping_add(SIMULATION));
    e.call(STEP_BEGIN_ST, &args![simulation, queue, time.to_bits()])
        .u32()
}

// Typed from 00c97d30
/// `hkpWorld::addConstraint` (Xbox PDB). While critical operations are locked the request is
/// queued (operation 8: constraint at +4) and 0 is returned. Otherwise: when the constraint's
/// data (+0xC) says it is of type 0xC (vtable slot 0x20) and its word +0x1C is 0, the object at
/// its +0x18 (slot 0x24) is asked for two words that go to +0x1C and +0x1E; blocks pending
/// operations (+0x9C) while it runs `00cf3e60`, gives the constraint the next uid
/// (`m_lastConstraintUid`, stored at +0x34), adds it to the simulation islands (`00cb3ca0`);
/// a constraint of kind 1 (vtable slot 0x18) also adds its action (+0x44) when that has no
/// world yet, and calls slot 0x40 of its data. Finally lifts the block and flushes the pending
/// operations when no critical section is open. Returns the `00cb3ca0` result.
pub fn add_constraint(e: &mut Engine, this: Ptr, constraint: u32) -> u32 {
    let world = this.addr();
    if operations_locked(e, world) {
        queue_operation(e, this, 8, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), constraint);
        });
        return 0;
    }
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    if e.vcall(data, 0x20, &args![]).u32() == 0xc && e.mem.u16(data.wrapping_add(0x1c)) == 0 {
        let owner = e.mem.u32(data.wrapping_add(0x18));
        e.with_stack(8, |e, local| {
            let local = local.addr();
            // The flag byte is the low byte of a pushed register that held the local's
            // address: the upper bytes are whatever the address was.
            e.vcall(owner, 0x24, &args![(local & !0xff) | 1, local]);
            let first = e.mem.u16(local);
            let second = e.mem.u16(local.wrapping_add(4));
            e.mem.set_u16(data.wrapping_add(0x1c), first);
            e.mem.set_u16(data.wrapping_add(0x1e), second);
        });
    }
    e.mem
        .set_u8(world.wrapping_add(BLOCK_EXECUTING_PENDING_OPERATIONS), 1);
    e.call(CONSTRAINT_PREPARE, &args![constraint]);
    let uid = e
        .mem
        .u32(world.wrapping_add(LAST_CONSTRAINT_UID))
        .wrapping_add(1);
    e.mem.set_u32(world.wrapping_add(LAST_CONSTRAINT_UID), uid);
    e.mem.set_u32(constraint.wrapping_add(0x34), uid);
    let result = e
        .call(ADD_CONSTRAINT_SI, &args![this, constraint, 1u32])
        .u32();
    if e.vcall(constraint, 0x18, &args![]).u32() == 1 {
        let action = e.mem.u32(constraint.wrapping_add(0x44));
        if e.mem.u32(action.wrapping_add(8)) == 0 {
            e.call(ADD_ACTION, &args![this, action]);
        }
        let data = e.mem.u32(constraint.wrapping_add(0xc));
        e.vcall(data, 0x40, &args![]);
    }
    let unlocked = !operations_locked(e, world);
    e.mem
        .set_u8(world.wrapping_add(BLOCK_EXECUTING_PENDING_OPERATIONS), 0);
    if unlocked && e.mem.u32(world.wrapping_add(PENDING_OPERATIONS_COUNT)) != 0 {
        e.call(FLUSH_PENDING, &args![this]);
    }
    result
}

// Typed from 00c977c0
/// `hkpWorld::setCollisionFilter` (Xbox PDB). Four stack words (`RET 0x10`): `filter`,
/// `update` (a byte) and the two words `first` and `second`. Without a filter a 0x30-byte
/// default one is allocated through the memory router (word +4 = 0x30), constructed
/// (`00cbfba0`), given its five vtables (`010c646c` at +0, `010c6460` at +8, `010c644c` at
/// +0xC, `010c6440` at +0x10, `010c6434` at +0x14) and the word +0x20 = 1; a given filter gets
/// a reference. The reference on the old filter (+0x7C) is dropped, the new one is stored there
/// and in the collision input (+0x78, word +0xC), and when `update` is non-zero the filter is
/// applied to the world (`updateCollisionFilterOnWorld`, `00c96ff0`, with `first` and
/// `second`).
pub fn set_collision_filter(
    e: &mut Engine,
    this: Ptr,
    filter: u32,
    update: u8,
    first: u32,
    second: u32,
) {
    let world = this.addr();
    let filter = if filter == 0 {
        let block = router_alloc(e, 0x30);
        e.mem.set_u16(block.wrapping_add(4), 0x30);
        e.call(COLLISION_FILTER_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, NULL_FILTER_VTABLE_0);
        e.mem.set_u32(block.wrapping_add(8), NULL_FILTER_VTABLE_8);
        e.mem.set_u32(block.wrapping_add(0xc), NULL_FILTER_VTABLE_C);
        e.mem
            .set_u32(block.wrapping_add(0x10), NULL_FILTER_VTABLE_10);
        e.mem
            .set_u32(block.wrapping_add(0x14), NULL_FILTER_VTABLE_14);
        e.mem.set_u32(block.wrapping_add(0x20), 1);
        block
    } else {
        e.call(ADD_REFERENCE, &args![filter]);
        filter
    };
    let old = e.mem.u32(world.wrapping_add(COLLISION_FILTER));
    e.call(REMOVE_REFERENCE, &args![old]);
    let input = e.mem.u32(world.wrapping_add(COLLISION_INPUT));
    e.mem.set_u32(world.wrapping_add(COLLISION_FILTER), filter);
    e.mem.set_u32(input.wrapping_add(0xc), filter);
    if update != 0 {
        e.call(
            UPDATE_COLLISION_FILTER_ON_WORLD,
            &args![this, first, second],
        );
    }
}
