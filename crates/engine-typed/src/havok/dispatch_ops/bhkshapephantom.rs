use engine_core::prelude::*;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const HAVOK_TRANSFORM: u32 = 0xb0;
const TRANSFORM_SIZE: u32 = 0x40;
// Typed from 00c9ec00
pub fn copies_the_transform_between_two_locks(e: &mut Engine, this: Ptr, out: Ptr) {
    if this.addr() == 0 {
        return;
    }
    let object = e.mem.u32(this.addr() + 8);
    if object == 0 {
        return;
    }
    e.call(EMPTY_LOCK, &args![this]);
    for word in 0..TRANSFORM_SIZE / 4 {
        let value = e.mem.u32(object + HAVOK_TRANSFORM + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    e.call(EMPTY_LOCK, &args![this]);
}
