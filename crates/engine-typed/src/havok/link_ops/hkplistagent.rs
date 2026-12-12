use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LINEAR_CAST_WRAPPER_VTABLE: u32 = 0x010c_e80c;
const SIGN_MASK: u32 = 0x010c_44d0;
const WRAPPER_FLOAT: u32 = 0x0104_da48;
fn xor_mask(e: &mut Engine, from: u32, mask: u32, to: u32) {
    let bits: [u32; 4] = std::array::from_fn(|lane| {
        let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
        e.mem.u32(from.wrapping_add(offset)) ^ e.mem.u32(mask.wrapping_add(offset))
    });
    for (lane, value) in bits.iter().enumerate() {
        e.mem.set_u32(
            to.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
// Typed from 00d36e80
pub fn hkp_symmetric_agent_hkp_list_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: Ptr,
    fourth: u32,
    fifth: u32,
) {
    let value = x87_quiet(e.global::<f32>(WRAPPER_FLOAT));
    e.with_stack(0xd8, |e, frame| {
        let at = frame.addr();
        let (wrapper, other, copy) = (at + 8, at + 0x38, at + 0x68);
        e.mem.set_f32(at + 0xc, value);
        for word in 0..0x1c {
            let source = e.mem.u32(third.addr() + 4 * word);
            e.mem.set_u32(copy + 4 * word, source);
        }
        for lane in 0..4 {
            let source = e.mem.u32(third.addr() + 0x50 + 4 * lane);
            e.mem.set_u32(at + 0x18 + 4 * lane, source);
        }
        e.mem.set_u32(at + 0x28, fourth);
        xor_mask(e, third.addr() + 0x50, SIGN_MASK, copy + 0x50);
        e.mem.set_u32(wrapper, LINEAR_CAST_WRAPPER_VTABLE);
        let extra = if fifth != 0 {
            e.mem.set_u32(other, LINEAR_CAST_WRAPPER_VTABLE);
            e.mem.set_f32(other + 4, value);
            for lane in 0..4 {
                let source = e.mem.u32(third.addr() + 0x50 + 4 * lane);
                e.mem.set_u32(other + 0x10 + 4 * lane, source);
            }
            e.mem.set_u32(other + 0x20, fifth);
            other
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00d3_6960,
            crate::havok::service_ops::hkplistagent::hkp_list_agent_linear_cast(
                e, this, second, first, copy, wrapper, extra
            )
        );
    });
}
