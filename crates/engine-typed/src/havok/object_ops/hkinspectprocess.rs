use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_VTABLE_AT_8: u32 = 0x010d_1508;
const LISTENER_CALLBACK: u32 = 0x00dd_b5d0;
const NOT_OWNED: u32 = 0x8000_0000;
const PROCESS_VTABLE: u32 = 0x010d_7e0c;
const PROCESS_VTABLE_AT_8: u32 = 0x010d_7dec;
const PROCESS_CREATOR: u32 = 0x00dd_b710;
const PROCESS_FACTORY_GLOBAL: u32 = 0x0126_9cd0;
const PROCESS_ID_GLOBAL: u32 = 0x0126_9cd4;
const PROCESS_NAME: u32 = 0x010d_7dd4;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00ddb600
pub fn the_constructor_registers_with_the_context_and_the_destructor_undoes_it(
    e: &mut Engine,
    this: Ptr,
    contexts: u32,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u8(at + 0xc, 1);
    e.mem.set_u32(at + 8, BASE_VTABLE_AT_8);
    e.mem.set_u32(at, PROCESS_VTABLE);
    e.mem.set_u32(at + 8, PROCESS_VTABLE_AT_8);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u32(at + 0x24, 0);
    e.mem.set_u32(at + 0x28, NOT_OWNED);
    let context = if e.mem.i32(contexts + 4) > 0 {
        let first = e.mem.u32(e.mem.u32(contexts));
        e.mem.u32(first + 4)
    } else {
        0
    };
    e.mem.set_u32(at + 0x2c, context);
    if context != 0 {
        e.call(ADD_REFERENCE, &args![context]);
        let context = e.mem.u32(at + 0x2c);
        typed_call!(
            FAMILY,
            0x00cd_13c0,
            crate::havok::sdk::hkvisualdebugger::a_listener_is_added_with_its_user_word(
                e,
                Ptr::new(context),
                LISTENER_CALLBACK,
                this.addr()
            )
        );
    }
    this
}

// Typed from 00ddb750
pub fn hk_inspect_process_register_process(e: &mut Engine) {
    let factory = e.global::<u32>(PROCESS_FACTORY_GLOBAL);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PROCESS_NAME, PROCESS_CREATOR],
        )
        .u32();
    e.set_global(PROCESS_ID_GLOBAL, id);
}
