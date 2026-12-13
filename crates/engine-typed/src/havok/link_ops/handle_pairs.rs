use engine_core::prelude::*;
fn owner(e: &Engine, handle: u32) -> u32 {
    handle.wrapping_add_signed(i32::from(e.mem.i8(handle.wrapping_add(5))))
}
fn notify(e: &mut Engine, pair: u32, kind: u8, slot: u32) {
    for off in [0, 4] {
        let current = e.mem.u32(pair.wrapping_add(off));
        if e.mem.u8(current.wrapping_add(4)) != kind {
            continue;
        }
        let other = e.mem.u32(pair.wrapping_add(4 - off));
        if off == 0 && kind == 3 && e.mem.u8(other.wrapping_add(4)) == 3 {
            return;
        }
        let main = owner(e, current);
        let receiver = main.wrapping_add_signed(i32::from(e.mem.i8(main.wrapping_add(16))));
        let argument = owner(e, other);
        e.vcall(receiver, slot, &args![argument]);
    }
}
// Typed from 00cf6de0
pub fn add_phantom_pair(e: &mut Engine, _this: Ptr, pair: Ptr) {
    notify(e, pair.addr(), 2, 0x1c);
}
// Typed from 00cf6e40
pub fn remove_phantom_pair(e: &mut Engine, _this: Ptr, pair: Ptr) {
    notify(e, pair.addr(), 2, 0x24);
}
// Typed from 00cf6ea0
pub fn add_border_pair(e: &mut Engine, _this: Ptr, pair: Ptr) {
    notify(e, pair.addr(), 3, 0x1c);
}
// Typed from 00cf6f10
pub fn remove_border_pair(e: &mut Engine, _this: Ptr, pair: Ptr) {
    notify(e, pair.addr(), 3, 0x24);
}
// Typed from 00d01fc0
pub fn threaded_add_phantom_pair(e: &mut Engine, _this: Ptr, pair: u32) {
    notify(e, pair, 2, 0x1c);
}
// Typed from 00d02020
pub fn threaded_remove_phantom_pair(e: &mut Engine, _this: Ptr, pair: u32) {
    notify(e, pair, 2, 0x24);
}
// Typed from 00d02080
pub fn threaded_add_border_pair(e: &mut Engine, _this: Ptr, pair: u32) {
    notify(e, pair, 3, 0x1c);
}
// Typed from 00d020f0
pub fn threaded_remove_border_pair(e: &mut Engine, _this: Ptr, pair: u32) {
    notify(e, pair, 3, 0x24);
}
