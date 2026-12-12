use engine_core::prelude::*;
const NI_STREAM_OBJECT: u32 = 0x00a8_9af0;
const VSLOT_CINFO_SIZE: u32 = 0xa8;
const VSLOT_POST_INIT: u32 = 0xa4;
fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}
const VSLOT_CREATE_CINFO: u32 = 0xb4;
// Typed from 00c87850
pub fn bhk_serializable_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (cinfo, flag) = create_cinfo(e, this.addr());
    e.call(NI_STREAM_OBJECT, &args![this, stream]);
    let size = e.vcall(this.addr(), VSLOT_CINFO_SIZE, &args![]).u32();
    let file = e.mem.u32(stream.addr() + 0x250);
    let write = e.mem.u32(file + 0xc);
    let count = e.with_stack(4, |e, one| {
        e.mem.set_u32(one.addr(), 1);
        e.call(write, &args![file, cinfo, size, one, 1u32]).u32()
    });
    let total = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, total.wrapping_add(count));
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![flag]);
}
