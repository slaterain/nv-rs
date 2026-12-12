use engine_core::prelude::*;

// Typed from 00df6a60
pub fn a_vetted_slot_runs_the_handler_the_table_selects(
    e: &mut Engine,
    this: Ptr,
    slot: Ptr,
) -> f32 {
    let base = this.addr();
    let target = e.mem.u32(slot.addr());
    if target != 0 {
        let other = e.mem.u32(base.wrapping_add(0x14));
        if other != slot.addr() {
            let filter = e.mem.u32(base.wrapping_add(0xc)).wrapping_add(8);
            let verdict = e.with_stack(4, |e, frame| {
                e.mem.set_u32(frame.addr(), slot.addr());
                let answer = e.vcall(filter, 4, &args![frame, other, slot]).u32();
                e.mem.u8(answer)
            });
            if verdict != 0 {
                let table = e.mem.u32(base.wrapping_add(0x20));
                let row = e.mem.u32(base.wrapping_add(0x18)).wrapping_add(0xd) << 5;
                let row = row.wrapping_add(e.mem.u32(target.wrapping_add(0xc)));
                let index = u32::from(e.mem.u8(row.wrapping_add(table)));
                let handler = e.mem.u32(
                    table
                        .wrapping_add(index.wrapping_mul(5).wrapping_mul(4))
                        .wrapping_add(0x9a8),
                );
                let other = e.mem.u32(base.wrapping_add(0x14));
                let owner = e.mem.u32(base.wrapping_add(0x10));
                e.call(handler, &args![other, slot, base.wrapping_add(0x20), owner]);
            }
        }
    }
    let inner = e.mem.u32(base.wrapping_add(0x10));
    x87_quiet(e.mem.f32(inner.wrapping_add(4)))
}
