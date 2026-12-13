use super::layouts::{HkArrayBase, HkMapBase};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const SLOT_SIZE: u32 = 12;
const NOT_OWNED: u32 = 0x8000_0000;
const MEM_SET: u32 = 0x00ec_61c0;
fn array_ensure_capacity(e: &mut Engine, array: Ptr<HkArrayBase>, wanted: i32, element_size: i32) {
    let allocator = router_allocator(e, 0xc);
    let capacity = (e.get(array, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                array.cast(),
                new_capacity,
                element_size
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dbe8c0
pub fn hk_map_base_get_with_default(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
    default: u32,
) -> u32 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let table = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = (key_low >> 4).wrapping_mul(HASH_MULTIPLIER) & mask;
        loop {
            let address = table.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
            if e.mem.u32(address) == 0 {
                break;
            }
            if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
                return e.mem.u32(address + 8);
            }
            slot = slot.wrapping_add(1) & mask;
        }
    }
    default
}

// Typed from 00dbe920
pub fn clear_empties_every_slot_and_keeps_the_not_owned_flag(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let mut offset = 0u32;
    for _ in 0..slots.max(0) {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(table.wrapping_add(offset), 0);
        offset = offset.wrapping_add(SLOT_SIZE);
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}

// Typed from 00dbef20
pub fn writer_member_write_flags_constructor(
    e: &mut Engine,
    this: Ptr<HkArrayBase>,
    count: i32,
) -> Ptr<HkArrayBase> {
    e.set(this, HkArrayBase::m_data, Ptr::NULL);
    e.set(this, HkArrayBase::m_size, 0);
    e.set(this, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let rounded = count.wrapping_add(7) & !7;
    array_ensure_capacity(e, this, rounded, 1);
    let size = e.get(this, HkArrayBase::m_size);
    let data = e.get(this, HkArrayBase::m_data).addr();
    let padding = rounded.wrapping_sub(size);
    if padding > 0 {
        e.call(
            MEM_SET,
            &args![data.wrapping_add(size as u32), 0u32, padding],
        );
    }
    e.set(this, HkArrayBase::m_size, rounded);
    array_ensure_capacity(e, this, count, 1);
    e.set(this, HkArrayBase::m_size, count);
    this
}

// Typed from 00dbefc0
pub fn writer_member_write_flags_from_bytes(
    e: &mut Engine,
    this: Ptr<HkArrayBase>,
    bytes: u32,
    count: i32,
) {
    let size = e.get(this, HkArrayBase::m_size);
    let rounded = size.wrapping_add(7) & !7;
    array_ensure_capacity(e, this, rounded, 1);
    let current = e.get(this, HkArrayBase::m_size);
    let data = e.get(this, HkArrayBase::m_data).addr();
    let padding = rounded.wrapping_sub(current);
    if padding > 0 {
        e.call(
            MEM_SET,
            &args![data.wrapping_add(current as u32), 0u32, padding],
        );
    }
    e.set(this, HkArrayBase::m_size, rounded);
    let mut flag_offset = 0u32;
    for index in 0..count.max(0) as u32 {
        let byte = e.mem.u8(bytes.wrapping_add(index));
        let data = e.get(this, HkArrayBase::m_data).addr();
        for bit in 0..8u32 {
            e.mem.set_u8(
                data.wrapping_add(flag_offset).wrapping_add(bit),
                (byte >> bit) & 1,
            );
        }
        flag_offset = flag_offset.wrapping_add(8);
    }
    array_ensure_capacity(e, this, size, 1);
    e.set(this, HkArrayBase::m_size, size);
}

// Typed from 00dbf0d0
pub fn writer_member_write_flags_to_bytes(e: &mut Engine, this: Ptr<HkArrayBase>, out: u32) {
    let size = e.get(this, HkArrayBase::m_size);
    let rounded = size.wrapping_add(7) & !7;
    array_ensure_capacity(e, this, rounded, 1);
    let current = e.get(this, HkArrayBase::m_size);
    let data = e.get(this, HkArrayBase::m_data).addr();
    let padding = rounded.wrapping_sub(current);
    if padding > 0 {
        e.call(
            MEM_SET,
            &args![data.wrapping_add(current as u32), 0u32, padding],
        );
    }
    e.set(this, HkArrayBase::m_size, rounded);
    let mut flag_offset = 0u32;
    let mut out = out;
    if rounded > 0 {
        loop {
            let data = e
                .get(this, HkArrayBase::m_data)
                .addr()
                .wrapping_add(flag_offset);
            // The eight flag bytes combined from the last to the first, in 8-bit arithmetic.
            let mut packed = e.mem.u8(data.wrapping_add(7));
            for bit in (0..7u32).rev() {
                packed = packed.wrapping_add(packed) | e.mem.u8(data.wrapping_add(bit));
            }
            e.mem.set_u8(out, packed);
            out = out.wrapping_add(1);
            flag_offset = flag_offset.wrapping_add(8);
            if (flag_offset as i32) >= e.get(this, HkArrayBase::m_size) {
                break;
            }
        }
    }
    array_ensure_capacity(e, this, size, 1);
    e.set(this, HkArrayBase::m_size, size);
}
