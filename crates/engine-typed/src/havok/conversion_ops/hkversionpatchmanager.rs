use engine_core::prelude::*;

// Typed from 00dba230
pub fn finds_a_record_by_its_first_two_words(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let base = this.addr();
    let size = e.mem.i32(base + 4);
    if size > 0 {
        let low = e.mem.u32(key.addr());
        let high = e.mem.u32(key.addr() + 4);
        let mut entry = e.mem.u32(base);
        let mut index = 0;
        while index < size {
            if low == e.mem.u32(entry) && high == e.mem.u32(entry + 4) {
                return true;
            }
            index += 1;
            entry = entry.wrapping_add(16);
        }
    }
    false
}
