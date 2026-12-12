use super::{load_vec, store_bits, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONTENT_CLASS_RECORD: u32 = 0x0126_8910;
const COLLECTION_VTABLE: u32 = 0x010c_c364;
const CONTAINER_VTABLE_FINAL: u32 = 0x010c_c344;
const CONTAINER_VTABLE_FIRST: u32 = 0x010c_6fb0;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_GET_AABB: u32 = 0x010c_e208;
const MAXIMUM_FLOAT: u32 = 0x0104_da48;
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00d213e0
pub fn hkp_shape_collection_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this,
            collector,
            Ptr::new(CONTENT_CLASS_RECORD)
        )
    );
}

// Typed from 00d21410
pub fn hkp_shape_collection_constructor(
    e: &mut Engine,
    this: Ptr,
    shape_type: u32,
    collection_type: u8,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0xc, shape_type);
    e.mem.set_u32(at + 0x10, CONTAINER_VTABLE_FIRST);
    e.mem.set_u32(at, COLLECTION_VTABLE);
    e.mem.set_u32(at + 0x10, CONTAINER_VTABLE_FINAL);
    e.mem.set_u8(at + 0x14, 0);
    e.mem.set_u8(at + 0x15, collection_type);
    this
}

// Typed from 00d215d0
pub fn hkp_shape_collection_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let container = this.addr() + 0x10;
    let transform = transform.addr();
    let out = out.addr();
    profile_record(e, LABEL_GET_AABB);
    let start_min: u32 = e.global(MAXIMUM_FLOAT);
    store_bits(e, out, [start_min; 4]);
    let start_max: u32 = e.global(MINIMUM_FLOAT);
    store_bits(e, out + 0x10, [start_max; 4]);
    let tolerance = x87_quiet_bits(tolerance.to_bits());
    // The exe keeps the box of a child (0x20 bytes) and the scratch buffer on its stack.
    e.with_stack(0x240, |e, frame| {
        let child_box = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x30;
        let mut key = e.vcall(container, 8, &args![]).u32();
        while key != NO_KEY {
            let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
            e.vcall(child, 0x1c, &args![transform, tolerance, child_box]);
            let minimum = zip_with(load_vec(e, out), load_vec(e, child_box), minps);
            store_vec(e, out, minimum);
            let maximum = zip_with(
                load_vec(e, out + 0x10),
                load_vec(e, child_box + 0x10),
                maxps,
            );
            store_vec(e, out + 0x10, maximum);
            key = e.vcall(container, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, LABEL_END);
}
