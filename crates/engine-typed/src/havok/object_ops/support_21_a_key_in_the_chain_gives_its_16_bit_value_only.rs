use engine_core::prelude::*;
use engine_core::types::NiTPointerMap;
const SLOT_HASH: u32 = 0x04;
const SLOT_IS_KEY_EQUAL: u32 = 0x08;
// Typed from 00c74990
pub fn a_key_in_the_chain_gives_its_16_bit_value_only(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    key: u32,
    value: Ptr,
) -> bool {
    let bucket = e.vcall(this.addr(), SLOT_HASH, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(this.addr(), SLOT_IS_KEY_EQUAL, &args![key, item_key])
            .bool()
        {
            let found = e.mem.u16(item.wrapping_add(8));
            e.mem.set_u16(value.addr(), found);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}
