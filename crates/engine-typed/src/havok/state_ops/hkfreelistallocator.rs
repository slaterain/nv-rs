use engine_core::prelude::*;

// Typed from 00d5f850
pub fn hk_free_list_allocator_reset_peak_memory_statistics(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x18, |e, stats| {
        e.vcall(base, 0x28, &args![stats]);
        let used = e.mem.u32(stats.addr() + 4);
        e.mem.set_u32(base + 0x20, used);
    });
}
