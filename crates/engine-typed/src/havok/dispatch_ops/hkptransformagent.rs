use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d42cf0
pub fn hkp_transform_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    let body = e.mem.u32(entry.addr());
    e.with_stack(0x50, |e, frame| {
        let record = frame.addr();
        let transform = frame.addr() + 0x10;
        let entry_transform = e.mem.u32(entry.addr() + 8);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(transform),
                Ptr::new(entry_transform),
                Ptr::new(body + 0x30)
            )
        );
        let first = e.mem.u32(body + 0x14);
        e.mem.set_u32(record, first);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, transform);
        e.mem.set_u32(record + 12, entry.addr());
        let agent = e.mem.u32(this.addr() + 0xc);
        e.vcall(agent, 0x14, &args![record, a, b, c, d]);
    });
}

// Typed from 00d431b0
pub fn hkp_motion_state_copy_constructor(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let from = source.addr();
    let to = this.addr();
    let head = e.mem.bytes(from, 0x40);
    e.mem.write(to, &head);
    let body = e.mem.bytes(from + 0x40, 0x50);
    e.mem.write(to + 0x40, &body);
    for offset in [0x90, 0x94, 0x98, 0x9c] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0xa0, 0xa4, 0xa8] {
        let value = x87_quiet(e.mem.f32(from + offset));
        e.mem.set_f32(to + offset, value);
    }
    for offset in [0xac, 0xad, 0xae] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    this
}
