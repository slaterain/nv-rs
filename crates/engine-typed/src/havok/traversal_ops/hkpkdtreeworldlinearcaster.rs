use engine_core::prelude::*;

// Typed from 00d98430
pub fn hkp_kd_tree_world_linear_caster_add_mid_phase_hit(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    candidate: Ptr,
) -> Ptr {
    let this = this.addr();
    let candidate = candidate.addr();
    let object = e.mem.u32(candidate);
    let held = e.mem.u32(this + 0x14);
    let handed_on = if object == 0 || held == candidate {
        false
    } else {
        e.with_stack(4, |e, flag| {
            let filter = e.mem.u32(this + 8);
            let verdict = e.vcall(filter, 4, &args![flag, held, candidate]).u32();
            if e.mem.u8(verdict) == 0 {
                return false;
            }
            let dispatcher = e.mem.u32(this + 0x20);
            let row = (e.mem.u32(this + 0x18).wrapping_add(0xd) << 5)
                .wrapping_add(e.mem.u32(object + 0xc));
            let entry = u32::from(e.mem.u8(dispatcher.wrapping_add(row)));
            let function = e.mem.u32(dispatcher.wrapping_add(entry * 20 + 0x9ac));
            let user = e.mem.u32(this + 0xc);
            let output = e.mem.u32(this + 0x10);
            e.call(function, &args![held, candidate, this + 0x20, user, output]);
            true
        })
    };
    e.mem.set_u8(result.addr(), u8::from(handed_on));
    result
}
