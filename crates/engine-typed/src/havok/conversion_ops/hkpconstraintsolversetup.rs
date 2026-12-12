use engine_core::prelude::*;

// Typed from 00d88470
pub fn constraints_fit_buffers(
    e: &mut Engine,
    out: Ptr,
    state: Ptr,
    array: Ptr,
    count: u32,
) -> Ptr {
    let at = state.addr();
    let mut sums = [e.mem.u32(at + 0x28), e.mem.u32(at + 0x38)];
    let start = array.addr();
    let end = start.wrapping_add(count.wrapping_mul(4));
    let bytes = end.wrapping_sub(start).wrapping_add(3) as i32;
    let adjust = if bytes < 0 { 3 } else { 0 };
    let pairs = bytes.wrapping_add(adjust) >> 2;
    let mut tail_total = e.mem.u32(at + 0x48);
    let mut even_total = 0u32;
    let mut odd_total = 0u32;
    let mut cursor = start;
    // The sums index and the two figures of a constraint: `[+0x1c] < 5` selects the first sum.
    let mut take = |e: &Engine, constraint: u32| -> u32 {
        let info = e.mem.u32(constraint + 0x30);
        let index = usize::from(e.mem.u8(constraint + 0x1c) >= 5);
        let uses = u32::from(e.mem.u16(info + 0x14));
        sums[index] = sums[index].wrapping_add(uses);
        u32::from(e.mem.u16(info + 0x18)).wrapping_mul(4)
    };
    if pairs >= 2 {
        let limit = end.wrapping_sub(4) as i32;
        loop {
            let first = e.mem.u32(cursor);
            even_total = even_total.wrapping_add(take(e, first));
            let second = e.mem.u32(cursor.wrapping_add(4));
            odd_total = odd_total.wrapping_add(take(e, second));
            cursor = cursor.wrapping_add(8);
            if (cursor as i32) >= limit {
                break;
            }
        }
    }
    if cursor < end {
        let last = e.mem.u32(cursor);
        tail_total = tail_total.wrapping_add(take(e, last));
    }
    let total = odd_total.wrapping_add(even_total).wrapping_add(tail_total);
    let fits = total <= e.mem.u32(at + 0x44)
        && sums[0].wrapping_add(4) <= e.mem.u32(at + 0x24)
        && sums[1].wrapping_add(4) <= e.mem.u32(at + 0x34);
    e.mem.set_u8(out.addr(), u8::from(fits));
    out
}
