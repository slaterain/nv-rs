//! The path smoother's arrays (the `pathsmoother` unit of `fallout shared/pathfinding`): the
//! `BSSimpleArray` and `BSScrapArray` destructor bodies, the scrap-heap allocate and reallocate,
//! the constructors, the 16-byte push and the scalar deleting destructors.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The vtable of the `BSSimpleArray<PathSmoother::AvoidNode,1024>` destructor body (`0106d88c`),
/// of `BSScrapArray<PathSmoother::AvoidNode,1024>` (`0106d878`) and of
/// `BSScrapArray<bool,1024>` (`0106c990`).
const ARRAY_VTABLE: u32 = 0x0106_d88c;
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d878;
const SCRAP_BOOL_ARRAY_VTABLE: u32 = 0x0106_c990;
/// `00401030` (cdecl: block): frees a block.
const FREE_BLOCK: u32 = 0x0040_1030;
/// `ScrapHeap::Allocate` (`00aa54a0`) and `ScrapHeap::Deallocate` (`00aa5610`).
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
/// The alignment word the scrap arrays allocate with (`010a2720`).
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// `00401020` (no arguments): the memory manager; `00aa42e0` on it is the thread's scrap heap.
const MEMORY_MANAGER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// `0076b610` (`thiscall`): a byte of an array; `009a4320` (`thiscall`): moves items.
const ARRAY_CHECK: u32 = 0x0076_b610;
const MOVE_ITEMS: u32 = 0x009a_4320;
/// The destructor bodies `PathSmoother::~PathSmoother` and the scalar deleting destructors run.
const DESTRUCT_ED510: u32 = 0x006e_d510;
const PATH_EDGE_DTOR_BODY: u32 = 0x006f_25b0;
const PATH_EDGE_SCRAP_DTOR_BODY: u32 = 0x006f_25d0;
const UNIQUE_VERT_DTOR_BODY: u32 = 0x006f_26d0;
const UNIQUE_VERT_SCRAP_DTOR_BODY: u32 = 0x006f_26f0;
const BOUNDS_EDGE_DTOR_BODY: u32 = 0x006f_27f0;
const BOUNDS_EDGE_SCRAP_DTOR_BODY: u32 = 0x006f_2810;
const LOCATION_SCRAP_DTOR_BODY: u32 = 0x006f_2bb0;
const SCRAP_HEAP_DTOR_BODY: u32 = 0x0098_2610;
/// `0069b940` (`thiscall`, `RET 8`: reserve, size): an array's initialisation.
const ARRAY_B_INIT: u32 = 0x0069_b940;

/// The arrays of element pointers at `array` (`0044ddc0`, `00877a30`): with `destroy`, each
/// element's `006ed4e0(element, 0)`; then each element is given back to the scrap heap at `+0x30`.
fn release_elements(e: &mut Engine, base: u32, array: u32, destroy: bool) {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + array)) {
        if destroy {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, base + array, index)
            );
            let element = e.mem.u32(slot);
            typed_call!(
                FAMILY,
                0x006e_d4e0,
                element_delete_ed4e0(e, Ptr::new(element), 0)
            );
        }
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, base + array, index)
        );
        let element = e.mem.u32(slot);
        e.call(SCRAP_HEAP_DEALLOCATE, &args![base + 0x30, element]);
        index += 1;
    }
}

/// Releases the array at `array` (`008454f0` with 1).
fn release_array(e: &mut Engine, array: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, Ptr::new(array), 1)
    );
}

/// A scalar deleting destructor: the body `body` on `this`, then the block freed (`00401030`)
/// when bit 0 of `flags` is set. Returns `this`.
fn scalar_delete(e: &mut Engine, this: Ptr, flags: u32, body: u32) -> Ptr {
    if body == 0x006f_2e00 {
        typed_call!(FAMILY, 0x006f_2e00, avoid_array_dtor_2e00(e, this));
    } else if body == 0x006f_2e40 {
        typed_call!(FAMILY, 0x006f_2e40, avoid_scrap_array_dtor_2e40(e, this));
    } else {
        e.call(body, &args![this]);
    }
    if flags & 1 != 0 {
        e.call(FREE_BLOCK, &args![this]);
    }
    this
}

/// `ScrapHeap::Allocate` on the array's scrap heap (`+0x10`) for `bytes`, with the alignment
/// word at `010a2720`.
fn scrap_allocate(e: &mut Engine, this: Ptr, bytes: u32) -> u32 {
    let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + 0x10);
    e.call(SCRAP_HEAP_ALLOCATE, &args![heap, bytes, alignment])
        .u32()
}

/// The shared body of the `_Reallocate`s: a new block for `count` elements of `size` bytes, the
/// current elements copied from `old` (`00401460`), the old block given back. Returns the new
/// block.
fn scrap_reallocate(e: &mut Engine, this: Ptr, old: u32, count: u32, size: u32) -> u32 {
    let block = scrap_allocate(e, this, count.wrapping_mul(size));
    let used = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, Ptr::new(block), Ptr::new(old), used.wrapping_mul(size))
    );
    let heap = e.mem.u32(this.addr() + 0x10);
    e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, old]);
    block
}

// Typed from 006f2e00
/// The `BSSimpleArray<PathSmoother::AvoidNode,1024>` destructor body (`thiscall`): the vtable
/// `0106d88c`, then `008454f0(this, 1)`.
pub fn avoid_array_dtor_2e00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    release_array(e, this.addr());
}

// Typed from 006f2e20
/// The `BSSimpleArray<PathSmoother::AvoidNode,1024>` buffer reallocation (`thiscall(this, buffer,
/// count)`, `RET 8`; `this` unused): `0042f5d0(buffer, count * 16)`. Answers the new buffer.
pub fn avoid_buffer_realloc_2e20(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(e, buffer, count << 4)
    )
}

// Typed from 006ed220
/// `PathSmoother::~PathSmoother` (engine map; `thiscall`, plain `RET`): the elements of the
/// arrays at `+0x40` and `+0x54` destroyed and given back to the scrap heap at `+0x30` (between
/// the two, `+0x54` twice gets `_MoveItems(0, 1)` when its `0076b610` is clear), both arrays
/// released; the elements of `+0x68`, `+0x7c` and `+0x90` given back too, and the arrays
/// released; then the members destroyed in reverse.
pub fn smoother_dtor_d220(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_elements(e, base, 0x40, true);
    if !e.call(ARRAY_CHECK, &args![base + 0x54]).bool() {
        e.call(MOVE_ITEMS, &args![base + 0x54, 0u32, 1u32]);
    }
    if !e.call(ARRAY_CHECK, &args![base + 0x54]).bool() {
        e.call(MOVE_ITEMS, &args![base + 0x54, 0u32, 1u32]);
    }
    release_elements(e, base, 0x54, true);
    release_array(e, base + 0x40);
    release_array(e, base + 0x54);
    release_elements(e, base, 0x68, false);
    release_elements(e, base, 0x7c, false);
    release_array(e, base + 0x68);
    release_array(e, base + 0x7c);
    release_elements(e, base, 0x90, false);
    release_array(e, base + 0x90);
    e.call(LOCATION_SCRAP_DTOR_BODY, &args![base + 0xa4]);
    e.call(PATH_EDGE_SCRAP_DTOR_BODY, &args![base + 0x90]);
    e.call(BOUNDS_EDGE_SCRAP_DTOR_BODY, &args![base + 0x7c]);
    e.call(BOUNDS_EDGE_SCRAP_DTOR_BODY, &args![base + 0x68]);
    e.call(UNIQUE_VERT_SCRAP_DTOR_BODY, &args![base + 0x54]);
    e.call(UNIQUE_VERT_SCRAP_DTOR_BODY, &args![base + 0x40]);
    e.call(SCRAP_HEAP_DTOR_BODY, &args![base + 0x30]);
}

// Typed from 006ed4e0
/// A scalar deleting destructor (`thiscall(this, flags) -> this`): the destructor body
/// `006ed510`, then the block freed when bit 0 of `flags` is set.
pub fn element_delete_ed4e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, DESTRUCT_ED510)
}

// Typed from 006f2c10
/// `BSScrapArray<PathingLocation,1024>::_Allocate` (engine map; `thiscall(this, count)`,
/// `RET 4`): `count` 0x28-byte elements from the scrap heap at `+0x10`.
pub fn location_scrap_allocate_2c10(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    scrap_allocate(e, this, count.wrapping_mul(0x28))
}

// Typed from 006f2c40
/// `BSScrapArray<PathingLocation,1024>::_Reallocate` (engine map; `thiscall(this, old, count)`,
/// `RET 8`): a new block for `count` 0x28-byte elements, the current ones copied over, the old
/// block given back. Answers the new block.
pub fn location_scrap_realloc_2c40(e: &mut Engine, this: Ptr, old: u32, count: u32) -> u32 {
    scrap_reallocate(e, this, old, count, 0x28)
}

// Typed from 006f2ca0
/// A `BSScrapArray<bool,1024>` constructor (`thiscall(this, size)`, `RET 4`): the `BSSimpleArray`
/// part (`006d0420`), the vtable `0106c990`, the thread's scrap heap at `+0x10`, then
/// `0069b940(this, size, size)`. Returns `this`.
pub fn bool_scrap_array_new_2ca0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006d_0420,
        super::arrays::array_b_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), SCRAP_BOOL_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &[]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    e.call(ARRAY_B_INIT, &args![this, size, size]);
    this
}

// Typed from 006f2d20
/// Appends a 16-byte element (`thiscall(this, item)`, `RET 4`): a slot from `006f31f0`, the
/// element there constructed (`006f3280` with 1) and the 16 bytes copied from `item`. Returns
/// the index.
pub fn avoid_push_2d20(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006f_31f0,
        super::search::array_push(e, this.cast())
    );
    let slot = (index << 4).wrapping_add(e.mem.u32(this.addr() + 4));
    typed_call!(
        FAMILY,
        0x006f_3280,
        super::search::construct_elements_10(e, this.cast(), slot, 1)
    );
    let slot = e.mem.u32(this.addr() + 4).wrapping_add(index << 4);
    for offset in [0, 4, 8, 0xc] {
        let word = e.mem.u32(item.addr() + offset);
        e.mem.set_u32(slot + offset, word);
    }
    index
}

// Typed from 006f2d80
/// `BSScrapArray<PathSmoother::AvoidNode,1024>`'s constructor (`thiscall(this)`, plain `RET`):
/// the `BSSimpleArray` part (`006f31c0`), the vtable `0106d878`, the thread's scrap heap at
/// `+0x10`, then `006f3320(this, 0, 0)`. Returns `this`.
pub fn avoid_scrap_array_new_2d80(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006f_31c0, avoid_simple_array_new_31c0(e, this));
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let manager = e.call(MEMORY_MANAGER, &[]).u32();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    typed_call!(
        FAMILY,
        0x006f_3320,
        super::search::array_init_sized(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 006f2e40
/// `BSScrapArray<PathSmoother::AvoidNode,1024>`'s destructor body (`thiscall`, plain `RET`):
/// the vtable `0106d878`, the array released (`008454f0` with 1), then the `BSSimpleArray`
/// part's destructor body (`006f2e00`).
pub fn avoid_scrap_array_dtor_2e40(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    release_array(e, this.addr());
    typed_call!(FAMILY, 0x006f_2e00, avoid_array_dtor_2e00(e, this));
}

// Typed from 006f2ea0
/// `BSScrapArray<PathSmoother::AvoidNode,1024>::_Allocate` (engine map; `thiscall(this, count)`,
/// `RET 4`): `count` 16-byte elements from the scrap heap at `+0x10`.
pub fn avoid_scrap_allocate_2ea0(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    scrap_allocate(e, this, count << 4)
}

// Typed from 006f2ed0
/// `BSScrapArray<PathSmoother::AvoidNode,1024>::_Reallocate` (engine map;
/// `thiscall(this, old, count)`, `RET 8`): as the `PathingLocation` one, with 16-byte elements.
pub fn avoid_scrap_realloc_2ed0(e: &mut Engine, this: Ptr, old: u32, count: u32) -> u32 {
    scrap_reallocate(e, this, old, count, 0x10)
}

// Typed from 006f2f30
/// `BSSimpleArray<PathSmoother::PathEdge*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f25b0`, then freed on bit 0.
pub fn path_edge_simple_delete_2f30(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, PATH_EDGE_DTOR_BODY)
}

// Typed from 006f2f60
/// `BSScrapArray<PathSmoother::PathEdge*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f25d0`, then freed on bit 0.
pub fn path_edge_scrap_delete_2f60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, PATH_EDGE_SCRAP_DTOR_BODY)
}

// Typed from 006f2f90
/// `BSSimpleArray<PathSmoother::UniqueVert*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f26d0`, then freed on bit 0.
pub fn unique_vert_simple_delete_2f90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, UNIQUE_VERT_DTOR_BODY)
}

// Typed from 006f2fc0
/// `BSScrapArray<PathSmoother::UniqueVert*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f26f0`, then freed on bit 0.
pub fn unique_vert_scrap_delete_2fc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, UNIQUE_VERT_SCRAP_DTOR_BODY)
}

// Typed from 006f2ff0
/// `BSSimpleArray<PathSmoother::BoundsEdge*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f27f0`, then freed on bit 0.
pub fn bounds_edge_simple_delete_2ff0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, BOUNDS_EDGE_DTOR_BODY)
}

// Typed from 006f3020
/// `BSScrapArray<PathSmoother::BoundsEdge*,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f2810`, then freed on bit 0.
pub fn bounds_edge_scrap_delete_3020(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, BOUNDS_EDGE_SCRAP_DTOR_BODY)
}

// Typed from 006f3050
/// `BSScrapArray<PathingLocation,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f2bb0`, then freed on bit 0.
pub fn location_scrap_delete_3050(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, LOCATION_SCRAP_DTOR_BODY)
}

// Typed from 006f3080
/// `BSSimpleArray<PathSmoother::AvoidNode,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f2e00`, then freed on bit 0.
pub fn avoid_simple_delete_3080(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, 0x006f_2e00)
}

// Typed from 006f30b0
/// `BSScrapArray<PathSmoother::AvoidNode,1024>`'s scalar deleting destructor (engine map;
/// `thiscall(this, flags)`, `RET 4`): `006f2e40`, then freed on bit 0.
pub fn avoid_scrap_delete_30b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_delete(e, this, flags, 0x006f_2e40)
}

// Typed from 006f31c0
/// `BSSimpleArray<PathSmoother::AvoidNode,1024>`'s constructor (`thiscall(this)`, plain `RET`):
/// the vtable `0106d88c`, then `006f3320(this, 0, 0)`. Returns `this`.
pub fn avoid_simple_array_new_31c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006f_3320,
        super::search::array_init_sized(e, this.cast(), 0, 0)
    );
    this
}
