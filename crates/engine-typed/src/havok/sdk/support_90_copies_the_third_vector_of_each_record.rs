use engine_core::prelude::*;

// Typed from 00ce9840
pub fn copies_the_third_vector_of_each_record(
    e: &mut Engine,
    destination: Ptr,
    source: Ptr,
    count: i32,
) {
    let mut remaining = count;
    if remaining > 0 {
        let mut to = destination.addr().wrapping_add(0x20);
        let mut from = source.addr().wrapping_add(0x20);
        loop {
            for lane in 0..4 {
                let word = e.mem.u32(from.wrapping_add(4 * lane));
                e.mem.set_u32(to.wrapping_add(4 * lane), word);
            }
            to = to.wrapping_add(0x30);
            from = from.wrapping_add(0x30);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}
