use crate::havok::{
    vector_ops::support_92_transposes_and_takes_reciprocals_of_the_differences as transpose, FAMILY,
};
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e2b070
pub fn build_contact_frame(e: &mut Engine, owner: Ptr, source: Ptr, value: u32, vector: Ptr) {
    assemble(e, owner, source, value, vector, 8, 0x00d1_d530);
}

// Typed from 00e2b510
pub fn build_alternate_frame(e: &mut Engine, owner: Ptr, source: Ptr, value: u32, vector: Ptr) {
    assemble(e, owner, source, value, vector, 12, 0x00d1_d490);
}

// The two callers select adjacent interfaces on each of the four local objects.
fn assemble(
    e: &mut Engine,
    owner: Ptr,
    source: Ptr,
    value: u32,
    vector: Ptr,
    interface: u32,
    callback: u32,
) {
    if owner.is_null() {
        return;
    }
    let source = source.addr();
    let vector = vector.addr();
    e.with_stack(0x420, |e, buffer| {
        let frame = buffer.addr() + 0x60;
        let converted = frame + 0x340;
        let points =
            [0, 0x10, 0x30, 0x40, 0x60, 0x70, 0x90, 0xa0].map(|off| source.wrapping_add(off));
        // Keep both outgoing argument blocks in their original positions in the guest frame.
        for (i, p) in (0u32..).zip([converted].into_iter().chain(points).chain([15])) {
            e.mem.set_u32(frame - 0x28 + 4 * i, p);
        }
        let [a, b, c, d, f, g, h, j] = points;
        typed_call!(
            FAMILY,
            0x00d1_bb50,
            transpose::transposes_and_takes_reciprocals_of_the_differences(
                e, converted, a, b, c, d, f, g, h, j, 15
            )
        );
        let flag = e.mem.u8(source + 0xc4);
        for i in 0..4 {
            let src = source + 0x30 * i;
            let record = frame + 0x30 + 0x40 * i;
            let object = frame + 0x130 + 0x80 * i;
            let weight = e.mem.u32(source + 0xc8 + 4 * i);
            for word in 0..8 {
                e.mem.set_u32(record + 4 * word, e.mem.u32(src + 4 * word));
            }
            e.mem.set_u8(record + 0x20, e.mem.u8(src + 0x20));
            e.mem.set_u32(record + 0x24, e.mem.u32(src + 0x24));
            e.mem.set_u32(record + 0x30, weight);
            e.mem.set_u32(record + 0x34, 1);
            e.mem.set_u32(record + 0x38, 0);
            e.mem.set_u8(record + 0x3c, 0);
            e.mem.set_u8(record + 0x3d, flag);
            for (offset, word) in [
                (0, 0x010d_baf8),
                (4, 0x010d_bae4),
                (8, 0x010d_bad8),
                (12, 0x010d_bacc),
                (16, value),
                (20, 1f32.to_bits()),
                (0x1c, record),
                (0x20, record),
                (0x24, weight),
                (0x28, weight),
                (0x50, 0),
                (0x54, 0),
                (0x60, 0),
            ] {
                e.mem.set_u32(object + offset, word);
            }
            e.mem.set_u8(object + 0x18, 0);
            e.mem.set_u32(frame + 0x20 + 4 * i, object + interface);
            e.mem.set_u32(
                frame + 0x10 + 4 * i,
                x87_quiet_bits(e.mem.u32(vector + 4 * i)),
            );
        }
        let index = e.mem.u32(source + 0xc0);
        e.mem.set_u32(
            frame + 0x3a0,
            e.mem
                .u32(0x011b_3830u32.wrapping_add(index.wrapping_mul(4))),
        );
        let words = [
            owner.addr(),
            e.mem.u32(owner.addr() + 16),
            0,
            converted,
            frame + 0x20,
            frame + 0x10,
        ];
        for (i, word) in (0u32..).zip(words) {
            e.mem.set_u32(frame - 0x40 + i * 4, word);
        }
        e.call(callback, &words);
        let result: [u32; 4] =
            std::array::from_fn(|i| e.mem.u32(frame + 0x10 + 4 * u32::try_from(i).unwrap()));
        for i in 0..4 {
            e.mem
                .set_u32(source + 0xe0 + i * 4, e.mem.u32(frame + 0x68 + i * 0x40));
        }
        for (i, word) in (0u32..).zip(result) {
            e.mem.set_u32(vector + i * 4, word);
        }
        for i in (0..4).rev() {
            let object = frame + 0x130 + 0x80 * i;
            for (off, table) in [
                (12, 0x010c_cfac),
                (8, 0x010c_cfa0),
                (4, 0x010c_cf8c),
                (0, 0x010c_3bb8),
            ] {
                e.mem.set_u32(object + off, table);
            }
        }
    });
}
