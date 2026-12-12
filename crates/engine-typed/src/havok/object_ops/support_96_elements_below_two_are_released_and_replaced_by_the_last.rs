use engine_core::prelude::*;
const RELEASE: u32 = 0x00c9_05b0;
// Typed from 00d74a20
pub fn elements_below_two_are_released_and_replaced_by_the_last(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = e.mem.u32(this.wrapping_add(4)).wrapping_sub(1) as i32;
    if index < 0 {
        return;
    }
    let mut offset = (index as u32).wrapping_mul(12);
    loop {
        let element = e.mem.u32(this).wrapping_add(offset);
        if e.mem.i32(element.wrapping_add(8)) < 2 {
            let first = e.mem.u32(element);
            if first != 0 {
                e.call(RELEASE, &args![first]);
            }
            let second = e
                .mem
                .u32(offset.wrapping_add(e.mem.u32(this)).wrapping_add(4));
            if second != 0 {
                e.call(RELEASE, &args![second]);
            }
            let count = e.mem.u32(this.wrapping_add(4)).wrapping_sub(1);
            e.mem.set_u32(this.wrapping_add(4), count);
            if count != index as u32 {
                let data = e.mem.u32(this);
                let mut target = data.wrapping_add(offset);
                let distance = data
                    .wrapping_add(count.wrapping_mul(3).wrapping_mul(4))
                    .wrapping_sub(target);
                for _ in 0..3 {
                    let word = e.mem.u32(distance.wrapping_add(target));
                    e.mem.set_u32(target, word);
                    target = target.wrapping_add(4);
                }
            }
        }
        index = index.wrapping_sub(1);
        offset = offset.wrapping_sub(12);
        if index < 0 {
            break;
        }
    }
}
