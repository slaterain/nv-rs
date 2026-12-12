use engine_core::prelude::*;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const ROUTER_TLS_INDEX: u32 = 0x0126_8108;
// Typed from 00c85760
pub fn hk_memory_router_get_instance_ptr(e: &mut Engine) -> u32 {
    let index = e.global::<u32>(ROUTER_TLS_INDEX);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}
