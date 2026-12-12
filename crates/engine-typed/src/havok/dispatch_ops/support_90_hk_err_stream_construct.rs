use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_03a0;
const OSTREAM_CONSTRUCT: u32 = 0x00cc_00b0;
// Typed from 00cb1600
pub fn hk_err_stream_construct(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> Ptr {
    let t = this.addr();
    e.call(OSTREAM_CONSTRUCT, &args![this, 0u32]);
    let end = buffer.wrapping_add(size).wrapping_sub(0x20);
    e.mem.set_u32(t, 0x010c_85a0);
    if end != 0 {
        let flag = (end & 0xffff_ff00) | 1;
        // Preserve the high bytes of the flag word for the registered writer constructor.
        let capacity = size.wrapping_sub(0x20);
        let writer = engine_core::typed_call!(
            crate::havok::FAMILY, 0x00d2_74c0,
            crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(
                e, Ptr::new(end), buffer, capacity, flag.to_le_bytes()[0]
            ); words end, buffer, capacity, flag
        ).addr();
        e.mem.set_u32(t + 8, writer);
        e.call(ADD_REFERENCE, &args![writer]);
    } else {
        e.mem.set_u32(t + 8, 0);
        e.call(ADD_REFERENCE, &args![0u32]);
    }
    this
}
