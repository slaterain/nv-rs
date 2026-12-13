use engine_core::prelude::*;
const ADD_CLASS_CONTENTS_ALL: u32 = 0x00cf_6920;
const HAS_CONTENTS: u32 = 0x00cf_6170;
const SKIPPED_CLASS: u32 = 0x0126_8748;
fn adjust_count(e: &mut Engine, this: Ptr, delta: u16) {
    let count = e.mem.u16(this.addr() + 6);
    e.mem.set_u16(this.addr() + 6, count.wrapping_add(delta));
}
const LOCK_RECORD: u32 = 0x0126_81d4;
// Typed from 00c90360
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, class: Ptr) {
    if class.addr() == 0 || class.addr() == SKIPPED_CLASS {
        return;
    }
    let has_contents = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), class.addr());
        let out = e.call(HAS_CONTENTS, &args![slot, class]).u32();
        e.mem.u8(out)
    });
    if has_contents != 0 {
        e.call(ADD_CLASS_CONTENTS_ALL, &args![this, class, collector]);
    }
}

// Typed from 00c903b0
pub fn remove_reference_lock_unchecked(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 4) == 0 {
        return;
    }
    adjust_count(e, this, 0xffff);
    if e.mem.u16(this.addr() + 6) == 0 {
        e.vcall(this.addr(), 0, &args![1u32]);
    }
}

// Typed from 00c90410
pub fn set_lock_mode(e: &mut Engine, mode: u32) {
    let lock = e.mem.u32(LOCK_RECORD);
    e.mem.set_u32(lock + 8, mode);
}
