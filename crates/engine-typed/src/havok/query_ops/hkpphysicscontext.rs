use engine_core::prelude::*;
fn find_word(e: &Engine, array: u32, value: u32) -> Option<u32> {
    let size = e.mem.i32(array + 4);
    if size <= 0 {
        return None;
    }
    let data = e.mem.u32(array);
    (0..size as u32).find(|index| e.mem.u32(data.wrapping_add(4 * index)) == value)
}
fn remove_word_swap_last(e: &mut Engine, array: u32, index: u32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size != index {
        let data = e.mem.u32(array);
        let last = e.mem.u32(data.wrapping_add(4 * size));
        e.mem.set_u32(data.wrapping_add(4 * index), last);
    }
}
// Typed from 00cd2210
pub fn a_listener_is_removed_by_moving_the_last_one_into_its_place(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let array = this.addr() + 0x84;
    if let Some(index) = find_word(e, array, listener) {
        remove_word_swap_last(e, array, index);
    }
}
