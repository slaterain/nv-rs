use engine_core::prelude::*;

// Typed from 00dfb490
pub fn hk_memory_resource_handle_external_link_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    e.call(0x00cb_0c00, &args![object.addr() + 4]);
    e.call(0x00cb_0c00, &args![object]);
}

// Typed from 00dfb570
pub fn hka_wavelet_compressed_animation_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_dc5c);
    if flag != 0 {
        e.call(0x00e2_fc10, &args![object]);
    }
}
