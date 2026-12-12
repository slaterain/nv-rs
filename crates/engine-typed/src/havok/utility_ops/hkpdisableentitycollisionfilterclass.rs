use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const FINAL_VTABLES: [(u32, u32); 6] = [
    (0x30, 0x0102_f13c),
    (0x14, 0x010c_3b8c),
    (0x10, 0x010c_3bac),
    (0x0c, 0x010c_3b98),
    (0x08, 0x010c_3b80),
    (0x00, 0x0102_e388),
];
const INTERIM_VTABLES: [(u32, u32); 6] = [
    (0x00, 0x010e_7700),
    (0x08, 0x010e_76f4),
    (0x0c, 0x010e_76e0),
    (0x10, 0x010e_76d4),
    (0x14, 0x010e_76c8),
    (0x30, 0x010e_76ac),
];
// Typed from 00dff930
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY,0x00e4_6900, crate::havok::utility_ops::hkpdisableentitycollisionfilterclass::destructor_detaches_the_listener_and_frees_the_entity_array(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00e46900
pub fn destructor_detaches_the_listener_and_frees_the_entity_array(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for (offset, vtable) in INTERIM_VTABLES {
        e.mem.set_u32(me + offset, vtable);
    }
    let listener = me + 0x30;
    let mut index = 0u32;
    if e.mem.i32(me + 0x38) > 0 {
        loop {
            let entity = e.mem.u32(e.mem.u32(me + 0x34) + 4 * index);
            if e.mem.u32(entity + 0x214) == 0 {
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                let record = e.vcall(allocator, 4, &args![0x10u32]).u32();
                if record != 0 {
                    e.mem.set_u32(record, 0);
                    e.mem.set_u16(record + 4, 0);
                    e.mem.set_u16(record + 6, 0x8000);
                    e.mem.set_u32(record + 8, 0);
                    e.mem.set_u16(record + 0xc, 0);
                    e.mem.set_u16(record + 0xe, 0x8000);
                }
                e.mem.set_u32(entity + 0x214, record);
            }
            let record = e.mem.u32(entity + 0x214);
            let count = u32::from(e.mem.u16(record + 0xc));
            let data = e.mem.u32(record + 8);
            let found = (0..count).any(|slot| e.mem.u32(data + 4 * slot) == listener);
            if found {
                let entity = e.mem.u32(e.mem.u32(me + 0x34) + 4 * index);
                typed_call!(FAMILY,0x00c9_c670, crate::havok::sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(e, Ptr::new(entity), listener));
            }
            index += 1;
            if index as i32 >= e.mem.i32(me + 0x38) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x3c);
    e.mem.set_u32(me + 0x38, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(me + 0x34);
        let bytes = (capacity & 0x3fff_ffff) * 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x34, 0);
    e.mem.set_u32(me + 0x3c, EMPTY_CAPACITY);
    for (offset, vtable) in FINAL_VTABLES {
        e.mem.set_u32(me + offset, vtable);
    }
}
