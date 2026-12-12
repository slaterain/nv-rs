use engine_core::prelude::*;
const SPLIT_CASES: [SplitCase; 5] = [
    (0x34, 0x3c, 0x38, 0x30),
    (0x24, 0x2c, 0x28, 0x20),
    (0x30, 0x38, 0x34, 0x10),
    (0x30, 0x38, 0x34, 0x40),
    (0x20, 0x28, 0x24, 0x30),
];
type SplitCase = (u32, u32, u32, u32);
// Typed from 00df7ad0
pub fn copies_the_job_and_splits_it(
    e: &mut Engine,
    _unused_1: u32,
    _unused_2: u32,
    job: Ptr,
    split: Ptr,
) -> u32 {
    let job = job.addr();
    let split = split.addr();
    for offset in (0..0x80u32).step_by(4) {
        let value = e.mem.u32(job.wrapping_add(offset));
        e.mem.set_u32(split.wrapping_add(offset), value);
    }
    let kind = e.mem.u8(job);
    if kind > 4 {
        return 0;
    }
    let (count, total, items, size) = SPLIT_CASES[usize::from(kind)];
    let first = e.mem.u32(job.wrapping_add(count));
    if (e.mem.u32(job.wrapping_add(total)) as i32) <= first as i32 {
        return 0;
    }
    e.mem.set_u32(split.wrapping_add(total), first);
    let count_now = e.mem.u32(job.wrapping_add(count));
    let left = e.mem.u32(job.wrapping_add(total)).wrapping_sub(count_now);
    e.mem.set_u32(job.wrapping_add(total), left);
    let moved = e
        .mem
        .u32(job.wrapping_add(items))
        .wrapping_add(count_now.wrapping_mul(size));
    e.mem.set_u32(job.wrapping_add(items), moved);
    1
}
