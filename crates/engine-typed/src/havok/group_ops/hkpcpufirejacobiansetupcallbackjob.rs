use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIRE_CALLBACKS: u32 = 0x00d9_2900;
const LABEL_ST_CONSTRAINT_CALLBACKS: u32 = 0x010d_3edc;
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_JOB_END: u32 = 0x0107_6f38;
const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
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
// Typed from 00d94c40
pub fn hk_cpu_fire_jacobian_setup_callback_job(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    let owner = owner.addr();
    let job = job.addr();
    let set = e.mem.u32(job + 0x18);
    e.with_stack(0x80, |e, input| {
        let input = input.addr();
        for word in 0..0x20 {
            let value = e.mem.u32(owner + 0x10 + 4 * word);
            e.mem.set_u32(input + 4 * word, value);
        }
        if e.mem.i32(set + 0x74) > 0 {
            profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_CONSTRAINT_CALLBACKS);
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(set + 0x74) {
                let list = e.mem.u32(set + 0x70);
                let item = e.mem.u32(list.wrapping_add(index.wrapping_mul(8)));
                let target = e.mem.u32(item);
                let word = e.mem.u32(item + 0x1c);
                e.mem.set_u32(input + 0x60, target);
                e.mem.set_u32(input + 0x64, word);
                for (field, source) in [(0x30, item + 4), (0x34, item + 8)] {
                    let object = e.mem.u32(source);
                    let sum = e.mem.u32(object + 0xa4).wrapping_add(e.mem.u32(set + 0x30));
                    e.mem.set_u32(input + field, sum);
                }
                for (field, source) in [(0x38, 0x14), (0x3c, 0x18)] {
                    let object = e.mem.u32(e.mem.u32(item) + source);
                    let word = e.mem.u32(object + 0x18);
                    e.mem.set_u32(input + field, word);
                }
                if e.mem.u8(item + 0x12) & 9 != 0 {
                    let target = e.mem.u32(item);
                    let object = e.mem.u32(target + 0xc);
                    let before = e.mem.u32(target + 0x10);
                    let mut atoms = e.mem.u32(item + 0xc);
                    while e.mem.u16(atoms) >= 0x17 {
                        atoms = e.mem.u32(atoms + 0x14);
                    }
                    e.call(FIRE_CALLBACKS, &args![object, input, atoms, 2u32]);
                    let after = e.mem.u32(e.mem.u32(item) + 0x10);
                    if before != after {
                        let list = e.mem.u32(set + 0x70);
                        let record = e.mem.u32(list.wrapping_add(index.wrapping_mul(8) + 4));
                        e.mem.set_u32(record, after);
                        let word = e.mem.u16(after + 0x10);
                        e.mem.set_u16(record + 0x14, word);
                    }
                }
                // 4d58: read again, after the callbacks above.
                if e.mem.u8(item + 0x12) & 4 != 0 {
                    let object = e.mem.u32(e.mem.u32(item) + 0xc);
                    e.vcall(object, 0x38, &args![input]);
                }
                index += 1;
            }
            let count = e.mem.u32(set + 0x74);
            let list = e.mem.u32(set + 0x70);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![list, count.wrapping_mul(8)]);
            e.mem.set_u32(set + 0x70, 0);
            e.mem.set_u32(set + 0x74, 0);
            profile_record(e, LABEL_JOB_END);
        }
    });
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
