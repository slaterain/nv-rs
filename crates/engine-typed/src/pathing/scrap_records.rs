//! The navmesh obstacle's vertex and edge records: their constructors and the scrap heap
//! allocators that place them.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::obstacle_geometry::record_is_settled;
use super::FAMILY;
use crate::animation;

/// Callees: `ScrapHeap::Allocate` on the heap at `this + 0xC` (`(size, alignment)`, the alignment
/// word at `010a2720`), the placement step (`006e6da0`, `(size, block)`) and the edge's member
/// constructor `006240d0`.
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const PLACE: u32 = 0x006e_6da0;
const MEMBER_CONSTRUCTOR: u32 = 0x0062_40d0;

/// A `size`-byte block from the scrap heap at `this + 0xC` and the placement step on it:
/// (block, placed).
fn scrap_block(e: &mut Engine, this: Ptr, size: u32) -> (u32, u32) {
    let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
    let block = e
        .call(
            SCRAP_HEAP_ALLOCATE,
            &args![this.addr() + 0xc, size, alignment],
        )
        .u32();
    let placed = e.call(PLACE, &args![size, block]).u32();
    (block, placed)
}

// Typed from 006bf480
/// The 8-byte vertex record constructor (`thiscall`): the 16-bit index, the flag bytes at +2 to
/// +4, and the bytes at +5 and +6 cleared. Returns `this`.
pub fn vertex_new(
    e: &mut Engine,
    this: Ptr,
    index: u16,
    flag_2: u8,
    flag_3: u8,
    flag_4: u8,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at, index);
    e.mem.set_u8(at + 2, flag_2);
    e.mem.set_u8(at + 3, flag_3);
    e.mem.set_u8(at + 4, flag_4);
    e.mem.set_u8(at + 5, 0);
    e.mem.set_u8(at + 6, 0);
    this
}

// Typed from 006bf3c0
/// An 8-byte block from the scrap heap at `this + 0xC`, constructed as a vertex record
/// ([`vertex_new`]) when the placement step answers it, and its byte at +5 set to whether it is
/// settled ([`record_is_settled`]). Returns the block.
pub fn vertex_alloc(
    e: &mut Engine,
    this: Ptr,
    index: u16,
    flag_2: u8,
    flag_3: u8,
    flag_4: u8,
) -> Ptr {
    let (block, placed) = scrap_block(e, this, 8);
    if placed != 0 {
        typed_call!(
            FAMILY,
            0x006b_f480,
            vertex_new(e, Ptr::new(placed), index, flag_2, flag_3, flag_4)
        );
    }
    let settled = typed_call!(
        FAMILY,
        0x006b_f1d0,
        record_is_settled(e, this, Ptr::new(block))
    );
    e.mem.set_u8(block.wrapping_add(5), u8::from(settled));
    Ptr::new(block)
}

// Typed from 006bf570
/// The 0x30-byte edge record constructor (`thiscall`): the members at +0x1C (`00633c90(0)`) and
/// +0x20 (`006240d0`) constructed, then the three words and the 16-bit and byte fields set.
/// Returns `this`.
pub fn edge_new(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> Ptr {
    let at = this.addr();
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(at + 0x1c), Ptr::NULL)
    );
    e.call(MEMBER_CONSTRUCTOR, &args![at + 0x20]);
    e.mem.set_u32(at, first);
    e.mem.set_u32(at + 4, second);
    for offset in [8u32, 0xa, 0xc, 0xe] {
        e.mem.set_u16(at + offset, 0xffff);
    }
    e.mem.set_u32(at + 0x10, third);
    e.mem.set_u16(at + 0x16, 0);
    e.mem.set_u8(at + 0x18, 0);
    e.mem.set_u8(at + 0x19, 0);
    e.mem.set_u16(at + 0x14, 0xffff);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u16(at + 0x24, 0xffff);
    e.mem.set_u32(at + 0x28, u32::MAX);
    e.mem.set_u16(at + 0x2c, 0xffff);
    e.mem.set_u8(at + 0x2e, 0);
    this
}

// Typed from 006bf4d0
/// A 0x30-byte block from the scrap heap at `this + 0xC`, constructed as an edge record
/// ([`edge_new`]) when the placement step answers it. Returns the block.
pub fn edge_alloc(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> Ptr {
    let (block, placed) = scrap_block(e, this, 0x30);
    if placed != 0 {
        typed_call!(
            FAMILY,
            0x006b_f570,
            edge_new(e, Ptr::new(placed), first, second, third)
        );
    }
    Ptr::new(block)
}
