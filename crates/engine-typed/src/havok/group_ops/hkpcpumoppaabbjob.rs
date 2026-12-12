use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const LABEL_TT_MOPP_AABB_QUERY: u32 = 0x010d_b998;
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
// Typed from 00df7010
pub fn hk_cpu_mopp_aabb_query_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_TT_MOPP_AABB_QUERY);
    let job = job.addr();
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        // The query block, the array (data, size, capacity word) and the machine object.
        let block = f + 0x20;
        let array = f + 0x14;
        let machine = f + 0x60;
        for word in 0..4 {
            let value = e.mem.u32(job + 0x20 + 4 * word);
            e.mem.set_u32(block + 0x10 + 4 * word, value);
        }
        let limit = e.mem.u32(job + 0x30);
        e.mem.set_u32(block + 0x20, limit);
        e.mem.set_u32(block + 0x24, 0x200);
        e.mem.set_u32(block + 0x28, 0x200);
        e.mem.set_u8(block + 0x2c, 2);
        let mut index = 0;
        while index < e.mem.i32(job + 0x3c) {
            let entry = e.mem.u32(job + 0x38).wrapping_add(0x30 * index as u32);
            let keys = e.mem.u32(entry + 0x20);
            e.mem.set_u32(array, keys);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_1000);
            typed_call!(
                FAMILY,
                0x00dd_1da0,
                crate::havok::mopp::obb_query_aabb(
                    e,
                    Ptr::new(machine),
                    Ptr::new(block),
                    Ptr::new(entry),
                    Ptr::new(array)
                )
            );
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let size = e.mem.u32(array + 4);
            if size == e.mem.u32(array + 8) & CAPACITY_MASK {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(array),
                        4u32 as i32
                    )
                );
            }
            let slot = e
                .mem
                .u32(array)
                .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
            if slot != 0 {
                e.mem.set_u32(slot, 0xffff_ffff);
            }
            let grown = e.mem.u32(array + 4).wrapping_add(1);
            e.mem.set_u32(array + 4, grown);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if capacity as i32 >= 0 {
                let data = e.mem.u32(array);
                e.vcall(
                    allocator,
                    0x10,
                    &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
                );
            }
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 8, EMPTY_CAPACITY);
            index += 1;
        }
    });
    profile_record(e, PROFILE_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
