use engine_core::prelude::*;
const END_LABEL: u32 = 0x010c_41f8;
const SHAPE_COLLECT_LABEL: u32 = 0x010c_e1f8;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d5e600
pub fn hands_each_child_a_body_record(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    parent: Ptr,
    third: u32,
) {
    profile_record(e, SHAPE_COLLECT_LABEL);
    let iterator = this.addr() + 0x14;
    e.with_stack(0x220, |e, frame| {
        let record = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        let mut key = e.vcall(iterator, 8, &args![]).u32();
        while key != u32::MAX {
            let child = e.vcall(iterator, 0x14, &args![key, buffer]).u32();
            let motion = e.mem.u32(parent.addr() + 8);
            e.mem.set_u32(record + 8, motion);
            e.mem.set_u32(record + 0xc, parent.addr());
            e.mem.set_u32(record, child);
            e.mem.set_u32(record + 4, key);
            e.vcall(child, 0x24, &args![first, record, third]);
            key = e.vcall(iterator, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, END_LABEL);
}
