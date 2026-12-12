//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HEAP_FREE: u32 = 0x00aa_4060;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_collidable_collidable_filter_delete() {
        Diff::new(entry!(0x00c6_6420, callback_ops::bhkworld::hkp_collidable_collidable_filter_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_ray_collidable_filter_delete() {
        Diff::new(entry!(0x00c6_6450, callback_ops::bhkworld::hkp_ray_collidable_filter_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_shape_collection_filter_delete() {
        Diff::new(entry!(0x00c6_6480, callback_ops::bhkworld::hkp_shape_collection_filter_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_ray_shape_collection_filter_delete() {
        Diff::new(entry!(0x00c6_64b0, callback_ops::bhkworld::hkp_ray_shape_collection_filter_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_broad_phase_cast_collector_delete() {
        Diff::new(entry!(0x00c6_64e0, callback_ops::bhkworld::hkp_broad_phase_cast_collector_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_delete() {
        Diff::new(entry!(0x00c6_6600, callback_ops::bhkworld::bhk_on_startup_callback_delete(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(8);

        e.register_double(HEAP_FREE, move |_, a| {
            assert_eq!(a, [HEAP_SINGLETON, this]);
            Ret::default()
        });
args![this, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_delete_adjustor_8() {
        Diff::new(entry!(0x00c6_6630, callback_ops::bhkworld::bhk_on_startup_callback_delete_adjustor_8(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_f470]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let adjustment: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let object = 0x0500_1000;
        e.register_double(0x00df_f470, move |_, a| {
            assert_eq!(a[0], object - adjustment);
            assert_eq!(a[1], 1);
            ret(a[0])
        });
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_delete_adjustor_12() {
        Diff::new(entry!(0x00c6_6640, callback_ops::bhkworld::bhk_on_startup_callback_delete_adjustor_12(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_f470]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let adjustment: u32 = 12;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let object = 0x0500_1000;
        e.register_double(0x00df_f470, move |_, a| {
            assert_eq!(a[0], object - adjustment);
            assert_eq!(a[1], 1);
            ret(a[0])
        });
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_delete_adjustor_16() {
        Diff::new(entry!(0x00c6_6650, callback_ops::bhkworld::bhk_on_startup_callback_delete_adjustor_16(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_f470]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let adjustment: u32 = 16;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let object = 0x0500_1000;
        e.register_double(0x00df_f470, move |_, a| {
            assert_eq!(a[0], object - adjustment);
            assert_eq!(a[1], 1);
            ret(a[0])
        });
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_on_startup_callback_delete_adjustor_20() {
        Diff::new(entry!(0x00c6_6660, callback_ops::bhkworld::bhk_on_startup_callback_delete_adjustor_20(Ptr, u8) -> Ptr)).goes_by_address(&[0x00df_f470]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let adjustment: u32 = 20;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let object = 0x0500_1000;
        e.register_double(0x00df_f470, move |_, a| {
            assert_eq!(a[0], object - adjustment);
            assert_eq!(a[1], 1);
            ret(a[0])
        });
args![object, 1u32].to_vec()
}).run().assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn install_router(e: &mut Engine, log: &CallLog, cursor: u32) -> (u32, u32) {
        let slots = [
            (4, 0x0900_a004),
            (8, ALLOCATOR_FREE_SIZED),
            (0xc, 0x0900_a00c),
            (0x10, ALLOCATOR_FREE),
        ];
        for (_, double) in slots {
            recorder(e, log, double, 0x2222_0000);
        }
        let allocator = object_with_vtable(e, &slots);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, cursor);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (router, allocator)
    }
    const ALLOCATOR_FREE: u32 = 0x0900_a010;
    const ALLOCATOR_FREE_SIZED: u32 = 0x0900_a008;
    fn object_with_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (slot, function) in slots {
            e.mem.set_u32(vtable + slot, *function);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }
    fn recorder(e: &mut Engine, log: &CallLog, address: u32, eax: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn empties_the_array_of_0xd0_byte_elements() {
        Diff::new(entry!(
            0x00c7_b0b0,
            callback_ops::bhkragdollcontroller::empties_the_array_of_0xd0_byte_elements(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 3);
            e.mem.set_u32(this + 8, 5 | 0x4000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn empties_the_array_of_4_byte_elements() {
        Diff::new(entry!(
            0x00c7_b0f0,
            callback_ops::bhkragdollcontroller::empties_the_array_of_4_byte_elements(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 3);
            e.mem.set_u32(this + 8, 5 | 0x4000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn empties_the_array_of_8_byte_elements() {
        Diff::new(entry!(
            0x00c7_bf10,
            callback_ops::bhkragdollcontroller::empties_the_array_of_8_byte_elements(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 3);
            e.mem.set_u32(this + 8, 5 | 0x4000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn empties_the_array_of_2_byte_elements() {
        Diff::new(entry!(
            0x00c7_bf50,
            callback_ops::bhkragdollcontroller::empties_the_array_of_2_byte_elements(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 3);
            e.mem.set_u32(this + 8, 5 | 0x4000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn empties_the_array_of_0x30_byte_elements() {
        Diff::new(entry!(
            0x00c7_bf90,
            callback_ops::bhkragdollcontroller::empties_the_array_of_0x30_byte_elements(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (_, _allocator) = install_router(e, &log, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, 0xd000);
            e.mem.set_u32(this + 4, 3);
            e.mem.set_u32(this + 8, 5 | 0x4000_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_stack_array_and_restores_the_allocation_cursor() {
        Diff::new(entry!(0x00c7_d480, callback_ops::bhkragdollcontroller::releases_the_stack_array_and_restores_the_allocation_cursor(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let (_router, _allocator) = install_router(e, &log, 0x1234);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0xd000);
        e.mem.set_u32(this + 4, 2);
        e.mem.set_u32(this + 8, 3);
        e.mem.set_u32(this + 0xc, 0xd000);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_stack_array_and_restores_the_allocation_cursor_ov2() {
        Diff::new(entry!(0x00c7_d520, callback_ops::bhkragdollcontroller::releases_the_stack_array_and_restores_the_allocation_cursor_ov2(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let (_router, _allocator) = install_router(e, &log, 0x1234);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0xd000);
        e.mem.set_u32(this + 4, 2);
        e.mem.set_u32(this + 8, 3);
        e.mem.set_u32(this + 0xc, 0xd000);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const MOTION_STATE_CONSTRUCT: u32 = 0x00cf_2410;
    #[test]
    fn construct() {
        Diff::new(
            entry!(0x00c8_6530, callback_ops::hkpmotion::construct(Ptr, Ptr, u32, u8) -> Ptr),
        )
        .goes_by_address(&[0x00cf_2410])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let first_value: f32 = 37.9;
            let use_class: u8 = 1;
            let this = e.mem.alloc(0x130);
            for offset in (0..0x130).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            let first = e.mem.alloc(0x10);
            e.mem.set_f32(first, first_value);
            e.register(MOTION_STATE_CONSTRUCT, |_, _| Ret::default());

            args![this, first, 0x1234u32, use_class].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbody {
    const RIGID_BODY_SET_POSITION: u32 = 0x00ca_8800;
    const RIGID_BODY_SET_ROTATION: u32 = 0x00ca_8830;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops::layouts::BhkRigidBody;
    use engine_typed::havok::{callback_ops, HAVOK};
    const EMPTY_LOCK: u32 = 0x00a2_9680;
    fn quiet_lock(e: &mut Engine) {
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }
    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn bhk_rigid_body_set_position() {
        Diff::new(entry!(
            0x00c8_d170,
            callback_ops::bhkrigidbody::bhk_rigid_body_set_position(Ptr<BhkRigidBody>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let setter: u32 = RIGID_BODY_SET_POSITION;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _hk) = rigid_body(e, &[]);
            quiet_lock(e);
            e.register(setter, |_, _| Ret::default());

            args![body, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_set_rotation() {
        Diff::new(entry!(
            0x00c8_d1a0,
            callback_ops::bhkrigidbody::bhk_rigid_body_set_rotation(Ptr<BhkRigidBody>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let setter: u32 = RIGID_BODY_SET_ROTATION;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _hk) = rigid_body(e, &[]);
            quiet_lock(e);
            e.register(setter, |_, _| Ret::default());

            args![body, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdebugdisplay {
    const THREE_F32: u32 = 0x0101_7718;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops::layouts::HkDebugDisplay;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARROW_HEAD_START: u32 = 0x0101_9de0;
    const ARROW_HEAD_WIDTH: u32 = 0x010c_69c4;
    const ARROW_HEAD_WIDTH_NEGATED: u32 = 0x010c_69c0;
    const ARROW_MINIMUM_LENGTH_SQUARED: u32 = 0x0104_da4c;
    const DISPLAY_LINE: u32 = 0x00c9_86c0;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    fn display_with(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let vtable = e.mem.alloc(0x40);
        for slot in (0xc..=0x3c).step_by(4) {
            e.mem.set_u32(vtable + slot, SLOTS + slot);
            e.register_double(SLOTS + slot, |_, _| Ret::default());
        }
        e.register_double(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register_double(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        let handlers: Vec<u32> = (0..count)
            .map(|_| {
                let handler = e.mem.alloc(0x10);
                e.mem.set_u32(handler, vtable);
                handler
            })
            .collect();
        let array = e.mem.alloc(4 * count.max(1));
        for (index, handler) in handlers.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *handler);
        }
        let lock = e.mem.alloc(0x18);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, array);
        e.mem.set_u32(this + 0xc, count);
        e.mem.set_u32(this + 0x10, count);
        e.mem.set_u32(this + 0x14, lock);
        (this, lock, handlers)
    }
    fn install_arrow_constants(e: &mut Engine) {
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(ARROW_MINIMUM_LENGTH_SQUARED, 0.0001f32);
        e.set_global(ARROW_HEAD_START, 0.85f32);
        e.set_global(ARROW_HEAD_WIDTH, 0.15f32);
        e.set_global(ARROW_HEAD_WIDTH_NEGATED, -0.15f32);
        for lane in 0..4 {
            e.set_global(ONES_VECTOR + 4 * lane, 1.0f32);
        }
    }
    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut().push(Line {
                words: a.to_vec(),
                from: load_vec(e, a[1]),
                to: load_vec(e, a[2]),
            });
            Ret::default()
        });
        lines
    }
    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    struct Line {
        words: Vec<u32>,
        from: [f32; 4],
        to: [f32; 4],
    }
    type Lines = Rc<RefCell<Vec<Line>>>;
    const SLOTS: u32 = 0x4a00_0000;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    const ABS_MASK: u32 = 0x0101_7d10;
    const DISPLAY_ARROW: u32 = 0x00c9_8880;
    const AMBIENT_BLUE: u32 = 0x010c_6850;
    const AMBIENT_GREEN: u32 = 0x0101_81bc;
    const BYTE_TO_UNIT: u32 = 0x0102_31e8;
    const DEBUG_DISPLAY_SINGLETON: u32 = 0x0126_81e0;
    const DISPLAY_TRIANGLE: u32 = 0x00c9_8720;
    const KEY_SCALE: u32 = 0x0101_6264;
    const LIGHT_ONE: [u32; 3] = [0x0101_6248, 0x0101_62c0, 0x0101_2068];
    const LIGHT_STRENGTH: u32 = 0x0101_77e8;
    const LIGHT_TWO: [u32; 3] = [0x0104_fe20, 0x0104_a494, 0x0101_2054];
    const RGB_FROM_FLOATS: u32 = 0x00ca_bb30;
    fn install_lighting_constants(e: &mut Engine) {
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for (address, value) in [
            (LIGHT_ONE[1], 2.0f32),
            (LIGHT_ONE[2], 1.0),
            (LIGHT_TWO[0], -3.0),
            (LIGHT_TWO[1], -2.0),
            (LIGHT_TWO[2], -1.0),
            (LIGHT_STRENGTH, 0.9),
            (AMBIENT_GREEN, 0.05),
            (AMBIENT_BLUE, 0.08),
            (KEY_SCALE, 0.75),
        ] {
            e.set_global(address, value);
        }
        e.set_global(BYTE_TO_UNIT, 1.0f64 / 255.0);
        for lane in 0..4 {
            e.set_global(ZERO_VECTOR + 4 * lane, 0.0f32);
        }
    }
    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;
    const DISPLAY_OFFSET_LINE: u32 = 0x00c9_8820;
    const ROTATION_BIAS: u32 = 0x010c_71e0;
    const TRANSFORM_POINT: u32 = 0x00c7_f7a0;
    fn install_rotation_bias(e: &mut Engine) {
        for lane in 0..4 {
            e.set_global(ROTATION_BIAS + 4 * lane, -0.5f32);
        }
    }
    fn install_transform(e: &mut Engine, address: u32) {
        e.register(address, |e, a| {
            let marker = e.mem.f32(a[1]);
            let mut v = load_vec(e, a[2]);
            v[0] += marker;
            store_vec(e, a[0], v);
            Ret::default()
        });
    }
    fn transform_with_marker(e: &mut Engine, marker: f32) -> u32 {
        let at = aligned(e, 0x40);
        e.mem.set_f32(at, marker);
        at
    }
    const BONE_LENGTH_BELOW_FLOOR: u32 = 0x0101_e2bc;
    const BONE_LENGTH_FLOOR: u32 = 0x0101_ffa0;
    const BONE_LENGTH_LIMIT: u32 = 0x0101_7b78;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const DISPLAY_BONES: u32 = 0x00c9_98b0;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const ALLOCATOR: u32 = 0x4b00_0000;
    #[test]
    fn arrow() {
        Diff::new(entry!(
            0x00c9_8880,
            callback_ops::hkdebugdisplay::arrow(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let start: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let direction: [f32; 4] = [3.0, 0.0, 0.0, 0.0];
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_arrow_constants(e);
            let _lines = record_lines(e, DISPLAY_LINE);
            let start_at = vector_at(e, start);
            let direction_at = vector_at(e, direction);
            args![this, start_at, direction_at, 0xff12_3456u32, 8u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn plane() {
        Diff::new(entry!(
            0x00c9_8e60,
            callback_ops::hkdebugdisplay::plane(Ptr<HkDebugDisplay>, u32, u32, f32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c9_8880])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let normal: [f32; 3] = [0.0, 0.0, 1.0];
            let offset: f32 = 2.0;
            let size: f32 = 2.0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            let _lines = record_lines(e, DISPLAY_LINE);
            let _arrows = record_lines(e, DISPLAY_ARROW);
            let plane_at = vector_at(e, [normal[0], normal[1], normal[2], offset]);
            let point_at = vector_at(e, [0.0; 4]);
            args![this, plane_at, point_at, size, 0x55u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn lit_triangle() {
        Diff::new(entry!(
            0x00c9_9210,
            callback_ops::hkdebugdisplay::lit_triangle(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00ca_bb30])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let argb: u32 = 0xff80_4020;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_lighting_constants(e);
            let display = e.mem.alloc(0x20);
            e.set_global(DEBUG_DISPLAY_SINGLETON, display);
            e.register(RGB_FROM_FLOATS, |_, _| Ret {
                eax: 0x1234_5678,
                ..Ret::default()
            });
            e.register(DISPLAY_TRIANGLE, |_, _| Ret::default());
            let a = vector_at(e, [0.0; 4]);
            let b = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
            let c = vector_at(e, [0.0, 1.0, 0.0, 0.0]);

            args![a, b, c, argb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn rotated_line() {
        Diff::new(entry!(
            0x00c9_9610,
            callback_ops::hkdebugdisplay::rotated_line(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_8820])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let rotation: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
            let vector: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            install_transform(e, TRANSFORM_POINT);
            let _lines = record_lines(e, DISPLAY_OFFSET_LINE);
            let transform = transform_with_marker(e, 10.0);
            store_vec(e, transform + 0x10, rotation);
            let point = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
            let vector_at_address = vector_at(e, vector);
            args![
                this,
                transform,
                point,
                vector_at_address,
                0x99u32,
                5u32,
                6u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn axis_arrows() {
        Diff::new(entry!(
            0x00c9_9720,
            callback_ops::hkdebugdisplay::axis_arrows(Ptr<HkDebugDisplay>, u32, f32, u32, u32)
        ))
        .goes_by_address(&[0x00c9_8880])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let size: f32 = 2.0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_transform(e, TRANSFORM_POINT);
            let _arrows = record_lines(e, DISPLAY_ARROW);
            let transform = transform_with_marker(e, 10.0);
            args![this, transform, size, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn two_bones() {
        Diff::new(entry!(
            0x00c9_98b0,
            callback_ops::hkdebugdisplay::two_bones(
                Ptr<HkDebugDisplay>,
                u16,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                f32,
                bool,
            )
        ))
        .goes_by_address(&[0x00c6_6320])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let child: [f32; 3] = [3.0, 4.0, 0.0];
            let scale: f32 = 2.0;
            let draw_root: bool = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            install_transform(e, TRANSFORM_POINT);
            e.register(QUATERNION_SET_MUL, |e, a| {
                store_vec(e, a[0], [0.0, 0.0, 0.0, 1.0]);
                Ret::default()
            });
            e.set_global(BONE_LENGTH_LIMIT, 10.0f32);
            e.set_global(BONE_LENGTH_FLOOR, 0.5f64);
            e.set_global(BONE_LENGTH_BELOW_FLOOR, 0.25f32);
            let lines = record_lines(e, DISPLAY_LINE);
            let (this, _lines) = (this, lines);
            let root = transform_with_marker(e, 100.0);
            let bones = aligned(e, 0x60);
            store_vec(e, bones + 0x30, [child[0], child[1], child[2], 0.0]);
            let parents = e.mem.alloc(4);
            e.mem.set_u16(parents, 0xffff);
            e.mem.set_u16(parents + 2, 0);
            args![this, 2u32, parents, bones, root, 4u32, 5u32, 0x66u32, scale, draw_root].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn compose() {
        Diff::new(entry!(
            0x00c9_9d40,
            callback_ops::hkdebugdisplay::compose(
                Ptr<HkDebugDisplay>,
                i32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                f32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c6_6320, 0x00c9_98b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count: i32 = 2;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _, _) = display_with(e, 0);
            install_rotation_bias(e);
            let stack = aligned(e, 0x400);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, stack);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            e.register(QUATERNION_SET_MUL, |e, a| {
                let q = load_vec(e, a[2]);
                store_vec(e, a[0], q);
                Ret::default()
            });

            store_vec(e, IDENTITY_TRANSFORM, [0.0; 4]);
            store_vec(e, IDENTITY_TRANSFORM + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, IDENTITY_TRANSFORM + 0x20, [1.0; 4]);
            let (this, router, _stack) = (this, router, stack);
            type Calls = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
            let drawn: Calls = Rc::default();
            let kept = Rc::clone(&drawn);
            e.register_double(DISPLAY_BONES, move |e, a| {
                kept.borrow_mut().push((a.to_vec(), e.mem.u32(router)));
                Ret::default()
            });
            let parents = e.mem.alloc(4);
            e.mem.set_u16(parents, 0xffff);
            e.mem.set_u16(parents + 2, 0);
            let locals = aligned(e, 0x60);
            for (bone, (translation, scale)) in
                [([1.0, 2.0, 3.0, 0.0], 2.0f32), ([4.0, 5.0, 6.0, 0.0], 3.0)]
                    .into_iter()
                    .enumerate()
            {
                let at = locals + 0x30 * bone as u32;
                store_vec(e, at, translation);
                store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
                store_vec(e, at + 0x20, [scale, scale, scale, 0.0]);
            }
            args![this, count, parents, locals, 0x1234u32, 4u32, 5u32, 0x66u32, 1.5f32, 1u32]
                .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_destructor() {
        Diff::new(entry!(
            0x00c9_9f10,
            callback_ops::hkdebugdisplay::hk_debug_display_destructor(Ptr<HkDebugDisplay>)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let capacity: u32 = 4;
            let lock: u32 = 0x7000;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0x10] {
                e.mem.set_u32(vtable + slot, ALLOCATOR + slot);
            }
            e.register(ALLOCATOR + 4, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATOR + 8, |_, _| Ret::default());
            e.register(ALLOCATOR + 0x10, |_, _| Ret::default());
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let (_, _allocator) = (router, allocator);
            e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, 3);
            e.mem.set_u32(this + 0x10, capacity);
            e.mem.set_u32(this + 0x14, lock);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstring {
    const CRT_MEMCPY: u32 = 0x00ec_44d0;
    const CRT_MEMMOVE: u32 = 0x00ec_7230;
    const CRT_MEMSET: u32 = 0x00ec_61c0;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};

    #[test]
    fn hk_string_mem_cpy() {
        Diff::new(
            entry!(0x00cb_1260, callback_ops::hkstring::hk_string_mem_cpy(Ptr, Ptr, u32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let runtime: u32 = CRT_MEMCPY;
            e.register(runtime, |_, a| Ret {
                eax: a[0] ^ a[1] ^ a[2],
                ..Ret::default()
            });

            args![0x1000u32, 0x20u32, 0x300u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_string_mem_move() {
        Diff::new(
            entry!(0x00cb_1270, callback_ops::hkstring::hk_string_mem_move(Ptr, Ptr, u32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let runtime: u32 = CRT_MEMMOVE;
            e.register(runtime, |_, a| Ret {
                eax: a[0] ^ a[1] ^ a[2],
                ..Ret::default()
            });

            args![0x1000u32, 0x20u32, 0x300u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_string_mem_set() {
        Diff::new(
            entry!(0x00cb_1280, callback_ops::hkstring::hk_string_mem_set(Ptr, i32, u32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let runtime: u32 = CRT_MEMSET;
            e.register(runtime, |_, a| Ret {
                eax: a[0] ^ a[1] ^ a[2],
                ..Ret::default()
            });

            args![0x1000u32, 0x20u32, 0x300u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcollidecapsuleutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOSEST_LINE_SEG_LINE_SEG: u32 = 0x00d2_2e40;
    const EDGE_VERTICES: u32 = 0x010c_b440;
    const HALF: u32 = 0x0101_6248;
    const LARGE_GAP: u32 = 0x0104_da48;
    const LARGE_NEGATIVE_GAP: u32 = 0x0104_e148;
    const ONES: u32 = 0x010e_c7f0;
    const PARAMETER_ABOVE: u32 = 0x010c_b42c;
    const PARAMETER_BELOW: u32 = 0x010c_b430;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TOUCH_EPSILON: u32 = 0x010c_b428;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO: u32 = 0x0101_1d78;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    fn capsule(e: &mut Engine, from: [f32; 3], to: [f32; 3]) -> Ptr {
        let at = e.mem.alloc(0x20);
        let first = vector(e, from);
        let second = vector(e, to);
        for lane in 0..4 {
            let low = e.mem.u32(first + 4 * lane);
            let high = e.mem.u32(second + 4 * lane);
            e.mem.set_u32(at + 4 * lane, low);
            e.mem.set_u32(at + 0x10 + 4 * lane, high);
        }
        Ptr::new(at)
    }
    fn exe_constants(e: &mut Engine) {
        for (at, length) in [
            (LARGE_GAP, 4),
            (LARGE_NEGATIVE_GAP, 4),
            (ONES, 16),
            (ZERO_VECTOR, 16),
            (SIGN_MASK, 16),
            (ZERO, 4),
            (THREE, 4),
            (HALF, 4),
            (TOUCH_EPSILON, 4),
            (PARAMETER_ABOVE, 4),
            (PARAMETER_BELOW, 8),
            (EDGE_VERTICES, 8),
        ] {
            e.map(at, length);
        }
        e.mem.set_u32(LARGE_GAP, LARGE_BITS);
        e.mem.set_u32(LARGE_NEGATIVE_GAP, 0xff7f_ffee);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_u32(TOUCH_EPSILON, 0x2880_0000);
        e.mem.set_u32(PARAMETER_ABOVE, 0x3f80_0347);
        e.mem.set_u64(PARAMETER_BELOW, 0xbf1a_36e2_e000_0000);
        for (i, index) in [2u8, 0, 1, 2, 0].into_iter().enumerate() {
            e.mem.set_u8(EDGE_VERTICES + i as u32, index);
        }
        e.register(X87_SQRT, |_, a| {
            let mut i = 0;
            Ret {
                st0: f64::take(a, &mut i).sqrt(),
                ..Ret::default()
            }
        });
    }
    fn segments(e: &mut Engine, replies: Vec<SegmentReply>) -> SegmentCalls {
        let calls = SegmentCalls::default();
        let seen = calls.clone();
        let mut replies = replies.into_iter();
        e.register_double(CLOSEST_LINE_SEG_LINE_SEG, move |e, a| {
            seen.borrow_mut().push(SegmentCall {
                start_a: a[0],
                direction_a: read(e, a[1]),
                start_b: a[2],
                direction_b: read(e, a[3]),
            });
            let reply = replies.next().expect("a reply for every call");
            put(e, a[4], reply.point);
            put(e, a[4] + 0x10, reply.difference);
            e.mem.set_f32(a[4] + 0x20, reply.squared);
            Ret {
                eax: reply.status,
                ..Ret::default()
            }
        });
        calls
    }
    const LARGE_BITS: u32 = 0x7f7f_ffee;
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    struct SegmentCall {
        start_a: u32,
        direction_a: [f32; 3],
        start_b: u32,
        direction_b: [f32; 3],
    }
    type SegmentCalls = Rc<RefCell<Vec<SegmentCall>>>;
    #[derive(Clone, Copy)]
    struct SegmentReply {
        status: u32,
        point: [f32; 3],
        difference: [f32; 3],
        squared: f32,
    }
    fn put(e: &mut Engine, at: u32, v: [f32; 3]) {
        for (lane, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, c);
        }
        e.mem.set_f32(at + 12, 0.0);
    }
    fn read(e: &Engine, at: u32) -> [f32; 3] {
        [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
    }
    fn vector(e: &mut Engine, v: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, c) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, c);
        }
        at
    }
    fn cache(e: &mut Engine, values: [f32; 5]) -> Ptr {
        let at = e.mem.alloc(0x14);
        for (i, v) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, v);
        }
        Ptr::new(at)
    }
    fn outputs(e: &mut Engine) -> (u32, u32) {
        let out = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_f32(out + 4 * word, 7.0);
        }
        let features = e.mem.alloc(0x18);
        for byte in 0..0x18 {
            e.mem.set_u8(features + byte, 0xee);
        }
        (out, features)
    }
    fn triangle(e: &mut Engine, vertices: [[f32; 3]; 3]) -> Ptr {
        let at = e.mem.alloc(0x30);
        for (i, v) in vertices.into_iter().enumerate() {
            put(e, at + 0x10 * i as u32, v);
        }
        Ptr::new(at)
    }
    #[test]
    fn hk_collide_capsule_util_clostest_point_caps_vs_caps() {
        Diff::new(entry!(0x00cd_6260, callback_ops::hkpcollidecapsuleutil::hk_collide_capsule_util_clostest_point_caps_vs_caps(Ptr, f32, Ptr, f32, f32, Ptr) -> u32)).goes_by_address(&[0x00d2_2e40]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let end_a: [f32; 3] = [2.0, 0.0, 0.0];
let reply=SegmentReply {status:0,point:[1.0,0.0,0.0],difference:[0.0,1.0,0.0],squared:1.6};
let radii: (f32, f32, f32) = (0.5, 0.5, 0.25);


        exe_constants(e);

        let _calls = segments(e, vec![reply]);
        let a = capsule(e, [0.0, 0.0, 0.0], end_a);
        let b = capsule(e, [1.0, 1.0, -1.0], [1.0, 1.0, 1.0]);
        let out = e.mem.alloc(0x20);
        for word in 0..8 {
            e.mem.set_f32(out + 4 * word, 7.0);
        }
args![a, radii.0, b, radii.1, radii.2, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_collide_capsule_util_caps_vs_tri() {
        Diff::new(entry!(
            0x00cd_6520,
            callback_ops::hkpcollidecapsuleutil::hk_collide_capsule_util_caps_vs_tri(
                Ptr, f32, Ptr, f32, Ptr, f32, u32, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00d2_2e40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            exe_constants(e);
            let far = SegmentReply {
                status: 0,
                point: [1.0, 1.0, 0.0],
                difference: [0.0, 2.0, 0.0],
                squared: 4.0,
            };
            let _calls = segments(
                e,
                vec![
                    SegmentReply {
                        status: 0,
                        point: [1.0, 1.0, 0.5],
                        difference: [0.0, 1.0, 0.0],
                        squared: 1.0,
                    },
                    far,
                    far,
                ],
            );

            let tri = triangle(e, [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
            let scales = cache(e, [1.0, 1.0, 1.0, 1.0, 0.0]);
            let capsule = capsule(e, [1.0, 1.0, 0.0], [1.0, 1.0, 2.0]);
            let (out, features) = outputs(e);
            args![capsule, 0.5f32, tri, 0.0f32, scales, 0.25f32, 0u32, out, features].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_run {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_MATRIX: u32 = 0x00cb_2d90;
    const FILL_LOCAL: u32 = 0x00c7_4ac0;
    const LENGTH_FLAG: u32 = 0x00ce_1500;
    const LOCAL_SCALAR: u32 = 0x00c7_4c20;
    const LOCAL_VECTOR: u32 = 0x00c7_4c90;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    #[test]
    fn run() {
        Diff::new(entry!(
            0x00cf_2180,
            callback_ops::support_90_run::run(Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_4c20, 0x00c7_4c90, 0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u8 = 1;
            let flag: u8 = flag;

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(FILL_LOCAL, move |_, a| {
                sink.borrow_mut().push(("fill", a.to_vec()));
                Ret::default()
            });
            e.register_double(LOCAL_SCALAR, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            e.register_double(LENGTH_FLAG, move |e, a| {
                e.mem.set_u8(a[1], flag);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            e.register_double(LOCAL_VECTOR, |e, a| {
                for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                    e.mem.set_f32(a[1] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(BUILD_MATRIX, move |e, a| {
                sink.borrow_mut().push(("matrix", a.to_vec()));
                let rows = [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                ];
                for (row, values) in rows.into_iter().enumerate() {
                    for (lane, value) in values.into_iter().enumerate() {
                        e.mem
                            .set_f32(a[0] + 0x10 * row as u32 + 4 * lane as u32, value);
                    }
                }
                Ret::default()
            });

            let state = e.mem.alloc(0xa0);
            put(e, state + 0x50, [1.0, 2.0, 3.0, 4.0]);
            put(e, state + 0x70, [5.0, 6.0, 7.0, 8.0]);
            put(e, state + 0x80, [2.0, 3.0, 4.0, 0.0]);
            let first = e.mem.alloc(0x10);
            put(e, first, [10.0, 11.0, 12.0, 13.0]);
            let second = e.mem.alloc(0x10);
            put(e, second, [20.0, 21.0, 22.0, 23.0]);
            let position = e.mem.alloc(0x10);
            put(e, position, [30.0, 31.0, 32.0, 33.0]);
            args![position, first, second, state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptransformshape {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops::layouts::HkpTransformShape;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    const CHILD_DOUBLE: u32 = 0x0900_0200;
    fn log_calls(e: &mut Engine, address: u32, eax: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }

    #[test]
    fn calc_size_for_spu() {
        Diff::new(entry!(
            0x00cf_5900,
            callback_ops::hkptransformshape::calc_size_for_spu(
                Ptr<HkpTransformShape>,
                u32,
                i32,
            ) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let size: i32 = 0x20;
            let inline: bool = false;
            let limit: i32 = 0x200;
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, CHILD_DOUBLE);
            let shape = e.mem.alloc(0x100);
            let child = if inline { shape + 0x70 } else { shape + 0xb0 };
            e.mem.set_u32(child, vtable);
            e.mem.set_u32(shape + 0x14, child);
            e.mem.set_u32(shape + 0x18, 0x5a5a);
            let _asked = log_calls(e, CHILD_DOUBLE, size as u32);
            args![shape, 0x99u32, limit].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimulation {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const NO_SNAP_TIME: u32 = 0x0101_2054;
    const ABORT_FLAG: u32 = 0x0126_9200;
    const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;
    const PROCESS_AGENT: u32 = 0x00cf_edd0;
    const AGENT_SLOTS: u32 = 0x0900_4000;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_double(e: &mut Engine, address: u32, log: &CallLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            answer.into_ret()
        });
    }
    fn object(e: &mut Engine, slots: u32, size: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        let entries: Vec<u32> = (0..16).map(|slot| slots + 4 * slot).collect();
        e.put_vtable(table, &entries);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn hkp_simulation_snap_simulate_time_and_get_time_to_advance_to() {
        Diff::new(entry!(0x00cf_89c0, callback_ops::hkpsimulation::hkp_simulation_snap_simulate_time_and_get_time_to_advance_to(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let snap: f32 = -1.0;
let time: f32 = 3.0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let this = e.mem.alloc(0x40);
        e.set_global(NO_SNAP_TIME, (-1.0f32).to_bits());
        e.mem.set_f32(this + 0x18, time);
        e.mem.set_f32(this + 0x20, snap);
        e.mem.set_f32(this + 0x24, 1e-4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn process_entry() {
        Diff::new(entry!(
            0x00cf_92c0,
            callback_ops::hkpsimulation::process_entry(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cf_edd0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let contact: bool = true;
            let abort: u32 = 0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let stream = e.mem.alloc(0x200);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.set_global(PROFILE_SLOT, 3u32);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());

            e.set_global(ABORT_FLAG, abort);
            e.set_global(OUTPUT_INITIAL_FLOAT, 0x7f80_0004u32);
            let log: CallLog = Rc::new(RefCell::new(Vec::new()));
            e.register_double(PROCESS_AGENT, {
                let log = Rc::clone(&log);
                move |e, a| {
                    log.borrow_mut()
                        .push(vec![PROCESS_AGENT, a[0], a[1], a[2], a[3]]);
                    if contact {
                        e.mem.set_u32(a[2], a[2] + 0x40);
                    }
                    Ret::default()
                }
            });
            log_double(e, AGENT_SLOTS + 0x18, &log, 0);
            let tables = e.mem.alloc(0x1d00);
            e.mem.set_u32(tables + 0x1bf0, 0x0bad_f00d);
            let info = e.mem.alloc(0x80);
            e.mem.set_u32(info, tables);
            let agent = object(e, AGENT_SLOTS, 0x10);
            let entry = e.mem.alloc(0x20);
            e.mem.set_u8(entry + 0xc, 0xff);
            e.mem.set_u32(entry + 8, agent);
            e.mem.set_u32(entry + 0x10, 0x1111);
            e.mem.set_u32(entry + 0x14, 0x2222);
            let output = e.mem.alloc(0x3090);

            args![0x0e00_0000u32, entry, info, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpphysicssystem {
    const BODIES: u32 = 0x08;
    const CONSTRAINTS: u32 = 0x14;
    const ACTIONS: u32 = 0x20;
    const PHANTOMS: u32 = 0x2c;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const ALLOCATE: u32 = 0x0900_0104;
    const ALLOCATE_GRANT: u32 = 0x0900_010c;
    const FREE: u32 = 0x0900_0110;
    fn fill_array(e: &mut Engine, array: u32, items: &[u32], capacity: u32) {
        let data = e.mem.alloc(4 * (items.len() as u32 + 4));
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
    }

    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    #[test]
    fn physics_system_remove_rigid_body() {
        Diff::new(entry!(
            0x00d0_6130,
            callback_ops::hkpphysicssystem::physics_system_remove_rigid_body(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = BODIES;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_remove_constraint() {
        Diff::new(entry!(
            0x00d0_61b0,
            callback_ops::hkpphysicssystem::physics_system_remove_constraint(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = CONSTRAINTS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_remove_action() {
        Diff::new(entry!(
            0x00d0_61f0,
            callback_ops::hkpphysicssystem::physics_system_remove_action(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = ACTIONS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xa1, 0xa2, 0xa3], 4);
            e.register(REMOVE_REFERENCE, |_, _| Ret::default());
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_add_rigid_body() {
        Diff::new(entry!(
            0x00d0_64a0,
            callback_ops::hkpphysicssystem::physics_system_add_rigid_body(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = BODIES;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xb1], 1);
            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_add_phantom() {
        Diff::new(entry!(
            0x00d0_64f0,
            callback_ops::hkpphysicssystem::physics_system_add_phantom(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = PHANTOMS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xb1], 1);
            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_add_constraint() {
        Diff::new(entry!(
            0x00d0_6540,
            callback_ops::hkpphysicssystem::physics_system_add_constraint(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = CONSTRAINTS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xb1], 1);
            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn physics_system_add_action() {
        Diff::new(entry!(
            0x00d0_6590,
            callback_ops::hkpphysicssystem::physics_system_add_action(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array: u32 = ACTIONS;
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_GRANT);
            e.mem.set_u32(vtable + 0x10, FREE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(ALLOCATE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(ALLOCATE_GRANT, |e, a| {
                let bytes = e.mem.u32(a[1]) + 8;
                e.mem.set_u32(a[1], bytes);
                Ret {
                    eax: e.mem.alloc(bytes),
                    ..Ret::default()
                }
            });
            e.register(FREE, |_, _| Ret::default());
            e.map(0x0200_0000, 0x1000);

            let system = e.mem.alloc(0x44);
            fill_array(e, system + array, &[0xb1], 1);
            e.register(ADD_REFERENCE, |_, _| Ret::default());
            e.register(ARRAY_RESERVE_MORE, |e, a| {
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![system, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const MAP_GET: u32 = 0x00cb_1980;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_map(e: &mut Engine, present: Vec<u32>) {
        e.register_double(MAP_GET, move |e, a| {
            assert_eq!(e.mem.u32(a[2]), a[1]);
            Ret {
                eax: u32::from(!present.contains(&a[1])),
                ..Ret::default()
            }
        });
        nothing(e, MAP_INSERT);
    }
    fn install_router(e: &mut Engine) -> Router {
        install_router_with(e, 0x16, 0)
    }
    fn manager(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    struct Router {
        router: u32,
        allocator: u32,
    }
    fn install_router_with(e: &mut Engine, granted: u32, fail_size: u32) -> Router {
        let table = e.mem.alloc(0x20);
        for (slot, double) in [
            (4, TAKE),
            (8, FREE_BLOCK),
            (0xc, TAKE_SIZED),
            (0x10, FREE_DATA),
        ] {
            e.mem.set_u32(table + slot, double);
        }
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(TAKE, move |e, a| Ret {
            eax: if a[1] == fail_size {
                0
            } else {
                e.mem.alloc(a[1])
            },
            ..Ret::default()
        });
        e.register_double(TAKE_SIZED, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(wanted),
                ..Ret::default()
            }
        });
        nothing(e, FREE_BLOCK);
        nothing(e, FREE_DATA);
        Router { router, allocator }
    }
    fn nothing(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    const FREE_BLOCK: u32 = 0x0900_0002;
    const FREE_DATA: u32 = 0x0900_0004;
    const TAKE: u32 = 0x0900_0001;
    const TAKE_SIZED: u32 = 0x0900_0003;
    const AABB_TREE_REMOVE: u32 = 0x00d9_c7d0;
    const GET_TREE_DATA: u32 = 0x00d0_83e0;
    fn entity(e: &mut Engine) -> u32 {
        e.mem.alloc(0x60)
    }
    fn manager_with_entities(e: &mut Engine, entities: &[u32]) -> u32 {
        let mgr = manager(e);
        e.mem.set_u8(mgr + 0x24, 1);
        let items: Vec<u32> = entities.iter().map(|entity| entity + 0x10).collect();
        set_active_list(e, mgr, &items, items.len() as u32);
        mgr
    }
    fn returning(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn set_active_list(e: &mut Engine, mgr: u32, items: &[u32], capacity_word: u32) {
        let data = put_words(e, items);
        e.mem.set_u32(mgr + 0x44, data);
        e.mem.set_u32(mgr + 0x48, items.len() as u32);
        e.mem.set_u32(mgr + 0x4c, capacity_word);
    }
    fn put_words(e: &mut Engine, words: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * words.len() as u32 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *word);
        }
        at
    }
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const SET_TREE_DATA: u32 = 0x00d0_8400;
    fn install_reserve_more(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let wanted = (capacity * 2).max(4);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let block = e.mem.alloc(wanted * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, wanted);
            Ret::default()
        });
    }
    fn install_tree_data(e: &mut Engine) {
        nothing(e, SET_TREE_DATA);
        nothing(e, MAP_CLEAR);
    }
    #[test]
    fn inserts_an_absent_key_with_the_value_one() {
        Diff::new(entry!(
            0x00d0_8940,
            callback_ops::hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_one(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _router = install_router(e);
            install_map(e, vec![0x5555]);
            let mgr = manager(e);
            args![mgr, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn inserts_an_absent_key_with_the_value_minus_one() {
        Diff::new(entry!(
            0x00d0_8980,
            callback_ops::hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_minus_one(
                Ptr, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _router = install_router(e);
            install_map(e, vec![0x5555]);
            let mgr = manager(e);
            args![mgr, 0x4444u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn forwards_to_the_removal_from_the_first_listener() {
        Diff::new(entry!(
            0x00d0_89c0,
            callback_ops::hkpaabbtreeworldmanager::forwards_to_the_removal_from_the_first_listener(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let offset: u32 = 0x14;
            let handle: u32 = 7;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            returning(e, GET_TREE_DATA, handle);
            nothing(e, AABB_TREE_REMOVE);
            let entities: Vec<u32> = (0..3).map(|_| entity(e)).collect();
            let mgr = manager_with_entities(e, &entities);
            e.mem.set_u32(mgr + 0xc, 0x1234);
            let (ents, mgr) = (entities, mgr);
            args![mgr + offset, ents[2]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn forwards_to_the_removal_from_the_first_listener_ov2() {
        Diff::new(entry!(0x00d0_89d0, callback_ops::hkpaabbtreeworldmanager::forwards_to_the_removal_from_the_first_listener_ov2(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x14;

        let handle: u32 = 7;

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        returning(e, GET_TREE_DATA, handle);
        nothing(e, AABB_TREE_REMOVE);
        let entities: Vec<u32> = (0..3).map(|_| entity(e)).collect();
        let mgr = manager_with_entities(e, &entities);
        e.mem.set_u32(mgr + 0xc, 0x1234);
        let ( ents, mgr) = (entities, mgr);
args![mgr + offset, ents[2]].to_vec()
}).run().assert_same();
    }

    #[test]
    fn forwards_to_the_removal_from_the_second_listener() {
        Diff::new(entry!(
            0x00d0_89e0,
            callback_ops::hkpaabbtreeworldmanager::forwards_to_the_removal_from_the_second_listener(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let offset: u32 = 0x18;
            let handle: u32 = 7;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            returning(e, GET_TREE_DATA, handle);
            nothing(e, AABB_TREE_REMOVE);
            let entities: Vec<u32> = (0..3).map(|_| entity(e)).collect();
            let mgr = manager_with_entities(e, &entities);
            e.mem.set_u32(mgr + 0xc, 0x1234);
            let (ents, mgr) = (entities, mgr);
            args![mgr + offset, ents[2]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn marks_the_manager_and_pushes_from_the_first_listener() {
        Diff::new(entry!(0x00d0_8fb0, callback_ops::hkpaabbtreeworldmanager::marks_the_manager_and_pushes_from_the_first_listener(Ptr, u32))).goes_by_address(&[0x00d0_8c90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x14;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        install_router(e);
        install_reserve_more(e);
        install_tree_data(e);
        let mgr = manager(e);
        e.mem.set_u8(mgr + 0x24, 1);
        e.mem.set_u8(mgr + 0x68, 5);
        let ent = entity(e);
args![mgr + offset, ent].to_vec()
}).run().assert_same();
    }

    #[test]
    fn marks_the_manager_and_pushes_from_the_second_listener() {
        Diff::new(entry!(0x00d0_8fd0, callback_ops::hkpaabbtreeworldmanager::marks_the_manager_and_pushes_from_the_second_listener(Ptr, u32))).goes_by_address(&[0x00d0_8c90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x18;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        install_router(e);
        install_reserve_more(e);
        install_tree_data(e);
        let mgr = manager(e);
        e.mem.set_u8(mgr + 0x24, 1);
        e.mem.set_u8(mgr + 0x68, 5);
        let ent = entity(e);
args![mgr + offset, ent].to_vec()
}).run().assert_same();
    }
}

mod hkpmultisphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const BOUND_MAX_START: u32 = 0x0104_e148;
    const BOUND_MIN_START: u32 = 0x0104_da48;
    const FOUR: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_1588;
    const ONES: u32 = 0x010e_c7f0;
    const OUT_HIT_FRACTION: u32 = 0x10;
    const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn hits(e: &mut Engine, fractions: &[f32], indices: &[u32]) -> (Ptr, Ptr, Ptr) {
        let spheres = e.mem.alloc(0x40);
        store_vec(e, spheres, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, spheres + 0x10, [0.0, 2.0, 0.0, 2.0]);
        let fraction_array = e.mem.alloc(0x20);
        let index_array = e.mem.alloc(0x20);
        for (i, f) in fractions.iter().enumerate() {
            e.mem.set_f32(fraction_array + 4 * i as u32, *f);
        }
        for (i, v) in indices.iter().enumerate() {
            e.mem.set_u32(index_array + 4 * i as u32, *v);
        }
        (
            Ptr::new(spheres),
            Ptr::new(fraction_array),
            Ptr::new(index_array),
        )
    }
    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }
    #[test]
    fn best_hit_picks_the_smallest_fraction_below_the_output() {
        Diff::new(entry!(0x00d2_a610, callback_ops::hkpmultisphereshape::best_hit_picks_the_smallest_fraction_below_the_output(Ptr, Ptr, Ptr, Ptr, i32, Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        store_vec(e, ONES, [1.0; 4]);
        e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
        e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
        e.set_global(FOUR, 4.0f64);
        e.set_global(HALF, 0.5f64);

        let (spheres, fractions, indices) = hits(e, &[0.6, 0.25, 0.25, 0.9], &[1, 0, 1, 0]);
        let input = ray(e, [0.0, 0.0, 0.0, 0.0], [0.0, 4.0, 0.0, 0.0]);
        let output = e.mem.alloc(0x50);
        e.mem.set_f32(output + OUT_HIT_FRACTION, 0.8);
        e.mem.set_u32(output + OUT_SHAPE_KEY_INDEX, 2);
args![output, spheres, fractions, indices, 4i32, input].to_vec()
}).run().assert_same();
    }
}

mod hkdefaulterror {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FORMAT_INTO: u32 = 0x00cb_0f60;
    const GET_STACK_TRACE: u32 = 0x00da_2b20;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const MAP_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCT: u32 = 0x00a2_9680;
    const MAP_ERASE: u32 = 0x00cb_1fb0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PRINT_STACK_TRACE: u32 = 0x00da_2990;
    const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
    const STACK_TRACER: u32 = 0x0126_9a84;
    const STACK_TRACER_CREATE: u32 = 0x00da_2bc0;
    const CALLBACK_DOUBLE: u32 = 0x0900_0021;
    const PRINTED_FREE_DOUBLE: u32 = 0x0900_0031;
    fn fill_buffer(e: &mut Engine) {
        e.register(FORMAT_INTO, |e, a| {
            for offset in 0..a[1] {
                e.mem.set_u8(a[0] + offset, b'x');
            }
            Ret::default()
        });
    }
    fn handler(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x00d2_b3b0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 0x20, CALLBACK_DOUBLE);
        e.mem.set_u32(this + 0x24, 0x7777);
        this
    }
    fn record_callback(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u8, u32)>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(CALLBACK_DOUBLE, move |e, a| {
            sink.borrow_mut().push((a[0], e.mem.u8(a[0] + 0x7ff), a[1]));
            Ret::default()
        });
        seen
    }
    #[test]
    fn hk_default_error_message() {
        Diff::new(entry!(0x00d2_b4f0, callback_ops::hkdefaulterror::hk_default_error_message(Ptr, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d2_b3e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let severity=1u32;
let id: u32 = 0x22;
let sections: &[u32] = &[];
let off: &[u32] = &[];


        e.map(0x0126_9000, 0x1000);


        e.map(0x010c_e000, 0x1000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, PRINTED_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        for address in [
            MAP_GET_WITH_DEFAULT,
            MAP_CLEAR,
            MAP_INSERT,
            MAP_ERASE,
            MAP_RESERVE,
            MAP_DEALLOCATE,
            MAP_DESTRUCT,
            FORMAT_INTO,
            ARRAY_RESERVE_MORE,
            STACK_TRACER_CREATE,
            REMOVE_REFERENCE,
            GET_STACK_TRACE,
            PRINT_STACK_TRACE,
            CALLBACK_DOUBLE,
            PRINTED_FREE_DOUBLE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });


        fill_buffer(e);
        record_callback(e);
        e.set_global(STACK_TRACER, 0x6200u32);
        e.register(GET_STACK_TRACE, |_, _| 4u32.into_ret());
        let off = off.to_vec();
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
            u32::from(off.contains(&a[1])).into_ret()
        });
        let this = handler(e);
        let data = e.mem.alloc(16);
        for (i, section) in sections.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *section);
        }
        e.mem.set_u32(this + 0x14, data);
        e.mem.set_u32(this + 0x18, sections.len() as u32);
args![this, severity, id, 0x33u32, 0x44u32, 0x55u32].to_vec()
}).run().assert_same();
    }
}

mod support_92_run {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const LARGEST_SINGLE: u32 = 0x0104_da48;
    fn write_lanes_00d39150(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    #[test]
    fn run() {
        Diff::new(entry!(
            0x00d3_9150,
            callback_ops::support_92_run::run(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cd_6520])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let upper: f32 = 5.0;
            let lower: f32 = 2.0;
            e.map(0x0104_d000, 0x1000);
            e.mem.set_u32(LARGEST_SINGLE, 0x7f7f_ffee);
            let matrix = |e: &mut Engine, shift: [f32; 3]| {
                let at = e.mem.alloc(0x40);
                for row in 0..4u32 {
                    let mut lanes = [0.0f32; 4];
                    if row < 3 {
                        lanes[row as usize] = 1.0;
                    } else {
                        lanes = [shift[0], shift[1], shift[2], 1.0];
                    }
                    write_lanes_00d39150(e, at + row * 0x10, lanes);
                }
                at
            };
            let first_matrix = matrix(e, [10.0, 20.0, 30.0]);
            let second_matrix = matrix(e, [100.0, 200.0, 300.0]);
            let object = |e: &mut Engine, radius: f32, vectors: usize| {
                let at = e.mem.alloc(0x60);
                e.mem.set_f32(at + 0x10, radius);
                for index in 0..vectors {
                    write_lanes_00d39150(e, at + 0x20 + index as u32 * 0x10, [1.0, 2.0, 3.0, 0.0]);
                }
                at
            };
            let first_object = object(e, 0.5, 2);
            let second_object = object(e, 0.25, 3);
            let first_pointer = e.mem.alloc(0x10);
            e.mem.set_u32(first_pointer, first_object);
            e.mem.set_u32(first_pointer + 8, first_matrix);
            let second_pointer = e.mem.alloc(0x10);
            e.mem.set_u32(second_pointer, second_object);
            e.mem.set_u32(second_pointer + 8, second_matrix);
            let job = e.mem.alloc(0x10);
            e.mem.set_u32(job, first_pointer);
            e.mem.set_u32(job + 4, second_pointer);
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cd_6520, move |e, a| {
                let mut words = a.to_vec();
                for index in 0..2 {
                    for lane in 0..4 {
                        words.push(e.mem.u32(a[0] + index * 0x10 + lane * 4));
                    }
                }
                for index in 0..3 {
                    for lane in 0..4 {
                        words.push(e.mem.u32(a[2] + index * 0x10 + lane * 4));
                    }
                }

                for lane in 0..4 {
                    e.mem.set_f32(a[7] + 0x10 + lane * 4, 1.0 + lane as f32);
                    e.mem.set_f32(a[7] + 0x30 + lane * 4, 11.0 + lane as f32);
                }
                e.mem.set_f32(a[7] + 0x1c, lower);
                e.mem.set_f32(a[7] + 0x3c, upper);
                *log.borrow_mut() = words;
                Ret::default()
            });
            let settings = e.mem.alloc(0x20);
            let result = e.mem.alloc(0x10);
            args![job, 0u32, settings, result].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkppredgskcylinderagent3 {
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const BODY_CELLS: u32 = 0x00d3_3260;
    const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
    const CAPSULE_MARGIN: u32 = 0x010c_f218;
    const CHECK_AGAIN_LIMIT: u32 = 0x0101_ffa0;
    const CYLINDER_RADIUS: u32 = 0x00d5_71a0;
    const GSK_CACHE_INIT: u32 = 0x00da_fcd0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SELECT_DISTANCE: u32 = 0x0101_3ea4;
    const SELECT_LIMIT: u32 = 0x0103_c7c8;
    const SEPARATING_NORMAL: u32 = 0x00d4_1930;
    const ALLOCATE: u32 = 0x0900_0100;
    fn body(e: &mut Engine, shape: u32, word2: u32) -> u32 {
        let body = e.mem.alloc(0x20);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, word2);
        body
    }
    fn shape(e: &mut Engine, radius: f32) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        store_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        shape
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn separating_distance_using_capsule_representations() {
        Diff::new(entry!(0x00d4_0be0, callback_ops::hkppredgskcylinderagent3::separating_distance_using_capsule_representations(Ptr, Ptr, Ptr) -> f32)).goes_by_address(&[0x00d3_3260,0x00c8_5750,0x00d5_71a0,0x00da_fcd0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x0101_1000,
            0x0101_3000,
            0x0101_6000,
            0x0101_7000,
            0x0101_f000,
            0x0103_c000,
            0x010c_f000,
            0x0126_8000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.mem.set_f32(SELECT_DISTANCE, 0.01);
        e.mem.set_f64(CHECK_AGAIN_LIMIT, 0.1);
        e.mem.set_f64(SELECT_LIMIT, 0.05);
        e.mem.set_f64(CAPSULE_MARGIN, f64::from(0.002f32));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(CYLINDER_RADIUS, |_, _| Ret {
            st0: 0.25,
            ..Ret::default()
        });
        e.register(CAPSULE_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(REMOVE_REFERENCE, |_, _| Ret::default());
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(PROFILE_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });


        let shapes = [shape(e, 0.5), shape(e, 0.75)];
        let bodies = [
            body(e, shapes[0], 0x1111),
            body(e, shapes[1], 0x2222),
        ];
        let agent = e.mem.alloc(0x100);
        for (offset, value) in [(0x60, 1), (0x70, 2), (0x74, 3), (0x78, 4), (0x7c, 5)] {
            e.mem.set_u32(agent + offset, value);
        }
        let entry = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u8(data + 0xb, 1);
        let seen = e.mem.alloc(0x100);
        e.register_double(BODY_CELLS, move |e, a| {
            e.mem.set_u32(a[0], bodies[0]);
            e.mem.set_u32(a[0] + 4, bodies[1]);
            Ret::default()
        });
        e.register_double(SEPARATING_NORMAL, move |e, a| {
            let record = e.mem.u32(a[0]);
            e.mem.set_u32(seen, record);
            e.mem.set_u32(seen + 4, e.mem.u32(record));
            e.mem.set_u32(seen + 8, e.mem.u32(a[0] + 4));
            for (index, offset) in [0x60, 0x70, 0x74, 0x78, 0x7c].into_iter().enumerate() {
                e.mem
                    .set_u32(seen + 0x10 + 4 * index as u32, e.mem.u32(a[0] + offset));
            }
            e.mem.set_f32(a[3] + 0xc, 0.375);
            Ret::default()
        });
        e.register(GSK_CACHE_INIT, |_, _| Ret::default());
args![agent, entry, data].to_vec()
}).run().assert_same();
    }
}

mod hkppredgskagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const CACHE_CLEANUP: u32 = 0x00da_d640;
    #[test]
    fn hkp_pred_gsk_agent3_cleanup() {
        Diff::new(entry!(0x00d4_1860, callback_ops::hkppredgskagent3::hkp_pred_gsk_agent3_cleanup(Ptr, Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let entry = e.mem.alloc(0x10);
        e.mem.set_u8(entry + 2, 9);
        let data = e.mem.alloc(0x100);
        e.register_double(CACHE_CLEANUP, move |e, a| {
            assert_eq!((a[0], a[1], a[2]), (data + 0xc, 0x11, 0x22));
            e.mem.set_u8(a[0], 2);
            e.mem.set_u8(a[0] + 1, 1);
            e.mem.set_u8(a[0] + 2, 3);
            Ret::default()
        });
args![entry, data, 0x11u32, 0x22u32].to_vec()
}).run().assert_same();
    }
}

mod hkbuiltintyperegistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    const DOUBLE_FREE: u32 = 0x0900_0a04;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn router(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let allocator = object_with(e, slots);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        allocator
    }
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, double) in slots {
            e.mem.set_u32(vtable + offset, *double);
            answer(e, *double, 0);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn deleting_destructor() {
        Diff::new(entry!(0x00d4_7b30, callback_ops::hkbuiltintyperegistry::deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00d8_77d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, STRING_MAP_DESTRUCT, 0);
        let _allocator = router(e, &[(8, DOUBLE_FREE)]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x30);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn deleting_destructor_ov2() {
        Diff::new(entry!(0x00d4_7b70, callback_ops::hkbuiltintyperegistry::deleting_destructor_ov2(Ptr, u8) -> Ptr)).goes_by_address(&[0x00d8_77d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, STRING_MAP_DESTRUCT, 0);
        let _allocator = router(e, &[(8, DOUBLE_FREE)]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x30);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }
}

mod hkpmotoraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HALF: u32 = 0x0101_6248;
    const THREE: u32 = 0x0101_7718;
    const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;
    const ZERO: u32 = 0x0101_1d78;
    fn map_constants(e: &mut Engine) {
        for (address, value) in [(ZERO, 0.0f32), (THREE, 3.0), (HALF, 0.5)] {
            e.map(address, 4);
            e.mem.set_f32(address, value);
        }
    }
    fn set_vector(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (index, lane) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, lane);
        }
    }
    #[test]
    fn hkp_motor_action_hkp_motor_action() {
        Diff::new(entry!(0x00d4_d720, callback_ops::hkpmotoraction::hkp_motor_action_hkp_motor_action(Ptr, u32, Ptr, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let axis: [f32; 4] = [3.0, 0.0, 4.0, 0.0];


        map_constants(e);
        e.register_double(UNARY_ACTION_CONSTRUCT, |_, _| Ret::default());

        let this = e.mem.alloc(0x40);
        let source = e.mem.alloc(0x10);
        set_vector(e, source, axis);
args![this, 0x1234u32, source, 0x7f80_0001u32, 2.5f32.to_bits()].to_vec()
}).run().assert_same();
    }
}

mod hkpprismaticconstraintdata {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    #[test]
    fn prismatic_is_valid() {
        Diff::new(entry!(0x00d4_fdd0, callback_ops::hkpprismaticconstraintdata::prismatic_is_valid(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_2e70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let answers: [u8; 2] = [1, 1];
let limits: [f32; 2] = [-1.0, 1.0];


        for page in [0x0101_1000, 0x0101_6000, 0x0101_7000] {
            e.map(page, 0x1000);
        }
        e.map(0x0104_d000, 0x2000);
        e.mem.set_f32(ZERO_F32, 0.0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            GET_CONSTRAINT_INFO_UTIL,
            SET_TRANSFORMED_INVERSE_POS,
        ] {
            e.register(address, |_, _| Ret::default());
        }


        e.mem.set_f32(ORTHONORMAL_EPSILON, 0.001);
        let data = e.mem.alloc(0x100);
        e.mem.set_f32(data + 0xc8, limits[0]);
        e.mem.set_f32(data + 0xcc, limits[1]);
        let queue = Rc::new(RefCell::new(answers.to_vec()));
        e.register_double(IS_ORTHONORMAL, move |e, a| {
            let answer = queue.borrow_mut().remove(0);
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let valid = e.mem.alloc(8);
        e.mem.set_u8(valid, 0xaa);
args![data, valid].to_vec()
}).run().assert_same();
    }
}

mod hkpplaneshape {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const CENTRE: u32 = 0x20;
    const HALF_EXTENTS: u32 = 0x30;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const ONES: u32 = 0x010e_c7f0;
    const PLANE: u32 = 0x10;
    fn collector_with_early_out(e: &mut Engine, early_out: f32) -> (u32, u32) {
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0900_0400);
        let collector = e.mem.alloc(0x10);
        e.mem.set_u32(collector, vtable);
        e.mem.set_f32(collector + 4, early_out);
        let seen = e.mem.alloc(0x50);
        e.register_double(0x0900_0400, move |e, a| {
            for word in 0..0x14 {
                let value = e.mem.u32(a[2] + 4 * word);
                e.mem.set_u32(seen + 4 * word, value);
            }
            Ret::default()
        });
        (collector, seen)
    }
    fn plane_shape(e: &mut Engine) -> u32 {
        let shape = e.mem.alloc(0x40);
        set_vec(e, shape + PLANE, [0.0, 1.0, 0.0, 0.0]);
        set_vec(e, shape + CENTRE, [0.0; 4]);
        set_vec(e, shape + HALF_EXTENTS, [10.0, 10.0, 10.0, 0.0]);
        shape
    }
    fn set_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn plane_shape_cast_sphere() {
        Diff::new(entry!(
            0x00d5_5000,
            callback_ops::hkpplaneshape::plane_shape_cast_sphere(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let from: Vec4 = [1.0, 2.0, 0.0, 0.0];
            let to: Vec4 = [1.0, -1.0, 0.0, 0.0];
            let limit: f32 = -1.0;
            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            let shape = plane_shape(e);
            let input = e.mem.alloc(0x40);
            set_vec(e, input, from);
            set_vec(e, input + 0x10, to);
            e.mem.set_f32(input + 0x30, 0.5);
            e.mem.set_f32(input + 0x34, limit);
            let (collector, _seen) = collector_with_early_out(e, 1.0);
            args![shape, input, 0x1234u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn plane_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d5_52f0, callback_ops::hkpplaneshape::plane_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let from: Vec4 = [1.0, 3.0, 0.0, 0.0];
let to: Vec4 = [1.0, -1.0, 0.0, 0.0];


        for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
        }


        let shape = plane_shape(e);
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(PROFILE_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        let input = e.mem.alloc(0x40);
        set_vec(e, input, from);
        set_vec(e, input + 0x10, to);
        let output = e.mem.alloc(0x50);
        e.mem.set_u32(output + 0x40, 2);
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, 0xaa);
args![shape, flag, input, output].to_vec()
}).run().assert_same();
    }
}

mod hksolverallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    #[test]
    fn allocator() {
        Diff::new(entry!(
            0x00d5_ecc0,
            callback_ops::hksolverallocator::allocator(Ptr, u32, i32, i32, u32, i32)
        ))
        .goes_by_address(&[0x00d2_cc70])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(MEM_MOVE, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(32);
            let source = e.mem.alloc(8);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 2);
            e.mem.set_u32(array + 8, 4);
            e.mem.set_u32(data + 8, 7);
            e.mem.set_u32(source, 9);
            args![array, 0u32, 1u32, 0u32, source, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkoarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    fn archive(e: &mut Engine, writer: u32, swap: u8) -> u32 {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);
        e.mem.set_u8(this + 0xc, swap);
        this
    }
    fn writer(e: &mut Engine) -> (u32, Writes) {
        let writes: Writes = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&writes);
        e.register_double(WRITE_DOUBLE, move |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            seen.borrow_mut().push((a[1], a[2], bytes));
            Ret {
                eax: 7,
                ..Ret::default()
            }
        });
        e.register(OK_DOUBLE, |_, _| Ret {
            eax: 9,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, WRITE_DOUBLE);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        (object, writes)
    }
    const OK_DOUBLE: u32 = 0x0900_0020;
    const WRITE_DOUBLE: u32 = 0x0900_0010;
    type Writes = Rc<RefCell<Vec<(u32, u32, Vec<u8>)>>>;
    #[test]
    fn hk_oarchive_write8() {
        Diff::new(
            entry!(0x00d6_05b0, callback_ops::hkoarchive::hk_oarchive_write8(Ptr, u8) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 0);
            args![this, 0x1234_56abu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writes_the_low_byte() {
        Diff::new(
            entry!(0x00d6_05d0, callback_ops::hkoarchive::writes_the_low_byte(Ptr, u8) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 0);
            args![this, 0x1234_56abu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmathutil {
    const SCALED: [Vec4; 4] = [
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 3.0, 0.0, 0.0],
        [0.0, 0.0, 4.0, 0.0],
        [5.0, 6.0, 7.0, 1.0],
    ];

    const THREE_F32: u32 = 0x0101_7718;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use engine_typed::havok::callback_ops::layouts::HkMathUtilDecomposition;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const EPSILON: u32 = 0x0104_da4c;
    const IDENTITY_COLUMNS: u32 = 0x0126_a3e0;
    const MATRIX3_ADD: u32 = 0x00cd_5140;
    const MATRIX3_INVERT: u32 = 0x00cd_4f10;
    const MATRIX3_IS_APPROXIMATELY_EQUAL: u32 = 0x00cd_4e00;
    const MATRIX3_SET_MUL_SCALAR: u32 = 0x00cd_4d40;
    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;
    const MATRIX4_CLOSE: u32 = 0x00de_8f10;
    const MATRIX4_COPY: u32 = 0x00de_9080;
    const MATRIX4_SET_MUL: u32 = 0x00de_8da0;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONE: u32 = 0x0101_2068;
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    const QUATERNION_STEP: u32 = 0x0056_11c0;
    const ROTATION_SET_FROM_QUATERNION: u32 = 0x00cb_2d90;
    const SET_4X4_COLUMN_MAJOR: u32 = 0x00cb_20b0;
    const TOLERANCE: u32 = 0x0101_7d00;
    const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;
    const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    #[derive(Default)]
    struct Log {
        quaternion_input: Vec<[Vec4; 3]>,
        rotation_from: Vec<(u32, Vec4)>,
        inverse_scale: Vec<[Vec4; 4]>,
        set_mul_calls: usize,
        equal_calls: usize,
    }
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn copy_four(e: &mut Engine, from: u32, to: u32) {
        for column in 0..4 {
            copy_vec(e, from + 0x10 * column, to + 0x10 * column);
        }
    }
    fn setup(scale: [f32; 3]) -> Setup {
        Setup {
            scale,
            skew: 0.0,
            equal_from: 1,
            shrink: 1.0,
        }
    }
    struct Setup {
        scale: [f32; 3],
        skew: f32,
        equal_from: usize,
        shrink: f32,
    }
    pub(crate) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, word);
        }
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    #[test]
    fn hk_math_util_decompose_4x4_col_transform() {
        Diff::new(entry!(
            0x00d7_2e90,
            callback_ops::hkmathutil::hk_math_util_decompose_4x4_col_transform(
                u32,
                Ptr<HkMathUtilDecomposition>,
            )
        ))
        .goes_by_address(&[
            0x00cb_20b0,
            0x00de_9080,
            0x00de_8f10,
            0x00cd_4f10,
            0x00cd_4b60,
            0x00cd_5140,
            0x00cd_4d40,
            0x00cd_4e00,
            0x00cb_26e0,
            0x0056_11c0,
            0x00cb_2d90,
            0x00cb_21e0,
            0x00de_8da0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let columns: [Vec4; 4] = SCALED;
            let setup: Setup = setup([2.0, 3.0, 4.0]);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EPSILON, 1.192_092_9e-7f32);
            e.set_global(TOLERANCE, 0.001f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            for lane in 0..4 {
                e.set_global(ABS_MASK + 4 * lane, 0x7fff_ffffu32);
            }
            for (column, value) in IDENTITY.into_iter().enumerate() {
                store_vec(e, IDENTITY_COLUMNS + 0x10 * column as u32, value);
            }
            let log = Rc::new(RefCell::new(Log::default()));
            let out = aligned(e, 0x100);
            let matrix = aligned(e, 0x40);
            for (index, column) in columns.into_iter().enumerate() {
                store_vec(e, matrix + 0x10 * index as u32, column);
            }
            e.register(SET_4X4_COLUMN_MAJOR, |e, a| {
                copy_four(e, a[1], a[0]);
                Ret::default()
            });
            e.register(MATRIX4_COPY, |e, a| {
                copy_four(e, a[1], a[0]);
                Ret::default()
            });
            e.register(MATRIX4_CLOSE, |e, a| {
                e.mem.set_u32(a[0] + 0x2c, 0);
                e.mem.set_u32(a[0] + 0x1c, 0);
                e.mem.set_u32(a[0] + 0xc, 0);
                e.mem.set_f32(a[0] + 0x3c, 1.0);
                Ret::default()
            });
            let shrink = setup.shrink;
            e.register_double(MATRIX3_INVERT, move |e, a| {
                for column in 0..3 {
                    let v = load_vec(e, a[0] + 0x10 * column);
                    store_vec(e, a[0] + 0x10 * column, v.map(|x| x * shrink));
                }
                Ret::default()
            });
            e.register(MATRIX3_TRANSPOSE, |_, _| Ret::default());
            e.register(MATRIX3_ADD, |e, a| {
                for column in 0..3 {
                    let sum = zip_with(
                        load_vec(e, a[0] + 0x10 * column),
                        load_vec(e, a[1] + 0x10 * column),
                        |x, y| x + y,
                    );
                    store_vec(e, a[0] + 0x10 * column, sum);
                }
                Ret::default()
            });
            let counted = Rc::clone(&log);
            e.register_double(MATRIX3_SET_MUL_SCALAR, move |e, a| {
                counted.borrow_mut().set_mul_calls += 1;
                let scalar = e.mem.f32(a[1]);
                for column in 0..3 {
                    let v = load_vec(e, a[2] + 0x10 * column);
                    store_vec(e, a[0] + 0x10 * column, v.map(|x| scalar * x));
                }
                Ret::default()
            });
            let calls = Rc::new(Cell::new(0usize));
            let compared = Rc::clone(&log);
            let equal_from = setup.equal_from;
            e.register_double(MATRIX3_IS_APPROXIMATELY_EQUAL, move |e, a| {
                compared.borrow_mut().equal_calls += 1;
                calls.set(calls.get() + 1);
                e.mem.set_u8(a[1], u8::from(calls.get() >= equal_from));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(QUATERNION_SET, move |e, a| {
                let input: [Vec4; 3] = std::array::from_fn(|c| load_vec(e, a[1] + 0x10 * c as u32));
                seen.borrow_mut().quaternion_input.push(input);
                store_vec(e, a[0], [1.0, 2.0, 3.0, 4.0]);
                Ret::default()
            });
            e.register(QUATERNION_STEP, |_, _| Ret::default());
            let rotated = Rc::clone(&log);
            e.register_double(ROTATION_SET_FROM_QUATERNION, move |e, a| {
                let q = load_vec(e, a[1]);
                rotated.borrow_mut().rotation_from.push((a[0], q));
                Ret::default()
            });
            e.register(TRANSFORM_SET_INVERSE, |_, _| Ret::default());
            let scaled = Rc::clone(&log);
            let (scale, skew) = (setup.scale, setup.skew);
            e.register_double(MATRIX4_SET_MUL, move |e, a| {
                if a[0] == out + 0x40 {
                    let diagonal = [
                        [scale[0], 0.0, 0.0, 0.0],
                        [0.0, scale[1], 0.0, 0.0],
                        [0.0, 0.0, scale[2], 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ];
                    for (column, value) in diagonal.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * column as u32, value);
                    }
                } else {
                    assert_eq!(a[0], out + 0x80);
                    assert_eq!(a[2], out + 0x40);
                    let inverse: [Vec4; 4] =
                        std::array::from_fn(|c| load_vec(e, a[1] + 0x10 * c as u32));
                    scaled.borrow_mut().inverse_scale.push(inverse);
                    let mut skewed = IDENTITY;
                    skewed[1][0] += skew;
                    for (column, value) in skewed.into_iter().enumerate() {
                        store_vec(e, a[0] + 0x10 * column as u32, value);
                    }
                }
                Ret::default()
            });

            args![matrix, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkaabb {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};

    #[test]
    fn hk_aabb_is_valid() {
        Diff::new(entry!(0x00da_0b30, callback_ops::hkaabb::hk_aabb_is_valid(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let lower: [f32; 3] = [-1.0, -2.0, -3.0];
                let upper: [f32; 3] = [1.0, 2.0, 3.0];
                let this = e.mem.alloc(0x20);
                let result = e.mem.alloc(8);
                e.mem.set_u8(result, 0xee);
                for (lane, (low, high)) in lower.iter().zip(&upper).enumerate() {
                    e.mem.set_f32(this + 4 * lane as u32, *low);
                    e.mem.set_f32(this + 0x10 + 4 * lane as u32, *high);
                }
                e.mem.set_u32(this + 12, 0x7fc0_0000);
                e.mem.set_u32(this + 0x1c, 0x7f80_0000);
                args![this, result].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbsdsocket {
    const RECEIVE: u32 = 0x00ee_6d56;
    const SEND: u32 = 0x00ee_6d5c;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HANDLE: u32 = 0x20;
    const LAST_ERROR: u32 = 0x00ee_6d50;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn socket_object(e: &mut Engine, handle: u32) -> u32 {
        answer(e, CLOSE_SLOT_DOUBLE, 0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, CLOSE_SLOT_DOUBLE);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + HANDLE, handle);
        object
    }
    const CLOSE_SLOT_DOUBLE: u32 = 0x0900_0010;
    #[test]
    fn hk_bsd_socket_read() {
        Diff::new(entry!(0x00da_2e10, callback_ops::hkbsdsocket::hk_bsd_socket_read(Ptr, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let winsock: u32 = RECEIVE;

        let winsock: u32 = winsock;
let count: u32 =  5;
let error: u32 =  0;
let handle: u32 =  3;

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, winsock, count);
        answer(e, LAST_ERROR, error);
        let socket = socket_object(e, handle);

args![socket, 0x1000u32, 16u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_bsd_socket_write() {
        Diff::new(entry!(0x00da_2e60, callback_ops::hkbsdsocket::hk_bsd_socket_write(Ptr, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let winsock: u32 = SEND;

        let winsock: u32 = winsock;
let count: u32 =  5;
let error: u32 =  0;
let handle: u32 =  3;

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, winsock, count);
        answer(e, LAST_ERROR, error);
        let socket = socket_object(e, handle);

args![socket, 0x1000u32, 16u32].to_vec()
}).run().assert_same();
    }
}

mod hkpgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_HIT_RECORD: u32 = 0x009c_1aa0;
    const EDGE_TOLERANCE: u32 = 0x0101_6978;
    const HALF: u32 = 0x0101_6248;
    const LINEAR_CAST_BOUND_LIMIT: u32 = 0x010d_51a8;
    const LINEAR_CAST_STALL_LIMIT: u32 = 0x0109_cc78;
    const LINEAR_CAST_START_DISTANCE: u32 = 0x010d_51b0;
    const MINUS_ONE: u32 = 0x0101_2054;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn ld(e: &Engine, at: u32) -> Vec4 {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }
    fn st(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }
    const ORIGIN: Vec4 = [0.0; 4];
    const SPHERE_CENTRE: Vec4 = [10.0, 0.0, 0.0, 0.0];
    fn copy_double(e: &mut Engine) -> Copies {
        let log: Copies = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(COPY_HIT_RECORD, move |e, a| {
            sink.borrow_mut()
                .push((a[0], a[1], e.mem.f32(a[1] + 0x10), e.mem.u32(a[1] + 0x4c)));
            Ret::default()
        });
        log
    }
    fn make_ray(e: &mut Engine, start: Vec4, end: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        st(e, at, start);
        st(e, at + 0x10, end);
        at
    }
    fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    fn record(e: &mut Engine, fraction: f32) -> u32 {
        let at = e.mem.alloc(0x60);
        st(e, at, SENTINEL);
        e.mem.set_f32(at + 0x10, fraction);
        at
    }
    fn sphere(e: &mut Engine, radius: f32, supports: &[Vec4]) -> (u32, Directions) {
        shape(e, 1, radius, SPHERE_CENTRE, supports)
    }
    type Copies = Rc<RefCell<Vec<(u32, u32, f32, u32)>>>;
    type Directions = Rc<RefCell<Vec<Vec4>>>;
    const SENTINEL: Vec4 = [9.0; 4];
    fn shape(
        e: &mut Engine,
        tag: u32,
        radius: f32,
        first: Vec4,
        supports: &[Vec4],
    ) -> (u32, Directions) {
        let table = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        e.mem.set_f32(object + 0x10, radius);
        let ids_code = 0x00ee_0000 + tag * 0x10;
        let support_code = ids_code + 4;
        e.mem.set_u32(table + 0x3c, ids_code);
        e.mem.set_u32(table + 0x38, support_code);
        e.register_double(ids_code, move |e, a| {
            st(e, a[3], first);
            Ret::default()
        });
        let directions: Directions = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&directions);
        let supports = supports.to_vec();
        let next = Cell::new(0usize);
        e.register_double(support_code, move |e, a| {
            sink.borrow_mut().push(ld(e, a[1]));
            let at = next.get().min(supports.len() - 1);
            next.set(next.get() + 1);
            st(e, a[2], supports[at]);
            Ret::default()
        });
        (object, directions)
    }
    #[test]
    fn hkp_gsk_cast_ray() {
        Diff::new(entry!(0x00da_ac40, callback_ops::hkpgsk::hkp_gsk_cast_ray(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f64(EDGE_TOLERANCE, 0.001);
        e.mem.set_f64(LINEAR_CAST_BOUND_LIMIT, 1e14);
        e.mem.set_f32(LINEAR_CAST_START_DISTANCE, 1e7);
        e.mem.set_f64(LINEAR_CAST_STALL_LIMIT, 1e-10);

        monitor(e, 0);
        copy_double(e);
        let (shape_a, _) = sphere(e, 1.0, &[SPHERE_CENTRE]);
        let ray = make_ray(e, ORIGIN, [20.0, 0.0, 0.0, 0.0]);
        let hit = record(e, 1.0);
        let this = e.mem.alloc(0x200);
        let found = e.mem.alloc(4);
args![this, found, shape_a, ray, hit].to_vec()
}).run().assert_same();
    }
}

mod support_98_drop_index {
    const FAR: [[f32; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
        [20.0, 20.0, 20.0],
    ];

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const EPSILON: u32 = 0x010d_5270;
    const GROWTH: u32 = 0x010d_5288;
    const RATIO: u32 = 0x010d_5268;
    const SQUARE_LIMIT: u32 = 0x010d_5280;
    const START_MINIMUM: u32 = 0x0104_da48;
    const START_RATIO: u32 = 0x010d_5278;
    fn make_points(e: &mut Engine, positions: [[f32; 3]; 5], depths: [f32; 5]) -> u32 {
        let points = e.mem.alloc(0x120);
        for (k, (position, depth)) in positions.iter().zip(depths).enumerate() {
            let at = points + 0x30 * k as u32;
            store_vec(e, at, [position[0], position[1], position[2], 0.0]);
            e.mem.set_f32(at + 0x1c, depth);
        }
        points
    }
    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.iter().enumerate() {
            e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn drop_index() {
        Diff::new(entry!(0x00da_ee00, callback_ops::support_98_drop_index::drop_index(u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let positions: [[f32; 3]; 5] = FAR;
                let depths: [f32; 5] = [0.0; 5];
                e.map(0x0100_0000, 0x0030_0000);

                e.mem.set_u32(START_MINIMUM, 0x7f7f_ffee);
                e.mem.set_u64(GROWTH, 0x3ff0_cccc_c000_0000);
                e.mem.set_u64(SQUARE_LIMIT, 526.0f64.to_bits());
                e.mem.set_u32(START_RATIO, 0x3cf9_8ae9);
                e.mem.set_u64(EPSILON, 0x3e11_2e0b_e000_0000);
                e.mem.set_u64(RATIO, 0x3f9f_315d_2000_0000);

                let points = make_points(e, positions, depths);
                args![points].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcontinuousgsk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HALF: u32 = 0x0101_1588;
    const LOWER_FRACTION: u32 = 0x0101_ffa0;
    const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;
    const QUARTER: u32 = 0x0102_90b0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TWO: u32 = 0x0101_1590;
    const UPPER_FRACTION: u32 = 0x0106_b9e8;
    const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    const VELOCITY_DIVISOR: u32 = 0x0102_90f0;
    fn motion(e: &mut Engine, start: [f32; 4], end: [f32; 4]) -> u32 {
        let record = e.mem.alloc(0x60);
        put(e, record + 0x40, start);
        put(e, record + 0x50, end);
        record
    }
    fn put(e: &mut Engine, at: u32, values: [f32; 4]) {
        for (lane, value) in values.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    fn vector(e: &mut Engine, values: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        put(e, at, values);
        at
    }

    const GET_CLOSEST_FEATURE: u32 = 0x00da_ad40;
    const SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    fn write_feature(e: &mut Engine, a: &[u32]) -> Ret {
        put(e, a[4], [0.0, 1.0, 0.0, 2.5]);
        Ret::default()
    }
    fn write_relative(e: &mut Engine, a: &[u32]) -> Ret {
        put(e, a[0], [1.0, 2.0, 3.0, 4.0]);
        put(e, a[0] + 0x10, [5.0, 6.0, 7.0, 8.0]);
        put(e, a[0] + 0x20, [9.0, 10.0, 11.0, 12.0]);
        put(e, a[0] + 0x30, [0.5, 1.0, 1.5, 2.0]);
        Ret::default()
    }
    #[test]
    fn calc_point_velocity_assuming_angular_velocity_error() {
        Diff::new(entry!(0x00db_49b0, callback_ops::hkpcontinuousgsk::calc_point_velocity_assuming_angular_velocity_error(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let direction: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
let time: u32 = 2.0f32.to_bits();


        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(TWO, 2.0);
        e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
        e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
        e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
        e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

        let first = motion(e, [0.0, 0.0, 0.0, 1.0], [4.0, 0.0, 0.0, 0.5]);
        let second = motion(e, [0.0, 0.0, 0.0, 0.0], [0.0, 4.0, 0.0, 0.25]);
        let axes = e.mem.alloc(0x20);
        put(e, axes, [0.0, 1.0, 0.0, 0.0]);
        put(e, axes + 0x10, [1.0, 0.0, 0.0, 0.0]);
        let point = vector(e, [1.0, 1.0, 1.0, 0.0]);
        let direction = vector(e, direction);
        let angular = vector(e, [1.0, 1.0, 1.0, 0.0]);
args![axes, second, first, point, direction, angular, time].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calc_separating_normal() {
        Diff::new(entry!(
            0x00db_52c0,
            callback_ops::hkpcontinuousgsk::calc_separating_normal(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let first: u32 = 1;
            let second: u32 = 0;
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_f64(VELOCITY_DIVISOR, f64::from(1.2f32));
            e.mem.set_f64(QUARTER, 0.25);
            e.mem.set_f64(HALF, 0.5);
            e.mem.set_f64(TWO, 2.0);
            e.mem.set_f64(LOWER_FRACTION, f64::from(0.1f32));
            e.mem.set_f64(UPPER_FRACTION, f64::from(0.9f32));
            e.mem.set_f32(LOWER_FRACTION_FLOAT, 0.1);
            e.mem.set_f32(UPPER_FRACTION_FLOAT, 0.9);

            e.register(SET_MUL_INVERSE_MUL, write_relative);
            e.register(GET_CLOSEST_FEATURE, write_feature);
            let gsk = e.mem.alloc(0x140);
            e.mem.set_u32(gsk, first);
            e.mem.set_u32(gsk + 4, second);
            put(e, gsk + 0x20, [4.0, 5.0, 6.0, 7.0]);
            put(e, gsk + 0xa0, [1.0, 1.0, 1.0, 1.0]);
            put(e, gsk + 0x130, [2.0, 2.0, 2.0, 2.0]);
            let transform_a = e.mem.alloc(0x40);
            put(e, transform_a, [1.0, 0.0, 0.0, 0.0]);
            put(e, transform_a + 0x10, [0.0, 2.0, 0.0, 0.0]);
            put(e, transform_a + 0x20, [0.0, 0.0, 3.0, 0.0]);
            let transform_b = e.mem.alloc(0x40);
            let shape_a = e.mem.alloc(0x20);
            let shape_b = e.mem.alloc(0x20);
            e.mem.set_f32(shape_a + 0x10, 0.5);
            e.mem.set_f32(shape_b + 0x10, 0.25);
            let normal = e.mem.alloc(0x10);
            let second_out = e.mem.alloc(0x10);
            args![
                gsk,
                transform_a,
                transform_b,
                shape_a,
                shape_b,
                normal,
                second_out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkserializedeprecated {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
    const VCALL_THIS: u32 = 0x7777_0000;
    #[test]
    fn hk_serialize_deprecated_load_old_packfile() {
        Diff::new(entry!(0x00db_a5d0, callback_ops::hkserializedeprecated::hk_serialize_deprecated_load_old_packfile(u32, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(STRING_PTR_ASSIGN, |_, _| Ret::default());
        let result = e.mem.alloc(8);

args![VCALL_THIS, 1u32, 2u32, result].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_deprecated_load_old_packfile_on_heap() {
        Diff::new(entry!(0x00db_a5f0, callback_ops::hkserializedeprecated::hk_serialize_deprecated_load_old_packfile_on_heap(u32, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(STRING_PTR_ASSIGN, |_, _| Ret::default());
        let result = e.mem.alloc(8);

args![VCALL_THIS, 1u32, 2u32, result].to_vec()
}).run().assert_same();
    }
}

mod hkbinarytagfilewriter {
    #[derive(Clone)]
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to four floats in game memory.
        Vector(u32),
    }
    impl Model {
        fn member_index(&self, object: u32, name: u32) -> u32 {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members.iter().position(|m| m.name == name).unwrap() as u32
        }

        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                self.arrays[container as usize - 1].elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use engine_typed::havok::callback_ops::layouts::TagfileWriter;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const WRITE_BYTE: u32 = 0x00d6_05d0;
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;
    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
    const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
    const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;
    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;
    const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;
    const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO: u32 = 0x00db_af10;
    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;
    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
    const DATA_CLASS_MEMBER_AT: u32 = 0x00db_a720;
    const DATA_CLASS_MEMBER_INDEX: u32 = 0x00db_a740;
    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const DATA_OBJECT_ITERATOR_IS_VALID: u32 = 0x00db_a8c0;
    const DATA_OBJECT_ITERATOR_MEMBER: u32 = 0x00db_a8e0;
    const DATA_OBJECT_ITERATOR_NEXT: u32 = 0x00db_a8d0;
    const DATA_OBJECT_ITERATOR_START: u32 = 0x00db_a8b0;
    const DATA_OBJECT_ITERATOR_VALUE: u32 = 0x00db_a8f0;
    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a890;
    const DEFAULT_OBJECT_RECORD: u32 = 0x010d_6848;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00ec_61c0;
    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
    const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
    const STRING_LENGTH: u32 = 0x00cb_10d0;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const WRITE_32: u32 = 0x00d6_0940;
    const WRITE_ARRAY_FLOAT_32: u32 = 0x00d6_0b00;
    const WRITE_FLOAT_32: u32 = 0x00d6_09c0;
    const WRITE_RAW: u32 = 0x00d6_07b0;
    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    type Shared<T> = Rc<RefCell<T>>;
    fn install_archive(e: &mut Engine) -> Shared<Vec<u8>> {
        let stream = Rc::new(RefCell::new(Vec::new()));
        let bytes = Rc::clone(&stream);
        e.register_double(WRITE_BYTE, move |_, a| {
            bytes.borrow_mut().push(a[1] as u8);
            Ret::default()
        });
        let raw = Rc::clone(&stream);
        e.register_double(WRITE_RAW, move |e, a| {
            let block = e.mem.bytes(a[1], a[2]);
            raw.borrow_mut().extend(block);
            Ret::default()
        });
        let words = Rc::clone(&stream);
        e.register_double(WRITE_32, move |_, a| {
            words.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let floats = Rc::clone(&stream);
        e.register_double(WRITE_FLOAT_32, move |_, a| {
            floats.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let float_array = Rc::clone(&stream);
        e.register_double(WRITE_ARRAY_FLOAT_32, move |e, a| {
            for n in 0..a[2] {
                let bits = e.mem.u32(a[1] + 4 * n);
                float_array.borrow_mut().extend(bits.to_le_bytes());
            }
            Ret::default()
        });
        stream
    }
    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }
    fn install_model(e: &mut Engine, model: &Shared<Model>) {
        install_object_handles(e);
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [0x00db_a870, DATA_OBJECT_MEMBER_VALUE] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        let member_count = move |e: &Engine, object: u32| -> u32 {
            let id = e.mem.u32(object);
            let model = m.borrow();
            let class = model.objects[id as usize - 1].class;
            model.classes[class as usize - 1].members.len() as u32
        };
        e.register(DATA_OBJECT_ITERATOR_START, |_, _| ret(0));
        let counter = member_count.clone();
        e.register_double(DATA_OBJECT_ITERATOR_IS_VALID, move |e, a| {
            ret(u32::from(a[1] < counter(e, a[0])))
        });
        e.register(DATA_OBJECT_ITERATOR_NEXT, |_, a| ret(a[1] + 1));
        e.register(DATA_OBJECT_ITERATOR_MEMBER, |_, a| ret(a[1]));
        e.register(DATA_OBJECT_ITERATOR_VALUE, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            e.mem.set_u32(a[1] + 4, a[2]);
            ret(a[1])
        });

        for in_array in [false, true] {
            let (get_type, as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_GET_TYPE,
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_GET_TYPE,
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
            let m = Rc::clone(model);
            e.register_double(get_type, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                let model = m.borrow();
                if in_array {
                    ret(model.arrays[container as usize - 1].kind)
                } else {
                    let class = model.objects[container as usize - 1].class;
                    ret(model.classes[class as usize - 1].members[index as usize].type_word)
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Int(number) => ret(number as u32),
                    _ => panic!("not an integer"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Real(real) => Ret {
                        st0: f64::from(real),
                        ..Ret::default()
                    },
                    _ => panic!("not a real"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Text(text) => ret(text),
                    _ => panic!("not a string"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Object(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an object"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_array, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Array(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an array"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Vector(pointer) => ret(pointer),
                    _ => panic!("not a vector"),
                }
            });
        }

        e.register(DATA_CLASS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].name)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].version as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let parent = m.borrow().classes[id as usize - 1].parent;
            e.mem.set_u32(a[1], parent);
            ret(a[1])
        });
        for address in [
            DATA_CLASS_GET_NUM_DECLARED_MEMBERS,
            DATA_CLASS_GET_NUM_MEMBERS,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                ret(m.borrow().classes[id as usize - 1].members.len() as u32)
            });
        }
        for address in [
            DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO,
            DATA_CLASS_GET_ALL_MEMBER_INFO,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let data = e.mem.u32(a[1]);
                let model = m.borrow();
                for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                    put_member_info(e, member, data + 0x14 * n as u32);
                }
                Ret::default()
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_MEMBER_AT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let model = m.borrow();
            put_member_info(
                e,
                &model.classes[id as usize - 1].members[a[1] as usize],
                a[2],
            );
            Ret::default()
        });
        e.register(DATA_CLASS_MEMBER_INDEX, |_, a| ret(a[1]));

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].kind)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().arrays[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        e.register(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
        for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
            e.register(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, a[2]);
                ret(a[1])
            });
        }

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            let mut model = m.borrow_mut();
            let mut elements = Vec::new();
            let mut kind = 0;
            for element in model.arrays[id as usize - 1].elements.clone() {
                let Val::Object(object) = element else {
                    panic!("not an object")
                };
                let index = model.member_index(object, a[2]);
                let class = model.objects[object as usize - 1].class;
                kind = model.classes[class as usize - 1].members[index as usize].type_word;
                elements.push(model.objects[object as usize - 1].values[index as usize].clone());
            }
            model.arrays.push(ArrayModel {
                kind,
                class: 0,
                elements,
            });
            e.mem.set_u32(a[1], model.arrays.len() as u32);
            ret(a[1])
        });
    }
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    struct ArrayModel {
        kind: u32,
        class: u32,
        elements: Vec<Val>,
    }
    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }
    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
    }

    fn install_object_handles(e: &mut Engine) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let implementation = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], implementation);
            ret(a[0])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }
    fn put_member_info(e: &mut Engine, member: &MemberModel, record: u32) {
        e.mem.set_u32(record, member.name);
        e.mem.set_u32(record + 8, member.type_word);
        e.mem.set_u32(record + 0xc, member.class);
        e.mem.set_u32(record + 0x10, member.tuple);
    }
    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    struct MemberModel {
        name: u32,
        type_word: u32,
        class: u32,
        tuple: u32,
    }
    #[test]
    fn varint_bytes() {
        Diff::new(entry!(
            0x00db_e790,
            callback_ops::hkbinarytagfilewriter::varint_bytes(Ptr, u32, i32)
        ))
        .goes_by_address(&[0x00d6_05d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let low: u32 = 0;
            let high: i32 = 0;
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let log = Rc::new(RefCell::new(Vec::new()));
            let inner = Rc::clone(&log);
            e.register_double(WRITE_BYTE, move |_, a| {
                inner.borrow_mut().push(a[1]);
                Ret::default()
            });
            args![0x1000u32, low, high].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writer_constructor() {
        Diff::new(entry!(
            0x00dc_0500,
            callback_ops::hkbinarytagfilewriter::writer_constructor(
                Ptr<TagfileWriter>,
                Ptr,
                Ptr,
            )
                -> Ptr<TagfileWriter>
        ))
        .goes_by_address(&[0x00d6_0830, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let _stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<HashMap<(u32, u32), u32>> = Rc::new(RefCell::new(HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            args![writer, stream_object, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_run {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const RETARGET_CLASS_INPLACE: u32 = 0x00dc_1960;
    #[test]
    fn run() {
        Diff::new(entry!(
            0x00dc_1bb0,
            callback_ops::support_98_run::run(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let found: i32 = 5;
            let limit: i32 = 3;
            let map = e.mem.alloc(0x20);
            e.mem.set_i32(map + 8, limit);
            type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
            let log: Calls = Rc::default();
            let seen = Rc::clone(&log);
            e.register_double(MAP_FIND_KEY, move |_, a| {
                seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
                Ret {
                    eax: found as u32,
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(RETARGET_CLASS_INPLACE, move |_, a| {
                seen.borrow_mut().push((RETARGET_CLASS_INPLACE, a.to_vec()));
                Ret::default()
            });
            args![0x11u32, 0x22u32, map, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectutil {
    use std::collections::HashMap;
    #[derive(Clone)]
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to floats in game memory.
        Vector(u32),
    }
    impl Model {
        fn member_index(&self, object: u32, name: u32) -> Option<u32> {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members
                .iter()
                .position(|m| m.name == name)
                .map(|n| n as u32)
        }

        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                let array = &self.arrays[container as usize - 1];
                if let Some(&(object, member)) = array.view.get(index as usize) {
                    return self.objects[object as usize - 1].values[member as usize].clone();
                }
                array.elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }
    const ARRAY_ACCESSORS: SimpleAccessors = SimpleAccessors {
        as_int: ARRAY_VALUE_AS_INT,
        as_real: ARRAY_VALUE_AS_REAL,
        as_vec: ARRAY_VALUE_AS_VEC,
        as_object: ARRAY_VALUE_AS_OBJECT,
        as_string: ARRAY_VALUE_AS_STRING,
    };

    const OBJECT_ACCESSORS: SimpleAccessors = SimpleAccessors {
        as_int: OBJECT_VALUE_AS_INT,
        as_real: OBJECT_VALUE_AS_REAL,
        as_vec: OBJECT_VALUE_AS_VEC,
        as_object: OBJECT_VALUE_AS_OBJECT,
        as_string: OBJECT_VALUE_AS_STRING,
    };

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use engine_typed::havok::callback_ops::layouts::Copier;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const CONVERT_MATRIX_3: u32 = 0x00c6_cd00;
    const CONVERT_MATRIX_3_B: u32 = 0x00c6_cd30;
    const CONVERT_MATRIX_4: u32 = 0x00c6_cd60;
    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const STRING_DUP: u32 = 0x00cb_1410;
    struct SimpleAccessors {
        as_int: u32,
        as_real: u32,
        as_vec: u32,
        as_object: u32,
        as_string: u32,
    }
    struct SimpleValue {
        integer: u32,
        real: f32,
        vector: u32,
        object: u32,
        string: u32,
    }
    fn copier_block(e: &mut Engine, flag: u32) -> (u32, u32) {
        let copier = e.mem.alloc(0x30);
        let package = e.mem.alloc(0x80);
        e.mem.set_u32(copier + 4, package);
        e.mem.set_u32(copier + 8, flag);
        (copier, package)
    }

    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }
    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }
    fn install_simple(e: &mut Engine, accessors: &SimpleAccessors, value: &SimpleValue) {
        let integer = value.integer;
        e.register_double(accessors.as_int, move |_, _| ret(integer));
        let real = value.real;
        e.register_double(accessors.as_real, move |_, _| Ret {
            st0: f64::from(real),
            ..Ret::default()
        });
        let vector = value.vector;
        e.register_double(accessors.as_vec, move |_, _| ret(vector));
        let object = value.object;
        e.register_double(accessors.as_object, move |e, a| {
            e.mem.set_u32(a[1], object);
            ret(a[1])
        });
        let string = value.string;
        e.register_double(accessors.as_string, move |_, _| ret(string));
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const CLASS_IS_SUPER_CLASS: u32 = 0x00d4_6d80;
    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;
    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;
    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
    const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
    const DATA_OBJECT_HAS_MEMBER: u32 = 0x00db_a910;
    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a870;
    const DATA_OBJECT_MEMBER_VALUE_OV2: u32 = 0x00db_a890;
    const MEMBER_CALL_00D86BC0: u32 = 0x00d8_6bc0;
    const MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
    const MEMBER_GET_CLASS: u32 = 0x00d8_6920;
    const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
    const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
    const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const POINTER_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    #[derive(Default)]
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    struct Natives {
        classes: HashMap<u32, NativeClass>,
        by_name: HashMap<u32, u32>,
        sizes_in_bytes: HashMap<u32, i32>,
        next: u32,
    }
    const REGISTRY_SLOT: u32 = 0x0900_0500;
    type Shared<T> = Rc<RefCell<T>>;
    fn install_model(e: &mut Engine, model: &Shared<Model>) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [DATA_OBJECT_MEMBER_VALUE, DATA_OBJECT_MEMBER_VALUE_OV2] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]).unwrap();
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_HAS_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(u32::from(m.borrow().member_index(id, a[1]).is_some()))
        });
        for in_array in [false, true] {
            let (as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
            let m = Rc::clone(model);
            e.register_double(as_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Int(number) => ret(number as u32),
                    _ => panic!("not an integer"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Real(real) => Ret {
                        st0: f64::from(real),
                        ..Ret::default()
                    },
                    _ => panic!("not a real"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Text(text) => ret(text),
                    _ => panic!("not a string"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Object(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an object"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_array, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Array(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an array"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Vector(pointer) => ret(pointer),
                    _ => panic!("not a vector"),
                }
            });
        }
        e.register(DATA_CLASS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].name)
        });
        e.register(DATA_CLASS_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].version as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let parent = m.borrow().classes[id as usize - 1].parent;
            e.mem.set_u32(a[1], parent);
            ret(a[1])
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NUM_MEMBERS, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].members.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_ALL_MEMBER_INFO, move |e, a| {
            let id = e.mem.u32(a[0]);
            let data = e.mem.u32(a[1]);
            let model = m.borrow();
            for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                let record = data + 0x14 * n as u32;
                e.mem.set_u32(record, member.name);
                e.mem.set_u32(record + 8, member.type_word);
                e.mem.set_u32(record + 0xc, member.class);
                e.mem.set_u32(record + 0x10, member.tuple);
            }
            Ret::default()
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
        });
        e.register(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
        for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
            e.register(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, a[2]);
                ret(a[1])
            });
        }
    }
    #[allow(dead_code)] // Keep the event or value layout used by the shared fixture.
    struct ArrayModel {
        kind: u32,
        class: u32,
        elements: Vec<Val>,

        view: Vec<(u32, u32)>,
    }
    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }
    struct NativeClass {
        name: u32,
        parent: u32,
        members: Vec<u32>,
        size: u32,
    }
    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
    }
    struct MemberModel {
        name: u32,
        type_word: u32,
        class: u32,
        tuple: u32,
    }
    #[test]
    fn copier_fill_native_simple_member_array_value() {
        Diff::new(entry!(
            0x00dc_4a80,
            callback_ops::hkdataobjectutil::copier_fill_native_simple_member_array_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let accessors: &SimpleAccessors = &ARRAY_ACCESSORS;
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let floats = e.mem.alloc(0x40);
            for n in 0..16 {
                e.mem.set_f32(floats + 4 * n, 1.0 + n as f32);
            }
            let text = e.mem.alloc(8);
            e.mem.set_cstr(text, b"txt");
            let value = SimpleValue {
                integer: 0xffff_ff85,
                real: 1.25,
                vector: floats,
                object: 0,
                string: text,
            };
            install_simple(e, accessors, &value);
            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(8);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register_double(CONVERT_MATRIX_3, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_3_B, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_4, |_, _| Ret::default());
            let (copier, _package) = copier_block(e, 0);
            let target = e.mem.alloc(0x40);
            let value_ptr = 0x6000u32;
            args![copier, target, 1u32, value_ptr, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_constructor() {
        Diff::new(entry!(
            0x00dc_4f20,
            callback_ops::hkdataobjectutil::copier_constructor(
                Ptr<Copier>,
                Ptr,
                u32,
            ) -> Ptr<Copier>
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let flag: u32 = 0;
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                next: 0x0a00_0000,
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let _package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            args![copier, registry, flag].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_fill_native_simple_member_object_value() {
        Diff::new(entry!(
            0x00dc_4fa0,
            callback_ops::hkdataobjectutil::copier_fill_native_simple_member_object_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let accessors: &SimpleAccessors = &OBJECT_ACCESSORS;
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let floats = e.mem.alloc(0x40);
            for n in 0..16 {
                e.mem.set_f32(floats + 4 * n, 1.0 + n as f32);
            }
            let text = e.mem.alloc(8);
            e.mem.set_cstr(text, b"txt");
            let value = SimpleValue {
                integer: 0xffff_ff85,
                real: 1.25,
                vector: floats,
                object: 0,
                string: text,
            };
            install_simple(e, accessors, &value);
            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(8);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register_double(CONVERT_MATRIX_3, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_3_B, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_4, |_, _| Ret::default());
            let (copier, _package) = copier_block(e, 0);
            let target = e.mem.alloc(0x40);
            let value_ptr = 0x6000u32;
            args![copier, target, 1u32, value_ptr, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_read_boolean {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FALSE_TEXT: u32 = 0x0102_fd24;
    const READ_CHARACTER: u32 = 0x00cb_1550;
    const STRING_COMPARE: u32 = 0x00cb_0fd0;
    const TRUE_TEXT: u32 = 0x0102_fd2c;
    const MARK_DOUBLE: u32 = 0x0072_001c;
    const READ_DOUBLE: u32 = 0x0072_0010;
    const REWIND_DOUBLE: u32 = 0x0072_0020;
    const SKIP_DOUBLE: u32 = 0x0072_0014;
    type Shared = Rc<RefCell<Stream>>;
    struct Stream {
        data: Vec<u8>,
        position: usize,
        mark: usize,
        log: Vec<String>,
    }
    fn istream(e: &mut Engine, reader: u32) -> u32 {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, reader);
        this
    }
    fn set_up_booleans(e: &mut Engine) {
        e.map(0x0102_f000, 0x1000);
        e.mem.set_cstr(TRUE_TEXT, b"true");
        e.mem.set_cstr(FALSE_TEXT, b"false");
        e.register(STRING_COMPARE, |e, a| {
            for i in 0..a[2] {
                let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
                if x != y {
                    return Ret {
                        eax: i32::from(x).wrapping_sub(i32::from(y)) as u32,
                        ..Ret::default()
                    };
                }
                if x == 0 {
                    break;
                }
            }
            Ret::default()
        });
    }
    #[test]
    fn read_boolean() {
        Diff::new(entry!(0x00dc_c4a0, callback_ops::support_98_read_boolean::read_boolean(u32, u32) -> u32)).goes_by_address(&[0x00dc_c1b0,0x00cb_0fd0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let text: &[u8] = b"true";

        let text: &[u8] = text;

        let stream: Shared = Rc::new(RefCell::new(Stream {
            data: text.to_vec(),
            position: 0,
            mark: 0,
            log: Vec::new(),
        }));
        e.put_vtable(
            0x0072_1000,
            &[
                0,
                0,
                0,
                0,
                READ_DOUBLE,
                SKIP_DOUBLE,
                0,
                MARK_DOUBLE,
                REWIND_DOUBLE,
            ],
        );
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x0072_1000);
        let s = Rc::clone(&stream);
        e.register_double(READ_DOUBLE, move |e, a| {
            let mut s = s.borrow_mut();
            let wanted = a[2] as usize;
            let available = s.data.len() - s.position;
            let n = wanted.min(available);
            for i in 0..n {
                let byte = s.data[s.position + i];
                e.mem.set_u8(a[1] + i as u32, byte);
            }
            s.position += n;
            s.log.push(format!("read {wanted} -> {n}"));
            Ret {
                eax: n as u32,
                ..Ret::default()
            }
        });
        let s = Rc::clone(&stream);
        e.register_double(SKIP_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.position += a[1] as usize;
            s.log.push(format!("skip {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(MARK_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.mark = s.position;
            s.log.push(format!("mark {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(REWIND_DOUBLE, move |_, _| {
            let mut s = s.borrow_mut();
            s.position = s.mark;
            s.log.push("rewind".to_string());
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(READ_CHARACTER, move |_, _| {
            let mut s = s.borrow_mut();
            let value = match s.data.get(s.position) {
                Some(&byte) => i32::from(byte as i8) as u32,
                None => 0xffff_ffff,
            };
            s.position += 1;
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let ( reader, _stream) = (reader, stream);
        set_up_booleans(e);
        let this = istream(e, reader);
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 7);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn read_until() {
        Diff::new(entry!(0x00dc_c600, callback_ops::support_98_read_boolean::read_until(u32, u32, i32, u32) -> i32)).goes_by_address(&[0x00dc_c1b0,0x00cb_1550]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let text: &[u8] = b"abc;
let capacity: i32 = def";
let delimiter: u32 = 8;

        let text: &[u8] = text;

        let stream: Shared = Rc::new(RefCell::new(Stream {
            data: text.to_vec(),
            position: 0,
            mark: 0,
            log: Vec::new(),
        }));
        e.put_vtable(
            0x0072_1000,
            &[
                0,
                0,
                0,
                0,
                READ_DOUBLE,
                SKIP_DOUBLE,
                0,
                MARK_DOUBLE,
                REWIND_DOUBLE,
            ],
        );
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x0072_1000);
        let s = Rc::clone(&stream);
        e.register_double(READ_DOUBLE, move |e, a| {
            let mut s = s.borrow_mut();
            let wanted = a[2] as usize;
            let available = s.data.len() - s.position;
            let n = wanted.min(available);
            for i in 0..n {
                let byte = s.data[s.position + i];
                e.mem.set_u8(a[1] + i as u32, byte);
            }
            s.position += n;
            s.log.push(format!("read {wanted} -> {n}"));
            Ret {
                eax: n as u32,
                ..Ret::default()
            }
        });
        let s = Rc::clone(&stream);
        e.register_double(SKIP_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.position += a[1] as usize;
            s.log.push(format!("skip {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(MARK_DOUBLE, move |_, a| {
            let mut s = s.borrow_mut();
            s.mark = s.position;
            s.log.push(format!("mark {}", a[1]));
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(REWIND_DOUBLE, move |_, _| {
            let mut s = s.borrow_mut();
            s.position = s.mark;
            s.log.push("rewind".to_string());
            Ret::default()
        });
        let s = Rc::clone(&stream);
        e.register_double(READ_CHARACTER, move |_, _| {
            let mut s = s.borrow_mut();
            let value = match s.data.get(s.position) {
                Some(&byte) => i32::from(byte as i8) as u32,
                None => 0xffff_ffff,
            };
            s.position += 1;
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let ( reader, _stream) = (reader, stream);
        let this = istream(e, reader);
        let buffer = e.mem.alloc(16);
        for i in 0..16 {
            e.mem.set_u8(buffer + i, 0x55);
        }
args![this, buffer, 16u32, delimiter].to_vec()
}).run().assert_same();
    }
}

mod support_98_run_group_36 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const LENGTH_LIMIT: u32 = 0x010d_33d0;
    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, lanes);
        at
    }
    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    #[test]
    fn run() {
        Diff::new(entry!(
            0x00dc_fec0,
            callback_ops::support_98_run_group_36::run(u32, u32, u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a: Vec4 = [0.0, 0.0, 0.5, 0.0];
            let b: Vec4 = [0.0, 0.0, 0.5, 0.0];
            let c: Vec4 = [2.0, 3.0, 4.0, 0.0];
            let d: Vec4 = [1.0, 0.0, 0.0, 0.0];
            e.map(LENGTH_LIMIT, 8);
            e.mem.set_f64(LENGTH_LIMIT, 1e-16);
            let log: Rc<RefCell<Vec<f32>>> = Rc::default();
            let seen = Rc::clone(&log);
            e.register_double(ATAN2_APPROXIMATION, move |_, w| {
                seen.borrow_mut()
                    .extend(w.iter().map(|word| f32::from_bits(*word)));
                Ret {
                    st0: 0.75,
                    ..Ret::default()
                }
            });
            let (a, b, c, d) = (vector(e, a), vector(e, b), vector(e, c), vector(e, d));
            let axis = e.mem.alloc(16);
            let angle = e.mem.alloc(4);
            args![a, b, c, d, axis, angle].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_run {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILDER_CONSTRUCTOR: u32 = 0x00dd_fb80;
    const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;
    const DISPLAY_OBJECT: u32 = 0x0126_81e0;
    const ENVIRONMENT_CONSTRUCTOR: u32 = 0x00dd_fb70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROCESS_GEOMETRIES: u32 = 0x00c9_83e0;
    const DESTRUCTOR: u32 = 0x7000_0001;
    const FREE_ARRAY: u32 = 0x7000_0002;
    const FREE_OBJECT: u32 = 0x7000_0003;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn run() {
        Diff::new(entry!(
            0x00de_0fe0,
            callback_ops::support_101_run::run(u32, u32, u32)
        ))
        .goes_by_address(&[0x00dd_fb70, 0x00dd_fb80, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let numbers: &[u32] = &[1, 2];
            let capacity: u32 = 4;
            let log: Log = Rc::default();
            let frame = Rc::new(Cell::new(0u32));
            let block = Rc::new(Cell::new(0u32));
            let size_when_freed: Rc<RefCell<Vec<u32>>> = Rc::default();

            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 8, FREE_OBJECT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let element_vtable = e.mem.alloc(8);
            e.mem.set_u32(element_vtable, DESTRUCTOR);
            let objects: Vec<u32> = (0..3).map(|_| e.mem.alloc(8)).collect();
            for object in &objects {
                e.mem.set_u32(*object, element_vtable);
            }
            e.map(DISPLAY_OBJECT, 4);
            e.mem.set_u32(DISPLAY_OBJECT, 0x5555);

            let seen = Rc::clone(&log);
            let frame_seen = Rc::clone(&frame);
            e.register_double(ENVIRONMENT_CONSTRUCTOR, move |e, a| {
                frame_seen.set(a[0]);
                seen.borrow_mut().push(("environment", a.to_vec()));
                e.mem.set_u32(a[0], 8);
                e.mem.set_u32(a[0] + 4, 8);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(BUILDER_CONSTRUCTOR, move |e, a| {
                let (first, second) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
                seen.borrow_mut()
                    .push(("builder", vec![a[0], a[1], first, second]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let block_seen = Rc::clone(&block);
            let numbers = numbers.to_vec();
            let element_objects = objects.clone();
            e.register_double(BUILD_DISPLAY_GEOMETRIES, move |e, a| {
                let initial = vec![e.mem.u32(a[2]), e.mem.u32(a[2] + 4), e.mem.u32(a[2] + 8)];
                seen.borrow_mut()
                    .push(("build", [vec![a[0], a[1], a[2]], initial].concat()));
                let at = e.mem.alloc(4 * numbers.len().max(1) as u32);
                block_seen.set(at);
                for (k, number) in numbers.iter().enumerate() {
                    let object = match *number {
                        0 => 0,
                        n => element_objects[n as usize - 1],
                    };
                    e.mem.set_u32(at + 4 * k as u32, object);
                }
                e.mem.set_u32(a[2], at);
                e.mem.set_u32(a[2] + 4, numbers.len() as u32);
                e.mem.set_u32(a[2] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(PROCESS_GEOMETRIES, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[1] + 4));
                seen.borrow_mut().push(("process", words));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(DESTRUCTOR, move |_, a| {
                seen.borrow_mut().push(("destroy", a.to_vec()));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let frame_seen = Rc::clone(&frame);
            let sizes = Rc::clone(&size_when_freed);
            e.register_double(FREE_ARRAY, move |e, a| {
                sizes.borrow_mut().push(e.mem.u32(frame_seen.get() + 4));
                seen.borrow_mut().push(("free array", a[1..].to_vec()));
                Ret::default()
            });

            let _pinned = e.next_stack_local(0x24);
            args![0x1111u32, 0x2222u32, 0x3333u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_axis_getter_copies_the_words_at_0x60 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    fn object(e: &mut Engine) -> u32 {
        let me = e.mem.alloc(0xa0);
        for word in 0x60 / 4..=0x9c / 4 {
            e.mem.set_u32(me + 4 * word, 0x1000 + word);
        }
        me
    }
    #[test]
    fn the_axis_getter_copies_the_words_at_0x60() {
        Diff::new(entry!(0x00de_48a0, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_axis_getter_copies_the_words_at_0x60(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = object(e);
        let out = e.mem.alloc(0x10);
args![me, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_direction_getter_copies_the_words_at_0x70() {
        Diff::new(entry!(0x00de_48c0, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_direction_getter_copies_the_words_at_0x70(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = object(e);
        let out = e.mem.alloc(0x10);
args![me, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_start_angle_getter_loads_the_float_at_0x90() {
        Diff::new(entry!(0x00de_48e0, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_start_angle_getter_loads_the_float_at_0x90(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x90;


        let me = object(e);
        e.mem.set_f32(me + offset, 2.5);
args![me].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_end_angle_getter_loads_the_float_at_0x94() {
        Diff::new(entry!(0x00de_48f0, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_end_angle_getter_loads_the_float_at_0x94(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x94;


        let me = object(e);
        e.mem.set_f32(me + offset, 2.5);
args![me].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_radius_getter_loads_the_float_at_0x98() {
        Diff::new(entry!(0x00de_4900, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_radius_getter_loads_the_float_at_0x98(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x98;


        let me = object(e);
        e.mem.set_f32(me + offset, 2.5);
args![me].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_centre_getter_copies_the_words_at_0x80() {
        Diff::new(entry!(0x00de_4920, callback_ops::support_101_the_axis_getter_copies_the_words_at_0x60::the_centre_getter_copies_the_words_at_0x80(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = object(e);
        let out = e.mem.alloc(0x10);
args![me, out].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_point_getter_copies_the_words_at_0x60 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    fn object(e: &mut Engine) -> u32 {
        let me = e.mem.alloc(0x90);
        for word in 0x60 / 4..=0x88 / 4 {
            e.mem.set_u32(me + 4 * word, 0x1000 + word);
        }
        me
    }
    #[test]
    fn the_point_getter_copies_the_words_at_0x60() {
        Diff::new(entry!(0x00de_5300, callback_ops::support_101_the_point_getter_copies_the_words_at_0x60::the_point_getter_copies_the_words_at_0x60(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = object(e);
        let out = e.mem.alloc(0x10);
args![me, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_direction_getter_copies_the_words_at_0x70() {
        Diff::new(entry!(0x00de_5320, callback_ops::support_101_the_point_getter_copies_the_words_at_0x60::the_direction_getter_copies_the_words_at_0x70(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = object(e);
        let out = e.mem.alloc(0x10);
args![me, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_scale_getter_loads_the_float_at_0x88() {
        Diff::new(entry!(0x00de_5340, callback_ops::support_101_the_point_getter_copies_the_words_at_0x60::the_scale_getter_loads_the_float_at_0x88(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x88;


        let me = object(e);
        e.mem.set_f32(me + offset, -4.5);
args![me].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_angle_getter_loads_the_float_at_0x84() {
        Diff::new(entry!(0x00de_5350, callback_ops::support_101_the_point_getter_copies_the_words_at_0x60::the_angle_getter_loads_the_float_at_0x84(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset: u32 = 0x84;


        let me = object(e);
        e.mem.set_f32(me + offset, -4.5);
args![me].to_vec()
}).run().assert_same();
    }
}

mod hkppointtopathconstraintdata {
    struct Setup {
        tangent: [f32; 3],
        orientation: i8,
        friction: f32,
        closed: bool,
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGULAR_BILATERAL_JACOBIAN: u32 = 0x00dc_ee80;
    const HEADER_RECORD: u32 = 0x00d6_f2b0;
    const LINEAR_BILATERAL_JACOBIAN: u32 = 0x00dc_f280;
    const LINEAR_FRICTION_JACOBIAN: u32 = 0x00dc_f100;
    const LINEAR_LIMIT_JACOBIAN: u32 = 0x00dc_fa30;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const VECTOR_SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const VECTOR_SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const VECTOR_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SLOT_10: u32 = 0x0900_0510;
    const SLOT_14: u32 = 0x0900_0514;
    const SLOT_18: u32 = 0x0900_0518;
    const SLOT_1C: u32 = 0x0900_051c;
    const SLOT_20: u32 = 0x0900_0520;
    const SLOT_24: u32 = 0x0900_0524;
    const SLOT_28: u32 = 0x0900_0528;
    type Seen = Rc<RefCell<Vec<(u32, Vec<f32>)>>>;
    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }
    fn path_object(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (0x10, SLOT_10),
            (0x14, SLOT_14),
            (0x18, SLOT_18),
            (0x1c, SLOT_1C),
            (0x20, SLOT_20),
            (0x24, SLOT_24),
            (0x28, SLOT_28),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let path = e.mem.alloc(0x40);
        e.mem.set_u32(path, vtable);
        path
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn point_to_path_build_jacobian() {
        Diff::new(entry!(
            0x00de_ea90,
            callback_ops::hkppointtopathconstraintdata::point_to_path_build_jacobian(Ptr, u32, u32)
        ))
        .goes_by_address(&[
            0x00cb_2240,
            0x00c7_f690,
            0x00c7_f640,
            0x00c7_f700,
            0x00dc_f280,
            0x00dc_ee80,
            0x00dc_fa30,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let setup: Setup = Setup {
                tangent: [1.0, 0.0, 0.0],
                orientation: 3,
                friction: 0.75,
                closed: false,
            };
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            e.register(HEADER_RECORD, |_, _| Ret::default());
            e.register(TRANSFORM_SET_MUL, |e, a| {
                store_vec(e, a[0], [11.0, 0.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x10, [0.0, 12.0, 0.0, 0.0]);
                store_vec(e, a[0] + 0x20, [0.0, 0.0, 13.0, 0.0]);
                store_vec(e, a[0] + 0x30, [7.0, 8.0, 9.0, 0.0]);
                Ret::default()
            });
            e.register(VECTOR_SET_TRANSFORMED_INVERSE_POS, |_, _| Ret::default());
            e.register(VECTOR_SET_TRANSFORMED_POS, |e, a| {
                store_vec(e, a[0], [3.0, 3.0, 3.0, 0.0]);
                Ret::default()
            });
            let calls = Rc::new(Cell::new(0));
            let rotated = Rc::clone(&calls);
            let [x, y, z] = setup.tangent;
            e.register_double(VECTOR_SET_ROTATED_DIR, move |e, a| {
                let first = rotated.get() == 0;
                rotated.set(rotated.get() + 1);

                store_vec(
                    e,
                    a[0],
                    if first {
                        [x, y, z, 0.0]
                    } else {
                        [0.0, 0.0, 1.0, 0.0]
                    },
                );
                Ret::default()
            });
            e.register(SLOT_10, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            e.register(SLOT_14, |e, a| {
                store_vec(e, a[2], [0.25, 0.5, 0.75, 0.0]);
                Ret::default()
            });
            e.register(SLOT_18, |_, _| Ret {
                st0: 1.5,
                ..Ret::default()
            });
            e.register(SLOT_1C, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            let slot_20 = Rc::new(Cell::new(0));
            let counter = Rc::clone(&slot_20);
            e.register_double(SLOT_20, move |_, a| {
                counter.set(counter.get() + 1);

                let st0 = if counter.get() == 1 {
                    -2.0
                } else {
                    f64::from(f32::from_bits(a[1])) * 10.0
                };
                Ret {
                    st0,
                    ..Ret::default()
                }
            });
            e.register(SLOT_24, |e, a| {
                store_vec(e, a[2], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            let closed = setup.closed;
            e.register_double(SLOT_28, move |e, a| {
                e.mem.set_u8(a[1], u8::from(closed));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            let seen: Seen = Rc::new(RefCell::new(Vec::new()));
            for (address, words) in [
                (LINEAR_FRICTION_JACOBIAN, 10),
                (LINEAR_BILATERAL_JACOBIAN, 12),
                (ANGULAR_BILATERAL_JACOBIAN, 12),
                (LINEAR_LIMIT_JACOBIAN, 14),
            ] {
                let log = Rc::clone(&seen);
                e.register_double(address, move |e, a| {
                    let block = (0..words).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
                    log.borrow_mut().push((address, block));
                    Ret::default()
                });
            }
            let path = path_object(e);
            let data = data_object(e);
            e.mem.set_u32(data + 0x18, path);
            e.mem.set_f32(data + 0x1c, setup.friction);
            e.mem.set_u8(data + 0x20, setup.orientation as u8);
            let record = e.mem.alloc(0x40);
            e.mem.set_f32(record + 0x38, 0.125);
            let input = e.mem.alloc(0x70);
            e.mem.set_u32(input + 0x38, 0x6000);
            e.mem.set_u32(input + 0x3c, 0x6100);
            e.mem.set_u32(input + 0x64, record);
            let output = e.mem.alloc(0x10);
            args![data, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_walk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn walk() {
        Diff::new(entry!(
            0x00df_2040,
            callback_ops::support_101_walk::walk(i32, i32, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let found: i32 = 3;
            let count: i32 = 5;
            let matrices = e.mem.alloc(0x3c0 * 6);
            let flags = e.mem.alloc(0x40 * 6);
            for word in 0..(0x3c0 * 6 / 4) {
                e.mem.set_f32(matrices + 4 * word, word as f32);
            }
            let log: CallLog = Rc::default();
            let seen = log.clone();
            e.register_double(0x00df_0870, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..48 {
                    words.push(e.mem.u32(a[3] + 4 * word));
                }
                words.push(e.mem.u32(a[4]));
                seen.borrow_mut().push(words);
                Ret::default()
            });
            args![found, count, flags, matrices].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_102_appending_a_point_fills_the_three_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const RANDOM_SCALE: u32 = 0x0102_29b8;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TINY: u32 = 0x010c_9300;
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn search(e: &mut Engine, count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        let difference = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x60, first);
        e.mem.set_u32(this + 0x64, second);
        e.mem.set_u32(this + 0x68, difference);
        e.mem.set_u32(this + 0x6c, count);
        e.mem.set_f32(this + 0x50, 0.1);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }
    const SUPPORT_OF_DIFFERENCE: u32 = 0x00df_9b50;
    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    #[test]
    fn appending_a_point_fills_the_three_arrays() {
        Diff::new(entry!(0x00df_9c40, callback_ops::support_102_appending_a_point_fills_the_three_arrays::appending_a_point_fills_the_three_arrays(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 1);
        let vecs = e.mem.alloc(0x30);
        store_vec(e, vecs, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, vecs + 0x10, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, vecs + 0x20, [9.0, 10.0, 11.0, 12.0]);
args![this, vecs].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_better_of_two_directions_is_kept() {
        Diff::new(entry!(0x00df_9ef0, callback_ops::support_102_appending_a_point_fills_the_three_arrays::the_better_of_two_directions_is_kept(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00df_9b50]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 0);

        e.register_double(SUPPORT_OF_DIFFERENCE, |e, a| {
            let direction = load_vec(e, a[1]);
            store_vec(e, a[2], direction);
            Ret::default()
        });
        let reference = e.mem.alloc(16);
        store_vec(e, reference, [0.0; 4]);
        let direction = e.mem.alloc(16);
        store_vec(e, direction, [0.0, 0.0, 2.0, 0.0]);
        let record = e.mem.alloc(0x40);
        let best = e.mem.alloc(4);
args![this, direction, reference, record, best].to_vec()
}).run().assert_same();
    }
}

mod hkptyremarksinfoclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn wheel_allocator(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let block_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            block_log.borrow_mut().push(vec![8, a[1], a[2]]);
            Ret::default()
        });
        let array_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
            array_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0012;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn hkp_tyremarks_wheel_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_c2c0, callback_ops::hkptyremarksinfoclass::hkp_tyremarks_wheel_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let capacity: u32 = 0x4000_0003;
let flags: u32 = 0xffff_fffe;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = wheel_allocator(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x1234);
        e.mem.set_u32(this + 0x10, 0x5000);
        e.mem.set_u32(this + 0x14, 7);
        e.mem.set_u32(this + 0x18, capacity);
args![this, flags].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppdefaultassembler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    const GENERATOR_RESIZE: u32 = 0x00e0_6490;
    const VALIDATE_JUMP_COMMANDS: u32 = 0x00e0_6480;
    fn make_assembler(e: &mut Engine, capacity: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x80);
        let generator = make_generator(e, capacity);
        e.mem.set_u32(this + 0x10, generator);
        (this, generator)
    }
    fn make_generator(e: &mut Engine, capacity: u32) -> u32 {
        let generator = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(capacity);
        e.mem.set_u32(generator + 8, capacity);
        e.mem.set_u32(generator + 0x10, buffer);
        generator
    }
    const FACTOR_HALF: u32 = 0x0101_1588;
    const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;
    const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;
    const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;
    const SCALE_FACTOR: u32 = 0x0106_b9e8;
    const SCALE_INFO_FACTOR: u32 = 0x0108_e058;
    const SCALE_INFO_FLOOR: u32 = 0x0101_2060;
    const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;
    const SPLIT_LANE_FILL: u32 = 0x0101_1d78;
    const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;
    const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;
    fn map_split_constants(e: &mut Engine) {
        map_f64(e, SPLIT_THRESHOLD, f64::from(0.1f32));
        map_f64(e, SPLIT_THRESHOLD_NEGATIVE, f64::from(-0.1f32));
        map_f32(e, SPLIT_LANE_FILL, 0.0);
        map_f64(e, FACTOR_HALF, 0.5);
        map_f64(e, FACTOR_PAIR_TWO, f64::from_bits(0x3ff6_a09e_6000_0000));
        map_f64(e, FACTOR_THREE_OUTER, f64::from_bits(0x3fd5_5555_6000_0000));
        map_f64(e, FACTOR_THREE_INNER, f64::from_bits(0x3ffb_b67a_e000_0000));
        map_f64(e, SCALE_FACTOR, f64::from(0.9f32));
        map_f64(e, SCALE_INFO_FLOOR, 0.0);
        map_f64(e, SCALE_INFO_NUMERATOR, 255.0);
        map_f64(e, SCALE_INFO_FACTOR, 65536.0);
    }
    fn map_f32(e: &mut Engine, addr: u32, value: f32) {
        e.map(addr, 4);
        e.mem.set_f32(addr, value);
    }
    fn map_f64(e: &mut Engine, addr: u32, value: f64) {
        e.map(addr, 8);
        e.mem.set_f64(addr, value);
    }
    #[test]
    fn carried_offset() {
        Diff::new(entry!(
            0x00e0_6b50,
            callback_ops::hkpmoppdefaultassembler::carried_offset(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let base: u32 = 0x10;
            let carried: u32 = 0;
            let own: u32 = 4;
            let other: u32 = 0;
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let this = e.mem.alloc(0x10);
            let first = e.mem.alloc(0x40);
            let second = e.mem.alloc(0x40);
            let third = e.mem.alloc(0x40);
            e.mem.set_u32(first + 0x24, base);
            e.mem.set_u32(second + 0x34, carried);
            e.mem.set_u32(second + 0x38, other);
            e.mem.set_u32(third + 0x38, own);
            args![this, first, second, third].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_default_assembler_add_jump() {
        Diff::new(entry!(
            0x00e0_6ed0,
            callback_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_jump(Ptr, i32)
        ))
        .goes_by_address(&[0x00e0_67b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let target: i32 = -6;
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let (this, _generator) = make_assembler(e, 0x40);
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_default_assembler_get_split_code() {
        Diff::new(entry!(0x00e0_6f20, callback_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_get_split_code(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let x: f32 = 1.0;
let y: f32 = 1.0;
let z: f32 = 1.0;


        e.register(GENERATOR_RESIZE, |_, _| Ret::default());
        e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());


        map_split_constants(e);
        let vector = e.mem.alloc(0x10);
        e.mem.set_f32(vector, x);
        e.mem.set_f32(vector + 4, y);
        e.mem.set_f32(vector + 8, z);
        let this = e.mem.alloc(0x10);
args![this, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn split_command() {
        Diff::new(entry!(
            0x00e0_7680,
            callback_ops::hkpmoppdefaultassembler::split_command(Ptr, i32, i32, i32, i32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let used: u32 = 0x20;
            let values: [i32; 5] = [4, 7, 2, 0x08, 0x10];
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let (this, generator) = make_assembler(e, 0x100);
            e.mem.set_u32(generator + 0xc, used);
            let [first, second, third, fourth, fifth] = values;
            args![this, first, second, third, fourth, fifth].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::callback_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_heap(e: &mut Engine) -> HeapLog {
        let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocations.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0008, move |e, a| {
            frees.borrow_mut().push((8, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        let array_allocations = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            let bytes = e.mem.u32(a[1]);
            array_allocations.borrow_mut().push((0x0c, bytes, 0));
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let storage_frees = Rc::clone(&log);
        e.register_double(0x0900_0010, move |e, a| {
            storage_frees.borrow_mut().push((0x10, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE, array_reserve_double);
        e.register(ARRAY_GROW, array_grow_double);
        log
    }
    fn pool_with_blocks(e: &mut Engine, maker: u32, blocks: u32) -> u32 {
        let pool = e.mem.alloc(0x14);
        for _ in 0..blocks {
            e.call(maker, &args![pool]);
        }
        pool
    }
    type HeapLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = if capacity < 2 { 4 } else { capacity * 2 };
        array_reserve_double(e, &[a[0], array, wanted, element])
    }
    fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, wanted, element) = (a[1], a[2], a[3]);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let capacity = e.mem.u32(array + 8);
        let storage = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(storage + byte, value);
        }
        if (capacity as i32) >= 0 {
            e.mem.free(old);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    }
    #[test]
    fn releases_the_blocks_of_a_0xa08_pool() {
        Diff::new(entry!(
            0x00e2_34e0,
            callback_ops::hkgpmesh::releases_the_blocks_of_a_0xa08_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3530;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn makes_a_block_of_0x50_byte_elements() {
        Diff::new(entry!(0x00e2_3530, callback_ops::hkgpmesh::makes_a_block_of_0x50_byte_elements(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_heap(e);
        let pool = e.mem.alloc(0x14);
args![pool].to_vec()
}).run().assert_same();
    }

    #[test]
    fn makes_a_block_of_0x14_byte_elements() {
        Diff::new(entry!(0x00e2_3670, callback_ops::hkgpmesh::makes_a_block_of_0x14_byte_elements(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_heap(e);
        let pool = e.mem.alloc(0x14);
args![pool].to_vec()
}).run().assert_same();
    }

    #[test]
    fn makes_a_block_of_0x24_byte_elements() {
        Diff::new(entry!(0x00e2_3710, callback_ops::hkgpmesh::makes_a_block_of_0x24_byte_elements(Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install_heap(e);
        let pool = e.mem.alloc(0x14);
args![pool].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroys_a_0xa08_pool() {
        Diff::new(entry!(
            0x00e2_3860,
            callback_ops::hkgpmesh::destroys_a_0xa08_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3530;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_blocks_of_a_0x288_pool() {
        Diff::new(entry!(
            0x00e2_39c0,
            callback_ops::hkgpmesh::releases_the_blocks_of_a_0x288_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3670;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_blocks_of_a_0x488_pool() {
        Diff::new(entry!(
            0x00e2_3a10,
            callback_ops::hkgpmesh::releases_the_blocks_of_a_0x488_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3710;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x388_pool() {
        Diff::new(entry!(
            0x00e2_3c70,
            callback_ops::hkgpmesh::destroys_a_0x388_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_35d0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x288_pool() {
        Diff::new(entry!(
            0x00e2_3cf0,
            callback_ops::hkgpmesh::destroys_a_0x288_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3670;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x488_pool() {
        Diff::new(entry!(
            0x00e2_3d70,
            callback_ops::hkgpmesh::destroys_a_0x488_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let maker: u32 = 0x00e2_3710;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2);
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_face_plane_is_the_unit_normal_and_its_distance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const MAX_FLOAT: u32 = 0x0104_da48;
    const MIN_FLOAT: u32 = 0x0104_e148;
    const NEG_TINY: u32 = 0x010e_b190;
    const NINE_TENTHS: u32 = 0x0106_b9e8;
    const SHRINK: u32 = 0x0106_d508;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const SMALL_STEP: u32 = 0x0101_7d00;
    const THREE: u32 = 0x0101_7718;
    type Vec4 = [f32; 4];
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn face_on(e: &mut Engine, vertices: [Vec4; 3]) -> u32 {
        let face = e.mem.alloc(0x50);
        for (k, v) in vertices.into_iter().enumerate() {
            let at = vector_at(e, v);
            e.mem.set_u32(face + 0x10 + 0x10 * k as u32, at);
        }
        face
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        address
    }
    fn ring(e: &mut Engine, states: [u32; 3]) -> (u32, [u32; 3], [u32; 3]) {
        let face = e.mem.alloc(0x50);
        let mut records = [0; 3];
        let mut neighbours = [0; 3];
        for k in 0..3 {
            let neighbour = e.mem.alloc(0x50);
            e.mem.set_u32(neighbour + 0x44, states[k]);
            let target = e.mem.alloc(0x40);
            let record = e.mem.alloc(0x10);
            e.mem.set_u32(record, target);
            e.mem.set_u32(record + 0xc, neighbour);
            e.mem.set_u32(face + 0x18 + 0x10 * k as u32, record);
            records[k] = record;
            neighbours[k] = neighbour;
        }
        (face, records, neighbours)
    }
    #[test]
    fn face_plane_is_the_unit_normal_and_its_distance() {
        Diff::new(entry!(0x00e2_cfe0, callback_ops::support_113_face_plane_is_the_unit_normal_and_its_distance::face_plane_is_the_unit_normal_and_its_distance(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.set_global(NEG_TINY, -1e-10f32 as f64);
        e.set_global(NINE_TENTHS, 0.9f32 as f64);
        e.set_global(SHRINK, 0.99f32 as f64);
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(SMALL_STEP, 0.001f32);

        let face = face_on(
            e,
            [
                [1.0, 0.0, 5.0, 0.0],
                [0.0, 0.0, 3.0, 0.0],
                [0.0, 1.0, 3.0, 0.0],
            ],
        );
args![face].to_vec()
}).run().assert_same();
    }

    #[test]
    fn walk_links_neighbours_that_are_in_state_two() {
        Diff::new(entry!(0x00e2_d0d0, callback_ops::support_113_face_plane_is_the_unit_normal_and_its_distance::walk_links_neighbours_that_are_in_state_two(Ptr, Ptr, u32, Ptr, Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
        e.set_global(MIN_FLOAT, f32::from_bits(0xff7f_ffee));
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.set_global(NEG_TINY, -1e-10f32 as f64);
        e.set_global(NINE_TENTHS, 0.9f32 as f64);
        e.set_global(SHRINK, 0.99f32 as f64);
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(SMALL_STEP, 0.001f32);

        let this = e.mem.alloc(0x1000);
        let (face, _records, _) = ring(e, [2, 5, 2]);
        let counter = e.mem.alloc(8);
args![this, face, 7u32, counter, counter + 4].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppearlyexitobbvirtualmachine {
    const IDENTITY: [[f32; 4]; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{callback_ops, HAVOK};
    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *lane);
        }
    }
    #[test]
    fn generate() {
        Diff::new(entry!(
            0x00e6_45b0,
            callback_ops::hkpmoppearlyexitobbvirtualmachine::generate(Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let half: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let rows: [[f32; 4]; 3] = IDENTITY;
            let translation: [f32; 4] = [10.0, 20.0, 30.0, 0.0];
            let radius: f32 = 0.5;
            let scale: f32 = 16384.0;
            let origin: [f32; 3] = [1.0, 2.0, 3.0];
            let this = e.mem.alloc(0x80);
            let object = e.mem.alloc(0x40);
            e.mem.set_f32(object + 0x1c, scale);
            for (i, lane) in origin.iter().enumerate() {
                e.mem.set_f32(object + 0x10 + 4 * i as u32, *lane);
            }
            e.mem.set_u32(this + 0x44, object);
            let half_at = e.mem.alloc(0x10);
            put(e, half_at, half);
            let transform = e.mem.alloc(0x40);
            for (i, row) in rows.iter().enumerate() {
                put(e, transform + 0x10 * i as u32, *row);
            }
            put(e, transform + 0x30, translation);
            let radius_at = e.mem.alloc(4);
            e.mem.set_f32(radius_at, radius);
            let query = e.mem.alloc(0x48);
            for i in 0..18 {
                e.mem.set_u32(query + 4 * i, 0xdead_beef);
            }
            args![this, half_at, transform, radius_at, query].to_vec()
        })
        .run()
        .assert_same();
    }
}
