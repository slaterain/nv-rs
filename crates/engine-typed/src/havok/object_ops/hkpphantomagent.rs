use engine_core::prelude::*;
const PHANTOM_CALLBACK_TYPE: u32 = 0x1d;
// Typed from 00d426b0
pub fn hkp_phantom_agent_cleanup(e: &mut Engine, this: Ptr, _unused: u32) {
    let me = this.addr();
    if e.mem.u32(me + 0x1c) == PHANTOM_CALLBACK_TYPE {
        let target = e.mem.u32(me + 0x14);
        let (first, second) = (e.mem.u32(me + 0xc), e.mem.u32(me + 0x10));
        e.vcall(target, 0x30, &args![first, second]);
    }
    if e.mem.u32(me + 0x20) == PHANTOM_CALLBACK_TYPE {
        let target = e.mem.u32(me + 0x18);
        let (first, second) = (e.mem.u32(me + 0xc), e.mem.u32(me + 0x10));
        e.vcall(target, 0x30, &args![second, first]);
    }
    e.vcall(me, 0, &args![1u32]);
}

// Typed from 00d42710
pub fn hkp_phantom_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    a: u32,
    b: u32,
    _unused: u32,
    collector: u32,
) {
    e.vcall(collector, 4, &args![a, b]);
}

// Typed from 00d42730
pub fn hands_the_first_two_words_to_the_collectors_slot_one(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _unused_2: u32,
    collector: Ptr,
) -> u32 {
    e.vcall(collector.addr(), 4, &args![body_a, body_b]).u32()
}
