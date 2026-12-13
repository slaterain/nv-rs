use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SEND_VERSION_INFORMATION: u32 = 0x00d6_1290;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cd12b0
pub fn the_sweep_deletes_the_clients_whose_first_word_is_null(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = e.mem.i32(base + 0x14).wrapping_sub(1);
    while index >= 0 {
        let first = e.mem.u32(
            e.mem
                .u32(base + 0x10)
                .wrapping_add((index as u32).wrapping_mul(8)),
        );
        if first == 0 {
            typed_call!(
                FAMILY,
                0x00cd_0e60,
                crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_delete_client(
                    e,
                    this,
                    index as u32
                )
            );
        }
        index = index.wrapping_sub(1);
    }
}

// Typed from 00cd1440
pub fn hk_visual_debugger_create_client(
    e: &mut Engine,
    this: Ptr,
    id: u32,
    stream: u32,
    version_target: u32,
) {
    let base = this.addr();
    if version_target != 0 {
        e.call(SEND_VERSION_INFORMATION, &args![version_target]);
    }
    let array = base + 0x10;
    let allocator = router_allocator(e);
    let old_size = e.mem.i32(array + 4);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    let wanted = old_size.wrapping_add(1);
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let count = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                8u32 as i32
            )
        );
    }
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, (old_size as u32).wrapping_add(1));
    let entry = data.wrapping_add((old_size as u32).wrapping_mul(8));
    e.mem.set_u32(entry, id);
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    let client = typed_call!(
        FAMILY,
        0x00d6_0f30,
        crate::havok::object_ops::hkserverprocesshandler::hk_server_process_handler_constructor(
            e,
            block,
            base + 0x1c,
            stream,
            version_target
        )
    );
    e.mem.set_u32(entry + 4, client);
    typed_call!(FAMILY,0x00d6_0d80, crate::havok::sdk::hkserverprocesshandler::registers_every_known_process_name_with_its_index(e, client));
    let mut name = 0i32;
    while name < e.mem.i32(base + 0x54) {
        let word = e.mem.u32(
            e.mem
                .u32(base + 0x50)
                .wrapping_add((name as u32).wrapping_mul(4)),
        );
        let client = e.mem.u32(entry + 4);
        let found = e.vcall(client + 8, 8, &args![word & 0xffff_fffe]).i32();
        if found >= 0 {
            let client = e.mem.u32(entry + 4);
            e.vcall(client + 8, 0x10, &args![found]);
        }
        name += 1;
    }
    let last = e.mem.u32(base + 0x14).wrapping_sub(1);
    typed_call!(
        FAMILY,
        0x00cd_0e00,
        crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_write_step(
            e, this, last, 0.0
        )
    );
}
