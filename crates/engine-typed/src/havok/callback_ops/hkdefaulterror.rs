use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_ASSERT: u32 = 0x0104_df40;
const LABEL_ERROR: u32 = 0x0104_df38;
const LABEL_NONE: u32 = 0x0101_1584;
const LABEL_REPORT: u32 = 0x0104_df50;
const LABEL_WARNING: u32 = 0x0104_df48;
// Typed from 00d2b4f0
pub fn hk_default_error_message(
    e: &mut Engine,
    this: Ptr,
    severity: u32,
    id: u32,
    text: u32,
    file: u32,
    line: u32,
) -> u32 {
    let handler = this.addr();
    let mut id = id;
    let sections = e.mem.u32(handler + 0x18);
    if id == 0xffff_ffff && sections != 0 {
        let stack = e.mem.u32(handler + 0x14);
        id = e
            .mem
            .u32(stack.wrapping_add(sections.wrapping_mul(4)).wrapping_sub(4));
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let out = e.vcall(handler, 0x14, &args![slot, id]).u32();
        if e.mem.u8(out) == 0 {
            return 0;
        }
        let (label, trace) = match severity {
            0 => (LABEL_REPORT, 0),
            1 => (LABEL_WARNING, 0),
            2 => (LABEL_ASSERT, 1),
            3 => (LABEL_ERROR, 1),
            _ => (LABEL_NONE, 0),
        };
        typed_call!(
            FAMILY,
            0x00d2_b3e0,
            crate::havok::dispatch_ops::hkdefaulterror::hk_default_error_show_message(
                e, this, label, id, text, file, line, trace
            )
        );
        u32::from(severity == 2 || severity == 3)
    })
}
