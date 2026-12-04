//! The `PathBuilder` unit's array template instances at its end: the element accessors of the
//! space, link, location and edge-location arrays, the two capacity setters, the virtual-node
//! array's add-slot and clear, and the `RET 0x10` stub `006ced60`.

use super::layout::SimpleArray;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees.
/// `00691750`: element `index` of a `BSSimpleArray<PathingLocation>` (0x28-byte elements).
const LOCATION_ELEMENT: u32 = 0x0069_1750;
/// `0072ba80`: destroys `count` 12-byte elements from `first`.
const SPACE_RANGE_DESTRUCT: u32 = 0x0072_ba80;
/// `009f6540`: reallocates a `BSSimpleArray<TeleportLink>` (0x10-byte elements).
const LINK_ARRAY_REALLOCATE: u32 = 0x009f_6540;
/// `00438b90` (`ECX` = array): a byte; nonzero when the array is full.
const ARRAY_IS_FULL: u32 = 0x0043_8b90;
/// `009a3910` (`ECX` = array): the capacity to grow to.
const ARRAY_GROWN_CAPACITY: u32 = 0x009a_3910;
/// The 0x18-byte `NavMeshEdgeLocation`.
const EDGE_LOCATION_SIZE: u32 = 0x18;
/// The 0x0c-byte `ParentSpaceNode`.
const PARENT_SPACE_NODE_SIZE: u32 = 0x0c;
/// The 0x10-byte `TeleportLink`.
const TELEPORT_LINK_SIZE: u32 = 0x10;
/// An array vtable's allocate slot.
const SLOT_ALLOCATE: u32 = 0x4;

// Typed from 006ced60
/// Returns true; the four argument words are not read (`thiscall`, `RET 0x10`).
pub fn ret_true(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> bool {
    true
}

// Typed from 006ced70
/// The first element of a `BSSimpleArray<ParentSpaceNode>` (`006a1440`).
pub fn first_space(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    typed_call!(FAMILY, 0x006a_1440, super::navmesh::entry_12(e, this, 0))
}

// Typed from 006ced90
/// The last element of a `BSSimpleArray<ParentSpaceNode>` (`006a1440`).
pub fn last_space(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    let last = e.get(this, SimpleArray::size).wrapping_sub(1);
    typed_call!(FAMILY, 0x006a_1440, super::navmesh::entry_12(e, this, last))
}

// Typed from 006cedb0
/// The last element of a `BSSimpleArray<TeleportLink>` (`00558dd0`).
pub fn last_link(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    let last = e.get(this, SimpleArray::size).wrapping_sub(1);
    typed_call!(
        FAMILY,
        0x0055_8dd0,
        super::navmesh::triangle_at(e, this, last)
    )
    .addr()
}

// Typed from 006cedd0
/// The last element of a `BSSimpleArray<PathingLocation>` (`00691750`).
pub fn last_location(e: &mut Engine, this: u32) -> u32 {
    let last = e
        .get(Ptr::<SimpleArray>::new(this), SimpleArray::size)
        .wrapping_sub(1);
    e.call(LOCATION_ELEMENT, &args![this, last]).u32()
}

// Typed from 006cedf0
/// The first element of a `BSSimpleArray<NavMeshEdgeLocation>` (`006cee10`).
pub fn first_edge(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    typed_call!(FAMILY, 0x006c_ee10, edge_element(e, this, 0))
}

// Typed from 006cee10
/// Element `index` of a `BSSimpleArray<NavMeshEdgeLocation>` (0x18 bytes each, from `pBuffer`).
pub fn edge_element(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    index
        .wrapping_mul(EDGE_LOCATION_SIZE)
        .wrapping_add(e.get(this, SimpleArray::data))
}

/// The capacity setter shared by `006cee30` and `006ceea0`: nothing when `count` is the capacity;
/// elements past `count` are destroyed (`0072ba80`) and the size cut; then `reallocate` (count,
/// size) and the new capacity.
fn set_capacity(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    count: u32,
    stride: u32,
    resize: impl Fn(&mut Engine, Ptr<SimpleArray>, u32, u32),
) {
    if count == e.get(this, SimpleArray::capacity) {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if count < size {
        let buffer = e.get(this, SimpleArray::data);
        e.call(
            SPACE_RANGE_DESTRUCT,
            &args![
                this.addr(),
                count.wrapping_mul(stride).wrapping_add(buffer),
                size.wrapping_sub(count),
            ],
        );
        e.set(this, SimpleArray::size, count);
    }
    let size = e.get(this, SimpleArray::size);
    resize(e, this, count, size);
    e.set(this, SimpleArray::capacity, count);
}

// Typed from 006cee30
/// Sets the capacity of a `BSSimpleArray<ParentSpaceNode>` (12-byte elements) to `count`
/// (`006dc590` reallocates).
pub fn reserve_spaces(e: &mut Engine, this: Ptr<SimpleArray>, count: u32) {
    set_capacity(
        e,
        this,
        count,
        PARENT_SPACE_NODE_SIZE,
        |e, this, count, size| {
            typed_call!(
                FAMILY,
                0x006d_c590,
                super::arrays::grow_dc590(e, this, count, size)
            )
        },
    );
}

// Typed from 006ceea0
/// Sets the capacity of a `BSSimpleArray<TeleportLink>` (16-byte elements) to `count`
/// (`009f6540` reallocates).
pub fn reserve_links(e: &mut Engine, this: Ptr<SimpleArray>, count: u32) {
    set_capacity(
        e,
        this,
        count,
        TELEPORT_LINK_SIZE,
        |e, this, count, size| {
            e.call(LINK_ARRAY_REALLOCATE, &args![this.addr(), count, size]);
        },
    );
}

// Typed from 006cef10
/// `BSSimpleArray<VirtualPathingNode>`: makes room for one more element (a full array allocates
/// 4 through virtual slot 4 when it has no capacity, otherwise grows to `009a3910`'s capacity
/// with `006cfe70`) and returns the new element's index (the size before).
pub fn virtual_node_add_slot(e: &mut Engine, this: Ptr<SimpleArray>) -> u32 {
    if e.call(ARRAY_IS_FULL, &args![this.addr()]).bool() {
        if e.get(this, SimpleArray::capacity) == 0 {
            let capacity = 4u32;
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, capacity);
        } else {
            let capacity = e.call(ARRAY_GROWN_CAPACITY, &args![this.addr()]).u32();
            let size = e.get(this, SimpleArray::size);
            typed_call!(
                FAMILY,
                0x006c_fe70,
                super::arrays::grow_fe70(e, this, capacity, size)
            );
            e.set(this, SimpleArray::capacity, capacity);
        }
    }
    let size = e.get(this, SimpleArray::size).wrapping_add(1);
    e.set(this, SimpleArray::size, size);
    size.wrapping_sub(1)
}

/// The clear shared by `006cefa0` and `006cf120`: destroys the elements, frees the buffer when
/// `free` (`006a8500`), size 0.
fn clear_array(e: &mut Engine, this: Ptr<SimpleArray>, free: bool) {
    if e.get(this, SimpleArray::data) == 0 {
        return;
    }
    let buffer = e.get(this, SimpleArray::data);
    let size = e.get(this, SimpleArray::size);
    typed_call!(
        FAMILY,
        0x006c_fe30,
        super::arrays::destruct_fe30(e, this.cast(), buffer, size)
    );
    if free {
        typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, this));
        e.set(this, SimpleArray::data, 0);
        e.set(this, SimpleArray::capacity, 0);
    }
    e.set(this, SimpleArray::size, 0);
}

// Typed from 006cefa0
/// Clears a `BSSimpleArray<VirtualPathingNode>` (`006cfe30` destroys the elements), freeing the
/// buffer when `free`.
pub fn clear_virtual_nodes(e: &mut Engine, this: Ptr<SimpleArray>, free: bool) {
    clear_array(e, this, free);
}
