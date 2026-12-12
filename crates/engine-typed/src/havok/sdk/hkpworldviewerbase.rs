use engine_core::prelude::*;
const LISTENER_VTABLE: u32 = 0x010d_7f04;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_VTABLE_SECONDARY: u32 = 0x010d_1508;
const CONTEXT_ADD_LISTENER: u32 = 0x00cd_2470;
const PHYSICS_TEXT: u32 = 0x010c_b2c0;
const STRING_COMPARE: u32 = 0x00cb_0fa0;
const VIEWER_VTABLE_LISTENER: u32 = 0x010d_7f14;
const VIEWER_VTABLE_PRIMARY: u32 = 0x010d_7f44;
const VIEWER_VTABLE_SECONDARY: u32 = 0x010d_7f24;
// Typed from 00ddcc40
pub fn hkp_physics_context_world_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00ddccb0
pub fn hkp_world_viewer_base_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, BASE_VTABLE_SECONDARY);
    e.mem.set_u8(me + 0xc, 1);
    e.mem.set_u32(me + 0x20, LISTENER_VTABLE);
    e.mem.set_u32(me, VIEWER_VTABLE_PRIMARY);
    e.mem.set_u32(me + 8, VIEWER_VTABLE_SECONDARY);
    e.mem.set_u32(me + 0x20, VIEWER_VTABLE_LISTENER);
    e.mem.set_u32(me + 0x24, 0);
    let count = e.mem.i32(contexts.addr() + 4);
    let mut index = 0i32;
    if count > index {
        loop {
            let data = e.mem.u32(contexts.addr());
            let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.vcall(object, 4, &args![]).u32();
            let equal = e.call(STRING_COMPARE, &args![PHYSICS_TEXT, name]).u32() == 0;
            if equal {
                let data = e.mem.u32(contexts.addr());
                let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                // The exe tests the object for null here (giving 0), but it has just called
                // through the same pointer's vtable, so a null object never gets this far.
                let context = if object != 0 {
                    object.wrapping_sub(8)
                } else {
                    0
                };
                e.mem.set_u32(me + 0x24, context);
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let context = e.mem.u32(me + 0x24);
    if context != 0 {
        e.call(CONTEXT_ADD_LISTENER, &args![context, me + 0x20]);
        let context = e.mem.u32(me + 0x24);
        e.call(ADD_REFERENCE, &args![context]);
    }
    this
}
