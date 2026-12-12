use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
// Typed from 00c66420
pub fn hkp_collidable_collidable_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_3b80);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66450
pub fn hkp_ray_collidable_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_3b8c);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66480
pub fn hkp_shape_collection_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_3b98);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c664b0
pub fn hkp_ray_shape_collection_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_3bac);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c664e0
pub fn hkp_broad_phase_cast_collector_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_3bb8);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66600
pub fn bhk_on_startup_callback_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010a_47b8);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66630
pub fn bhk_on_startup_callback_delete_adjustor_8(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_f470,
        crate::havok::type_info_107::destroy_and_free_if_owned_ov2(
            e,
            Ptr::new(this.addr() - 8),
            flags
        )
    )
}

// Typed from 00c66640
pub fn bhk_on_startup_callback_delete_adjustor_12(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_f470,
        crate::havok::type_info_107::destroy_and_free_if_owned_ov2(
            e,
            Ptr::new(this.addr() - 0xc),
            flags
        )
    )
}

// Typed from 00c66650
pub fn bhk_on_startup_callback_delete_adjustor_16(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_f470,
        crate::havok::type_info_107::destroy_and_free_if_owned_ov2(
            e,
            Ptr::new(this.addr() - 0x10),
            flags
        )
    )
}

// Typed from 00c66660
pub fn bhk_on_startup_callback_delete_adjustor_20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_f470,
        crate::havok::type_info_107::destroy_and_free_if_owned_ov2(
            e,
            Ptr::new(this.addr() - 0x14),
            flags
        )
    )
}
