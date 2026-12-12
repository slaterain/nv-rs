use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_MAXIMUM_PROJECTION: u32 = 0x010c_e228;
const MINIMUM_FLOAT: u32 = 0x0104_e148;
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
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d216e0
pub fn hkp_shape_collection_get_maximum_projection(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
) -> f32 {
    profile_record(e, LABEL_MAXIMUM_PROJECTION);
    let mut maximum = x87_quiet(e.global::<f32>(MINIMUM_FLOAT));
    let container = this.addr() + 0x10;
    e.with_stack(0x210, |e, buffer| {
        let mut key = e.vcall(container, 8, &args![]).u32();
        while key != NO_KEY {
            let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
            let projection = e.vcall(child, 0xc, &args![direction]).f32();
            if projection.partial_cmp(&maximum) != Some(std::cmp::Ordering::Less) {
                maximum = x87_quiet(projection);
            }
            key = e.vcall(container, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, LABEL_END);
    maximum
}
