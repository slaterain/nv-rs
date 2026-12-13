use engine_core::prelude::*;
const NEGATE_XYZ: u32 = 0x010c_4c00;
// Typed from 00d34c10
pub fn hkp_symmetric_agent_linear_cast_convex_list_process_collision(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    result: Ptr,
) {
    let result = result.addr();
    let before = x87_quiet(e.mem.f32(result + 0x3030));
    let mut cursor = e.mem.u32(result);
    e.call(0x00d3_3f40, &args![this, second, first, third, result]);
    let negate = [0u32, 1, 2, 3].map(|lane| e.mem.u32(NEGATE_XYZ + 4 * lane));
    while cursor < e.mem.u32(result) {
        let point = [0u32, 1, 2, 3].map(|lane| e.mem.f32(cursor + 4 * lane));
        let normal = [0u32, 1, 2, 3].map(|lane| e.mem.f32(cursor + 0x10 + 4 * lane));
        for lane in 0..4usize {
            e.mem.set_f32(
                cursor + 4 * u32::try_from(lane).expect("index fits in a game word"),
                normal[3] * normal[lane] + point[lane],
            );
            let bits = e
                .mem
                .u32(cursor + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"));
            e.mem.set_u32(
                cursor + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits ^ negate[lane],
            );
        }
        cursor = cursor.wrapping_add(0x30);
    }
    let after = x87_quiet(e.mem.f32(result + 0x3030));
    if after != before {
        for (lane, mask) in negate.iter().enumerate() {
            let at = result + 0x3020 + 4 * u32::try_from(lane).expect("index fits in a game word");
            let bits = e.mem.u32(at);
            e.mem.set_u32(at, bits ^ mask);
        }
        let nibbles = e.mem.u8(result + 0x304a);
        e.mem
            .set_u8(result + 0x304a, (nibbles >> 4) | ((nibbles & 0xf) << 4));
        let old_second = e.mem.u8(result + 0x3049);
        let old_first = e.mem.u8(result + 0x3048);
        e.mem.set_u8(result + 0x3049, old_first);
        e.mem.set_u8(result + 0x3048, old_second);
        let index = (u32::from(old_second) + u32::from(old_first)).wrapping_sub(1);
        let head = e.mem.u16(result + 0x3040);
        let other_at = result
            .wrapping_add(0x3040)
            .wrapping_add(index.wrapping_mul(2));
        let other = e.mem.u16(other_at);
        e.mem.set_u16(result + 0x3040, other);
        e.mem.set_u16(other_at, head);
        if e.mem.u8(result + 0x3048) & e.mem.u8(result + 0x3049) == 2 {
            let low = e.mem.u16(result + 0x3042);
            let high = e.mem.u16(result + 0x3044);
            e.mem.set_u16(result + 0x3042, high);
            e.mem.set_u16(result + 0x3044, low);
        }
    }
}
