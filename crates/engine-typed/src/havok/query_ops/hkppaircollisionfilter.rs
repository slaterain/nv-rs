use engine_core::prelude::*;
const MAP: u32 = 0x30;
const MAP_FIND_KEY: u32 = 0x00cb_1c60;
fn halves(value: u64) -> (u32, u32) {
    (
        u32::from_le_bytes((value).to_le_bytes()[..4].try_into().unwrap()),
        (value >> 32) as u32,
    )
}
fn pair_key(a: u32, b: u32) -> u64 {
    let first = i64::from(a as i32) as u64;
    let second = i64::from(b as i32) as u64;
    if first < second {
        (first << 32).wrapping_add(second)
    } else {
        (second << 32).wrapping_add(first)
    }
}
// Typed from 00def3d0
pub fn looking_up_a_pair_compares_the_index_with_the_highest_one(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    if a != 0 && b != 0 {
        let map = this.addr() + MAP;
        let (low, high) = halves(pair_key(a, b));
        let index = e.call(MAP_FIND_KEY, &args![map, low, high]).u32();
        let highest = e.mem.u32(map + 8);
        e.mem.set_u8(out, u8::from(index as i32 > highest as i32));
        return out;
    }
    e.mem.set_u8(out, 1);
    out
}
