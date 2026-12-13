use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILDER_VECTOR: u32 = 0x0126_84d0;
const BUILD_TREE: u32 = 0x00d9_d880;
const LABEL_FAST_DISTRIBUTED: u32 = 0x010d_ba54;
const SPLIT_TREE_BUILDING: u32 = 0x00df_37b0;
fn write_job_header(e: &mut Engine, job: u32, kind: u8, size: u16) {
    e.mem.set_u8(job, kind);
    e.mem.set_u8(job + 1, 3);
    e.mem.set_u8(job + 2, 1);
    e.mem.set_u16(job + 4, size);
    e.mem.set_u16(job + 6, 0xffff);
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;
const LABEL_FAST_DISTRIBUTED_SUB: u32 = 0x010d_ba74;
const INITIALIZE_BUILD_SETUP_JOBS: u32 = 0x00e2_aa70;
const LABEL_COORDINATOR: u32 = 0x010d_ba98;
// Typed from 00df7e20
pub fn hk_cpu_kd_tree_build_fast_distributed_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_FAST_DISTRIBUTED);
    let job = job.addr();
    e.with_stack(0x500, |e, frame| {
        let f = frame.addr();
        let input = f + 0x18;
        let result = f + 0x14;
        let first = e.mem.u32(job + 0x20);
        let next = e.mem.u32(job + 0x24);
        e.mem.set_u32(input, first);
        e.mem.set_u32(input + 4, next);
        let count = e.mem.i32(job + 0x38);
        if count < 8 {
            let args = args![
                input,
                e.mem.u32(job + 0x28),
                e.mem.u32(job + 0x2c),
                e.mem.u32(job + 0x3c),
                count,
                e.mem.u32(job + 0x40),
                result
            ];
            e.call(BUILD_TREE, &args);
            let results = e.mem.u32(job + 0x30);
            if results != 0 {
                for word in 0..4 {
                    let value = e.mem.u32(result);
                    e.mem.set_u32(results + 4 * word, value);
                }
            }
        } else {
            let bounds = f + 0x20;
            for offset in [0, 2, 4] {
                e.mem.set_u16(bounds + offset, 0);
                e.mem.set_u16(bounds + 8 + offset, 0xffff);
            }
            let outputs = f + 0x1d0;
            for k in 0..4 {
                let output = outputs + 0x50 * k;
                e.mem.set_u32(output, f + 0x1b0 + 8 * k);
                e.mem.set_u32(output + 8, 0xffff_ffff);
                copy_vec(e, BUILDER_VECTOR, output + 0x40);
            }
            let args = args![
                input,
                e.mem.u32(job + 0x28),
                e.mem.u32(job + 0x3c),
                count,
                outputs,
                e.mem.u32(job + 0x34),
                bounds
            ];
            e.call(SPLIT_TREE_BUILDING, &args);
            let total = e.mem.i32(job + 0x40);
            let share = total.wrapping_add((total >> 31) & 3) >> 2;
            let step = (share & 1).wrapping_add(share);
            let entries = e.mem.u32(job + 0x28);
            let counters = e.mem.u32(job + 0x34);
            let results = e.mem.u32(job + 0x30);
            let mut skipped = 8u32;
            for k in 0..4 {
                let block = f + 0x30 + 0x60 * k;
                let output = outputs + 0x50 * k;
                let pair = e.mem.u32(output);
                write_job_header(e, block, 4, 0x60);
                e.mem.set_u32(block + 0x18, 0);
                for offset in [0x10, 0x14] {
                    let value = e.mem.u32(job + offset);
                    e.mem.set_u32(block + offset, value);
                }
                e.mem
                    .set_u32(block + 0x20, entries.wrapping_add(skipped.wrapping_mul(8)));
                let value = e.mem.u32(job + 0x2c);
                e.mem.set_u32(block + 0x24, value);
                for (to, from) in [(0x28, 4), (0x34, 0xc), (0x38, 0x10), (0x54, 8)] {
                    let value = e.mem.u32(output + from);
                    e.mem.set_u32(block + to, value);
                }
                for (to, from) in [(0x2c, 0), (0x30, 4)] {
                    let value = e.mem.u32(pair + from);
                    e.mem.set_u32(block + to, value);
                }
                copy_vec(e, output + 0x20, block + 0x40);
                let slot = if results == 0 { 0 } else { results + 4 * k };
                e.mem.set_u32(block + 0x50, slot);
                let size = if k == 3 {
                    total.wrapping_sub(share.wrapping_mul(3))
                } else {
                    share
                };
                e.mem.set_i32(block + 0x58, size);
                let counter = counters + 4 * k;
                let advanced = e.mem.i32(counter).wrapping_add(step);
                e.mem.set_i32(counter, advanced);
                skipped = skipped.wrapping_add(advanced as u32);
            }
            let flag = e.mem.u32(job + 0x14);
            e.mem.set_u32(flag, 4);
            let token = typed_call!(
                FAMILY,
                0x00d0_4400,
                crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(
                    e,
                    Ptr::new(second),
                    f + 0x310
                )
            );
            for k in 0..4 {
                typed_call!(
                    FAMILY,
                    0x00d0_4b00,
                    crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_queue_locked(
                        e,
                        Ptr::new(second),
                        Ptr::new(token),
                        Ptr::new(f + 0x30 + 0x60 * k),
                        0u32
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00d0_4420,
                crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(
                    e,
                    Ptr::new(second),
                    token
                )
            );
        }
    });
    let done = typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32));
    profile_record(e, PROFILE_END);
    done
}

// Typed from 00df8440
pub fn hk_cpu_kd_tree_build_fast_distributed_sub_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_FAST_DISTRIBUTED_SUB);
    let job = job.addr();
    let done = e.with_stack(0x1c0, |e, frame| {
        let f = frame.addr();
        for (to, from) in [
            (0x28, 0x2c),
            (0x2c, 0x30),
            (0x34, 0x28),
            (0x38, 0x54),
            (0x3c, 0x34),
            (0x40, 0x38),
        ] {
            let value = e.mem.u32(job + from);
            e.mem.set_u32(f + to, value);
        }
        e.mem.set_u32(f + 0x30, f + 0x28);
        copy_vec(e, job + 0x40, f + 0x50);
        copy_vec(e, BUILDER_VECTOR, f + 0x70);
        typed_call!(FAMILY,0x00df_3110, crate::havok::scalar::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(e, Ptr::new(f + 0x80)));
        let input = e.mem.u32(job + 0x20);
        e.mem.set_u32(f + 0x1c, input);
        e.mem.set_u32(f + 0x20, 1);
        let size = e.mem.u32(job + 0x58);
        e.mem.set_u32(f + 0x24, size);
        e.mem.set_u32(f + 0x60, f + 0x80);
        let args = args![
            f + 0x30,
            f + 0x1c,
            e.mem.u32(job + 0x24),
            f + 0x20,
            f + 0x24
        ];
        let built = e.call(BUILD_TREE_RECURSIVE, &args).u32();
        let out = e.mem.u32(job + 0x50);
        e.mem.set_u32(out, built.wrapping_add(2));
        let done = typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32));
        typed_call!(FAMILY,0x00df_3160, crate::havok::registry::hk_kd_tree_builder_sparse_writer_flush(e, Ptr::new(f + 0x80)));
        done
    });
    profile_record(e, PROFILE_END);
    done
}

// Typed from 00df8570
pub fn hk_cpu_kd_tree_build_coordinator_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_COORDINATOR);
    let job = job.addr();
    e.with_stack(0x400, |e, frame| {
        let f = frame.addr();
        let jobs = f + 0x20;
        for k in 0..4 {
            let at = jobs + 0x70 * k;
            write_job_header(e, at, 5, 0x70);
            for offset in [0x10, 0x14, 0x18, 0x30, 0x60] {
                e.mem.set_u32(at + offset, 0);
            }
        }
        let count = e.mem.i32(job + 0x38).min(4);
        let flag = e.mem.u32(job + 0x14);
        e.mem.set_i32(flag, count);
        if count > 0 {
            for offset in [
                0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
            ] {
                let value = e.mem.u32(job + offset);
                e.mem.set_u32(jobs + offset, value);
            }
            e.mem.set_u32(jobs + 0x60, 1);
            let args = args![
                e.mem.u32(job + 0x50),
                e.mem.u32(job + 0x38),
                e.mem.u32(job + 0x20),
                e.mem.u32(job + 0x10),
                count,
                jobs
            ];
            e.call(INITIALIZE_BUILD_SETUP_JOBS, &args);
            let token = typed_call!(
                FAMILY,
                0x00d0_4400,
                crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(
                    e,
                    Ptr::new(second),
                    f + 0x1e0
                )
            );
            for k in 0..count as u32 {
                typed_call!(
                    FAMILY,
                    0x00d0_4b00,
                    crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_queue_locked(
                        e,
                        Ptr::new(second),
                        Ptr::new(token),
                        Ptr::new(jobs + 0x70 * k),
                        0u32
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00d0_4420,
                crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(
                    e,
                    Ptr::new(second),
                    token
                )
            );
        }
    });
    let done = typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32));
    profile_record(e, PROFILE_END);
    done
}
