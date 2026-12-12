use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const NO_SNAP_TIME: u32 = 0x0101_2054;
const ABORT_FLAG: u32 = 0x0126_9200;
const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;
// Typed from 00cf89c0
pub fn hkp_simulation_snap_simulate_time_and_get_time_to_advance_to(
    e: &mut Engine,
    this: Ptr,
) -> f32 {
    let base = this.addr();
    let marker = x87_quiet(e.global::<f32>(NO_SNAP_TIME));
    if marker.partial_cmp(&e.mem.f32(base + 0x20)) != Some(Ordering::Equal) {
        let difference = crate::native::to_float(
            f64::from(x87_quiet(e.mem.f32(base + 0x20)))
                - f64::from(x87_quiet(e.mem.f32(base + 0x18))),
        );
        let distance = x87_quiet(difference).abs();
        let tolerance = x87_quiet(e.mem.f32(base + 0x24));
        if tolerance.partial_cmp(&distance) == Some(Ordering::Greater) {
            let time = x87_quiet_bits(e.mem.u32(base + 0x18));
            e.mem.set_u32(base + 0x20, time);
        }
    }
    let snapped = marker.partial_cmp(&e.mem.f32(base + 0x20));
    let time = x87_quiet(e.mem.f32(base + 0x18));
    if snapped == Some(Ordering::Equal) {
        return time;
    }
    let snap_time = x87_quiet(e.mem.f32(base + 0x20));
    if snap_time.partial_cmp(&time) == Some(Ordering::Greater) {
        time
    } else {
        snap_time
    }
}

// Typed from 00cf92c0
pub fn process_entry(e: &mut Engine, _this: u32, entry: u32, info: u32, output: u32) {
    let fill = x87_quiet_bits(e.mem.u32(OUTPUT_INITIAL_FLOAT));
    e.mem.set_u32(output + 0x3030, fill);
    e.mem.set_u32(output + 0x3080, 0);
    let points = output + 0x10;
    e.mem.set_u32(output, points);
    let tables = e.mem.u32(info);
    e.mem.set_u32(info + 0x60, tables.wrapping_add(0x1c60));
    let row = (i32::from(e.mem.i8(entry + 0xc)) as u32).wrapping_shl(6);
    let value = e.mem.u32(row.wrapping_add(tables).wrapping_add(0x1c30));
    e.mem.set_u32(info + 0x14, value);
    let agent = e.mem.u32(entry + 8);
    typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(entry), Ptr::new(info), Ptr::new(output)); words entry,info,output,agent);
    if e.global::<u32>(ABORT_FLAG) == 1 || e.mem.u32(output) == points {
        return;
    }
    let first = e.mem.u32(entry + 0x10);
    let second = e.mem.u32(entry + 0x14);
    let agent = e.mem.u32(entry + 8);
    e.vcall(agent, 0x18, &args![first, second, info, output]);
}
