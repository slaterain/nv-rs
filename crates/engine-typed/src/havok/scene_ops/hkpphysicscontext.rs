use engine_core::prelude::*;
const ACTION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b230;
const ACTION_LISTENER_VTABLE: u32 = 0x010c_b1d4;
const CONSTRAINT_LISTENER_FINAL_VTABLE: u32 = 0x010c_b240;
const CONSTRAINT_LISTENER_VTABLE: u32 = 0x010c_b1e4;
const CONTEXT_VTABLE: u32 = 0x010c_b2b4;
const DELETION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b294;
const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const ENTITY_LISTENER_FINAL_VTABLE: u32 = 0x010c_b278;
const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
const PHANTOM_LISTENER_FINAL_VTABLE: u32 = 0x010c_b260;
const PROCESS_CONTEXT_BASE_VTABLE: u32 = 0x010c_b220;
const PROCESS_CONTEXT_VTABLE: u32 = 0x010c_b2a4;
const WORLD_DELETION_LISTENER_VTABLE: u32 = 0x010c_b1c4;
const OPERATOR_DELETE: u32 = 0x0040_1030;
// Typed from 00cd25d0
pub fn the_constructor_builds_the_vtables_and_the_empty_arrays(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, PROCESS_CONTEXT_BASE_VTABLE);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x10, me + 0x1c);
    e.mem.set_u32(me + 0x18, 0x8000_0006);
    e.mem.set_u32(me + 0x3c, 0x8000_0006);
    e.mem.set_u32(me + 0x38, 0);
    e.mem.set_u32(me + 0x34, me + 0x40);
    e.mem.set_u32(me + 0x58, WORLD_DELETION_LISTENER_VTABLE);
    e.mem.set_u32(me + 0x5c, ENTITY_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + 0x60, PHANTOM_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + 0x64, CONSTRAINT_LISTENER_VTABLE);
    e.mem.set_u32(me + 0x68, ACTION_LISTENER_VTABLE);
    e.mem.set_u32(me, CONTEXT_VTABLE);
    e.mem.set_u32(me + 8, PROCESS_CONTEXT_VTABLE);
    e.mem.set_u32(me + 0x58, DELETION_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x5c, ENTITY_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x60, PHANTOM_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x64, CONSTRAINT_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + 0x68, ACTION_LISTENER_FINAL_VTABLE);
    for array in [0x6c, 0x78, 0x84] {
        e.mem.set_u32(me + array, 0);
        e.mem.set_u32(me + array + 4, 0);
        e.mem.set_u32(me + array + 8, 0x8000_0000);
    }
    this
}

// Typed from 00cd2870
pub fn hk_process_context_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00cd_27f0, &args![this.addr()]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this.addr()]);
    }
    this
}
