use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn report(e: &mut Engine, message: u32, id: u32, line: u32) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        e.call(REPORT_BUILDER_TEXT, &args![builder, message]);
        let sink = e.global::<u32>(REPORT_SINK);
        e.vcall(sink, 0xc, &args![1u32, id, buffer, REPORT_FILE, line]);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
const REPORT_FILE: u32 = 0x010e_ca10;
const REPORT_SINK: u32 = 0x0126_8360;
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [u32; 4];
// Typed from 00e5ad40
pub fn get_constraint_pivots(e: &mut Engine, constraint: Ptr, out_a: Ptr, out_b: Ptr) -> u32 {
    let data = e.mem.u32(constraint.addr() + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    let (from_a, from_b) = match kind {
        0 => (0x20, 0x30),
        1 | 2 | 7 => (0x50, 0x90),
        _ => {
            report(e, 0x010e_ca40, 0xabba_bf3b, 0xe2);
            return 1;
        }
    };
    copy_vector(e, data + from_a, out_a.addr());
    copy_vector(e, data + from_b, out_b.addr());
    0
}
