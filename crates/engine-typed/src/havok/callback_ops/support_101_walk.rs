use engine_core::prelude::*;
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
type Xmm = [f32; 4];
// Typed from 00df2040
pub fn walk(e: &mut Engine, found: i32, count: i32, flags: Ptr, matrices: Ptr) {
    e.with_stack(0xf0, |e, frame| {
        let base = frame.addr();
        let locals = base.wrapping_add(0x20);
        let pointer_slot = base.wrapping_add(0x18);
        let flag_slot = base.wrapping_add(0x1c);
        let counter_slot = base.wrapping_add(0x14);
        let last = found.wrapping_sub(1);
        let k = if last < 0 { 0 } else { last };
        let cursor = if k != 0 {
            let at = (k as u32).wrapping_mul(0x3c0).wrapping_add(matrices.addr());
            for i in 0..12u32 {
                let vector = movaps(e, at.wrapping_sub(0xc0).wrapping_add(0x10 * i));
                store_xmm(e, locals.wrapping_add(0x10 * i), vector);
            }
            at.wrapping_add(0xffff_fdc0)
        } else {
            for i in 0..12u32 {
                store_xmm(e, locals.wrapping_add(0x10 * i), [0.0; 4]);
            }
            locals
        };
        e.mem.set_u32(pointer_slot, cursor);
        if k >= count {
            return;
        }
        let mut block = (k as u32).wrapping_mul(0x3c0).wrapping_add(matrices.addr());
        let mut record = ((k as u32) << 6).wrapping_add(flags.addr());
        let remaining = count.wrapping_sub(k);
        let mut after = remaining.wrapping_sub(1);
        e.mem.set_u32(counter_slot, remaining as u32);
        loop {
            e.mem.set_u8(flag_slot, u8::from(after != 0));
            let flag = e.mem.u32(flag_slot);
            e.call(
                0x00df_0870,
                &args![flag, block, record, locals, pointer_slot],
            );
            after = after.wrapping_sub(1);
            record = record.wrapping_add(0x40);
            block = block.wrapping_add(0x3c0);
            let left = e.mem.u32(counter_slot).wrapping_sub(1);
            e.mem.set_u32(counter_slot, left);
            if left == 0 {
                break;
            }
        }
    });
}
