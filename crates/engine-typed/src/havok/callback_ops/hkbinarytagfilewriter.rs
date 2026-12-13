use super::layouts::{HkArrayBase, HkMapBase, ListenerCache, TagfileWriter};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_STRING: u32 = 0x0101_1584;
const NOT_OWNED: u32 = 0x8000_0000;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}
// Typed from 00dbe790
pub fn varint_bytes(e: &mut Engine, this: Ptr, low: u32, high: i32) {
    let mut value = (u64::from(high as u32) << 32) | u64::from(low);
    if high < 0 {
        value = value.wrapping_neg();
        value = (value << 1) | 1;
    } else {
        value <<= 1;
    }
    let mut byte = (value.to_le_bytes()[0]) & 0x7f;
    value >>= 7;
    while value != 0 {
        typed_call!(
            FAMILY,
            0x00d6_05d0,
            crate::havok::callback_ops::hkoarchive::writes_the_low_byte(e, this, byte | 0x80)
        );
        byte = (value.to_le_bytes()[0]) & 0x7f;
        value >>= 7;
    }
    typed_call!(
        FAMILY,
        0x00d6_05d0,
        crate::havok::callback_ops::hkoarchive::writes_the_low_byte(
            e,
            this,
            byte
        ); words this, (low & 0xffff_ff00) | u32::from(byte)
    );
}

// Typed from 00dc0500
pub fn writer_constructor(
    e: &mut Engine,
    this: Ptr<TagfileWriter>,
    stream: Ptr,
    listener: Ptr,
) -> Ptr<TagfileWriter> {
    typed_call!(
        FAMILY,
        0x00d6_0830,
        crate::havok::dispatch_ops::hkoarchive::hk_oarchive_constructor(
            e,
            this.cast(),
            stream,
            0u8
        ); words this, stream, this.addr() & 0xffff_ff00
    );
    let ignored = stream.addr() & 0xffff_ff00;
    let strings = this.at(TagfileWriter::strings);
    e.call(STRING_MAP_CONSTRUCT, &args![strings, ignored]);
    let classes = this.at(TagfileWriter::classes);
    e.call(STRING_MAP_CONSTRUCT, &args![classes, ignored]);
    e.set(this, TagfileWriter::next_object_number, 0);
    let object_indices = this.at(TagfileWriter::object_indices);
    e.set(object_indices, HkMapBase::m_elem, 0);
    e.set(object_indices, HkMapBase::m_numElems, 0);
    e.set(object_indices, HkMapBase::m_hashMod, -1);
    let allocator = router_allocator(e, 0x10);
    e.call(0x00db_edb0, &args![object_indices, allocator, 0]);
    let bytes = this.at(TagfileWriter::flag_bytes);
    e.set(bytes, HkArrayBase::m_data, Ptr::NULL);
    e.set(bytes, HkArrayBase::m_size, 0);
    e.set(bytes, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let records = this.at(TagfileWriter::records);
    e.set(records, HkArrayBase::m_data, Ptr::NULL);
    e.set(records, HkArrayBase::m_size, 0);
    e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    e.call(0x00dc_0380, &args![this.at(TagfileWriter::cache), listener])
        .ptr::<ListenerCache>();
    e.call(STRING_MAP_INSERT, &args![classes, EMPTY_STRING, 0u32]);
    e.call(STRING_MAP_INSERT, &args![strings, EMPTY_STRING, 0u32]);
    this
}
