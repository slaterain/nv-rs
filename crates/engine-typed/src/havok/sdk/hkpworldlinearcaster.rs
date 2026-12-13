use engine_core::prelude::*;

// Typed from 00cfae50
pub fn hkp_world_linear_caster_add_broad_phase_handle(
    e: &mut Engine,
    this: Ptr,
    handle: u32,
    _unused_3: u32,
) -> f32 {
    let t = this.addr();
    let collidable = handle.wrapping_add(e.mem.i8(handle + 5) as i32 as u32);
    let shape = e.mem.u32(collidable);
    if shape != 0 && e.mem.u32(t + 0x14) != collidable {
        let filter = e.mem.u32(t + 8);
        let caster_collidable = e.mem.u32(t + 0x14);
        let accepted = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            let result = e
                .vcall(
                    filter,
                    4,
                    &args![slot.addr(), caster_collidable, collidable],
                )
                .u32();
            e.mem.u8(result) != 0
        });
        if accepted {
            let table = e.mem.u32(t + 0x20);
            let index = e
                .mem
                .u32(t + 0x18)
                .wrapping_add(0xd)
                .wrapping_shl(5)
                .wrapping_add(e.mem.u32(shape + 0xc));
            let entry = e.mem.u8(index.wrapping_add(table)) as u32;
            let dispatch = e.mem.u32(
                table
                    .wrapping_add(entry.wrapping_mul(0x14))
                    .wrapping_add(0x9ac),
            );
            let first = e.mem.u32(t + 0x14);
            let third = e.mem.u32(t + 0xc);
            let fourth = e.mem.u32(t + 0x10);
            e.call(dispatch, &args![first, collidable, t + 0x20, third, fourth]);
        }
    }
    let output = e.mem.u32(t + 0xc);
    x87_quiet(e.mem.f32(output + 4))
}
