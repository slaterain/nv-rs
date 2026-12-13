use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_RAY_CAST_COLLECT: u32 = 0x010c_e1f8;
const SHAPE_BUFFER_SIZE: u32 = 0x200;
fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d217d0
pub fn without_a_filter_every_child_is_cast_with_a_body_on_the_parent(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    parent_body: Ptr,
    collector: Ptr,
) {
    profile_record(e, LABEL_RAY_CAST_COLLECT);
    let container = this.addr() + 0x10;
    let filter = e.mem.u32(input.addr() + 0x24);
    // The stack frame: the child body (16 bytes), the filter's answer byte, the shape buffer.
    e.with_stack(0x20 + SHAPE_BUFFER_SIZE, |e, frame| {
        let body = frame.addr();
        let answer = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        let mut key = e.vcall(container, 0x8, &args![]).i32();
        while key != -1 {
            let wanted = if filter == 0 {
                true
            } else {
                let verdict = e
                    .vcall(filter, 0, &args![answer, input, this, container, key])
                    .u32();
                e.mem.u8(verdict) != 0
            };
            if wanted {
                let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
                let parent_motion = e.mem.u32(parent_body.addr() + 8);
                e.mem.set_u32(body, child);
                e.mem.set_i32(body + 4, key);
                e.mem.set_u32(body + 8, parent_motion);
                e.mem.set_u32(body + 0xc, parent_body.addr());
                e.vcall(child, 0x24, &args![input, body, collector]);
            }
            key = e.vcall(container, 0xc, &args![key]).i32();
        }
    });
    profile_record(e, LABEL_END);
}
