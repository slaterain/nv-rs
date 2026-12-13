use engine_core::prelude::*;
const FIRST_FLOAT: u32 = 0x0104_da48;
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
const RECORD_VTABLE: u32 = 0x0108_f288;
// Typed from 00df6e00
pub fn the_handler_gets_the_two_records_and_the_results_are_copied(
    e: &mut Engine,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    count: i32,
) {
    e.with_stack(0x774, |e, frame| {
        let s = frame.addr();
        let buffer = s.wrapping_add(0x74);
        let first = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
        e.mem.set_u32(s.wrapping_add(0xc), first);
        let height = x87_quiet_bits(e.mem.u32(a1.addr().wrapping_add(0x20)));
        e.mem.set_u32(s.wrapping_add(0x10), buffer);
        e.mem.set_u32(s.wrapping_add(0x2c), height);
        let dispatcher_word = e.mem.u32(a2.addr().wrapping_add(0xc));
        let dispatcher = e.mem.u32(a2.addr());
        e.mem.set_u32(s.wrapping_add(0x14), buffer);
        e.mem.set_u32(s.wrapping_add(0x8), RECORD_VTABLE);
        e.mem.set_u32(s.wrapping_add(0x18), 1);
        e.mem.set_u32(s.wrapping_add(0x1c), 0);
        e.mem.set_u32(s.wrapping_add(0x24), dispatcher);
        e.mem.set_u32(s.wrapping_add(0x30), dispatcher_word);
        if count <= 0 {
            return;
        }
        let mut rec = a3.addr().wrapping_add(0xc);
        e.mem.set_u32(s.wrapping_add(4), count as u32);
        loop {
            let body_a = e.mem.u32(rec.wrapping_sub(0xc));
            let first = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
            let shape_a = e.mem.u32(body_a);
            let body_b = e.mem.u32(rec.wrapping_sub(8));
            let shape_b = e.mem.u32(body_b);
            e.mem.set_u32(s.wrapping_add(0xc), first);
            e.mem.set_u32(s.wrapping_add(0x10), buffer);
            e.mem.set_u32(s.wrapping_add(0x14), buffer);
            let word = e.mem.u32(rec);
            e.mem.set_u32(s.wrapping_add(0x18), word);
            let dispatcher = e.mem.u32(a2.addr());
            e.mem.set_u32(s.wrapping_add(0x8), RECORD_VTABLE);
            e.mem.set_u32(s.wrapping_add(0x1c), 0);
            let row = e.mem.u32(shape_a.wrapping_add(0xc)).wrapping_add(0xd) << 5;
            let row = row.wrapping_add(e.mem.u32(shape_b.wrapping_add(0xc)));
            let kind = u32::from(e.mem.u8(row.wrapping_add(dispatcher)));
            let handler = e.mem.u32(
                dispatcher
                    .wrapping_add(kind.wrapping_mul(5).wrapping_mul(4))
                    .wrapping_add(0x9a8),
            );
            e.call(
                handler,
                &args![body_a, body_b, s.wrapping_add(0x24), s.wrapping_add(8)],
            );
            let counter = e.mem.u32(rec.wrapping_add(8));
            let mut keep = true;
            let mut target = e.mem.u32(rec.wrapping_sub(4));
            if counter != 0 {
                let results = e.mem.u32(s.wrapping_add(0x1c));
                let old = e
                    .call(INTERLOCKED_EXCHANGE_ADD, &args![counter, results])
                    .u32();
                let total = old.wrapping_add(results) as i32;
                if total > e.mem.i32(rec) {
                    let counter = e.mem.u32(rec.wrapping_add(8));
                    e.call(
                        INTERLOCKED_EXCHANGE_ADD,
                        &args![counter, results.wrapping_neg()],
                    );
                    keep = false;
                } else {
                    target = old
                        .wrapping_mul(0x70)
                        .wrapping_add(e.mem.u32(rec.wrapping_sub(4)));
                }
            }
            if keep && target != 0 {
                let results = u32::from(e.mem.u16(s.wrapping_add(0x1c)));
                e.mem.set_u32(rec.wrapping_add(4), results);
                // Seven 16-byte pieces per result, copied a dword at a time.
                let mut left = results.wrapping_mul(7) as i32;
                let mut from = buffer;
                let mut to = target;
                while left > 0 {
                    for lane in 0..4 {
                        let word = e.mem.u32(from.wrapping_add(4 * lane));
                        e.mem.set_u32(to.wrapping_add(4 * lane), word);
                    }
                    left -= 1;
                    from = from.wrapping_add(0x10);
                    to = to.wrapping_add(0x10);
                }
            }
            rec = rec.wrapping_add(0x20);
            let remaining = e.mem.u32(s.wrapping_add(4)).wrapping_sub(1);
            e.mem.set_u32(s.wrapping_add(4), remaining);
            if remaining == 0 {
                break;
            }
        }
    })
}
