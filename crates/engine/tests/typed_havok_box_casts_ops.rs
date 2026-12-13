//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpmoppaabbcastvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{box_casts_ops, HAVOK};

    #[test]
    fn hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree() {
        Diff::new(entry!(0x00da_71c0, box_casts_ops::hkpmoppaabbcastvirtualmachine::hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(Ptr, Ptr, Ptr, Ptr, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u8(0x0126_9b0c, 1);
                let shape = e.mem.alloc(32);
                let tail = e.mem.alloc(4);
                e.mem.set_u8(tail, 1);
                e.register_double(0x0200_0100, move |_, _| shape.into_ret());
                e.register_double(0x0200_0120, move |_, _| tail.into_ret());
                e.register_double(0x0200_0140, |e, a| {
                    e.mem.set_f32(a[3] + 4, 0.5);
                    Ret::default()
                });
                let code = &[0x09u8, 5, 0x31];
                let shape_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(shape_vtable + 0x14, 0x0200_0100);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x10, shape_vtable);
                let inner = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x34, table);
                let code_object = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x14, code_object);
                let holder = e.mem.alloc(0x20);
                e.mem.set_u32(holder, inner);
                e.mem.set_u32(holder + 8, 0x7777);
                let base = e.mem.alloc(0x1100);
                e.mem.write(base, code);
                e.mem.set_u32(code_object + 0x20, base);
                e.mem.set_f32(code_object + 0x1c, 2.0);
                let tail_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(tail_vtable + 4, 0x0200_0120);
                let tail_object = e.mem.alloc(0x20);
                e.mem.set_u32(tail_object, tail_vtable);
                let keys = e.mem.alloc(0x1000);
                e.mem.set_u8(keys + 0x1a0, 2);
                e.mem.set_u32(keys + 2 * 0x14 + 0x9ac, 0x0200_0140);
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(list, keys);
                e.mem.set_u32(list + 0xc, tail_object - 0xc);
                let chain = e.mem.alloc(0x20);
                let chain_end = e.mem.alloc(0x20);
                e.mem.set_u32(chain, chain_end);
                e.mem.set_u32(chain_end + 0xc, 0x0800_0000);
                let top = e.mem.alloc(0x60);
                e.mem.set_u32(top + 0x30, list);
                e.mem.set_u32(top + 0x34, chain);
                e.mem.set_u32(top + 0x38, holder);
                let out = e.mem.alloc(0x10);
                e.mem.set_f32(out + 4, 1.0);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x10, code_object);
                e.mem.set_f32(this + 0x14, 1.0);
                e.mem.set_f32(this + 0x1c, 1.0);
                e.mem.set_f32(this + 0x20, 1.0);
                e.mem.set_u32(this + 0x24, out);
                e.mem.set_u32(this + 0x28, 0x5555);
                e.mem.set_u32(this + 0x2c, top);
                let rec = e.mem.alloc(0x40);
                e.mem.set_f32(rec + 0x28, 1.0);
                let ray = e.mem.alloc(0x20);

                args![this, rec, base, ray, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_mopp_aabb_cast_virtual_machine_aabb_cast() {
        Diff::new(entry!(0x00da_8180, box_casts_ops::hkpmoppaabbcastvirtualmachine::hkp_mopp_aabb_cast_virtual_machine_aabb_cast(Ptr, Ptr, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u8(0x0126_9b0c, 1);
                let shape = e.mem.alloc(32);
                let tail = e.mem.alloc(4);
                e.mem.set_u8(tail, 1);
                e.register_double(0x0200_0100, move |_, _| shape.into_ret());
                e.register_double(0x0200_0120, move |_, _| tail.into_ret());
                e.register_double(0x0200_0140, |e, a| {
                    e.mem.set_f32(a[3] + 4, 0.5);
                    Ret::default()
                });
                let code = &[0x09u8, 5, 0x31];
                let shape_vtable = e.mem.alloc(0x40);
                e.mem.set_u32(shape_vtable + 0x14, 0x0200_0100);
                let table = e.mem.alloc(0x40);
                e.mem.set_u32(table + 0x10, shape_vtable);
                let inner = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x34, table);
                let code_object = e.mem.alloc(0x40);
                e.mem.set_u32(inner + 0x14, code_object);
                let holder = e.mem.alloc(0x20);
                e.mem.set_u32(holder, inner);
                e.mem.set_u32(holder + 8, 0x7777);
                let base = e.mem.alloc(0x1100);
                e.mem.write(base, code);
                e.mem.set_u32(code_object + 0x20, base);
                e.mem.set_f32(code_object + 0x1c, 2.0);
                let tail_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(tail_vtable + 4, 0x0200_0120);
                let tail_object = e.mem.alloc(0x20);
                e.mem.set_u32(tail_object, tail_vtable);
                let keys = e.mem.alloc(0x1000);
                e.mem.set_u8(keys + 0x1a0, 2);
                e.mem.set_u32(keys + 2 * 0x14 + 0x9ac, 0x0200_0140);
                let list = e.mem.alloc(0x20);
                e.mem.set_u32(list, keys);
                e.mem.set_u32(list + 0xc, tail_object - 0xc);
                let chain = e.mem.alloc(0x20);
                let chain_end = e.mem.alloc(0x20);
                e.mem.set_u32(chain, chain_end);
                e.mem.set_u32(chain_end + 0xc, 0x0800_0000);
                let top = e.mem.alloc(0x60);
                e.mem.set_u32(top + 0x30, list);
                e.mem.set_u32(top + 0x34, chain);
                e.mem.set_u32(top + 0x38, holder);
                let out = e.mem.alloc(0x10);
                e.mem.set_f32(out + 4, 1.0);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x10, code_object);
                e.mem.set_f32(this + 0x14, 1.0);
                e.mem.set_f32(this + 0x1c, 1.0);
                e.mem.set_f32(this + 0x20, 1.0);
                e.mem.set_u32(this + 0x24, out);
                e.mem.set_u32(this + 0x28, 0x5555);
                e.mem.set_u32(this + 0x2c, top);

                args![this, top, out, 0x6666u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
