use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DANGER_FORMAT: u32 = 0x010d_1190;
const DANGER_RULE: u32 = 0x010d_1148;
const HK_SNPRINTF: u32 = 0x00cb_0f60;
fn print(e: &mut Engine, base: u32, text: u32) {
    let context = e.mem.u32(base + 0x3c);
    let function = e.mem.u32(base + 0x38);
    e.call(function, &args![text, context]);
}
// Typed from 00d5edc0
pub fn hk_leak_detect_allocator_danger(
    e: &mut Engine,
    this: Ptr,
    message: u32,
    address: u32,
    record: Ptr,
) {
    let base = this.addr();
    e.with_stack(0x180, |e, frame| {
        let line = frame.addr();
        let stack = frame.addr() + 0x100;
        let size = e.mem.u32(record.addr() + 4);
        e.call(
            HK_SNPRINTF,
            &args![line, 0x100u32, DANGER_FORMAT, address, size],
        );
        print(e, base, message);
        print(e, base, line);
        let entry = e.mem.u32(record.addr());
        let count = typed_call!(FAMILY,0x00da_2b50, crate::havok::dispatch_ops::hkstacktracer::hk_stack_tracer_call_tree_get_call_stack(e, Ptr::new(base + 8), entry as i32, stack, 0x20u32 as i32)) as u32;
        let tracer = e.mem.u32(base + 4);
        let function = e.mem.u32(base + 0x38);
        let context = e.mem.u32(base + 0x3c);
        typed_call!(FAMILY,0x00da_2990, crate::havok::dispatch_ops::hkleakdetectallocator::prints_a_line_per_address_until_win_main(e, Ptr::new(tracer), Ptr::new(stack), count as i32, function, context));
        print(e, base, DANGER_RULE);
    });
}
