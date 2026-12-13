use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
// Typed from 00e05240
pub fn tests_the_count_word(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x20) != 0
}

// Typed from 00e05370
pub fn hkp_packfile_data_call_destructors(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x30) != 0 && e.mem.i32(base + 0x20) > 0 {
        let mask = e.mem.i32(base + 0x18);
        let mut index = 0i32;
        if mask >= 0 {
            let mut entry = e.mem.u32(base + 0x10);
            loop {
                if e.mem.u32(entry) != 0xffff_ffff {
                    break;
                }
                index += 1;
                entry = entry.wrapping_add(8);
                if index > mask {
                    break;
                }
            }
        }
        if index <= mask {
            loop {
                let entries = e.mem.u32(base + 0x10);
                let value = e
                    .mem
                    .u32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
                let record = e
                    .call(
                        STRING_MAP_GET_WITH_DEFAULT,
                        &args![base + 0x1c, value, 0u32],
                    )
                    .u32();
                if record != 0 {
                    let function = e.mem.u32(record + 8);
                    if function != 0 {
                        let entries = e.mem.u32(base + 0x10);
                        let key = e
                            .mem
                            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
                        e.call(function, &args![key]);
                    }
                }
                let mask = e.mem.i32(base + 0x18);
                let mut next = index + 1;
                if next <= mask {
                    let mut entry = e
                        .mem
                        .u32(base + 0x10)
                        .wrapping_add((next as u32).wrapping_mul(8));
                    loop {
                        if e.mem.u32(entry) != 0xffff_ffff {
                            break;
                        }
                        next += 1;
                        entry = entry.wrapping_add(8);
                        if next > mask {
                            break;
                        }
                    }
                }
                index = next;
                if index > mask {
                    break;
                }
            }
        }
    }
    e.mem.set_u32(base + 8, 0);
    e.call(MAP_CLEAR, &args![base + 0x10]);
    typed_call!(
        FAMILY,
        0x00d8_7760,
        crate::havok::record_ops::hkstringmap::hk_cached_hash_map_clear(e, Ptr::new(base + 0x1c))
    );
}

// Typed from 00e05950
pub fn finds_the_first_used_entry(e: &mut Engine, this: Ptr) -> i32 {
    let mask = e.mem.i32(this.addr() + 8);
    let mut index = 0;
    if mask >= 0 {
        let mut entry = e.mem.u32(this.addr());
        loop {
            if e.mem.u32(entry) != 0xffff_ffff {
                break;
            }
            index += 1;
            entry = entry.wrapping_add(8);
            if index > mask {
                break;
            }
        }
    }
    index
}
