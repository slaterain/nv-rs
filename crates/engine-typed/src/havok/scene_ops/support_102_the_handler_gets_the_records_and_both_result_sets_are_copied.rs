use engine_core::prelude::*;
const FIRST_FLOAT: u32 = 0x0104_da48;
const RECORD_VTABLE: u32 = 0x0108_f288;
const SECOND_FLOAT: u32 = 0x0104_da4c;
fn copy_chunks(e: &mut Engine, mut from: u32, mut to: u32, mut chunks: i32) {
    while chunks > 0 {
        for lane in 0..4u32 {
            let word = e.mem.u32(from.wrapping_add(4 * lane));
            e.mem.set_u32(to.wrapping_add(4 * lane), word);
        }
        chunks -= 1;
        from = from.wrapping_add(0x10);
        to = to.wrapping_add(0x10);
    }
}
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
type Xmm = [f32; 4];
fn mulps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::mulps(a, b)
}
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn subps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::subps(a, b)
}
fn sum3(v: Xmm) -> f32 {
    let one = addss(shufps(v, v, 0x55), v);
    addss(shufps(v, v, 0xaa), one)[0]
}
fn addss(dest: Xmm, src: Xmm) -> Xmm {
    engine_core::sse::addss(dest, src)
}
fn shufps(dest: Xmm, src: Xmm, imm: u8) -> Xmm {
    [
        dest[usize::from(imm & 3)],
        dest[usize::from((imm >> 2) & 3)],
        src[usize::from((imm >> 4) & 3)],
        src[usize::from((imm >> 6) & 3)],
    ]
}
// Typed from 00df7760
pub fn the_handler_gets_the_records_and_both_result_sets_are_copied(
    e: &mut Engine,
    a1: Ptr,
    a2: Ptr,
    a3: Ptr,
    count: i32,
) {
    e.with_stack(0xed0, |e, frame| {
        let b = frame.addr();
        let at = |offset: u32| b.wrapping_add(offset);
        let mut eps = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
        e.mem.set_u32(at(0x20), eps);
        e.mem.set_u32(at(0x38), eps);
        e.mem.set_u32(at(0x28), at(0xd0));
        e.mem.set_u32(at(0x1c), RECORD_VTABLE);
        e.mem.set_u32(at(0x34), RECORD_VTABLE);
        e.mem.set_u32(at(0x2c), 0x10);
        e.mem.set_u32(at(0x44), 0x10);
        e.mem.set_u32(at(0x3c), at(0x7d0));
        e.mem.set_u32(at(0x40), at(0x7d0));
        let word = e.mem.u32(a1.addr().wrapping_add(0x2c));
        let float = x87_quiet_bits(e.mem.u32(a1.addr().wrapping_add(0x28)));
        e.mem.set_u32(at(0x54), word);
        e.mem.set_u32(at(0x50), float);
        let float = x87_quiet_bits(e.mem.u32(SECOND_FLOAT));
        e.mem.set_u32(at(0xc0), float);
        let float = x87_quiet_bits(e.mem.u32(a1.addr().wrapping_add(0x20)));
        let dispatcher = e.mem.u32(a2.addr());
        e.mem.set_u32(at(0x68), float);
        let word = e.mem.u32(a2.addr().wrapping_add(0xc));
        e.mem.set_u32(at(0x6c), word);
        e.mem.set_u32(at(0x24), at(0xd0));
        e.mem.set_u32(at(0xc8), at(0x50));
        e.mem.set_u32(at(0x30), 0);
        e.mem.set_u32(at(0x48), 0);
        e.mem.set_u32(at(0x64), 0);
        e.mem.set_u32(at(0x60), dispatcher);
        if count <= 0 {
            return;
        }
        let mut rec = a3.addr().wrapping_add(0x2c);
        e.mem.set_u32(at(0x18), count as u32);
        let mut first_pass = true;
        loop {
            if !first_pass {
                eps = x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
            }
            first_pass = false;
            let body_a = e.mem.u32(rec.wrapping_sub(0xc));
            let shape_a = e.mem.u32(body_a);
            let body_b = e.mem.u32(rec.wrapping_sub(8));
            let shape_b = e.mem.u32(body_b);
            let from = movaps(e, rec.wrapping_sub(0x2c));
            let to = movaps(e, rec.wrapping_sub(0x1c));
            let delta = subps(to, from);
            store_xmm(e, at(0xb0), delta);
            let length = sum3(mulps(delta, delta)).sqrt();
            e.mem.set_f32(at(0x4c), length);
            e.mem.set_u32(at(0xc4), x87_quiet_bits(length.to_bits()));
            e.mem.set_u32(at(0x1c), RECORD_VTABLE);
            let float = x87_quiet_bits(e.mem.u32(a1.addr().wrapping_add(0x20)));
            e.mem.set_u32(at(0x30), 0);
            e.mem.set_u32(at(0x68), float);
            let float = x87_quiet_bits(e.mem.u32(a1.addr().wrapping_add(0x24)));
            e.mem.set_u32(at(0x24), at(0xd0));
            e.mem.set_u32(at(0xc0), float);
            e.mem.set_u32(at(0x28), at(0xd0));
            let word = e.mem.u32(rec);
            e.mem.set_u32(at(0x20), eps);
            e.mem.set_u32(at(0x2c), word);
            let second_output = e.mem.u32(rec.wrapping_add(8));
            if second_output != 0 {
                e.mem.set_u32(at(0x38), eps);
                e.mem.set_u32(at(0x3c), at(0x7d0));
                e.mem.set_u32(at(0x40), at(0x7d0));
                let word = e.mem.u32(rec.wrapping_add(0xc));
                e.mem.set_u32(at(0x34), RECORD_VTABLE);
                e.mem.set_u32(at(0x44), word);
                e.mem.set_u32(at(0x48), 0);
            }
            let row = e.mem.u32(shape_a.wrapping_add(0xc)).wrapping_add(0xd) << 5;
            let dispatcher = e.mem.u32(a2.addr());
            let row = row.wrapping_add(e.mem.u32(shape_b.wrapping_add(0xc)));
            let kind = u32::from(e.mem.u8(row.wrapping_add(dispatcher)));
            let extra = if second_output != 0 { at(0x34) } else { 0 };
            let handler = e.mem.u32(
                dispatcher
                    .wrapping_add(kind.wrapping_mul(5).wrapping_mul(4))
                    .wrapping_add(0x9ac),
            );
            e.call(handler, &args![body_a, body_b, at(0x60), at(0x1c), extra]);
            let first_count = u32::from(e.mem.u16(at(0x30)));
            let second_count = u32::from(e.mem.u16(at(0x48)));
            e.mem.set_u32(rec.wrapping_add(4), first_count);
            e.mem.set_u32(rec.wrapping_add(0x10), second_count);
            if first_count as i32 > 0 {
                let to = e.mem.u32(rec.wrapping_sub(4));
                copy_chunks(e, at(0xd0), to, first_count.wrapping_mul(7) as i32);
            }
            let second_output = e.mem.u32(rec.wrapping_add(8));
            if second_output != 0 {
                let second_count = e.mem.u32(rec.wrapping_add(0x10));
                if second_count as i32 > 0 {
                    copy_chunks(
                        e,
                        at(0x7d0),
                        second_output,
                        second_count.wrapping_mul(7) as i32,
                    );
                }
            }
            rec = rec.wrapping_add(0x40);
            let remaining = e.mem.u32(at(0x18)).wrapping_sub(1);
            e.mem.set_u32(at(0x18), remaining);
            if remaining == 0 {
                break;
            }
        }
    })
}
