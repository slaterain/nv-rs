use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d0daa0
pub fn sets_up_the_pair_and_runs_the_helper(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    let start = x87_quiet_bits(e.global::<u32>(0x0104_da48));
    e.mem.set_u32(third.wrapping_add(0x3030), start);
    e.mem.set_u32(third.wrapping_add(0x3080), 0);
    let list = third.wrapping_add(0x10);
    e.mem.set_u32(third, list);
    let offset = (i32::from(e.mem.i8(first.wrapping_add(0xc))) << 6) as u32;
    let base = e.mem.u32(second);
    let record = offset.wrapping_add(base).wrapping_add(0x1c20);
    e.mem.set_u32(second.wrapping_add(0x60), record);
    let word = e.mem.u32(record.wrapping_add(0x10));
    e.mem.set_u32(second.wrapping_add(0x14), word);
    let owner = e.mem.u32(first.wrapping_add(8));
    typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(first), Ptr::new(second), Ptr::new(third)); words first,second,third,owner);
    if e.global::<u32>(0x0126_9200) != 1 {
        if e.mem.u32(third) != list {
            let object = e.mem.u32(first.wrapping_add(8));
            let second_word = e.mem.u32(first.wrapping_add(0x14));
            let first_word = e.mem.u32(first.wrapping_add(0x10));
            e.vcall(object, 0x18, &args![first_word, second_word, second, third]);
        }
        let value = x87_load32(e.mem.u32(third.wrapping_add(0x3030)));
        let limit: f64 = e.global(0x0104_e138);
        // `FCOMP` then `TEST AH,0x44` / `JNP`: the call is skipped only when the two are equal;
        // for a NaN `!=` is true, as the flags say.
        if value != limit {
            typed_call!(FAMILY,0x00d0_d150, crate::havok::dispatch_ops::hkpcontinuoussimulation::hkp_continuous_simulation_add_toi_event(e, this.cast(), third, first));
        }
    }
}
