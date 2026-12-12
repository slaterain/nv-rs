use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LARGE_FLOAT: u32 = 0x0104_da48;
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00d2daf0
pub fn builds_the_records_and_calls(
    e: &mut Engine,
    first: u32,
    second: u32,
    info: Ptr,
    value_a: u32,
    value_b: u32,
) {
    e.with_stack(0xd8, |e, frame| {
        let s = frame.addr();
        let at = info.addr();
        let large = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
        e.mem.set_u32(s + 0xc, large);
        let vector = [0u32, 1, 2, 3].map(|lane| e.mem.u32(at + 0x50 + lane * 4));
        let mask = [0u32, 1, 2, 3].map(|lane| e.mem.u32(SIGN_MASK + lane * 4));
        for word in 0..0x1c {
            let value = e.mem.u32(at + word * 4);
            e.mem.set_u32(s + 0x68 + word * 4, value);
        }
        for lane in 0..4 {
            let value = e.mem.u32(at + 0x50 + lane * 4);
            e.mem.set_u32(s + 0x18 + lane * 4, value);
        }
        e.mem.set_u32(s + 0x28, value_a);
        for lane in 0..4 {
            e.mem.set_u32(
                s + 0xb8 + lane * 4,
                vector[lane as usize] ^ mask[lane as usize],
            );
        }
        e.mem.set_u32(s + 8, 0x010c_e80c);
        let record_b = if value_b != 0 {
            e.mem.set_u32(s + 0x38, 0x010c_e80c);
            e.mem.set_u32(s + 0x3c, large);
            for lane in 0..3 {
                let value = e.mem.u32(at + 0x50 + lane * 4);
                e.mem.set_u32(s + 0x48 + lane * 4, value);
            }
            e.mem.set_u32(s + 0x58, value_b);
            let last = e.mem.u32(at + 0x5c);
            e.mem.set_u32(s + 0x54, last);
            s + 0x38
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00d2_f0d0,
            crate::havok::vector_ops::hkpmoppagent::hkp_mopp_agent_static_linear_cast(
                e,
                Ptr::new(second),
                Ptr::new(first),
                Ptr::new(s + 0x68),
                s + 8,
                record_b
            )
        );
    });
}
