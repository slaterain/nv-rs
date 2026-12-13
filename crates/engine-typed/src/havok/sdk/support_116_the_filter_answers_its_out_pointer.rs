use engine_core::prelude::*;
const FIND_AGENT: u32 = 0x00cf_dd70;
const REMOVE_AGENT: u32 = 0x00cc_1160;
// Typed from 00e46df0
pub fn the_filter_answers_its_out_pointer(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let owner = e.mem.u32(this.addr().wrapping_add(0x20));
    if owner != 0 {
        let answer = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), second);
            let at = e
                .vcall(owner.wrapping_add(0x14), 4, &args![slot, first, second])
                .u32();
            e.mem.u8(at)
        });
        if answer == 0 {
            e.mem.set_u8(out, 0);
            return out;
        }
    }
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00e46e30
pub fn found_agent_is_removed(e: &mut Engine, _this: Ptr, entity: u32) {
    let object = e.mem.u32(entity.wrapping_add(0xc));
    let kind = e.vcall(object, 0x20, &[]).u32();
    if kind == 0xb {
        return;
    }
    let second = e.mem.u32(entity.wrapping_add(0x18)).wrapping_add(0x10);
    let first = e.mem.u32(entity.wrapping_add(0x14)).wrapping_add(0x10);
    let agent = e.call(FIND_AGENT, &args![first, second]).u32();
    if agent != 0 {
        e.call(REMOVE_AGENT, &args![agent]);
    }
}
