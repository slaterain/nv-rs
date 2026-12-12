use super::layouts::HkOstream;
use engine_core::prelude::*;
const OSTREAM_VTABLE: u32 = 0x010c_9314;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
// Typed from 00cc00e0
pub fn hk_ostream_destruct(e: &mut Engine, this: Ptr<HkOstream>) {
    e.set(this, HkOstream::vftable, OSTREAM_VTABLE);
    let writer = e.get(this, HkOstream::m_writer);
    if writer.addr() != 0 {
        e.call(REMOVE_REFERENCE, &args![writer]);
    }
    e.set(this, HkOstream::vftable, REFERENCED_OBJECT_VTABLE);
}
