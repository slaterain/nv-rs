use engine_core::prelude::*;
const THREAD_MEMORIES: u32 = 0xc6c;
const THREAD_MEMORY_CACHED_SIZE: u32 = 0x00d2_c350;
const THREAD_MEMORY_COUNT: u32 = 32;
const THREAD_MEMORY_SIZE: u32 = 0x138;
// Typed from 00cd06f0
pub fn hk_free_list_memory_system_get_memory_statistics(e: &mut Engine, this: Ptr, stats: Ptr) {
    let base = this.addr();
    let stats = stats.addr();
    for index in 0..THREAD_MEMORY_COUNT {
        let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
        if e.mem.u8(record + 0x12c) != 0 {
            let cached = e.call(THREAD_MEMORY_CACHED_SIZE, &args![record]).u32();
            let second = e.mem.u32(stats + 4).wrapping_add(cached);
            e.mem.set_u32(stats + 4, second);
            let first = e.mem.u32(stats).wrapping_add(e.mem.u32(record + 0x130));
            e.mem.set_u32(stats, first);
        }
    }
    e.mem.set_u32(stats + 8, 0);
}
