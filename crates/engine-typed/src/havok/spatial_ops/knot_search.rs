use engine_core::prelude::*;
fn knot(e: &Engine, table: Ptr, i: i32) -> f32 {
    let base = e.mem.u32(table.addr());
    e.mem.f32(base.wrapping_add((i as u32).wrapping_mul(4)))
}
// Typed from 00e54750
pub fn lower_bound(e: &mut Engine, u: f32, table: Ptr, last: i32) -> i32 {
    if knot(e, table, last) < u {
        return last.wrapping_add(1);
    }
    if knot(e, table, 0) >= u {
        return 0;
    }
    let mut low = 0;
    let mut high = last;
    while high.wrapping_sub(low) > 1 {
        let mid = low.wrapping_add(high) / 2;
        if knot(e, table, mid) >= u {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}
// Typed from 00e547d0
pub fn multiplicity(e: &mut Engine, first: i32, last: i32, table: Ptr) -> i32 {
    let v = knot(e, table, first);
    let mut n = 0i32;
    for i in first..=last {
        if knot(e, table, i) != v {
            break;
        }
        n = n.wrapping_add(1);
    }
    for i in (0..first).rev() {
        if knot(e, table, i) != v {
            break;
        }
        n = n.wrapping_add(1);
    }
    n
}
// Typed from 00e54840
pub fn distinct_count(e: &mut Engine, table: Ptr, last: i32) -> i32 {
    let mut count = 1i32;
    for i in 0..last {
        if knot(e, table, i) != knot(e, table, i + 1) {
            count = count.wrapping_add(1);
        }
    }
    count
}
// Typed from 00e548f0
pub fn mark_change(e: &mut Engine, out: Ptr, i: i32, table: Ptr, last: i32) -> Ptr {
    let changed = i == last || knot(e, table, i) != knot(e, table, i.wrapping_add(1));
    e.mem.set_u8(out.addr(), u8::from(changed));
    out
}
// Typed from 00e54930
pub fn minimum_index(e: &mut Engine, table: Ptr, count: i32) -> i32 {
    if count <= 0 {
        return -1;
    }
    let mut best = 0;
    for i in 1..count {
        if knot(e, table, i) < knot(e, table, best) {
            best = i;
        }
    }
    best
}
