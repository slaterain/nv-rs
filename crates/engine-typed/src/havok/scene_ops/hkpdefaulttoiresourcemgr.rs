use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STATISTICS_LABEL: u32 = 0x010d_42f0;
const START_SIZE: u32 = 0x0002_0000;
const VTABLE: u32 = 0x010d_4310;
const COUNTER_START: u32 = 0x3e8;
const SLOT_ALLOCATE_BUFFER: u32 = 0x0c;
const SLOT_FREE_BUFFER: u32 = 0x10;
// Typed from 00d9fb40
pub fn flag_function_sets_the_byte_and_returns_its_address(
    e: &mut Engine,
    _this: Ptr,
    flag: Ptr,
    _unused_2: u32,
) -> Ptr {
    e.mem.set_u8(flag.addr(), 1);
    flag
}

// Typed from 00d9fb50
pub fn hkp_default_toi_resource_mgr_calc_content_statistics(
    e: &mut Engine,
    _this: Ptr,
    collector: u32,
    _unused_2: u32,
) {
    e.vcall(collector, 0x18, &args![STATISTICS_LABEL]);
    e.vcall(collector, 0x1c, &args![]);
}

// Typed from 00d9fb90
pub fn constructor_sets_the_version_word_the_vtable_and_the_start_size(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + 0xc, START_SIZE);
    this
}

// Typed from 00d9fbb0
pub fn hkp_default_toi_resource_mgr_begin_toi_and_setup_resources(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    _unused_2: u32,
    record: Ptr,
) -> u32 {
    let (me, record) = (this.addr(), record.addr());
    e.with_stack(4, |e, scratch| {
        e.mem.set_u32(scratch.addr(), first);
        let flag = typed_call!(FAMILY,0x00d9_fb40, crate::havok::scene_ops::hkpdefaulttoiresourcemgr::flag_function_sets_the_byte_and_returns_its_address(e, this, scratch, first)).cast::<()>();
        if e.mem.u8(flag.addr()) == 0 {
            return 1;
        }
        let start = e.mem.u32(me + 0xc);
        e.mem.set_u32(record + 0x1c, start);
        e.mem.set_u32(me + 8, start);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x18);
        e.mem.set_u32(scratch.addr(), start);
        let buffer = e
            .vcall(allocator, SLOT_ALLOCATE_BUFFER, &args![scratch.addr()])
            .u32();
        let size = e.mem.u32(scratch.addr());
        e.mem.set_u32(me + 8, size);
        e.mem.set_u32(record + 0x18, buffer);
        for offset in [8, 0xc, 4] {
            e.mem.set_u32(record + offset, COUNTER_START);
        }
        e.mem.set_u32(record + 0x10, 3);
        e.mem.set_u32(record + 0x14, 4);
        e.mem.set_u32(record, 3);
        0
    })
}

// Typed from 00d9fc30
pub fn hkp_default_toi_resource_mgr_end_toi_and_free_resources(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    record: Ptr,
) {
    let size = e.mem.u32(this.addr() + 8);
    let buffer = e.mem.u32(record.addr() + 0x18);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x18);
    e.vcall(allocator, SLOT_FREE_BUFFER, &args![buffer, size]);
}
