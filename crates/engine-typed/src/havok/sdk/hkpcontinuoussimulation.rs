use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const OUTPUT_EXTRA: u32 = 0x3080;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_TT_NARROW_PHASE_TOI: u32 = 0x010c_d440;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
fn profile_stream(e: &mut Engine) -> u32 {
    let slot = e.global::<u32>(PROFILE_SLOT);
    e.call(TLS_GET_VALUE, &args![slot]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
// Typed from 00d0c9c0
pub fn hkp_continuous_simulation_process_agent_nn_entries(
    e: &mut Engine,
    _this: u32,
    entries: u32,
    count: i32,
    input: u32,
    owner: u32,
    use_toi_quality: u32,
) {
    profile_record(e, PROFILE_TT_NARROW_PHASE_TOI);
    e.with_stack(0x3090, |e, output| {
        let output = output.addr();
        let mut i = 0;
        while i < count {
            let entry = e.mem.u32(entries + 4 * i as u32);
            let dispatcher = e.mem.u32(input);
            e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
            e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
            e.mem.set_u32(
                output + OUTPUT_TOI_TIME,
                x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
            );
            e.mem.set_u32(output, output + 0x10);
            e.mem.set_u32(output + 4, owner);
            e.mem.set_u32(output + OUTPUT_EXTRA, 0);
            let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
            let quality_info = if use_toi_quality.to_le_bytes()[0] != 0 {
                dispatcher.wrapping_add(0x1de0)
            } else {
                dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20)
            };
            e.mem.set_u32(input + 0x60, quality_info);
            let creation = e
                .mem
                .u32(dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c30));
            e.mem.set_u32(input + 0x14, creation);
            let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
            typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(input), Ptr::new(output)); words entry,input,output,manager);
            if e.mem.u32(output) != output + 0x10 {
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                let first = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                let second = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                e.vcall(manager, 0x18, &args![first, second, input, output]);
            }
            i += 1;
        }
    });
    profile_record(e, PROFILE_END);
}
