use engine_core::prelude::*;
const PROCESS_CHUNK: u32 = 0x00c6_74d0;
const FINISH_BATCH: u32 = 0x00c6_76e0;
const FINISH_UPDATE: u32 = 0x00c6_7850;
const FLUSH_LIST: u32 = 0x00c6_8a40;
const UPDATE_BATCH: u32 = 0x00c6_aac0;
const TRIMMED_FLAG: u32 = 0x0126_77a2;
const TRIM_LIMIT: u32 = 0x011a_fe80;
// Typed from 00c6b540
pub fn a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) {
    let me = this.addr();
    let counter = e.mem.u32(me + 0x18);
    if counter == 0 {
        if e.mem.u32(me + 0x30) != 0 && flag.to_le_bytes()[0] == 0 {
            e.call(FLUSH_LIST, &args![this]);
        }
        return;
    }
    let counter = counter - 1;
    e.mem.set_u32(me + 0x18, counter);
    if counter != 0 {
        return;
    }
    if flag.to_le_bytes()[0] == 0 {
        e.call(FLUSH_LIST, &args![this]);
    } else {
        let size = e.mem.u32(me + 0x30);
        if size != 0 && e.mem.u8(TRIMMED_FLAG) == 0 {
            if size >= 0xbb8 {
                e.mem.set_u32(me + 0x30, 0xbb8);
            }
            let size = e.mem.u32(me + 0x30);
            let count = size.min(e.mem.u32(TRIM_LIMIT));
            let rest = size - count;
            let list = e.mem.u32(me + 0x2c);
            let chunk = list.wrapping_add(rest.wrapping_mul(4));
            e.call(PROCESS_CHUNK, &args![this, chunk, count]);
            e.mem.set_u32(me + 0x30, rest);
            e.mem.set_u8(TRIMMED_FLAG, 1);
        }
    }
    e.call(FINISH_BATCH, &args![this]);
    e.call(UPDATE_BATCH, &args![this]);
    e.call(FINISH_UPDATE, &args![this]);
}
