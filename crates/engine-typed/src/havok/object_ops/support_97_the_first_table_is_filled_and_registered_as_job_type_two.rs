use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00da3400
pub fn the_first_table_is_filled_and_registered_as_job_type_two(e: &mut Engine, queue: u32) {
    e.mem.set_u32(0x0126_9afc, 0x00df_79d0);
    e.mem.set_u32(0x0126_9b00, 0x00df_7340);
    e.mem.set_u32(0x0126_9af0, 0x00df_7010);
    e.mem.set_u32(0x0126_9af4, 0x00df_6f80);
    e.mem.set_u32(0x0126_9af8, 0x00df_6b50);
    e.mem.set_u32(0x0126_9b04, 0x00df_6950);
    e.mem.set_u32(0x0126_9b08, 0x00df_6850);
    typed_call!(
        FAMILY,
        0x00d0_44c0,
        crate::havok::scalar::set_job_handlers(
            e,
            Ptr::new(queue),
            2u32,
            0x0126_9af0u32,
            7u32,
            0x00df_7ad0u32,
            0x00df_7a90u32
        )
    );
}

// Typed from 00da3480
pub fn the_second_table_is_filled_and_registered_as_job_type_three(e: &mut Engine, queue: u32) {
    e.mem.set_u32(0x0126_9ad0, 0x00df_94b0);
    e.mem.set_u32(0x0126_9ad4, 0x00df_8df0);
    e.mem.set_u32(0x0126_9ad8, 0x00df_7d60);
    e.mem.set_u32(0x0126_9adc, 0x00df_7e20);
    e.mem.set_u32(0x0126_9ae0, 0x00df_8440);
    e.mem.set_u32(0x0126_9ae4, 0x00df_8800);
    e.mem.set_u32(0x0126_9ae8, 0x00df_8570);
    e.mem.set_u32(0x0126_9aec, 0x00df_7c00);
    typed_call!(
        FAMILY,
        0x00d0_44c0,
        crate::havok::scalar::set_job_handlers(
            e,
            Ptr::new(queue),
            3u32,
            0x0126_9ad0u32,
            8u32,
            0x00df_9880u32,
            0x00df_9920u32
        )
    );
}
