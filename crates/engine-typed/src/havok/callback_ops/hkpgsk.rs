use engine_core::prelude::*;
use std::cmp::Ordering;
const COPY_HIT_RECORD: u32 = 0x009c_1aa0;
const LABEL_CAST_RAY_END: u32 = 0x010c_41f8;
const LABEL_CAST_RAY_START: u32 = 0x010d_51b4;
type Vec4 = [f32; 4];
fn monitor_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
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
// Typed from 00daac40
pub fn hkp_gsk_cast_ray(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    shape: Ptr,
    ray: Ptr,
    hit: Ptr,
) -> Ptr {
    monitor_record(e, LABEL_CAST_RAY_START);
    e.with_stack(0xa0, |e, frame| {
        let f = frame.addr();
        for index in 0..20 {
            let word = e.mem.u32(hit.addr() + 4 * index);
            e.mem.set_u32(f + 0x50 + 4 * index, word);
        }
        let identity: [Vec4; 3] = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        for (row, value) in identity.into_iter().enumerate() {
            st(
                e,
                f + 0x20 + 16 * u32::try_from(row).expect("index fits in a game word"),
                value,
            );
        }
        e.call(
            0x00da_9b30,
            &args![
                this,
                Ptr::<()>::new(f + 0x1b),
                shape,
                0,
                Ptr::<()>::new(f + 0x20),
                ray,
                Ptr::<()>::new(f + 0x50),
            ],
        );
        monitor_record(e, LABEL_CAST_RAY_END);
        let hit_found = e.mem.u8(f + 0x1b) != 0;
        let fraction = e.mem.f32(f + 0x60);
        // `FLDZ; FCOMP; TEST AH,0x44; JNP`: only an ordered equality with zero is a miss.
        if hit_found && fraction.partial_cmp(&0.0) != Some(Ordering::Equal) {
            e.call(COPY_HIT_RECORD, &args![hit, f + 0x50]);
            e.mem.set_u8(found.addr(), 1);
        } else {
            e.mem.set_u8(found.addr(), 0);
        }
    });
    found
}
