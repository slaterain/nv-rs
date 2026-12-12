use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d2de20
pub fn hkp_bv_tree_stream_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    let this = this.addr();
    for word in 0..8 {
        e.mem.set_u32(this + 0x10 + 4 * word, 0);
    }
    let object = e.mem.u32(body_b.addr());
    let answer = e.vcall(object, 0x10, &args![]).u32();
    let contact_mgr = e.mem.u32(this + 8);
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        for (index, word) in [
            body_a.addr(),
            body_b.addr(),
            0,
            answer,
            third,
            contact_mgr,
            fourth,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(block + 4 * u32::try_from(index).expect("index fits in a game word"), word);
        }
        typed_call!(FAMILY,0x00da_48e0, crate::havok::link_ops::hkpagent1nmachine::hk_agent1n_machine_update_shape_collection_filter(e, Ptr::new(this + 0x30), Ptr::new(block)));
    });
}
