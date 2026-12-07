//! The `BSSimpleArray<PortalEdgeSwap,1024>` (0x1C-byte elements): its append, element address and
//! allocation, and the sort and equality callbacks over the words and edge handles of the obstacle
//! cutter's undo data.

use super::layout::SimpleArray;
use super::FAMILY;
use crate::extra_data;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const ELEMENT_SIZE: u32 = 0x1c;

/// Callees: the next free index (`006bfd40`), the element-range constructor (`006bfdd0`), the
/// element's assignment (`006bfc40`) and `operator new` (`00401000`).
const NEXT_INDEX: u32 = 0x006b_fd40;
const CONSTRUCT_ELEMENTS: u32 = 0x006b_fdd0;
const ELEMENT_ASSIGN: u32 = 0x006b_fc40;
const OPERATOR_NEW: u32 = 0x0040_1000;

/// The address of element `index`.
fn element(e: &Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    index
        .wrapping_mul(ELEMENT_SIZE)
        .wrapping_add(e.get(this, SimpleArray::data))
}

// Typed from 006bf730
/// Appends `value`: the next index (`006bfd40`), one element constructed there (`006bfdd0`) and
/// `value` assigned to it (`006bfc40`). Returns the index.
pub fn append(e: &mut Engine, this: Ptr<SimpleArray>, value: u32) -> u32 {
    let index = e.call(NEXT_INDEX, &args![this]).u32();
    let at = element(e, this, index);
    e.call(CONSTRUCT_ELEMENTS, &args![this, at, 1u32]);
    let at = element(e, this, index);
    e.call(ELEMENT_ASSIGN, &args![at, value]);
    index
}

// Typed from 006bf670
/// The address of element `index`: the buffer plus `index * 0x1C`.
pub fn element_at(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    element(e, this, index)
}

// Typed from 006bf780
/// `_Allocate`: `operator new(count * 0x1C)`.
pub fn allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(ELEMENT_SIZE)])
        .u32()
}

// Typed from 006bf7b0
/// `_Reallocate`: `0042f5d0(buffer, count * 0x1C)`, its result returned.
pub fn reallocate(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0042_f5d0,
        extra_data::arrays::reallocate(e, buffer, count.wrapping_mul(ELEMENT_SIZE))
    )
}

// Typed from 006bfb30
/// Sort callback over two pointers to words: 1 when the first word is greater (unsigned), -1 when
/// it is less, else 0.
pub fn compare_words(e: &mut Engine, first: u32, second: u32) -> i32 {
    match e.mem.u32(first).cmp(&e.mem.u32(second)) {
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
    }
}

// Typed from 006bfb70
/// Equality callback over two pointers to 0xC-byte handles: [`handles_equal`].
pub fn handles_equal_callback(e: &mut Engine, first: u32, second: u32) -> u8 {
    typed_call!(
        FAMILY,
        0x006b_fb90,
        handles_equal(e, Ptr::new(first), Ptr::new(second))
    )
}

// Typed from 006bfb90
/// Whether two 0xC-byte handles are equal: the words at +0 and +8 and the 16-bit value at +4.
pub fn handles_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    let (a, b) = (this.addr(), other.addr());
    let equal = e.mem.u32(a) == e.mem.u32(b)
        && e.mem.u16(a + 4) == e.mem.u16(b + 4)
        && e.mem.u32(a + 8) == e.mem.u32(b + 8);
    u8::from(equal)
}
