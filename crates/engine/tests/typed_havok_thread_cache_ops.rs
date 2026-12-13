//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkthreadmemory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{thread_cache_ops, HAVOK};

    #[test]
    fn hk_thread_memory_on_row_full() {
        Diff::new(entry!(
            0x00d2_c450,
            thread_cache_ops::hkthreadmemory::hk_thread_memory_on_row_full(Ptr, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            e.mem.set_u32(this + 8, 2);
            let block = e.mem.alloc(32);
            let vt = e.mem.alloc(32);
            e.mem.set_u32(vt + 0x1c, 0x0900_001c);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, vt);
            e.mem.set_u32(this + 4, allocator);
            e.register_double(0x0900_001c, |_, _| Ret::default());
            args![this, 2i32, block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_alloc() {
        Diff::new(entry!(0x00d2_c5a0, thread_cache_ops::hkthreadmemory::hk_thread_memory_block_alloc(Ptr, i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x140);
                let head = e.mem.alloc(32);
                let next = e.mem.alloc(32);
                e.mem.set_u32(head, next);
                e.mem.set_u32(next, 0);
                e.mem.set_u32(this + 8, 4);
                e.mem.set_u8(this + 0xda, 2);
                e.mem.set_u32(this + 0x1c, head);
                e.mem.set_u32(this + 0x20, 2);
                e.mem.set_u32(this + 0x9c, 32);
                args![this, 32i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_free() {
        Diff::new(entry!(
            0x00d2_c600,
            thread_cache_ops::hkthreadmemory::hk_thread_memory_block_free(Ptr, u32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            let block = e.mem.alloc(32);
            args![this, block, 32i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_release_cached_memory() {
        Diff::new(entry!(
            0x00d2_c7a0,
            thread_cache_ops::hkthreadmemory::hk_thread_memory_release_cached_memory(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            e.register_double(0x00d2_c520, |e, a| {
                e.mem.set_u32(a[0] + 12 + 8 * a[1], 0);
                e.mem.set_u32(a[0] + 16 + 8 * a[1], 0);
                Ret::default()
            });
            args![this].to_vec()
        })
        .goes_by_address(&[0x00d2_c520])
        .run()
        .assert_same();
    }
}

#[test]
#[should_panic(expected = "was written: its link was")]
fn a_cached_block_overwrite_is_reported_before_reuse() {
    use engine_core::hkmem_check::{force, Mode};
    use engine_core::prelude::*;
    use engine_typed::havok::thread_cache_ops::hkthreadmemory::{
        hk_thread_memory_block_alloc, hk_thread_memory_block_free,
    };

    let mut e = Engine::new();
    let cache = e.mem.alloc(0x140);
    let block = e.mem.alloc(32);
    e.mem.set_u32(cache + 8, 4);
    e.mem.set_u8(cache + 0xda, 2);
    e.mem.set_u32(cache + 0x9c, 32);
    force(Mode::Allocs);
    hk_thread_memory_block_free(&mut e, Ptr::new(cache), block, 32);
    e.mem.set_u32(block, 0x3a03_3c7b);
    hk_thread_memory_block_alloc(&mut e, Ptr::new(cache), 32);
}
