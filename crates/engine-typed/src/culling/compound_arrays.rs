//! The compound frustum's life: the shadow scene node builds one on its stack for each shadow light's
//! visibility pass and the rendering system copies one into each accumulation task, every frame. Its
//! constructor, destructor and member copy, and its two `BSSimpleArray`s (Xbox PDB): the plane sets
//! (`NiFrustumPlanes`, 0x64 bytes) and the operations (`FunctionOp`, 0xc bytes), with their sizing,
//! the item constructors and moves, and the memory slots of their vtables.
//!
//! An array reaches its memory through its own vtable (+4 allocate `count` items, +8 free a block,
//! +0xc reallocate a block to `count` items). A slot that holds the known function is answered in
//! place; any other goes by address. No floats: the plane sets are copied as words.

use super::{camera, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BSSimpleArray` (0x10 bytes): vtable, `pBuffer`, `iSize`, `iReservedSize`.
const BUFFER: u32 = 0x4;
const SIZE: u32 = 0x8;
const RESERVED: u32 = 0xc;
/// The arrays' vtables (`BSSimpleArray<NiFrustumPlanes, 1024>`, `<FunctionOp, 1024>`) and the
/// functions their memory slots hold.
const PLANES_VTABLE: u32 = 0x010c_1e88;
const OPS_VTABLE: u32 = 0x010c_1e9c;
const SLOT_ALLOCATE: u32 = 0x4;
const SLOT_FREE: u32 = 0x8;
const SLOT_REALLOCATE: u32 = 0xc;
/// Item sizes: a plane set (six `NiPlane`s and the active mask at +0x60), an operation.
const PLANES_SIZE: u32 = 0x64;
const OP_SIZE: u32 = 0xc;
const ACTIVE_MASK: u32 = 0x60;
const ALL_ACTIVE: u32 = 0x3f;
/// `BSCompoundFrustum` (0xa4 bytes): `bPrethreaded`, the plane-set array (+4), the operation array
/// (+0x14), `iFreePlane`, `iFreeOp`, `iFirstOp`, the view frustum (+0x30, a plane set), the view
/// position (+0x94), `bSkipViewFrustum` (+0xa0).
const PRETHREADED: u32 = 0x00;
const PLANES: u32 = 0x04;
const OPS: u32 = 0x14;
const FREE_PLANE: u32 = 0x24;
const FREE_OP: u32 = 0x28;
const FIRST_OP: u32 = 0x2c;
const VIEW_FRUSTUM: u32 = 0x30;
const VIEW_POSITION: u32 = 0x94;
const SKIP_VIEW_FRUSTUM: u32 = 0xa0;
/// The camera position the frustum starts from (three floats, moved as words).
const VIEW_POSITION_GLOBAL: u32 = 0x011f_426c;
/// The memory manager and its allocate, free and reallocate (the heap replacer's: by address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_REALLOCATE: u32 = 0x00aa_4150;
/// The move of `FunctionOp`s the operation array shares with another template (`thiscall(array,
/// target, source, count)`).
const MOVE_OPS: u32 = 0x006d_c6e0;

#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// The array's allocate slot (+4) for `count` items.
fn allocate(e: &mut Engine, array: u32, count: u32) -> u32 {
    match crate::slot_target(e, array, SLOT_ALLOCATE) {
        0x00c4_a860 => typed_call!(
            FAMILY,
            0x00c4_a860,
            planes_allocate(e, Ptr::new(array), count)
        ),
        0x00c4_a900 => typed_call!(FAMILY, 0x00c4_a900, ops_allocate(e, Ptr::new(array), count)),
        _ => e.vcall(array, SLOT_ALLOCATE, &args![count]).u32(),
    }
}

/// The array's free slot (+8) on `block`.
fn free(e: &mut Engine, array: u32, block: u32) {
    if crate::slot_target(e, array, SLOT_FREE) == 0x00c4_a890 {
        typed_call!(FAMILY, 0x00c4_a890, array_free(e, Ptr::new(array), block));
    } else {
        e.vcall(array, SLOT_FREE, &args![block]);
    }
}

/// The array's reallocate slot (+0xc): `block` to `count` items.
fn reallocate(e: &mut Engine, array: u32, block: u32, count: u32) -> u32 {
    match crate::slot_target(e, array, SLOT_REALLOCATE) {
        0x00c4_a8b0 => typed_call!(
            FAMILY,
            0x00c4_a8b0,
            planes_reallocate(e, Ptr::new(array), block, count)
        ),
        0x00c4_a930 => typed_call!(
            FAMILY,
            0x00c4_a930,
            ops_reallocate(e, Ptr::new(array), block, count)
        ),
        _ => e.vcall(array, SLOT_REALLOCATE, &args![block, count]).u32(),
    }
}

/// Six `NiPlane` constructors from `at`, 0x10 bytes apart.
fn six_planes(e: &mut Engine, at: u32) {
    for k in 0..6 {
        let plane = at.wrapping_add(0x10 * k);
        typed_call!(FAMILY, 0x00a6_9940, camera::plane_new(e, Ptr::new(plane)));
    }
}

/// `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for k in 0..count {
        let w = word(e, from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), w);
    }
}

// Typed from 00c47660
/// `BSCompoundFrustum::BSCompoundFrustum` (Xbox PDB, `thiscall`): the two arrays constructed, the view
/// frustum's six planes (all active), no plane sets or operations in use, the view position from the
/// global camera position, room for 4 plane sets and 10 operations, not prethreaded, the program from
/// operation 0, the view frustum tested. Answers `this`.
pub fn new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00c4_9fe0,
        planes_array_new(e, Ptr::new(t + PLANES))
    );
    typed_call!(FAMILY, 0x00c4_a1b0, ops_array_new(e, Ptr::new(t + OPS)));
    six_planes(e, t + VIEW_FRUSTUM);
    e.mem.set_u32(t + VIEW_FRUSTUM + ACTIVE_MASK, ALL_ACTIVE);
    e.mem.set_u32(t + FREE_PLANE, 0);
    e.mem.set_u32(t + FREE_OP, 0);
    copy_words(e, VIEW_POSITION_GLOBAL, t + VIEW_POSITION, 3);
    typed_call!(
        FAMILY,
        0x00c4_a070,
        planes_set_size(e, Ptr::new(t + PLANES), 4, true)
    );
    typed_call!(
        FAMILY,
        0x00c4_a1e0,
        ops_set_size(e, Ptr::new(t + OPS), 10, true)
    );
    e.mem.set_u8(t + PRETHREADED, 0);
    e.mem.set_u32(t + FIRST_OP, 0);
    e.mem.set_u8(t + SKIP_VIEW_FRUSTUM, 0);
    this
}

// Typed from 00c47770
/// `BSCompoundFrustum::~BSCompoundFrustum` (Xbox PDB, `thiscall`): both arrays cleared with their
/// buffers freed, then the two arrays' destructors (operations first).
pub fn destroy(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    typed_call!(FAMILY, 0x00c4_a9c0, clear(e, Ptr::new(t + PLANES), true));
    typed_call!(FAMILY, 0x00c4_a9c0, clear(e, Ptr::new(t + OPS), true));
    typed_call!(FAMILY, 0x00c4_a8e0, ops_array_destroy(e, Ptr::new(t + OPS)));
    typed_call!(
        FAMILY,
        0x00c4_a840,
        planes_array_destroy(e, Ptr::new(t + PLANES))
    );
}

// Typed from 00c477f0
/// `BSCompoundFrustum::CopyMembers` (Xbox PDB, `thiscall(this, target)`): the counters, the view
/// position and frustum and the prethreaded byte into `target`, then `target`'s arrays sized to this
/// one's capacities and every operation and plane set of the capacity copied (not only those in use).
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr) {
    let (t, to) = (this.addr(), target.addr());
    for at in [FREE_OP, FREE_PLANE, FIRST_OP] {
        let w = word(e, t + at);
        e.mem.set_u32(to + at, w);
    }
    copy_words(e, t + VIEW_POSITION, to + VIEW_POSITION, 3);
    copy_words(e, t + VIEW_FRUSTUM, to + VIEW_FRUSTUM, PLANES_SIZE / 4);
    let prethreaded = e.mem.u8(t + PRETHREADED);
    e.mem.set_u8(to + PRETHREADED, prethreaded);

    let capacity = word(e, t + OPS + RESERVED);
    typed_call!(
        FAMILY,
        0x00c4_a1e0,
        ops_set_size(e, Ptr::new(to + OPS), capacity, true)
    );
    let mut index = 0u32;
    while index < word(e, t + OPS + RESERVED) {
        let from = word(e, t + OPS + BUFFER).wrapping_add(index.wrapping_mul(OP_SIZE));
        let into = word(e, to + OPS + BUFFER).wrapping_add(index.wrapping_mul(OP_SIZE));
        copy_words(e, from, into, OP_SIZE / 4);
        index += 1;
    }

    let capacity = word(e, t + PLANES + RESERVED);
    typed_call!(
        FAMILY,
        0x00c4_a070,
        planes_set_size(e, Ptr::new(to + PLANES), capacity, true)
    );
    let mut index = 0u32;
    while index < word(e, t + PLANES + RESERVED) {
        let from = word(e, t + PLANES + BUFFER).wrapping_add(index.wrapping_mul(PLANES_SIZE));
        let into = word(e, to + PLANES + BUFFER).wrapping_add(index.wrapping_mul(PLANES_SIZE));
        copy_words(e, from, into, PLANES_SIZE / 4);
        index += 1;
    }
}

// Typed from 00c49fe0
/// The plane-set array's constructor (`thiscall`): its vtable, no buffer, nothing used or reserved.
/// Answers `this`.
pub fn planes_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, PLANES_VTABLE);
    e.mem.set_u32(t + BUFFER, 0);
    e.mem.set_u32(t + SIZE, 0);
    e.mem.set_u32(t + RESERVED, 0);
    this
}

// Typed from 00c4a1b0
/// The operation array's constructor (`thiscall`): its vtable, then set up empty
/// ([`ops_init`] with 0 and 0). Answers `this`.
pub fn ops_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), OPS_VTABLE);
    typed_call!(FAMILY, 0x00c4_a5a0, ops_init(e, this, 0, 0));
    this
}

// Typed from 00c4a5a0
/// The operation array's set-up `thiscall(this, capacity, size)`: emptied, then a buffer of the larger
/// of the two (when not 0) from the allocate slot, and `size` items in use (when not 0).
pub fn ops_init(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    let t = this.addr();
    e.mem.set_u32(t + BUFFER, 0);
    e.mem.set_u32(t + SIZE, 0);
    e.mem.set_u32(t + RESERVED, 0);
    let capacity = capacity.max(size);
    if capacity != 0 {
        let buffer = allocate(e, t, capacity);
        e.mem.set_u32(t + BUFFER, buffer);
        e.mem.set_u32(t + RESERVED, capacity);
    }
    if size != 0 {
        e.mem.set_u32(t + SIZE, size);
    }
}

/// `SetSize` of either array (see [`planes_set_size`]); `planes` constructs the new plane sets and
/// regrows through the plane array's buffer move, else the operation array's.
fn set_size(e: &mut Engine, t: u32, count: u32, shrink: bool, planes: bool) {
    if count == 0 {
        typed_call!(FAMILY, 0x00c4_a9c0, clear(e, Ptr::new(t), shrink));
        return;
    }
    let regrow = |e: &mut Engine, new_count: u32, old_count: u32| {
        if planes {
            typed_call!(
                FAMILY,
                0x00c4_a420,
                planes_reallocate_buffer(e, Ptr::new(t), new_count, old_count)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00c4_a4e0,
                ops_reallocate_buffer(e, Ptr::new(t), new_count, old_count)
            );
        }
    };
    let construct = |e: &mut Engine, size: u32| {
        if planes {
            let first = word(e, t + BUFFER).wrapping_add(size.wrapping_mul(PLANES_SIZE));
            typed_call!(
                FAMILY,
                0x00c4_a360,
                planes_construct_items(e, Ptr::new(t), first, count.wrapping_sub(size))
            );
        }
    };
    let reserved = word(e, t + RESERVED);
    let size = word(e, t + SIZE);
    if count > reserved {
        if reserved == 0 {
            let buffer = allocate(e, t, count);
            e.mem.set_u32(t + BUFFER, buffer);
            e.mem.set_u32(t + RESERVED, count);
        } else {
            regrow(e, count, size);
            e.mem.set_u32(t + RESERVED, count);
        }
        construct(e, size);
        e.mem.set_u32(t + SIZE, count);
    } else if count < size {
        // The destructor loop over the dropped items is empty.
        e.mem.set_u32(t + SIZE, count);
        if shrink && count <= reserved >> 2 {
            regrow(e, count, count);
            e.mem.set_u32(t + RESERVED, count);
        }
    } else {
        construct(e, size);
        e.mem.set_u32(t + SIZE, count);
    }
}

// Typed from 00c4a070
/// `BSSimpleArray<NiFrustumPlanes, 1024>::SetSize` (Xbox PDB, `thiscall(this, count, shrink)`): 0
/// clears (`shrink` frees the buffer); more than the capacity allocates or regrows to exactly `count`
/// and constructs the new plane sets; fewer than in use shrinks (and, with `shrink`, regrows when the
/// count is at most a quarter of the capacity); in between constructs the new ones (unsigned
/// compares).
pub fn planes_set_size(e: &mut Engine, this: Ptr, count: u32, shrink: bool) {
    set_size(e, this.addr(), count, shrink, true);
}

// Typed from 00c4a1e0
/// `BSSimpleArray<FunctionOp, 1024>::SetSize` (Xbox PDB): [`planes_set_size`]'s rule with items that
/// need no constructor.
pub fn ops_set_size(e: &mut Engine, this: Ptr, count: u32, shrink: bool) {
    set_size(e, this.addr(), count, shrink, false);
}

// Typed from 00c4a360
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_ConstructItems` (Xbox PDB, `thiscall(this, first,
/// count)`): `count` plane sets from `first` (one at address 0 skipped), six planes each, all active.
pub fn planes_construct_items(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    for index in 0..count {
        let item = index.wrapping_mul(PLANES_SIZE).wrapping_add(first);
        if item != 0 {
            six_planes(e, item);
            e.mem.set_u32(item + ACTIVE_MASK, ALL_ACTIVE);
        }
    }
}

/// `_ReallocateBuffer` of either array (see [`planes_reallocate_buffer`]); `planes` moves with the
/// plane array's `_MoveItems`, else with the operations' shared move.
fn reallocate_buffer(e: &mut Engine, t: u32, new_count: u32, old_count: u32, planes: bool) {
    let buffer = word(e, t + BUFFER);
    if buffer == 0 {
        let block = allocate(e, t, new_count);
        e.mem.set_u32(t + BUFFER, block);
        e.mem.set_u32(t + RESERVED, new_count);
    } else if old_count == word(e, t + RESERVED) {
        let block = reallocate(e, t, buffer, new_count);
        e.mem.set_u32(t + BUFFER, block);
    } else {
        let block = allocate(e, t, new_count);
        let old = word(e, t + BUFFER);
        if planes {
            typed_call!(
                FAMILY,
                0x00c4_a640,
                planes_move_items(e, Ptr::new(t), block, old, old_count)
            );
        } else {
            e.call(MOVE_OPS, &args![t, block, old, old_count]);
        }
        free(e, t, old);
        e.mem.set_u32(t + BUFFER, block);
    }
}

// Typed from 00c4a420
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_ReallocateBuffer` (Xbox PDB, `thiscall(this, new_count,
/// old_count)`): with no buffer, one of `new_count` from the allocate slot (and that capacity); when
/// `old_count` is the capacity, the buffer regrown in place by the reallocate slot; otherwise a new
/// block, the `old_count` items moved into it and the old block freed.
pub fn planes_reallocate_buffer(e: &mut Engine, this: Ptr, new_count: u32, old_count: u32) {
    reallocate_buffer(e, this.addr(), new_count, old_count, true);
}

// Typed from 00c4a4e0
/// The operation array's `_ReallocateBuffer`: [`planes_reallocate_buffer`]'s, moving with the shared
/// `006dc6e0(this, new, old, count)`.
pub fn ops_reallocate_buffer(e: &mut Engine, this: Ptr, new_count: u32, old_count: u32) {
    reallocate_buffer(e, this.addr(), new_count, old_count, false);
}

// Typed from 00c4a640
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_MoveItems` (Xbox PDB, `thiscall(this, target, source,
/// count)`): `count` plane sets moved (the exe's `memmove` of each, done in place), first to last
/// when the target is below the source, last to first when above, none when the two are the same.
pub fn planes_move_items(e: &mut Engine, _this: Ptr, target: u32, source: u32, count: u32) {
    if count == 0 || target == source {
        return;
    }
    let move_item = |e: &mut Engine, index: u32| {
        let offset = index.wrapping_mul(PLANES_SIZE);
        let bytes = e.mem.bytes(source.wrapping_add(offset), PLANES_SIZE);
        e.mem.write(target.wrapping_add(offset), &bytes);
    };
    if target < source {
        for index in 0..count {
            move_item(e, index);
        }
    } else {
        // The exe counts down with a signed index: from `count - 1` while it is not negative.
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            move_item(e, index as u32);
            index -= 1;
        }
    }
}

// Typed from 00c4a860
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_Allocate` (Xbox PDB, `thiscall(this, count)`): `count`
/// plane sets from the memory manager.
pub fn planes_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(
        MEMORY_ALLOCATE,
        &args![MEMORY_MANAGER, count.wrapping_mul(PLANES_SIZE)],
    )
    .u32()
}

// Typed from 00c4a900
/// `BSSimpleArray<FunctionOp, 1024>::_Allocate` (Xbox PDB): `count` operations from the memory
/// manager.
pub fn ops_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(
        MEMORY_ALLOCATE,
        &args![MEMORY_MANAGER, count.wrapping_mul(OP_SIZE)],
    )
    .u32()
}

// Typed from 00c4a890
/// The arrays' shared `_Deallocate` (`thiscall(this, block)`): the block back to the memory manager.
pub fn array_free(e: &mut Engine, _this: Ptr, block: u32) {
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00c4a8b0
/// `BSSimpleArray<NiFrustumPlanes, 1024>::_Reallocate` (Xbox PDB, `thiscall(this, block, count)`):
/// the block regrown to `count` plane sets by the memory manager.
pub fn planes_reallocate(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(
        MEMORY_REALLOCATE,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(PLANES_SIZE)],
    )
    .u32()
}

// Typed from 00c4a930
/// `BSSimpleArray<FunctionOp, 1024>::_Reallocate` (Xbox PDB): the block regrown to `count`
/// operations.
pub fn ops_reallocate(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(
        MEMORY_REALLOCATE,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(OP_SIZE)],
    )
    .u32()
}

// Typed from 00c4a840
/// `BSSimpleArray<NiFrustumPlanes, 1024>::~BSSimpleArray` (Xbox PDB): its vtable again, then cleared
/// with the buffer freed.
pub fn planes_array_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PLANES_VTABLE);
    typed_call!(FAMILY, 0x00c4_a9c0, clear(e, this, true));
}

// Typed from 00c4a8e0
/// `BSSimpleArray<FunctionOp, 1024>::~BSSimpleArray` (Xbox PDB): its vtable again, then cleared with
/// the buffer freed.
pub fn ops_array_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), OPS_VTABLE);
    typed_call!(FAMILY, 0x00c4_a9c0, clear(e, this, true));
}

// Typed from 00c4a9c0
/// `BSSimpleArray<...>::Clear` (Xbox PDB, both arrays, `thiscall(this, free)`): nothing without a
/// buffer; with `free` the buffer goes back through the free slot and the buffer and capacity are
/// zeroed; nothing is in use after (the exe's loop over the items has no destructor to run).
pub fn clear(e: &mut Engine, this: Ptr, free_buffer: bool) {
    let t = this.addr();
    let buffer = word(e, t + BUFFER);
    if buffer == 0 {
        return;
    }
    if free_buffer {
        free(e, t, buffer);
        e.mem.set_u32(t + BUFFER, 0);
        e.mem.set_u32(t + RESERVED, 0);
    }
    e.mem.set_u32(t + SIZE, 0);
}
