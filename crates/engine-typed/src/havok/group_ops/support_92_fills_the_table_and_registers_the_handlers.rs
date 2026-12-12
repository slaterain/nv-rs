use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_HANDLER: u32 = 0x00d0_1e50;
const JOB_HANDLER_TABLE: u32 = 0x0126_8a90;
// Typed from 00d2cca0
pub fn fills_the_table_and_registers_the_handlers(e: &mut Engine, queue: Ptr) {
    for index in 0..17 {
        e.mem
            .set_u32(JOB_HANDLER_TABLE + index * 4, DEFAULT_HANDLER);
    }
    if e.mem.i32(queue.addr() + 0x60) < 2 {
        e.mem.set_i32(queue.addr() + 0x60, 2);
    }
    typed_call!(
        FAMILY,
        0x00d0_4a20,
        crate::havok::service_ops::hkjobqueue::appends_a_rule_and_recomputes_the_queues(
            e, queue, 0u32, 0xcu8, 1u32
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_44c0,
        crate::havok::scalar::set_job_handlers(
            e,
            queue,
            0u32,
            JOB_HANDLER_TABLE,
            0x11u32,
            0x00d9_6600u32,
            0x00d9_69e0u32
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_44c0,
        crate::havok::scalar::set_job_handlers(
            e,
            queue,
            1u32,
            JOB_HANDLER_TABLE,
            0x11u32,
            0x00d9_67a0u32,
            0x00d9_68e0u32
        )
    );
    typed_call!(FAMILY,0x00da_3400, crate::havok::object_ops::support_97_the_first_table_is_filled_and_registered_as_job_type_two::the_first_table_is_filled_and_registered_as_job_type_two(e, queue.addr()));
    typed_call!(FAMILY,0x00da_3480, crate::havok::object_ops::support_97_the_first_table_is_filled_and_registered_as_job_type_two::the_second_table_is_filled_and_registered_as_job_type_three(e, queue.addr()));
}
