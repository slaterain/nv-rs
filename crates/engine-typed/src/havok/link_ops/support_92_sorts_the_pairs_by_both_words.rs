use engine_core::prelude::*;
fn pair(e: &Engine, array: u32, index: i32) -> (u32, u32) {
    let at = array.wrapping_add((index as u32).wrapping_mul(8));
    (e.mem.u32(at), e.mem.u32(at.wrapping_add(4)))
}
// Typed from 00d36520
pub fn sorts_the_pairs_by_both_words(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    unused_4: u32,
) {
    visit_sorts_the_pairs_by_both_words(e, array, low, high, unused_4)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_sorts_the_pairs_by_both_words(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    unused_4: u32,
) {
    let array = array.addr();
    let mut low = low;
    loop {
        let (mut i, mut j) = (low, high);
        let pivot = pair(e, array, low.wrapping_add(high) >> 1);
        loop {
            while pair(e, array, i) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < pair(e, array, j) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let at = |index: i32| array.wrapping_add((index as u32).wrapping_mul(8));
                let (from, to) = (at(i), at(j));
                let (to_first, to_second) = (e.mem.u32(to), e.mem.u32(to + 4));
                let (from_first, from_second) = (e.mem.u32(from), e.mem.u32(from + 4));
                e.mem.set_u32(to, from_first);
                e.mem.set_u32(to + 4, from_second);
                e.mem.set_u32(from, to_first);
                e.mem.set_u32(from + 4, to_second);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if low < j {
            visit_sorts_the_pairs_by_both_words(e, Ptr::new(array), low, j, unused_4);
        }
        if i < high {
            low = i;
        } else {
            return;
        }
    }
}
