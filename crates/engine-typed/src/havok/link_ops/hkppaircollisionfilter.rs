use engine_core::prelude::*;

// Typed from 00def450
pub fn hkp_pair_collision_filter_is_collision_enabled_ov2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    let me = this.addr();
    let object = e.mem.u32(me + 0x34);
    if object != 0 {
        // The scratch hkBool is the frame's argument slot (`ESP+0x20` at the call), tested
        // through the address the slot answers while it is there, as in `00def120`.
        let enabled = e.with_stack(4, |e, scratch| {
            let result = e.vcall(object + 8, 4, &args![scratch, a, b]).u32();
            e.mem.u8(result) != 0
        });
        if !enabled {
            e.mem.set_u8(out, 0);
            return out;
        }
    }
    let entity_of = |e: &Engine, handle: u32| {
        if e.mem.u8(handle + 0x18) == 1 {
            handle.wrapping_add(i32::from(e.mem.i8(handle + 0x10)) as u32)
        } else {
            0
        }
    };
    let first = entity_of(e, a);
    let second = entity_of(e, b);
    e.call(
        0x00de_f3d0,
        &args![Ptr::<()>::new(me.wrapping_sub(8)), out, first, second],
    )
    .u32();
    out
}
