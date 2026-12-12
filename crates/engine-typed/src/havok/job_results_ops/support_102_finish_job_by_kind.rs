use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const JOB_HANDLERS: [u32; 8] = [
    0x00df_993c,
    0x00df_993c,
    0x00df_9941,
    0x00df_99b1,
    0x00df_993c,
    0x00df_9952,
    0x00df_99c8,
    0x00df_99d0,
];
fn result_header(e: &mut Engine, block: u32, first: u8) {
    e.mem.set_u8(block, first);
    e.mem.set_u8(block.wrapping_add(1), 3);
    e.mem.set_u8(block.wrapping_add(2), 2);
    e.mem.set_u16(block.wrapping_add(4), 0x50);
}
// Typed from 00df9920
pub fn finish_job_by_kind(
    e: &mut Engine,
    _unused_1: u32,
    _unused_2: u32,
    job: Ptr,
    out: Ptr,
) -> u32 {
    let job = job.addr();
    let out = out.addr();
    let kind = u32::from(e.mem.u8(job));
    let counter = e.mem.u32(job.wrapping_add(0x14));
    if kind > 7 {
        return 1;
    }
    match JOB_HANDLERS[kind as usize] {
        0x00df_993c => {
            let left = e.mem.u32(counter).wrapping_sub(1);
            e.mem.set_u32(counter, left);
            if left == 0 {
                typed_call!(FAMILY,0x00df_9840, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(e, Ptr::new(job)));
            }
            1
        }
        0x00df_9941 => {
            typed_call!(FAMILY,0x00df_9840, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(e, Ptr::new(job)));
            1
        }
        0x00df_99b1 => {
            if (e.mem.u32(job.wrapping_add(0x38)) as i32) < 8 {
                typed_call!(FAMILY,0x00df_9840, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(e, Ptr::new(job)));
            }
            1
        }
        0x00df_99c8 => {
            if e.mem.u32(counter) == 0 {
                typed_call!(FAMILY,0x00df_9840, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(e, Ptr::new(job)));
            }
            1
        }
        0x00df_9952 => {
            if counter != 0 {
                let left = e.mem.u32(counter).wrapping_sub(1);
                e.mem.set_u32(counter, left);
            }
            if e.mem.u32(job.wrapping_add(0x60)) == 0 {
                typed_call!(FAMILY,0x00df_9840, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(e, Ptr::new(job)));
                return 1;
            }
            // 00df995f reads the counter even when its pointer is null, as the exe does.
            if e.mem.u32(counter) != 0 {
                return 1;
            }
            let block = out.wrapping_add(0x10);
            if block != 0 {
                let word = e.mem.u32(job.wrapping_add(0x14));
                result_header(e, block, 3);
                e.mem.set_u16(block.wrapping_add(6), 0xffff);
                e.mem.set_u32(block.wrapping_add(0x10), 0);
                e.mem.set_u32(block.wrapping_add(0x18), 0);
                e.mem.set_u8(block.wrapping_add(2), 1);
                e.mem.set_u32(block.wrapping_add(0x30), 0);
                e.mem.set_u32(block.wrapping_add(0x14), word);
            }
            e.mem.set_u32(out, 0);
            typed_call!(FAMILY,0x00df_7d00, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore::the_copy_moves_exactly_the_listed_words(e, Ptr::new(job), Ptr::new(block)));
            0
        }
        // 00df99d0: kind 7.
        _ => {
            let block = out.wrapping_add(0x10);
            if block != 0 {
                let word_60 = e.mem.u32(job.wrapping_add(0x60));
                let word_44 = e.mem.u32(job.wrapping_add(0x44));
                let word_5c = e.mem.u32(job.wrapping_add(0x5c));
                let word_54 = e.mem.u32(job.wrapping_add(0x54));
                let total = e.mem.u32(job.wrapping_add(0x48));
                let target = e.mem.u32(job.wrapping_add(0x58));
                result_header(e, block, 1);
                e.mem.set_u32(block.wrapping_add(0x10), word_5c);
                e.mem.set_u16(block.wrapping_add(6), 0xffff);
                e.mem.set_u32(block.wrapping_add(0x24), word_44);
                e.mem.set_u32(block.wrapping_add(0x1c), word_54);
                e.mem.set_u32(block.wrapping_add(0x18), 0);
                e.mem.set_u8(block.wrapping_add(2), 1);
                e.mem.set_u32(block.wrapping_add(0x14), target);
                e.mem.set_u32(block.wrapping_add(0x20), 0x40);
                e.mem.set_u32(block.wrapping_add(0x28), total);
                e.mem.set_u32(block.wrapping_add(0x34), word_60);
                // DEC; CDQ; AND EDX, 0x3f; ADD; SAR 6: a signed division by 64 toward zero.
                let blocks = if total == 0 {
                    1
                } else {
                    ((total.wrapping_sub(1) as i32) / 64).wrapping_add(1) as u32
                };
                e.mem.set_u32(target, blocks);
                for offset in [0x38u32, 0x3c, 0x40, 0x2c, 0x30] {
                    e.mem.set_u32(block.wrapping_add(offset), 0);
                }
            }
            for (to, from) in [
                (0x38u32, 0x64u32),
                (0x3c, 0x68),
                (0x40, 0x6c),
                (0x2c, 0x4c),
                (0x30, 0x50),
            ] {
                let word = e.mem.u32(job.wrapping_add(from));
                e.mem.set_u32(block.wrapping_add(to), word);
            }
            e.mem.set_u32(out, 1);
            e.mem.set_u8(out.wrapping_add(0x12), 1);
            0
        }
    }
}
