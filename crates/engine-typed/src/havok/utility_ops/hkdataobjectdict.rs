use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dc9a20
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_96a0,
        crate::havok::hkdataobjectdict_e::hk_data_object_dict_destruct(e, this)
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dca190
pub fn deleting_destructor_ov2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_a0f0,
        crate::havok::hkdataobjectdict_j::pointer_array_destruct(e, this.addr())
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dcbf90
pub fn deleting_destructor_ov3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_8080,
        crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(e, this)
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
