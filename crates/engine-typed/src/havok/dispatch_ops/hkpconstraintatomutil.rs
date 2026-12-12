use engine_core::prelude::*;
fn copy_16(e: &mut Engine, from: u32, to: u32) {
    let words: [u32; 4] = std::array::from_fn(|word| {
        e.mem
            .u32(from + 4 * u32::try_from(word).expect("index fits in a game word"))
    });
    for (word, value) in words.into_iter().enumerate() {
        e.mem.set_u32(
            to + 4 * u32::try_from(word).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00d92440
pub fn atom_size_round_up(_e: &mut Engine, size: i32) -> i32 {
    for limit in [
        0x10, 0x20, 0x30, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0x100, 0x140, 0x200, 0x280, 0x400, 0x800,
        0x1000, 0x2000,
    ] {
        if size <= limit {
            return limit;
        }
    }
    size
}

// Typed from 00d925b0
pub fn hkp_simple_contact_constraint_atom_util_copy_contents(e: &mut Engine, dst: Ptr, src: Ptr) {
    let (dst, src) = (dst.addr(), src.addr());
    for word in 0..8 {
        let value = e.mem.u32(src + 0x10 + 4 * word);
        e.mem.set_u32(dst + 0x10 + 4 * word, value);
    }
    let count = e.mem.u16(src + 4);
    e.mem.set_u16(dst + 4, count);
    let striding = u32::from(e.mem.u8(src + 0xa));
    let mut dst_point = dst + 0x30;
    let mut dst_properties = dst + 0x30 + (u32::from(e.mem.u16(dst + 6)) << 5);
    let mut src_properties = src + 0x30 + (u32::from(e.mem.u16(src + 6)) << 5);
    let mut src_point = src + 0x30;
    if e.mem.u16(src + 4) != 0 {
        let mut index = 0;
        loop {
            copy_16(e, src_point, dst_point);
            copy_16(e, src_point + 0x10, dst_point + 0x10);
            src_point += 0x20;
            dst_point += 0x20;
            for word in 0..striding >> 2 {
                let value = e.mem.u32(src_properties + 4 * word);
                e.mem.set_u32(dst_properties + 4 * word, value);
            }
            index += 1;
            dst_properties += striding;
            src_properties += striding;
            if index >= u32::from(e.mem.u16(src + 4)) {
                break;
            }
        }
    }
}
