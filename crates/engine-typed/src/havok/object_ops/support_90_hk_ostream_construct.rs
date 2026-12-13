use super::layouts::HkOstream;
use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_03a0;
const OSTREAM_VTABLE: u32 = 0x010c_9314;
// Typed from 00cc00b0
pub fn hk_ostream_construct(e: &mut Engine, this: Ptr<HkOstream>, writer: Ptr) -> Ptr<HkOstream> {
    e.set(this, HkOstream::m_referenceCount, 1);
    e.set(this, HkOstream::vftable, OSTREAM_VTABLE);
    e.set(this, HkOstream::m_writer, writer);
    if writer.addr() != 0 {
        e.call(ADD_REFERENCE, &args![writer]);
    }
    this
}
