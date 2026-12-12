use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const VTABLE: u32 = 0x010c_e688;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d2b990
pub fn hk_buffered_stream_reader_refill_buffer(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    // The local byte is at +3 of the exe's one-word frame.
    let ok = e.with_stack(4, |e, local| {
        let result = e.vcall(stream, 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(result)
    });
    if ok == 0 {
        return true;
    }
    typed_call!(FAMILY,0x00d2_b900, crate::havok::dispatch_ops::hkbufferedstreamreader::hk_buffered_stream_reader_prepare_buffer_for_refill(e, this));
    let space = (e.mem.u32(t + 0x18) as i32).wrapping_sub(e.mem.u32(t + 0x14) as i32);
    let mut total: i32 = 0;
    if space > 0 {
        loop {
            let destination = e.mem.u32(t + 0xc).wrapping_add(e.mem.u32(t + 0x10));
            let stream = e.mem.u32(t + 8);
            let count = e
                .vcall(stream, 0x10, &args![destination, space as u32])
                .u32();
            let end = e.mem.u32(t + 0x14).wrapping_add(count);
            e.mem.set_u32(t + 0x14, end);
            total = total.wrapping_add(count as i32);
            if count != space as u32 {
                return total == 0;
            }
            if total >= space {
                break;
            }
        }
    }
    false
}

// Typed from 00d2bc30
pub fn construct(e: &mut Engine, this: Ptr, stream: u32, size: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t + 8, stream);
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t, VTABLE);
    typed_call!(
        FAMILY,
        0x00d2_bbd0,
        crate::havok::dispatch_ops::hkbufferedstreamreader::construct_buffer(
            e,
            Ptr::<()>::new(t + 0xc),
            size
        )
    )
    .cast::<()>();
    let stream = e.mem.u32(t + 8);
    e.call(ADD_REFERENCE, &args![stream]);
    this
}

// Typed from 00d2bc70
pub fn destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    e.mem.set_u32(t, VTABLE);
    e.call(REMOVE_REFERENCE, &args![stream]);
    typed_call!(
        FAMILY,
        0x00d2_bc10,
        crate::havok::dispatch_ops::hkbufferedstreamreader::destruct_buffer(
            e,
            Ptr::<()>::new(t + 0xc)
        )
    );
    e.mem.set_u32(t, BASE_VTABLE);
}
