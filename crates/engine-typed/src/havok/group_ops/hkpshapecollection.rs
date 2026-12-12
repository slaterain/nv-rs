use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_SHAPE_COLLECT: u32 = 0x010c_e1f8;
const NO_KEY: u32 = 0xffff_ffff;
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
// Typed from 00d21450
pub fn walk_without_a_filter_remembers_the_last_hitting_key(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, LABEL_SHAPE_COLLECT);
    let depth = e.mem.u32(output.addr() + 0x40).wrapping_add(1);
    e.mem.set_u32(output.addr() + 0x40, depth);
    let container = this.addr() + 0x10;
    let filter = e.mem.u32(input.addr() + 0x24);
    let hit_key = e.with_stack(0x240, |e, base| {
        // the function's stack frame: the hit flag byte, the remembered key, the filter's
        // answer byte and the child shape's scratch buffer
        let hit_flag = base.addr() + 0x13;
        let remembered = base.addr() + 0x14;
        let filter_answer = base.addr() + 0x1b;
        let buffer = base.addr() + 0x20;
        e.mem.set_u32(remembered, NO_KEY);
        let mut key = e.vcall(container, 8, &args![]).u32();
        while key != NO_KEY {
            let accepted = if filter == 0 {
                true
            } else {
                let answer = e
                    .vcall(
                        filter,
                        0,
                        &args![filter_answer, input, this, container, key],
                    )
                    .u32();
                e.mem.u8(answer) != 0
            };
            if accepted {
                let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
                e.vcall(child, 0x20, &args![hit_flag, input, output]);
                if e.mem.u8(hit_flag) != 0 {
                    e.mem.set_u32(remembered, key);
                }
            }
            key = e.vcall(container, 0xc, &args![key]).u32();
        }
        e.mem.u32(remembered)
    });
    let depth = e.mem.u32(output.addr() + 0x40).wrapping_sub(1);
    e.mem.set_u32(output.addr() + 0x40, depth);
    if hit_key != NO_KEY {
        e.mem
            .set_u32(output.addr() + 0x20 + depth.wrapping_mul(4), hit_key);
    }
    profile_record(e, LABEL_END);
    e.mem.set_u8(out.addr(), u8::from(hit_key != NO_KEY));
    out
}
