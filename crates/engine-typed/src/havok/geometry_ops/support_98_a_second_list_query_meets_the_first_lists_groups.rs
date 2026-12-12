use engine_core::prelude::*;
struct PairSink {
    cursor: u32,
    end: u32,
    overflow: u32,
}
fn sweep_groups(
    e: &mut Engine,
    mut group: u32,
    query: u32,
    query_first: bool,
    sink: &mut PairSink,
) {
    let min_y = e.mem.u32(query + 4);
    let min_z = e.mem.u32(query + 8);
    let max_x = e.mem.u32(query + 0x10);
    let max_y = e.mem.u32(query + 0x14);
    let max_z = e.mem.u32(query + 0x18);
    loop {
        let node = |index: u32, word: u32| group + 0x20 * index + 4 * word;
        let mut miss = [0u32; 4];
        for index in 0..4u32 {
            let low_y = e.mem.u32(node(index, 1));
            let low_z = e.mem.u32(node(index, 2));
            let high_y = e.mem.u32(node(index, 5));
            let high_z = e.mem.u32(node(index, 6));
            miss[index as usize] = (max_y.wrapping_sub(low_y)
                | max_z.wrapping_sub(low_z)
                | high_y.wrapping_sub(min_y)
                | high_z.wrapping_sub(min_z))
                & SIGN_BIT;
        }
        if miss[0] & miss[1] & miss[2] & miss[3] == 0 {
            for index in 0..4u32 {
                if miss[index as usize] != 0 {
                    continue;
                }
                if index != 0 && e.mem.u32(node(index, 0)) > max_x {
                    continue;
                }
                let tag = e.mem.u32(node(index, 3));
                let own = e.mem.u32(query + 0xc);
                if query_first {
                    sink.push(e, own, tag);
                } else {
                    sink.push(e, tag, own);
                }
            }
        }
        group = group.wrapping_add(0x80);
        if e.mem.u32(group) >= max_x {
            break;
        }
    }
}
const SIGN_BIT: u32 = 0x8000_0000;
// Typed from 00db00f0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn a_second_list_query_meets_the_first_lists_groups(
    e: &mut Engine,
    mut first: u32,
    mut first_count: i32,
    mut second: u32,
    mut second_count: i32,
    out: u32,
    max_pairs: i32,
    overflow: u32,
) -> i32 {
    let mut sink = PairSink {
        cursor: out,
        end: out.wrapping_add((max_pairs as u32).wrapping_mul(8)),
        overflow,
    };
    e.mem.set_u32(overflow, 0);
    loop {
        let first_start = e.mem.u32(first);
        let second_start = e.mem.u32(second);

        let remaining = if first_start > second_start {
            let query_end = e.mem.u32(second + 0x10);
            if first_start < query_end {
                sweep_groups(e, first, second, false, &mut sink);
            }
            second = second.wrapping_add(0x20);
            second_count = second_count.wrapping_sub(1);
            second_count
        } else {
            let query_end = e.mem.u32(first + 0x10);
            if second_start < query_end {
                sweep_groups(e, second, first, true, &mut sink);
            }
            first = first.wrapping_add(0x20);
            first_count = first_count.wrapping_sub(1);
            first_count
        };
        if remaining <= 0 {
            break;
        }
    }
    (sink.cursor.wrapping_sub(out) as i32) >> 3
}
impl PairSink {
    /// Writes the pair `(first, second)` when there is room, else counts it as lost.
    fn push(&mut self, e: &mut Engine, first: u32, second: u32) {
        if self.cursor < self.end {
            e.mem.set_u32(self.cursor, first);
            e.mem.set_u32(self.cursor + 4, second);
            self.cursor = self.cursor.wrapping_add(8);
        } else {
            let lost = e.mem.u32(self.overflow);
            e.mem.set_u32(self.overflow, lost.wrapping_add(1));
        }
    }
}
