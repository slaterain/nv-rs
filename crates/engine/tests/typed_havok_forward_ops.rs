//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::rc::Rc;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const VCALL_THIS: u32 = 0x7777_0000;
    fn reference_setup(e: &mut Engine, log: &CallLog, decrement: u32) -> (u32, u32, u32) {
        recorder(e, log, INTERLOCKED_INCREMENT, 1);
        recorder(e, log, INTERLOCKED_DECREMENT, decrement);
        recorder(e, log, 0x0900_0004, 0);
        let item = e.mem.alloc(0x10);
        let old = object_with_vtable(e, &[(4, 0x0900_0004)]);
        let new = object_with_vtable(e, &[(4, 0x0900_0004)]);
        (item, old, new)
    }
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
    const HEAP_FREE: u32 = 0x00aa_10f0;
    const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    #[test]
    fn item_pointer_setters_swap_the_reference_and_drop_the_callers_extra_one_2() {
        Diff::new(entry!(0x00c7_5e20, forward_ops::bhkragdollcontroller::item_pointer_setters_swap_the_reference_and_drop_the_callers_extra_one_2(u32, Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (item, old, new) = reference_setup(e, &log, 0);
            e.mem.set_u32(item + 8, old);
args![VCALL_THIS, item, 0x42u32, new].to_vec()
}).run().assert_same();
    }

    #[test]
    fn ni_t_map_pose_array_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_a570, forward_ops::bhkragdollcontroller::ni_t_map_pose_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [MAP_REMOVE_ALL, HEAP_FREE, MEMORY_DEALLOCATE, 0x0900_00f0] {
            recorder(e, &log, address, 0);
        }
        e.mem.set_u32(0x010c_4dc0, 0x0900_00f0);
        e.mem.set_u32(0x010c_4cec, 0x0900_00f0);

            log.borrow_mut().clear();
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn ni_t_map_ragdoll_share_data_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_a590, forward_ops::bhkragdollcontroller::ni_t_map_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [MAP_REMOVE_ALL, HEAP_FREE, MEMORY_DEALLOCATE, 0x0900_00f0] {
            recorder(e, &log, address, 0);
        }
        e.mem.set_u32(0x010c_4dc0, 0x0900_00f0);
        e.mem.set_u32(0x010c_4cec, 0x0900_00f0);

            log.borrow_mut().clear();
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn ni_t_map_ni_av_object_short_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_a5b0, forward_ops::bhkragdollcontroller::ni_t_map_ni_av_object_short_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [MAP_REMOVE_ALL, HEAP_FREE, MEMORY_DEALLOCATE, 0x0900_00f0] {
            recorder(e, &log, address, 0);
        }
        e.mem.set_u32(0x010c_4dc0, 0x0900_00f0);
        e.mem.set_u32(0x010c_4cec, 0x0900_00f0);

            log.borrow_mut().clear();
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bs_simple_array_bone_transf_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_a690, forward_ops::bhkragdollcontroller::bs_simple_array_bone_transf_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [MAP_REMOVE_ALL, HEAP_FREE, MEMORY_DEALLOCATE, 0x0900_00f0] {
            recorder(e, &log, address, 0);
        }
        e.mem.set_u32(0x010c_4dc0, 0x0900_00f0);
        e.mem.set_u32(0x010c_4cec, 0x0900_00f0);

            log.borrow_mut().clear();
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_a6e0, forward_ops::bhkragdollcontroller::bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        for address in [MAP_REMOVE_ALL, HEAP_FREE, MEMORY_DEALLOCATE, 0x0900_00f0] {
            recorder(e, &log, address, 0);
        }
        e.mem.set_u32(0x010c_4dc0, 0x0900_00f0);
        e.mem.set_u32(0x010c_4cec, 0x0900_00f0);

            log.borrow_mut().clear();
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }
}

mod support_90_listeners_are_notified_inside_the_section_1 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    const SLOT_4_DOUBLE: u32 = 0x0900_0041;
    const SLOT_8_DOUBLE: u32 = 0x0900_0081;
    #[test]
    fn listeners_are_notified_inside_the_section_1() {
        Diff::new(entry!(0x00c9_83e0, forward_ops::support_90_listeners_are_notified_inside_the_section_1::listeners_are_notified_inside_the_section_1(Ptr, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let count: u32 = 3;

        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_4_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot4", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_8_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot8", a.to_vec()));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, SLOT_4_DOUBLE);
        e.mem.set_u32(vtable + 8, SLOT_8_DOUBLE);
        let listeners: Vec<u32> = (0..3)
            .map(|_| {
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener, vtable);
                listener
            })
            .collect();
        let data = e.mem.alloc(0x10);
        for (i, listener) in listeners.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *listener);
        }
        let list = e.mem.alloc(0x20);
        e.mem.set_u32(list + 8, data);
        e.mem.set_u32(list + 0xc, count);
        e.mem.set_u32(list + 0x14, 0x0222_2000);
        let ( _log, list, _listeners) = (log, list, listeners);
args![list, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn listeners_are_notified_inside_the_section_2() {
        Diff::new(entry!(0x00c9_8440, forward_ops::support_90_listeners_are_notified_inside_the_section_1::listeners_are_notified_inside_the_section_2(Ptr, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let count: u32 = 3;

        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_4_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot4", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(SLOT_8_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("slot8", a.to_vec()));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, SLOT_4_DOUBLE);
        e.mem.set_u32(vtable + 8, SLOT_8_DOUBLE);
        let listeners: Vec<u32> = (0..3)
            .map(|_| {
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener, vtable);
                listener
            })
            .collect();
        let data = e.mem.alloc(0x10);
        for (i, listener) in listeners.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *listener);
        }
        let list = e.mem.alloc(0x20);
        e.mem.set_u32(list + 8, data);
        e.mem.set_u32(list + 0xc, count);
        e.mem.set_u32(list + 0x14, 0x0222_2000);
        let ( _log, list, _listeners) = (log, list, listeners);
args![list, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }
}

mod hkdebugdisplay {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops::layouts::HkDebugDisplay;
    use engine_typed::havok::{forward_ops, HAVOK};
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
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
    const SLOTS: u32 = 0x4a00_0000;
    #[test]
    fn camera_quiets_signalling_nans() {
        Diff::new(entry!(
            0x00c9_8590,
            forward_ops::hkdebugdisplay::update_camera(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .setup(|e, _| {
            let (this, _, _) = display_with(e, 2);
            vec![this, 10, 11, 12, 0x7f80_0001, 0x3f80_0000, 0xff80_0002, 13]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn hk_debug_display_update_geometry() {
        Diff::new(entry!(
            0x00c9_84f0,
            forward_ops::hkdebugdisplay::hk_debug_display_update_geometry(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 4, 5, 6].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_remove_geometry() {
        Diff::new(entry!(
            0x00c9_8540,
            forward_ops::hkdebugdisplay::hk_debug_display_remove_geometry(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 7, 8, 9].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_update_behavior() {
        Diff::new(entry!(
            0x00c9_8600,
            forward_ops::hkdebugdisplay::hk_debug_display_update_behavior(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4, 5, 6, 7, 8].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_point() {
        Diff::new(entry!(
            0x00c9_8670,
            forward_ops::hkdebugdisplay::hk_debug_display_display_point(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_line() {
        Diff::new(entry!(
            0x00c9_86c0,
            forward_ops::hkdebugdisplay::hk_debug_display_display_line(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4, 5].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_triangle() {
        Diff::new(entry!(
            0x00c9_8720,
            forward_ops::hkdebugdisplay::hk_debug_display_display_triangle(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4, 5, 6].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_text() {
        Diff::new(entry!(
            0x00c9_90b0,
            forward_ops::hkdebugdisplay::hk_debug_display_display_text(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_3d_text() {
        Diff::new(entry!(
            0x00c9_9100,
            forward_ops::hkdebugdisplay::hk_debug_display_display_3d_text(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4, 5].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_geometry_with_tag() {
        Diff::new(entry!(
            0x00c9_9160,
            forward_ops::hkdebugdisplay::hk_debug_display_display_geometry_with_tag(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4, 5].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_debug_display_display_geometry() {
        Diff::new(entry!(
            0x00c9_91c0,
            forward_ops::hkdebugdisplay::hk_debug_display_display_geometry(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let (this, _lock, _handlers) = display_with(e, 2);
            args![this, 1, 2, 3, 4].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpentity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};

    #[test]
    fn constraint_count_and_lookup_span_masters_then_slaves_2() {
        Diff::new(entry!(0x00c9_c390, forward_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves_2(Ptr, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let index = 2i32;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let entity = e.mem.alloc(0x220);
        let masters = e.mem.alloc(0x100);
        e.mem.set_u32(masters, 0x1000);
        e.mem.set_u32(masters + 0x30, 0x2000);
        let slaves = e.mem.alloc(0x10);
        e.mem.set_u32(slaves, 0x3000);
        e.mem.set_u32(slaves + 4, 0x4000);
        e.mem.set_u32(entity + 0xac, masters);
        e.mem.set_u16(entity + 0xb0, 2);
        e.mem.set_u32(entity + 0xb4, slaves);
        e.mem.set_u32(entity + 0xb8, 2);


args![entity, index].to_vec()
}).run().assert_same();
    }

    #[test]
    fn constraint_count_and_lookup_span_masters_then_slaves_3() {
        Diff::new(entry!(0x00c9_c3c0, forward_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves_3(Ptr, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let index = 2i32;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let entity = e.mem.alloc(0x220);
        let masters = e.mem.alloc(0x100);
        e.mem.set_u32(masters, 0x1000);
        e.mem.set_u32(masters + 0x30, 0x2000);
        let slaves = e.mem.alloc(0x10);
        e.mem.set_u32(slaves, 0x3000);
        e.mem.set_u32(slaves + 4, 0x4000);
        e.mem.set_u32(entity + 0xac, masters);
        e.mem.set_u16(entity + 0xb0, 2);
        e.mem.set_u32(entity + 0xb4, slaves);
        e.mem.set_u32(entity + 0xb8, 2);


args![entity, index].to_vec()
}).run().assert_same();
    }
}

mod hkostream {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NULL_TEXT: u32 = 0x010c_9308;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const ALLOCATE_SLOT: u32 = 0x0900_0031;
    const FREE_ARRAY_SLOT: u32 = 0x0900_0033;
    const FREE_BLOCK_SLOT: u32 = 0x0900_0032;
    type Log = Rc<RefCell<Vec<String>>>;
    const WRITE_SLOT: u32 = 0x0900_0030;
    fn install_snprintf(e: &mut Engine, log: &Log) {
        let seen = Rc::clone(log);
        e.register_double(SNPRINTF, move |e, a| {
            let words: Vec<String> = a[3..].iter().map(|w| format!("{w:x}")).collect();
            seen.borrow_mut()
                .push(format!("snprintf:{:x}:{:x}", a[1], a[2]));
            let text = format!("[{}]", words.join(","));
            e.mem.set_cstr(a[0], text.as_bytes());
            Ret::default()
        });
    }
    #[test]
    fn shl_of_64_bit_numbers_passes_both_words_1() {
        Diff::new(entry!(0x00cc_0370, forward_ops::hkostream::shl_of_64_bit_numbers_passes_both_words_1(Ptr, u64) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0126_8000, 0x1000);
        e.map(0x010c_9000, 0x1000);
        e.mem.set_cstr(NULL_TEXT, b"(null)");
        let log: Log = Rc::new(RefCell::new(Vec::new()));

        let seen = Rc::clone(&log);
        e.register_double(WRITE_SLOT, move |e, a| {
            let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
            seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);

        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);

        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let ( log, this, _) = (log, this, writer);
            install_snprintf(e, &log);
args![this, 0x1122_3344_5566_7788u64].to_vec()
}).goes_by_address(&[0x00cc_0080]).run().assert_same();
    }

    #[test]
    fn shl_of_64_bit_numbers_passes_both_words_2() {
        Diff::new(entry!(0x00cc_03c0, forward_ops::hkostream::shl_of_64_bit_numbers_passes_both_words_2(Ptr, u64) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0126_8000, 0x1000);
        e.map(0x010c_9000, 0x1000);
        e.mem.set_cstr(NULL_TEXT, b"(null)");
        let log: Log = Rc::new(RefCell::new(Vec::new()));

        let seen = Rc::clone(&log);
        e.register_double(WRITE_SLOT, move |e, a| {
            let text = String::from_utf8_lossy(&e.mem.bytes(a[1], a[2])).into_owned();
            seen.borrow_mut().push(format!("write:{}:{}", a[2], text));
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, WRITE_SLOT);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);

        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);

        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY_SLOT, move |_, a| {
            seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let ( log, this, _) = (log, this, writer);
            install_snprintf(e, &log);
args![this, 0x1122_3344_5566_7788u64].to_vec()
}).goes_by_address(&[0x00cc_0080]).run().assert_same();
    }
}

mod support_90_a_missing_modifier_is_made_and_filled_on_either_side_2 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_MODIFIER: u32 = 0x00d2_7960;
    const FIND_MODIFIER: u32 = 0x00d2_77c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const ONE: u32 = 0x0101_2068;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ALLOCATE_DOUBLE: u32 = 0x0900_0021;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    const NOTIFY_SLOT_DOUBLE: u32 = 0x0900_0061;
    const OWNER_SLOT_DOUBLE: u32 = 0x0900_0041;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        first: u32,
        second: u32,
        owner: u32,
        stream: u32,
        block: u32,
    }
    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, word);
        }
        at
    }

    #[test]
    fn a_missing_modifier_is_made_and_filled_on_either_side_2() {
        Diff::new(entry!(0x00cd_fac0, forward_ops::support_90_a_missing_modifier_is_made_and_filled_on_either_side_2::a_missing_modifier_is_made_and_filled_on_either_side_2(u32, u32, u32, u32, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let owner_answer: bool = false;
let found: u32 =  0;


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x14, 7);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x40, OWNER_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x18, NOTIFY_SLOT_DOUBLE);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(first, vtable);
        e.mem.set_u32(second, vtable);
        let sink = Rc::clone(&log);
        let answer = if owner_answer { owner } else { 0 };
        e.register_double(OWNER_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("owner", a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(NOTIFY_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("notify", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FIND_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("find", a.to_vec()));
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        let sink = Rc::clone(&log);
        e.register_double(ADD_MODIFIER, move |_, a| {
            sink.borrow_mut().push(("add", a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x40);
        let allocator_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator_vtable + 4, ALLOCATE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, allocator_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_DOUBLE, move |_, a| {
            sink.borrow_mut().push(("allocate", a.to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0xf0);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        e.mem.set_u32(ONE, 0x3f80_0000);
        let r = Rig{log,
            first,
            second,
            owner,
            stream,
            block,
        };
            let (a, b) = (
                vector(e, [1, 2, 3, 4]),
                vector(e, [5, 6, 7, 8]),
            );
args![r.first, 7u32, 0u32, r.second, a, b].to_vec()
}).run().assert_same();
    }
}

mod support_91_releasing_marks_clears_the_owner_at_zero_1 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CRITICAL_SECTION: u32 = 0x0126_8794;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const THREAD_TOKEN: u32 = 0x00d8_7a40;
    const SECTION: u32 = 0x0222_2000;
    fn set(e: &mut Engine, marker: u32, owner: u32, count: u16, marks: u16) {
        e.mem.set_u32(marker, owner);
        e.mem.set_u16(marker + 4, count);
        e.mem.set_u16(marker + 6, marks);
    }
    #[test]
    fn releasing_marks_clears_the_owner_at_zero_1() {
        Diff::new(entry!(0x00cf_6c60, forward_ops::support_91_releasing_marks_clears_the_owner_at_zero_1::releasing_marks_clears_the_owner_at_zero_1(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(CRITICAL_SECTION, SECTION);
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a[0]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a[0]));
            Ret::default()
        });
        e.register_double(THREAD_TOKEN, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        let marker = e.mem.alloc(0x10);
        let ( _log, marker) = (log, marker);
            set(e, marker, 0x77, 2, 0b101);
args![marker].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releasing_marks_clears_the_owner_at_zero_2() {
        Diff::new(entry!(0x00cf_6cb0, forward_ops::support_91_releasing_marks_clears_the_owner_at_zero_1::releasing_marks_clears_the_owner_at_zero_2(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(CRITICAL_SECTION, SECTION);
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a[0]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a[0]));
            Ret::default()
        });
        e.register_double(THREAD_TOKEN, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        let marker = e.mem.alloc(0x10);
        let ( _log, marker) = (log, marker);
            set(e, marker, 0x77, 2, 0b101);
args![marker].to_vec()
}).run().assert_same();
    }
}

mod hksocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn socket_with_adapter(e: &mut Engine, answers: &'static [i32]) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x14u32, 0x18] {
            let log = Rc::clone(&calls);
            let mut next = 0;
            e.register_double(0x0c00_0000 + slot, move |_, a| {
                log.borrow_mut().push((a[1], a[2]));
                let n = answers.get(next).copied().unwrap_or(0);
                next += 1;
                Ret {
                    eax: n as u32,
                    ..Ret::default()
                }
            });
        }
        e.register_double(0x0c00_000c, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        for slot in [0xcu32, 0x14, 0x18] {
            e.mem.set_u32(vtable + slot, 0x0c00_0000 + slot);
        }
        let socket = e.mem.alloc(0x40);
        e.mem.set_u32(socket, vtable);
        let adapter = e.mem.alloc(0x10);
        e.mem.set_u32(adapter + 8, socket);
        (adapter, calls)
    }
    type Calls = crate::Observations<(u32, u32)>;
    #[test]
    fn hk_socket_reader_adapter_is_ok() {
        Diff::new(entry!(0x00d2_b790, forward_ops::hksocket::hk_socket_reader_adapter_is_ok(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let (adapter, _) = socket_with_adapter(e, &[]);
            let out = e.mem.alloc(4);
args![adapter, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_socket_writer_adapter_is_ok() {
        Diff::new(entry!(0x00d2_b800, forward_ops::hksocket::hk_socket_writer_adapter_is_ok(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


            let (adapter, _) = socket_with_adapter(e, &[]);
            let out = e.mem.alloc(4);
args![adapter, out].to_vec()
}).run().assert_same();
    }
}

mod hkpbvtreestreamagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_UPDATE_FILTER: u32 = 0x00da_48e0;
    const POINTED: u32 = 0x0910_0000;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn agent(e: &mut Engine, log: &Log) -> u32 {
        let this = logging_object(e, log, AGENT);
        e.mem.set_u32(this + 8, 0x88);
        e.mem.set_u32(this + 0xc, 0x99);
        this
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    const AGENT: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hkp_bv_tree_stream_agent_update_shape_collection_filter() {
        Diff::new(entry!(0x00d2_de20, forward_ops::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        let this = agent(e, &log);
        for word in 0..8 {
            e.mem.set_u32(this + 0x10 + 4 * word, 0xdead_0000 + word);
        }
        let pointed = logging_object(e, &log, POINTED);
        log_double(e, &log, POINTED + 0x10, 0x4242);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, pointed);
        let seen: Words = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        e.register_double(STREAM_UPDATE_FILTER, move |e, a| {
            let mut all = a.to_vec();
            all.extend(words(e, a[1], 7));
            copy.borrow_mut().push(all);
            Ret::default()
        });

args![this,0x11, holder, 0x33, 0x44].to_vec()
}).goes_by_address(&[0x00da_48e0]).run().assert_same();
    }
}

mod hkpconvexlistagent3 {
    const PREDICATE_SLOT_0C: u32 = 0x00d4_17b0;
    const PREDICATE_SLOT_10: u32 = 0x00d4_17f0;
    const PREDICATE_SLOT_14: u32 = 0x00d4_1830;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    fn answering(e: &mut Engine, address: u32) {
        e.register(address, |_, _| Ret {
            eax: 0x99,
            ..Ret::default()
        });
    }
    fn entry_with(e: &mut Engine, flags: u8) -> u32 {
        let entry = e.mem.alloc(0x40);
        e.mem.set_u8(entry + 0xb, flags);
        entry
    }
    #[test]
    fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_1() {
        Diff::new(entry!(0x00d3_2be0, forward_ops::hkpconvexlistagent3::the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_1(u32, Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let target = PREDICATE_SLOT_0C;


        let cleaned = entry_with(e, 0x20);
        let _live = entry_with(e, 0);

            answering(e, target);

args![1u32, cleaned, 3u32].to_vec()
}).goes_by_address(&[0x00d4_17b0]).run().assert_same();
    }

    #[test]
    fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_2() {
        Diff::new(entry!(0x00d3_2c00, forward_ops::hkpconvexlistagent3::the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_2(u32, Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let target = PREDICATE_SLOT_10;


        let cleaned = entry_with(e, 0x20);
        let _live = entry_with(e, 0);

            answering(e, target);

args![1u32, cleaned, 3u32].to_vec()
}).goes_by_address(&[0x00d4_17f0]).run().assert_same();
    }

    #[test]
    fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_3() {
        Diff::new(entry!(0x00d3_2c20, forward_ops::hkpconvexlistagent3::the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_3(u32, Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let target = PREDICATE_SLOT_14;


        let cleaned = entry_with(e, 0x20);
        let _live = entry_with(e, 0);

            answering(e, target);

args![1u32, cleaned, 3u32].to_vec()
}).goes_by_address(&[0x00d4_1830]).run().assert_same();
    }
}

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GSK_COMMIT_POTENTIAL: u32 = 0x00da_cb60;
    const GSK_CREATE_ZOMBIE: u32 = 0x00da_cba0;
    const GSK_INVALIDATE_TIM: u32 = 0x00da_beb0;
    const GSK_REMOVE_POINT: u32 = 0x00da_cb20;
    const GSK_WARP_TIME: u32 = 0x00da_bed0;
    const MACHINE_CALC_STATISTICS: u32 = 0x00d9_7250;
    const MACHINE_INVALIDATE_TIM: u32 = 0x00da_3510;
    const MACHINE_WARP_TIME: u32 = 0x00da_35f0;
    const SIGNALLING: u32 = 0x7f80_0001;
    fn agent_with_flag(e: &mut Engine, gsk: bool) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u8(this + 0x84, u8::from(gsk));
        this
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn record_calls(e: &mut Engine, log: &CallLog, addrs: &[u32]) {
        for &addr in addrs {
            double(e, log, addr, |_, _| Ret::default());
        }
    }
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    fn double(
        e: &mut Engine,
        log: &CallLog,
        addr: u32,
        mut behave: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |e, a| {
            sink.borrow_mut().push((addr, a.to_vec()));
            behave(e, a)
        });
    }
    const CAST_FORWARD: u32 = 0x00d4_3b90;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const ITERATIVE_LINEAR_CAST: u32 = 0x00da_f8e0;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn monitor_rig(e: &mut Engine) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| returns(stream));
        (stream, records)
    }
    fn new_words() -> Words {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn snapshot(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn returns(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_convex_list_agent_remove_point() {
        Diff::new(entry!(
            0x00d3_37f0,
            forward_ops::hkpconvexlistagent::hkp_convex_list_agent_remove_point(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            e.call(0x00d3_3740, &args![multi, stats, 0u32]);
            e.call(0x00d3_3770, &args![multi, 7u32]);
            e.call(0x00d3_37a0, &args![multi, one_and_half, SIGNALLING, 9u32]);

            args![multi, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_commit_potential() {
        Diff::new(entry!(
            0x00d3_3810,
            forward_ops::hkpconvexlistagent::hkp_convex_list_agent_commit_potential(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            e.call(0x00d3_3740, &args![multi, stats, 0u32]);
            e.call(0x00d3_3770, &args![multi, 7u32]);
            e.call(0x00d3_37a0, &args![multi, one_and_half, SIGNALLING, 9u32]);

            args![multi, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_create_zombie() {
        Diff::new(entry!(
            0x00d3_3830,
            forward_ops::hkpconvexlistagent::hkp_convex_list_agent_create_zombie(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(
                e,
                &log,
                &[
                    MACHINE_CALC_STATISTICS,
                    MACHINE_INVALIDATE_TIM,
                    MACHINE_WARP_TIME,
                    GSK_INVALIDATE_TIM,
                    GSK_WARP_TIME,
                    GSK_REMOVE_POINT,
                    GSK_COMMIT_POTENTIAL,
                    GSK_CREATE_ZOMBIE,
                ],
            );
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats + 8, 0x1234);
            let one_and_half = 1.5f32.to_bits();
            let multi = agent_with_flag(e, false);
            e.call(0x00d3_3740, &args![multi, stats, 0u32]);
            e.call(0x00d3_3770, &args![multi, 7u32]);
            e.call(0x00d3_37a0, &args![multi, one_and_half, SIGNALLING, 9u32]);

            args![multi, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_stubs_build_the_negated_copy_and_the_collectors_1() {
        Diff::new(entry!(
            0x00d3_49b0,
            forward_ops::hkpconvexlistagent::cast_stubs_build_the_negated_copy_and_the_collectors_1(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let forwarded = [false, true][0];
            let start = [0u32, 0x4444][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            for lane in 0..4 {
                e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
            }
            let casts = new_words();
            let sink = Rc::clone(&casts);
            double(e, &log, ITERATIVE_LINEAR_CAST, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));
                sink.borrow_mut().push(words);
                e.mem.set_u8(a[3] + 8, u8::from(forwarded));
                Ret::default()
            });
            let forwards = new_words();
            let sink = Rc::clone(&forwards);
            double(e, &log, CAST_FORWARD, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));

                words.extend(snapshot(e, e.mem.u32(a[3] + 0x20), 9));
                if a[4] != 0 {
                    words.extend(snapshot(e, e.mem.u32(a[4] + 0x20), 9));
                }
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for i in 0..0x1c {
                e.mem.set_u32(input + 4 * i, 0x100 + i);
            }
            let (a1, a2, cast_collector) = (0x1001u32, 0x1002u32, 0x3333u32);
            args![a1, a2, input, cast_collector, start].to_vec()
        })
        .goes_by_address(&[0x00d3_3ca0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_convex_list_linear_cast() {
        Diff::new(entry!(
            0x00d3_4b40,
            forward_ops::hkpconvexlistagent::hkp_symmetric_agent_convex_list_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let forwarded = [false, true][0];
            let start = [0u32, 0x4444][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            for lane in 0..4 {
                e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
            }
            let casts = new_words();
            let sink = Rc::clone(&casts);
            double(e, &log, ITERATIVE_LINEAR_CAST, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));
                sink.borrow_mut().push(words);
                e.mem.set_u8(a[3] + 8, u8::from(forwarded));
                Ret::default()
            });
            let forwards = new_words();
            let sink = Rc::clone(&forwards);
            double(e, &log, CAST_FORWARD, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));

                words.extend(snapshot(e, e.mem.u32(a[3] + 0x20), 9));
                if a[4] != 0 {
                    words.extend(snapshot(e, e.mem.u32(a[4] + 0x20), 9));
                }
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for i in 0..0x1c {
                e.mem.set_u32(input + 4 * i, 0x100 + i);
            }
            let (a1, a2, cast_collector) = (0x1001u32, 0x1002u32, 0x3333u32);
            args![0u32, a1, a2, input, cast_collector, start].to_vec()
        })
        .goes_by_address(&[0x00d3_3da0])
        .run()
        .assert_same();
    }
}

mod hkpshapecollectionagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = crate::Observations<(&'static str, Vec<u32>)>;
    #[test]
    fn hkp_shape_collection_agent_static_get_closest_points() {
        Diff::new(entry!(0x00d3_6920, forward_ops::hkpshapecollectionagent::hkp_shape_collection_agent_static_get_closest_points(u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let target = 0x00d3_47d0u32;


            let log: Log = Rc::new(RefCell::new(vec![]));
            let sink = log.clone();
            e.register_double(target, move |_, a| {
                sink.borrow_mut().push(("target", a.to_vec()));
                Ret::default()
            });
args![1u32, 2u32, 3u32, 4u32].to_vec()
}).goes_by_address(&[0x00d3_47d0]).run().assert_same();
    }
}

mod hkptransformagent {
    const LARGE_FLOAT: u32 = 0x0104_da48;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const CHILD: u32 = 0x0900_0000;
    const CHILD_TYPE: u32 = 3;
    const OTHER_TYPE: u32 = 7;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        log: Log,
        this: u32,
        child: u32,
        transform_shape: u32,
        child_shape: u32,
        motion: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        dispatcher: u32,
    }
    const THIS: u32 = 0x0910_0000;
    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const CREATE_FUNCTION: u32 = 0x0930_0000;
    fn install_allocator(e: &mut Engine, r: &Rig, block: u32) {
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
        log_double(e, &r.log, ALLOCATE, block);
    }
    fn offer(e: &mut Engine, r: &Rig, row: u32, index: u8, slot: u32, function: u32) {
        set_matrix(e, r.dispatcher, row, (CHILD_TYPE, OTHER_TYPE), index);
        set_entry(e, r.dispatcher, index, slot, function);
    }
    fn snapshot(e: &mut Engine, log: &Log, address: u32, index: usize, eax: u32) -> Bytes {
        let seen: Bytes = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(e.mem.bytes(a[index], 0xc0));
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    const ALLOCATE: u32 = 0x0950_0004;
    type Bytes = Rc<RefCell<Vec<Vec<u8>>>>;
    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }
    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }
    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32, eax: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..n).map(|word| e.mem.u32(a[index] + 4 * word)).collect();
            copies.borrow_mut().push(words);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    const STATIC_FUNCTION: u32 = 0x0940_0000;
    #[test]
    fn hkp_transform_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d4_2a00,
            forward_ops::hkptransformagent::hkp_transform_agent_invalidate_tim(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_remove_point() {
        Diff::new(entry!(
            0x00d4_2a40,
            forward_ops::hkptransformagent::hkp_transform_agent_remove_point(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_commit_potential() {
        Diff::new(entry!(
            0x00d4_2a50,
            forward_ops::hkptransformagent::hkp_transform_agent_commit_potential(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_create_zombie() {
        Diff::new(entry!(
            0x00d4_2a60,
            forward_ops::hkptransformagent::hkp_transform_agent_create_zombie(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            args![r.this, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn creation_makes_the_child_agent_and_fills_the_header_1() {
        Diff::new(entry!(0x00d4_2a70, forward_ops::hkptransformagent::creation_makes_the_child_agent_and_fills_the_header_1(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let flag = 0;
let row = 0x1a0;
let swapped = false;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            let block = e.mem.alloc(0x10);
            install_allocator(e,&r, block);
            e.mem.set_u32(r.input + 0x14, flag);
            for offset in 0..0xb0 {
                e.mem.set_u8(r.motion + offset, (offset as u8) ^ 0x55);
            }
            offer(e,&r, row, 1, 0, CREATE_FUNCTION);
            let _seen = snapshot(e, &r.log, CREATE_FUNCTION, 0, 0x4141);
            let (first, second) = if swapped {
                (r.body_b, r.body_a)
            } else {
                (r.body_a, r.body_b)
            };
args![first, second, r.input, 0x77u32].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d4_31b0,0x00cb_2240]).run().assert_same();
    }

    #[test]
    fn hkp_transform_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_2de0,
            forward_ops::hkptransformagent::hkp_transform_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot = 0x10;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(e, &r.log, CHILD + slot, 1, 4, 0);
            args![r.this, r.body_a, r.body_b, r.input, 0x5151u32].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn static_queries_pick_the_table_word_by_the_types_2() {
        Diff::new(entry!(
            0x00d4_2e50,
            forward_ops::hkptransformagent::static_queries_pick_the_table_word_by_the_types_2(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot = 8;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(e, &r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _seen = capture(e, &r.log, STATIC_FUNCTION + slot, 0, 4, 0);
            args![r.body_a, r.body_b, r.input, 0x5151u32].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_transform_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_2ed0,
            forward_ops::hkptransformagent::hkp_transform_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot = 0xc;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            let _seen = capture(e, &r.log, CHILD + slot, 1, 4, 0);
            args![r.this, r.body_a, r.body_b, r.input, 0x5151u32].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn static_queries_pick_the_table_word_by_the_types_1() {
        Diff::new(entry!(
            0x00d4_2f40,
            forward_ops::hkptransformagent::static_queries_pick_the_table_word_by_the_types_1(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot = 4;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let child = logging_object(e, &log, CHILD);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 0xc, child);
            let child_shape = shape(e, CHILD_TYPE, 0, 0);
            let transform_shape = e.mem.alloc(0x80);
            e.mem.set_u32(transform_shape + 0x14, child_shape);
            let motion = e.mem.alloc(0xb0);
            let other_shape = shape(e, OTHER_TYPE, 0, 0);
            let body_a = body(e, transform_shape, motion);
            let body_b = body(e, other_shape, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, TRANSFORM_SET_MUL, 0);
            log_double(e, &log, QUATERNION_SET_MUL, 0);
            let r = Rig {
                log,
                this,
                child,
                transform_shape,
                child_shape,
                motion,
                body_a,
                body_b,
                input,
                dispatcher,
            };
            offer(e, &r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _seen = capture(e, &r.log, STATIC_FUNCTION + slot, 0, 4, 0);
            args![r.body_a, r.body_b, r.input, 0x5151u32].to_vec()
        })
        .goes_by_address(&[0x00cb_2240])
        .run()
        .assert_same();
    }

    #[test]
    fn creation_makes_the_child_agent_and_fills_the_header_2() {
        Diff::new(entry!(0x00d4_3030, forward_ops::hkptransformagent::creation_makes_the_child_agent_and_fills_the_header_2(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let flag = 1;
let row = 0x5a0;
let swapped = true;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            let block = e.mem.alloc(0x10);
            install_allocator(e,&r, block);
            e.mem.set_u32(r.input + 0x14, flag);
            for offset in 0..0xb0 {
                e.mem.set_u8(r.motion + offset, (offset as u8) ^ 0x55);
            }
            offer(e,&r, row, 1, 0, CREATE_FUNCTION);
            let _seen = snapshot(e, &r.log, CREATE_FUNCTION, 0, 0x4141);
            let (first, second) = if swapped {
                (r.body_b, r.body_a)
            } else {
                (r.body_a, r.body_b)
            };
args![first, second, r.input, 0x77u32].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00d4_31b0,0x00cb_2240]).run().assert_same();
    }

    #[test]
    fn symmetric_static_queries_swap_the_bodies_and_flip_the_collector_1() {
        Diff::new(entry!(0x00d4_32f0, forward_ops::hkptransformagent::symmetric_static_queries_swap_the_bodies_and_flip_the_collector_1(Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let slot = 4;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
            offer(e,&r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _flip = capture(e, &r.log, STATIC_FUNCTION + slot, 3, 3, 0);
args![r.body_b, r.body_a, r.input, 0x5151u32].to_vec()
}).goes_by_address(&[0x00d4_2f40]).run().assert_same();
    }

    #[test]
    fn symmetric_static_queries_swap_the_bodies_and_flip_the_collector_2() {
        Diff::new(entry!(0x00d4_3330, forward_ops::hkptransformagent::symmetric_static_queries_swap_the_bodies_and_flip_the_collector_2(Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let slot = 8;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
            offer(e,&r, 0x1a0, 2, slot, STATIC_FUNCTION + slot);
            let _flip = capture(e, &r.log, STATIC_FUNCTION + slot, 3, 3, 0);
args![r.body_b, r.body_a, r.input, 0x5151u32].to_vec()
}).goes_by_address(&[0x00d4_2e50]).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_transform_agent_get_penetrations() {
        Diff::new(entry!(0x00d4_3460, forward_ops::hkptransformagent::hkp_symmetric_agent_linear_cast_transform_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let slot = 0xc;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
            let _flip = capture(e, &r.log, CHILD + slot, 4, 3, 0);
args![r.this, r.body_b, r.body_a, r.input, 0x5151u32].to_vec()
}).goes_by_address(&[0x00d4_2ed0]).run().assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_transform_agent_get_closest_points() {
        Diff::new(entry!(0x00d4_34a0, forward_ops::hkptransformagent::hkp_symmetric_agent_linear_cast_transform_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let slot = 0x10;




        e.map(0x0100_0000, 0x0030_0000);

        let log = new_log();
        e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
        let child = logging_object(e, &log, CHILD);
        let this = logging_object(e, &log, THIS);
        e.mem.set_u32(this + 0xc, child);
        let child_shape = shape(e, CHILD_TYPE, 0, 0);
        let transform_shape = e.mem.alloc(0x80);
        e.mem.set_u32(transform_shape + 0x14, child_shape);
        let motion = e.mem.alloc(0xb0);
        let other_shape = shape(e, OTHER_TYPE, 0, 0);
        let body_a = body(e, transform_shape, motion);
        let body_b = body(e, other_shape, 0x5678);
        let (input, dispatcher) = input(e);
        log_double(e, &log, TRANSFORM_SET_MUL, 0);
        log_double(e, &log, QUATERNION_SET_MUL, 0);
        let r = Rig{log,
            this,
            child,
            transform_shape,
            child_shape,
            motion,
            body_a,
            body_b,
            input,
            dispatcher,
        };
            e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
            let _flip = capture(e, &r.log, CHILD + slot, 4, 3, 0);
args![r.this, r.body_b, r.body_a, r.input, 0x5151u32].to_vec()
}).goes_by_address(&[0x00d4_2de0]).run().assert_same();
    }
}

mod hkpbvagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    pub(crate) const LARGE_FLOAT: u32 = 0x0104_da48;

    const CREATE_BV: u32 = 0x0920_0100;
    const CREATE_CHILD: u32 = 0x0920_0000;
    const FIRST: u32 = 0x0900_0000;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Fixture {
        log: Log,
        stream: u32,
        records: u32,
        this: u32,
        first: u32,
        second: u32,
        child_shape: u32,
        bv_shape: u32,
        body_a: u32,
        body_b: u32,
        input: u32,
        output: u32,
    }
    const SECOND: u32 = 0x0910_0000;
    const STATIC_BV: u32 = 0x0920_0200;
    const STATIC_CHILD: u32 = 0x0920_0300;
    const THIS: u32 = 0x0930_0000;
    const TYPE_BV: u32 = 2;
    const TYPE_CHILD: u32 = 3;
    const TYPE_OTHER: u32 = 7;
    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn input(e: &mut Engine) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x1000);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(input, dispatcher);
        (input, dispatcher)
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) fn set_entry(e: &mut Engine, dispatcher: u32, index: u8, slot: u32, function: u32) {
        e.mem.set_u32(
            dispatcher + 0x9a0 + u32::from(index) * 0x14 + slot,
            function,
        );
    }
    pub(crate) fn set_matrix(
        e: &mut Engine,
        dispatcher: u32,
        offset: u32,
        types: (u32, u32),
        index: u8,
    ) {
        e.mem
            .set_u8(dispatcher + offset + (types.0 << 5) + types.1, index);
    }
    pub(crate) fn shape(e: &mut Engine, shape_type: u32, bv: u32, child: u32) -> u32 {
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, shape_type);
        e.mem.set_u32(shape + 0x10, bv);
        e.mem.set_u32(shape + 0x18, child);
        shape
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn probe(
        e: &mut Engine,
        log: &Log,
        address: u32,
        body_index: usize,
        flag: Option<(usize, u32)>,
    ) -> Bodies {
        let bodies: Bodies = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&bodies);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let words = (0..4)
                .map(|word| e.mem.u32(a[body_index] + 4 * word))
                .collect::<Vec<u32>>();
            seen.borrow_mut().push(words);
            if let Some((index, offset)) = flag {
                e.mem.set_u8(a[index] + offset, 1);
            }
            Ret::default()
        });
        bodies
    }
    type Bodies = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    fn capture(e: &mut Engine, log: &Log, address: u32, index: usize, n: u32) -> Bodies {
        let seen: Bodies = Rc::new(RefCell::new(Vec::new()));
        let copies = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            copies.borrow_mut().push(words(e, a[index], n));
            Ret::default()
        });
        seen
    }
    #[test]
    fn hkp_bv_agent_remove_point() {
        Diff::new(entry!(
            0x00d4_52f0,
            forward_ops::hkpbvagent::hkp_bv_agent_remove_point(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            args![f.this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_commit_potential() {
        Diff::new(entry!(
            0x00d4_5310,
            forward_ops::hkpbvagent::hkp_bv_agent_commit_potential(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            args![f.this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_create_zombie() {
        Diff::new(entry!(
            0x00d4_5330,
            forward_ops::hkpbvagent::hkp_bv_agent_create_zombie(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            args![f.this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_5970,
            forward_ops::hkpbvagent::hkp_bv_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 0x10;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let _bodies = probe(e, &f.log, SECOND + second_slot, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_point_queries_use_their_table_slots_1() {
        Diff::new(entry!(
            0x00d4_5af0,
            forward_ops::hkpbvagent::static_point_queries_use_their_table_slots_1(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 8;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, STATIC_BV + 4, 0, Some((3, 4)));
            let _child = probe(e, &f.log, STATIC_CHILD + second_slot, 0, None);
            args![f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bv_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_5c50,
            forward_ops::hkpbvagent::hkp_bv_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 0xc;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let _bodies = probe(e, &f.log, SECOND + second_slot, 1, None);
            args![f.this, f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn static_point_queries_use_their_table_slots_2() {
        Diff::new(entry!(
            0x00d4_5dd0,
            forward_ops::hkpbvagent::static_point_queries_use_their_table_slots_2(
                Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 4;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, STATIC_BV + 4, 0, Some((3, 4)));
            let _child = probe(e, &f.log, STATIC_CHILD + second_slot, 0, None);
            args![f.body_a, f.body_b, f.input, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_bv_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d4_61a0,
            forward_ops::hkpbvagent::hkp_symmetric_agent_linear_cast_bv_agent_get_penetrations(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 0xc;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let _flip = capture(e, &f.log, SECOND + second_slot, 4, 3);
            args![f.this, f.body_b, f.body_a, f.input, 0x5151u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_bv_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d4_61e0,
            forward_ops::hkpbvagent::hkp_symmetric_agent_linear_cast_bv_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let second_slot = 0x10;
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.mem.set_u32(LARGE_FLOAT, 0x7f7f_ffee);
            let first = logging_object(e, &log, FIRST);
            let second = logging_object(e, &log, SECOND);
            let this = logging_object(e, &log, THIS);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0xc, first);
            let bv_shape = shape(e, TYPE_BV, 0, 0);
            let child_shape = shape(e, TYPE_CHILD, 0, 0);
            let shape_a = shape(e, 5, bv_shape, child_shape);
            let shape_b = shape(e, TYPE_OTHER, 0, 0);
            let body_a = body(e, shape_a, 0x1234);
            let body_b = body(e, shape_b, 0x5678);
            let (input, dispatcher) = input(e);
            log_double(e, &log, CREATE_CHILD, second);
            log_double(e, &log, CREATE_BV, first);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_CHILD, TYPE_OTHER), 1);
            set_entry(e, dispatcher, 1, 0, CREATE_CHILD);
            set_matrix(e, dispatcher, 0x1a0, (TYPE_BV, TYPE_OTHER), 3);
            set_entry(e, dispatcher, 3, 0, CREATE_BV);
            for slot in [4, 8, 0xc] {
                log_double(e, &log, STATIC_BV + slot, 0);
                log_double(e, &log, STATIC_CHILD + slot, 0);
                set_entry(e, dispatcher, 3, slot, STATIC_BV + slot);
                set_entry(e, dispatcher, 1, slot, STATIC_CHILD + slot);
            }
            let output = e.mem.alloc(0x3100);
            e.mem.set_u32(output + 4, 0xabc0);
            let f = Fixture {
                log,
                stream,
                records,
                this,
                first,
                second,
                child_shape,
                bv_shape,
                body_a,
                body_b,
                input,
                output,
            };
            probe(e, &f.log, FIRST + 0xc, 1, Some((4, 4)));
            let _flip = capture(e, &f.log, SECOND + second_slot, 4, 3);
            args![f.this, f.body_b, f.body_a, f.input, 0x5151u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpgenericconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EPSILON: u32 = 0x0104_da4c;
    const HALF: u32 = 0x0101_6248;
    const LINEAR_BILATERAL: u32 = 0x00dc_f280;
    const MINUS_PI: u32 = 0x0101_ff58;
    const ONE: u32 = 0x0101_2070;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const TABLE_A: u32 = 0x011b_5a90;
    const TWO_PI: u32 = 0x0101_ff48;
    fn new_log() -> Log {
        Rc::default()
    }
    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * n as u32, *value);
        }
    }
    fn put_words(e: &mut Engine, address: u32, values: &[u32]) {
        for (n, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * n as u32, *value);
        }
    }
    fn rig(e: &mut Engine, ops: &[u32], floats: &[f32]) -> Rig {
        let ops_address = e.mem.alloc(4 * ops.len() as u32 + 4);
        put_words(e, ops_address, ops);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, ops_address);
        let float_values = e.mem.alloc(0x100);
        put_floats(e, float_values, floats);
        let floats_cell = e.mem.alloc(4);
        e.mem.set_u32(floats_cell, float_values);
        let schema = e.mem.alloc(0x60);
        let motors = e.mem.alloc(0x40);
        e.mem.set_u32(schema + 0x34, motors);
        let data = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        let info = e.mem.alloc(0x100);
        e.mem.set_u32(info + 0x64, table);
        let extra = e.mem.alloc(8);
        e.mem.set_u32(extra, 0x77);
        Rig {
            ops: ops_address,
            cursor,
            floats: floats_cell,
            float_values,
            schema,
            data,
            info,
            extra,
            table,
            motors,
        }
    }
    fn watch(e: &mut Engine, log: &Log, address: u32, words: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                address,
                args: a.to_vec(),
                block,
            });
            Ret::default()
        });
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Call {
        address: u32,
        args: Vec<u32>,
        block: Vec<u32>,
    }
    type Log = Rc<RefCell<Vec<Call>>>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        ops: u32,
        cursor: u32,
        floats: u32,
        float_values: u32,
        schema: u32,
        data: u32,
        info: u32,
        extra: u32,
        table: u32,
        motors: u32,
    }
    const LINEAR_FRICTION: u32 = 0x00dc_f100;
    const ANGULAR_BILATERAL: u32 = 0x00dc_ee80;
    fn bits(values: &[f32]) -> Vec<u32> {
        values.iter().map(|value| value.to_bits()).collect()
    }
    fn watch_and_write(e: &mut Engine, log: &Log, address: u32, words: u32, rewrite: Vec<u32>) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let block = (0..words).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            log.borrow_mut().push(Call {
                address,
                args: a.to_vec(),
                block,
            });
            for (n, word) in rewrite.iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * n as u32, *word);
            }
            Ret::default()
        });
    }
    const BLOCK_BUILD: u32 = 0x00d6_cb30;
    const FOUR_VECTOR_BUILD: u32 = 0x00dc_fec0;
    const LINEAR_LIMIT: u32 = 0x00dc_fa30;
    const CALC_MOTOR_DATA: u32 = 0x00dc_fff0;
    const FLOAT_TO_INT: u32 = 0x00ec_62c0;
    const LINEAR_MOTOR_BEGIN: u32 = 0x00dd_0260;
    const LINEAR_MOTOR_COMMIT: u32 = 0x00dd_03c0;
    fn motor_rig(e: &mut Engine, ops: &[u32], motor: u32, previous: f32, turns: f32) -> Rig {
        e.register_double(FLOAT_TO_INT, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let r = rig(e, ops, &[1.0, previous, turns, 9.9]);
        e.mem.set_u32(r.motors + 4, motor);

        e.mem.set_u32(r.data + 0xb8, 1);
        put_words(e, r.table + 8, &[0xaaaa, 0xbbbb]);
        r
    }
    const ANGULAR_FRICTION: u32 = 0x00dc_efb0;
    #[test]
    fn builds_the_three_axis_rows_1() {
        Diff::new(entry!(
            0x00d5_03c0,
            forward_ops::hkpgenericconstraintdata::builds_the_three_axis_rows_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_BILATERAL, 12);
            let r = rig(e, &[7], &[]);
            put_floats(e, r.data, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
            e.mem.set_u32(r.data + 0xb8, 10);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_f280])
        .run()
        .assert_same();
    }

    #[test]
    fn set_linear_friction_w() {
        Diff::new(entry!(
            0x00d5_05c0,
            forward_ops::hkpgenericconstraintdata::set_linear_friction_w(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_FRICTION, 10);

            let r = rig(e, &[0x15, 3], &[]);
            e.mem.set_u32(r.float_values, 0x7f80_0001);
            put_floats(e, r.data, &[5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0]);
            put_floats(e, r.data + 0x50, &[9.0, 10.0, 11.0, 12.0]);
            e.mem.set_u32(r.data + 0xb8, 2);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_f100])
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_pivots_and_register_block_1() {
        Diff::new(entry!(
            0x00d5_0d00,
            forward_ops::hkpgenericconstraintdata::builds_the_pivots_and_register_block_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_BILATERAL, 12);
            let r = rig(e, &[6, 2], &[]);
            let pivots: Vec<f32> = (1..=8).map(|n| n as f32).collect();
            put_floats(e, r.data, &pivots);
            put_floats(e, r.data + 0x40, &[9.0, 10.0, 11.0, 12.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_f280])
        .run()
        .assert_same();
    }

    #[test]
    fn builds_two_blocks_the_second_from_the_first_call_1() {
        Diff::new(entry!(0x00d5_0d60, forward_ops::hkpgenericconstraintdata::builds_two_blocks_the_second_from_the_first_call_1(Ptr, Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.mem.set_f32(EPSILON, 1.192_092_9e-7);
        put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
        e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
        e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
        e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_u32(TABLE_A + 4, 1);
        e.mem.set_u32(TABLE_A + 8, 2);

        let log = new_log();
        watch_and_write(
            e,
            &log,
            ANGULAR_BILATERAL,
            12,
            bits(&[100.0, 101.0, 102.0, 103.0]),
        );
        let r = rig(e, &[0xc, 1], &[]);

        put_floats(e, r.data + 0x70, &[1.0, 2.0, 3.0, 4.0]);
        put_floats(e, r.data + 0x60, &[5.0, 6.0, 7.0, 8.0]);
        put_floats(e, r.data + 0x90, &[9.0, 10.0, 11.0, 12.0]);

args![r.cursor,r.floats,r.schema,r.data,r.info,r.extra].to_vec()
}).goes_by_address(&[0x00dc_ee80]).run().assert_same();
    }

    #[test]
    fn chains_three_blocks_of_rotation_vectors_1() {
        Diff::new(entry!(
            0x00d5_0e10,
            forward_ops::hkpgenericconstraintdata::chains_three_blocks_of_rotation_vectors_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();

            let first_log = Rc::clone(&log);
            let mut count = 0;
            e.register_double(ANGULAR_BILATERAL, move |e, a| {
                count += 1;
                let block = (0..12).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
                first_log.borrow_mut().push(Call {
                    address: ANGULAR_BILATERAL,
                    args: a.to_vec(),
                    block,
                });
                let base = if count == 1 { 200.0 } else { 300.0 };
                put_floats(e, a[0], &[base, base + 1.0, base + 2.0, base + 3.0]);
                Ret::default()
            });
            let r = rig(e, &[0xd], &[]);
            for (offset, base) in [
                (0x50, 10.0),
                (0x60, 20.0),
                (0x70, 30.0),
                (0x80, 40.0),
                (0x90, 50.0),
                (0xa0, 60.0),
            ] {
                put_floats(
                    e,
                    r.data + offset,
                    &[base, base + 1.0, base + 2.0, base + 3.0],
                );
            }

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_ee80])
        .run()
        .assert_same();
    }

    #[test]
    fn scales_the_cross_product_and_adds_the_dot_1() {
        Diff::new(entry!(
            0x00d5_0ec0,
            forward_ops::hkpgenericconstraintdata::scales_the_cross_product_and_adds_the_dot_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, BLOCK_BUILD, 8);
            let r = rig(e, &[0x12, 0], &[0.25, 0.75]);
            put_floats(e, r.data + 0x50, &[1.0, 2.0, 3.0, 0.0]);
            put_floats(e, r.data + 0x80, &[4.0, 5.0, 6.0, 0.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00d6_cb30])
        .run()
        .assert_same();
    }

    #[test]
    fn hands_the_four_vectors_to_the_helper_1() {
        Diff::new(entry!(
            0x00d5_1060,
            forward_ops::hkpgenericconstraintdata::hands_the_four_vectors_to_the_helper_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();

            let seen = Rc::clone(&log);
            e.register_double(FOUR_VECTOR_BUILD, move |e, a| {
                seen.borrow_mut().push(Call {
                    address: FOUR_VECTOR_BUILD,
                    args: a.to_vec(),
                    block: Vec::new(),
                });
                put_floats(e, a[4], &[7.0, 8.0, 9.0, 10.0]);
                e.mem.set_f32(a[5], 11.0);
                Ret::default()
            });
            watch(e, &log, BLOCK_BUILD, 8);
            let r = rig(e, &[0x13, 1, 2], &[0.25, 0.75]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_fec0, 0x00d6_cb30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_linear_limit_w() {
        Diff::new(entry!(
            0x00d5_1100,
            forward_ops::hkpgenericconstraintdata::set_linear_limit_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_LIMIT, 14);
            let r = rig(e, &[0x10, 1], &[0.5, 0.25, 7.0, 8.0]);
            let pivots: Vec<f32> = (1..=8).map(|n| n as f32).collect();
            put_floats(e, r.data, &pivots);
            put_floats(e, r.data + 0x30, &[21.0, 22.0, 23.0, 24.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_fa30])
        .run()
        .assert_same();
    }

    #[test]
    fn set_linear_motor_w() {
        Diff::new(entry!(
            0x00d5_1270,
            forward_ops::hkpgenericconstraintdata::set_linear_motor_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, LINEAR_MOTOR_COMMIT, 0);
            let calc_log = Rc::clone(&log);
            e.register_double(CALC_MOTOR_DATA, move |e, a| {
                let block = (0..6).map(|n| e.mem.u32(a[1] + 4 * n)).collect();
                calc_log.borrow_mut().push(Call {
                    address: CALC_MOTOR_DATA,
                    args: a.to_vec(),
                    block,
                });
                Ret::default()
            });
            e.register_double(LINEAR_MOTOR_BEGIN, {
                let log = Rc::clone(&log);
                move |e, a| {
                    let block = (0..4).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
                    log.borrow_mut().push(Call {
                        address: LINEAR_MOTOR_BEGIN,
                        args: a.to_vec(),
                        block,
                    });
                    e.mem.set_u32(a[4], 0x1234);
                    Ret::default()
                }
            });
            let r = motor_rig(e, &[0xf, 2], 0x5000, 0.0, 0.0);
            put_floats(e, r.data, &[4.0, 6.0, 8.0, 1.0, 1.0, 2.0, 3.0, 1.0]);

            put_floats(e, r.data + 0x40, &[1.0, 2.0, 3.0, 4.0]);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dd_0260, 0x00dc_fff0, 0x00dd_03c0])
        .run()
        .assert_same();
    }

    #[test]
    fn set_angular_friction_w() {
        Diff::new(entry!(
            0x00d5_1390,
            forward_ops::hkpgenericconstraintdata::set_angular_friction_w(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(EPSILON, 1.192_092_9e-7);
            put_words(e, SIGN_MASK, &[0x8000_0000; 4]);
            e.mem.set_u64(PI, 0x4009_21fb_6000_0000);
            e.mem.set_u64(TWO_PI, 0x4019_21fb_6000_0000);
            e.mem.set_u64(MINUS_PI, 0xc009_21fb_6000_0000_u64);
            e.mem.set_f64(ONE, 1.0);
            e.mem.set_u32(TABLE_A + 4, 1);
            e.mem.set_u32(TABLE_A + 8, 2);

            let log = new_log();
            watch(e, &log, ANGULAR_FRICTION, 4);
            let r = rig(e, &[0x14, 2], &[0.75]);
            e.mem.set_u32(r.data + 0xb8, 3);

            args![r.cursor, r.floats, r.schema, r.data, r.info, r.extra].to_vec()
        })
        .goes_by_address(&[0x00dc_efb0])
        .run()
        .assert_same();
    }
}

mod hkoarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_COPY: u32 = 0x00cb_1260;
    fn archive(e: &mut Engine, writer: u32, swap: u8) -> u32 {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);
        e.mem.set_u8(this + 0xc, swap);
        this
    }
    fn data(e: &mut Engine, bytes: &[u8]) -> u32 {
        let block = e.mem.alloc(bytes.len().max(1) as u32);
        e.mem.write(block, bytes);
        block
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
    type Writes = crate::Observations<(u32, u32, Vec<u8>)>;
    #[test]
    fn hk_oarchive_write_array32u() {
        Diff::new(entry!(
            0x00d6_0aa0,
            forward_ops::hkoarchive::hk_oarchive_write_array32u(Ptr, Ptr, i32)
        ))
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
            let this = archive(e, w, 1);
            let block = data(e, &[1, 2, 3, 4, 5, 6, 7, 8]);
            args![this, block, 2u32].to_vec()
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write_array_float32() {
        Diff::new(entry!(
            0x00d6_0b00,
            forward_ops::hkoarchive::hk_oarchive_write_array_float32(Ptr, Ptr, i32)
        ))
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
            let this = archive(e, w, 1);
            let block = data(e, &[1, 2, 3, 4, 5, 6, 7, 8]);
            args![this, block, 2u32].to_vec()
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }
}

mod hkgpconvexhull {
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLMUL: u32 = 0x00ec_c300;
    const ARRAY_REDUCE: u32 = 0x00c9_09d0;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ARRAY_SWAP: u32 = 0x00d9_ec10;
    const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;
    const FTOL: u32 = 0x00ec_62c0;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const LOCAL_NO_EFFECT: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_REMOVE_KEY: u32 = 0x00cb_1fb0;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MATRIX3_ADD_SCALED: u32 = 0x00cd_4d90;
    const MATRIX3_CHANGE_BASIS: u32 = 0x00cd_5880;
    const MATRIX3_DIAGONALIZE: u32 = 0x00cd_56c0;
    const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;
    const MATRIX3_GET_IDENTITY: u32 = 0x00cd_4b50;
    const MATRIX3_INVERT: u32 = 0x00cd_4f10;
    const MATRIX3_SET_MUL: u32 = 0x00cd_55b0;
    const MATRIX3_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
    const MATRIX3_SUB: u32 = 0x00cd_5180;
    const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;
    const MATRIX4_MUL_ASSIGN: u32 = 0x00de_8e50;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;
    const ROTATION_SET: u32 = 0x00cb_2d90;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const SUPPORT_BUILD: u32 = 0x00de_dcf0;
    const SUPPORT_QUERY: u32 = 0x00de_a810;
    const VECTOR4_IS_NORMALIZED3: u32 = 0x00c7_f520;
    const X87_SQRT: u32 = 0x00ec_6040;
    fn add(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x + y)
    }
    fn mul(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x * y)
    }
    fn splat(value: f32) -> Vec4 {
        [value; 4]
    }
    fn sub(a: Vec4, b: Vec4) -> Vec4 {
        zip_with(a, b, |x, y| x - y)
    }
    fn install_bench(e: &mut Engine) -> Log {
        install_constants(e);
        install_identity(e);
        install_maps(e);
        install_math(e);
        install_counter(e);
        install_support_points(e);
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let block_log = Rc::clone(&frees);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            block_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let free_log = Rc::clone(&frees);
        e.register_double(FREE_ARRAY_SLOT_DOUBLE, move |_, a| {
            free_log
                .borrow_mut()
                .push((FREE_ARRAY_SLOT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4).min(capacity);
            let raw = e.mem.alloc(capacity * element + 16);
            let block = (raw + 15) & !15;
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            move_array(e, a[1], (size * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_REDUCE, |e, a| {
            move_array(e, a[1], a[4], a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + 4 * word);
                let theirs = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, theirs);
                e.mem.set_u32(a[1] + 4 * word, mine);
            }
            Ret::default()
        });
        e.register(VECTOR4_IS_NORMALIZED3, |e, a| {
            let v = load_vec(e, a[0]);
            let squared = f64::from(v[0]) * f64::from(v[0])
                + f64::from(v[1]) * f64::from(v[1])
                + f64::from(v[2]) * f64::from(v[2]);
            let normalised = v.iter().all(|lane| lane.is_finite())
                && (squared - 1.0).abs() < f64::from(f32::from_bits(a[2]));
            e.mem.set_u8(a[1], u8::from(normalised));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| Ret {
            eax: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32,
            ..Ret::default()
        });
        e.register(X87_SQRT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        e.register(ALLMUL, |_, a| {
            let product = (u64::from(a[0]) | u64::from(a[1]) << 32)
                .wrapping_mul(u64::from(a[2]) | u64::from(a[3]) << 32);
            Ret {
                eax: product as u32,
                edx: (product >> 32) as u32,
                ..Ret::default()
            }
        });
        frees
    }
    fn pool_with_two_blocks(e: &mut Engine, vertices: bool) -> (u32, u32, u32) {
        let pool = new_pool(e);
        let address = if vertices { 0x00d7_c2a0 } else { 0x00d7_c340 };
        let first = e.call(address, &args![pool]).u32();
        let second = e.call(address, &args![pool]).u32();
        e.mem.set_u32(pool + 0xc, 0x1234);
        e.mem.set_u32(pool + 0x10, 5);
        (pool, first, second)
    }
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0012;
    const FREE_ARRAY_SLOT_DOUBLE: u32 = 0x0900_0013;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    fn install_constants(e: &mut Engine) {
        const WORDS: &[(u32, &[u32])] = &[
            (0x0101_1588, &[0x0000_0000, 0x3fe0_0000]),
            (0x0101_1590, &[0x0000_0000, 0x4000_0000]),
            (0x0101_1d78, &[0]),
            (0x0101_2054, &[0xbf80_0000]),
            (0x0101_2068, &[0x3f80_0000]),
            (0x0101_41cc, &[0x38d1_b717]),
            (0x0101_6248, &[0x3f00_0000]),
            (0x0101_7718, &[0x4040_0000]),
            (0x0101_7d10, &[0x7fff_ffff; 4]),
            (0x0101_a6b0, &[0x0000_0000, 0xbff0_0000]),
            (0x0101_dae8, &[0x8000_0000, 0x3ee4_f8b5]),
            (0x0101_db80, &[0x0000_0000, 0x4010_0000]),
            (0x0102_0758, &[0x0000_0000, 0x4024_0000]),
            (0x0102_295c, &[0xbf00_0000]),
            (0x0102_29c0, &[0x0000_0000, 0x3df0_0000]),
            (0x0102_fc70, &[0x0000_0000, 0x4034_0000]),
            (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
            (0x0103_4208, &[0x0000_0000, 0x4018_0000]),
            (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
            (
                0x0104_e138,
                &[0xc000_0000, 0x47ef_fffd, 0xc000_0000, 0xc7ef_fffd],
            ),
            (0x0104_e148, &[0xff7f_ffee]),
            (0x0106_c288, &[0x33d6_bf95]),
            (0x0106_ea1c, &[0x3f7f_f972]),
            (0x0109_9378, &[0x4f80_0000]),
            (0x0109_9ee0, &[0x6000_0000, 0x3fd5_5555]),
            (0x010c_44d0, &[0x8000_0000; 4]),
            (0x010c_4990, &[0x8000_0000]),
            (0x010c_7160, &[0; 4]),
            (0x010c_7170, &[0x3f80_0000; 4]),
            (0x010c_92e0, &[1, 2, 4, 8]),
            (0x010d_1018, &[0x35a0_0000]),
            (
                0x010d_35e0,
                &[0x0000_0000, 0x4013_580a, 0x6000_0000, 0x3fe5_5555],
            ),
            (
                0x010d_3688,
                &[0x0000_0000, 0xc0c0_0000, 0x45ff_f800, 0xc600_0000],
            ),
            (0x010d_3698, &[0x0000_0000, 0x40bf_ff00]),
            (
                0x010d_36cc,
                &[0x00d7_d1c0, 0x00c9_0350, 0x00c9_0360, 0x00d7_c950],
            ),
            (0x010d_36e0, &[0x00d7_f060, 0x00c9_0350, 0x00c9_0360]),
            (0x010d_37d8, &[0x0000_0000, 0x3eb4_0000]),
            (0x010e_c7f0, &[0x3f80_0000; 4]),
        ];
        for (address, words) in WORDS {
            for (index, word) in words.iter().enumerate() {
                e.mem.set_u32(address + 4 * index as u32, *word);
            }
        }

        for diagonal in 0..4u32 {
            e.mem
                .set_u32(CONTAINMENT_MATRIX + 0x14 * diagonal, 0x3f80_0000);
        }
    }
    fn install_counter(e: &mut Engine) {
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old.wrapping_add(a[1]));
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
    }
    fn install_identity(e: &mut Engine) {
        let identity = e.mem.alloc(0x30);
        for column in 0..3u32 {
            put_vec(e, identity + 0x10 * column, {
                let mut v = [0.0; 4];
                v[column as usize] = 1.0;
                v
            });
        }
        e.register_double(MATRIX3_GET_IDENTITY, move |_, _| Ret {
            eax: identity,
            ..Ret::default()
        });
    }
    fn install_maps(e: &mut Engine) {
        type Pairs = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
        let pairs: Pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
        e.register_double(MAP_RESERVE, |_, _| Ret::default());
        e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
        let insert = Rc::clone(&pairs);
        e.register_double(MAP_INSERT, move |_, a| {
            insert.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let get = Rc::clone(&pairs);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: get.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let remove = Rc::clone(&pairs);
        e.register_double(MAP_REMOVE_KEY, move |_, a| Ret {
            eax: u32::from(remove.borrow_mut().remove(&(a[0], a[1])).is_none()),
            ..Ret::default()
        });
        e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            pairs.borrow_mut().retain(|(map, _), _| *map != a[0]);
            Ret::default()
        });
    }
    fn install_math(e: &mut Engine) {
        e.mem
            .set_u32(PROFILE_STREAM_AT + 4, PROFILE_STREAM_AT + 0x10);
        e.mem
            .set_u32(PROFILE_STREAM_AT + 0xc, PROFILE_STREAM_AT + 0x10 + 12 * 8);
        e.register(TLS_GET_VALUE, |_, _| Ret {
            eax: PROFILE_STREAM_AT,
            ..Ret::default()
        });
        fn transformed(e: &mut Engine, a: &[u32], translate: bool) -> Ret {
            let position = load_vec(e, a[2]);
            let columns = [0u32, 0x10, 0x20, 0x30].map(|offset| load_vec(e, a[1] + offset));
            let by_y = mul(splat(position[1]), columns[1]);
            let by_x = mul(splat(position[0]), columns[0]);
            let by_z = mul(splat(position[2]), columns[2]);
            let tail = if translate {
                add(by_z, columns[3])
            } else {
                by_z
            };
            let sum = add(add(by_y, by_x), tail);
            store_vec(e, a[0], sum);
            Ret::default()
        }
        e.register(SET_TRANSFORMED_POS, |e, a| transformed(e, a, true));
        e.register(SET_ROTATED_DIR, |e, a| transformed(e, a, false));
        e.register(MATRIX3_INVERT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let m = |row: usize, column: usize| f64::from(columns[column][row]);
            let determinant = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
                - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
                + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
            if determinant.abs() < f64::from(f32::from_bits(a[1])) {
                return Ret {
                    eax: 1,
                    ..Ret::default()
                };
            }
            let cofactor = |row: usize, column: usize| {
                let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
                let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
                m(r1, c1) * m(r2, c2) - m(r1, c2) * m(r2, c1)
            };
            for column in 0..3 {
                let mut inverse = [0.0f32; 4];
                for (row, value) in inverse.iter_mut().take(3).enumerate() {
                    *value = (cofactor(column, row) / determinant) as f32;
                }
                put_vec(e, a[0] + 0x10 * column as u32, inverse);
            }
            Ret::default()
        });
        e.register(MATRIX3_GET_DETERMINANT, |e, a| {
            let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
            let c = |column: usize, row: usize| columns[column][row];
            let determinant = (c(1, 2) * c(0, 1) - c(0, 2) * c(1, 1)) * c(2, 0)
                + (c(0, 2) * c(2, 1) - c(2, 2) * c(0, 1)) * c(1, 0)
                + (c(2, 2) * c(1, 1) - c(1, 2) * c(2, 1)) * c(0, 0);
            put_vec(e, a[1], [determinant, 0.0, 0.0, 0.0]);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(MATRIX3_SKEW_SYMMETRIC, |e, a| {
            let v = get_vec(e, a[1]);
            put_vec(e, a[0], [0.0, v[2], -v[1], 0.0]);
            put_vec(e, a[0] + 0x10, [-v[2], 0.0, v[0], 0.0]);
            put_vec(e, a[0] + 0x20, [v[1], -v[0], 0.0, 0.0]);
            Ret::default()
        });
        e.register(MATRIX3_SET_MUL, |e, a| {
            let first = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[1] + offset));
            let second = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[2] + offset));
            for (column, b) in second.iter().enumerate() {
                let sum = add(
                    add(mul(splat(b[0]), first[0]), mul(splat(b[1]), first[1])),
                    mul(splat(b[2]), first[2]),
                );
                put_vec(e, a[0] + 0x10 * column as u32, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_TRANSPOSE, |e, a| {
            for (low, high) in [(1u32, 4u32), (2, 8), (6, 9)] {
                let (first, second) = (a[0] + 4 * low, a[0] + 4 * high);
                let (x, y) = (e.mem.u32(first), e.mem.u32(second));
                e.mem.set_u32(first, y);
                e.mem.set_u32(second, x);
            }
            Ret::default()
        });
        e.register(MATRIX3_SUB, |e, a| {
            for column in 0..3u32 {
                let difference = sub(
                    get_vec(e, a[0] + 0x10 * column),
                    get_vec(e, a[1] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, difference);
            }
            Ret::default()
        });
        e.register(MATRIX3_ADD_SCALED, |e, a| {
            let scale = e.mem.f32(a[1]);
            for column in 0..3u32 {
                let sum = add(
                    mul(splat(scale), get_vec(e, a[2] + 0x10 * column)),
                    get_vec(e, a[0] + 0x10 * column),
                );
                put_vec(e, a[0] + 0x10 * column, sum);
            }
            Ret::default()
        });
        e.register(MATRIX3_DIAGONALIZE, |e, a| {
            let diagonal = [
                e.mem.f32(a[0]),
                e.mem.f32(a[0] + 0x14),
                e.mem.f32(a[0] + 0x28),
                0.0,
            ];
            put_vec(e, a[2], diagonal);
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[1] + 0x10 * column, identity);
            }
            Ret::default()
        });

        e.register(MATRIX4_MUL_ASSIGN, |e, a| {
            let this = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[0] + offset));
            let other = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[1] + offset));
            for (row, values) in other.iter().enumerate() {
                let mut product = [0.0f32; 4];
                for (column, value) in product.iter_mut().enumerate() {
                    *value = (0..4).map(|k| values[k] * this[k][column]).sum();
                }
                put_vec(e, a[0] + 0x10 * row as u32, product);
            }
            Ret::default()
        });
        e.register(MATRIX3_CHANGE_BASIS, |_, _| Ret::default());
        e.register(ROTATION_RENORMALIZE, |_, _| Ret::default());
        e.register_double(ROTATION_SET, |e, a| {
            for column in 0..3u32 {
                let mut identity = [0.0; 4];
                identity[column as usize] = 1.0;
                put_vec(e, a[0] + 0x10 * column, identity);
            }
            Ret::default()
        });
    }
    fn install_support_points(e: &mut Engine) {
        type Points = Rc<RefCell<Vec<[f32; 4]>>>;
        let points: Points = Rc::new(RefCell::new(Vec::new()));
        let built = Rc::clone(&points);
        e.register_double(SUPPORT_BUILD, move |e, a| {
            let size = e.mem.u32(a[0] + 4);
            let data = e.mem.u32(a[0]);
            *built.borrow_mut() = (0..size)
                .map(|index| get_vec(e, data + 16 * index))
                .collect();
            e.mem.set_u32(a[1] + 4, 1);
            Ret::default()
        });
        e.register_double(SUPPORT_QUERY, move |e, a| {
            let direction = get_vec(e, a[1]);
            let dot =
                |p: &[f32; 4]| p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2];
            let mut best = points.borrow()[0];
            for point in points.borrow().iter() {
                if dot(point) > dot(&best) {
                    best = *point;
                }
            }
            put_vec(e, a[2], best);
            Ret::default()
        });
    }
    fn new_pool(e: &mut Engine) -> u32 {
        let pool = e.mem.alloc(0x14);
        e.mem.set_u32(pool + 8, 0x8000_0000);
        pool
    }
    const PROFILE_STREAM_AT: u32 = 0x0129_0000;
    fn get_vec(e: &Engine, at: u32) -> [f32; 4] {
        load_vec(e, at)
    }
    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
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
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    #[test]
    fn hk_geometry_processing_pool_allocator_vertex_release() {
        Diff::new(entry!(
            0x00d7_adb0,
            forward_ops::hkgpconvexhull::hk_geometry_processing_pool_allocator_vertex_release(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count_offset = 0x804u32;
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, first, second) = pool_with_two_blocks(e, vertices);

            e.mem.set_u32(first + count_offset, 2);
            e.mem.set_u32(second + count_offset, 1);

            args![pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pool_release_counts_down_and_frees_an_empty_block_3() {
        Diff::new(entry!(
            0x00d7_aea0,
            forward_ops::hkgpconvexhull::pool_release_counts_down_and_frees_an_empty_block_3(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let count_offset = 0x904;
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, first, second) = pool_with_two_blocks(e, vertices);

            e.mem.set_u32(first + count_offset, 2);
            e.mem.set_u32(second + count_offset, 1);

            args![pool, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pool_clearing_frees_the_blocks_and_forgets_the_items_1() {
        Diff::new(entry!(
            0x00d7_c200,
            forward_ops::hkgpconvexhull::pool_clearing_frees_the_blocks_and_forgets_the_items_1(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_clearing_frees_the_blocks_and_forgets_the_items_2() {
        Diff::new(entry!(
            0x00d7_c250,
            forward_ops::hkgpconvexhull::pool_clearing_frees_the_blocks_and_forgets_the_items_2(
                Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_destruction_also_frees_the_block_list_1() {
        Diff::new(entry!(
            0x00d7_c850,
            forward_ops::hkgpconvexhull::pool_destruction_also_frees_the_block_list_1(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = true;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            let _blocks = e.mem.u32(pool);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn pool_destruction_also_frees_the_block_list_2() {
        Diff::new(entry!(
            0x00d7_c8d0,
            forward_ops::hkgpconvexhull::pool_destruction_also_frees_the_block_list_2(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = false;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_bench(e);
            e.mem.set_f32(ZERO_F32, 0.0);
            let _frees = log;
            let (pool, _first, _second) = pool_with_two_blocks(e, vertices);
            let _blocks = e.mem.u32(pool);
            args![pool].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_ATOMS_BASE: u32 = 0x00d8_5300;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn install(e: &mut Engine) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            sink.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
            let block = e.mem.alloc(a[1]);
            for offset in 0..a[1] {
                e.mem.set_u8(block + offset, 0xcc);
            }
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        for address in CONSTRUCTORS.into_iter().chain([0x00d4_df30, 0x00cd_f710]) {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                e.mem.set_u32(a[0], address);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&log);
        e.register_double(MEM_COPY, move |e, a| {
            sink.borrow_mut().push((MEM_COPY, a.to_vec()));
            for offset in 0..a[2] {
                let byte = e.mem.u8(a[1] + offset);
                e.mem.set_u8(a[0] + offset, byte);
            }
            Ret::default()
        });
        for address in [REMOVE_REFERENCE, 0x00de_e6f0, COPY_ATOMS_BASE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x30),
            ..Ret::default()
        });
        e.register_double(PATH_SLOT, |_, _| Ret {
            eax: PATH_ANSWER,
            ..Ret::default()
        });
        e.register_double(MOTOR_CLONE_SLOT, |_, _| Ret {
            eax: MOTOR_CLONE,
            ..Ret::default()
        });
        e.register_double(0x00cd_f6d0, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x38),
            ..Ret::default()
        });
        log
    }
    fn make_data(e: &mut Engine, kind: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, TYPE_SLOT);
        e.mem.set_u32(vtable + 0x34, PATH_SLOT);
        e.mem.set_u32(vtable + 0xc, MOTOR_CLONE_SLOT);
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x30, kind);
        for offset in (0x40..0x1f0).step_by(4) {
            e.mem.set_u32(data + offset, 0x1000_0000 + offset);
        }
        for offset in (4..0x30).step_by(4) {
            e.mem.set_u32(data + offset, 0x2000_0000 + offset);
        }
        data
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0004;
    const CONSTRUCTORS: [u32; 11] = [
        0x00d5_4290,
        0x00cb_e7b0,
        0x00cb_9090,
        0x00de_e750,
        0x00d4_fe80,
        0x00cd_f2f0,
        0x00d4_f0f0,
        0x00d4_edc0,
        0x00de_efd0,
        0x00d5_2fc0,
        0x00d4_f2a0,
    ];
    type CallLog = crate::Observations<(u32, Vec<u32>)>;
    const MOTOR_CLONE: u32 = 0xc10e_0001;
    const MOTOR_CLONE_SLOT: u32 = 0x0900_000c;
    const PATH_ANSWER: u32 = 0x7a7a_0001;
    const PATH_SLOT: u32 = 0x0900_0034;
    const TYPE_SLOT: u32 = 0x0900_0020;
    #[test]
    fn copy_constraint_atoms_ball_and_socket() {
        Diff::new(entry!(0x00d8_5360, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_ball_and_socket(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_hinge() {
        Diff::new(entry!(0x00d8_53a0, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_hinge(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_limited_hinge() {
        Diff::new(entry!(0x00d8_53f0, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_limited_hinge(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_point_to_path() {
        Diff::new(entry!(0x00d8_5440, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_point_to_path(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_prismatic() {
        Diff::new(entry!(0x00d8_5490, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_prismatic(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_ragdoll() {
        Diff::new(entry!(0x00d8_54e0, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_ragdoll(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_stiff_spring() {
        Diff::new(entry!(0x00d8_5530, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_stiff_spring(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_wheel() {
        Diff::new(entry!(0x00d8_5570, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_wheel(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn each_copy_function_builds_its_object_and_copies_its_range_17() {
        Diff::new(entry!(0x00d8_5610, forward_ops::hkpconstraintdatacloningutil::each_copy_function_builds_its_object_and_copies_its_range_17(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_hinge_limits() {
        Diff::new(entry!(0x00d8_5660, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_hinge_limits(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }

    #[test]
    fn copy_constraint_atoms_ragdoll_limits() {
        Diff::new(entry!(0x00d8_56b0, forward_ops::hkpconstraintdatacloningutil::copy_constraint_atoms_ragdoll_limits(Ptr) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

            let _log = install(e);
            let source = make_data(e, 0);
args![source].to_vec()
}).goes_by_address(&[0x00c8_5750,0x00cb_1260]).run().assert_same();
    }
}

mod hkpconstraintcallbackutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn array_of(e: &mut Engine, entries: &[u32]) -> u32 {
        let header = e.mem.alloc(8);
        let data = e.mem.alloc(4 * entries.len() as u32 + 4);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entry);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u16(header + 4, entries.len() as u16);
        header
    }
    fn listener(e: &mut Engine, vtable: u32) -> u32 {
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        object
    }
    fn listener_setup(
        e: &mut Engine,
        room: u32,
    ) -> (crate::Observations<(u32, u32, u32)>, u32, u32) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        for (slot, double) in [(4u32, 0x0900_0004u32), (8, 0x0900_0008), (0xc, 0x0900_000c)] {
            e.mem.set_u32(vtable + slot, double);
            let sink = Rc::clone(&log);
            e.register_double(double, move |_, a| {
                sink.borrow_mut().push((a[0], slot, a[1]));
                Ret::default()
            });
        }
        e.set_global(0x0126_835c, 5u32);
        let stream = e.mem.alloc(0x10);
        let records = e.mem.alloc(12 * room.max(1));
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(0x00fd_f044, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (log, vtable, stream)
    }
    #[test]
    fn listeners_are_called_last_to_first_between_timer_records_1() {
        Diff::new(entry!(0x00d8_5d90, forward_ops::hkpconstraintcallbackutil::listeners_are_called_last_to_first_between_timer_records_1(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (log, vtable, stream) = listener_setup(e, 16);
        let first = listener(e, vtable);
        let last = listener(e, vtable);
        let instance = e.mem.alloc(0x40);
        let header = array_of(e, &[first, 0, last]);
        e.mem.set_u32(instance + 0x20, e.mem.u32(header));
        e.mem.set_u16(instance + 0x24, 3);

            log.borrow_mut().clear();
            let _records = e.mem.u32(stream + 4);
args![instance].to_vec()
}).run().assert_same();
    }

    #[test]
    fn listeners_are_called_last_to_first_between_timer_records_2() {
        Diff::new(entry!(0x00d8_5e40, forward_ops::hkpconstraintcallbackutil::listeners_are_called_last_to_first_between_timer_records_2(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (log, vtable, stream) = listener_setup(e, 16);
        let first = listener(e, vtable);
        let last = listener(e, vtable);
        let instance = e.mem.alloc(0x40);
        let header = array_of(e, &[first, 0, last]);
        e.mem.set_u32(instance + 0x20, e.mem.u32(header));
        e.mem.set_u16(instance + 0x24, 3);

            log.borrow_mut().clear();
            let _records = e.mem.u32(stream + 4);
args![instance].to_vec()
}).run().assert_same();
    }
}

mod hkobjectresource {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
    const CLASS_NAME: u32 = 0x00d4_6d40;
    const CLASS_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    type Log = Rc<RefCell<Vec<String>>>;
    fn resource(e: &mut Engine) -> u32 {
        e.mem.alloc(0x20)
    }
    #[test]
    fn setters_add_the_new_reference_before_removing_the_old_one_1() {
        Diff::new(entry!(0x00e0_4eb0, forward_ops::hkobjectresource::setters_add_the_new_reference_before_removing_the_old_one_1(Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset = 0x10;



        e.map(0x0126_8000, 0x2000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ADD_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("add:{:x}", a[0]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("remove:{:x}", a[0]));
            Ret::default()
        });
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });


        e.register(CLASS_CHAIN_CONTAINS, |e, a| {
            let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
            e.mem.set_u8(a[1], u8::from(found));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let _log = log;
            let this = resource(e);
            e.mem.set_u32(this + offset, 0xaaa0);
args![this, 0xbbb0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn setters_add_the_new_reference_before_removing_the_old_one_2() {
        Diff::new(entry!(0x00e0_4ee0, forward_ops::hkobjectresource::setters_add_the_new_reference_before_removing_the_old_one_2(Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let offset = 0x14;



        e.map(0x0126_8000, 0x2000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ADD_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("add:{:x}", a[0]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            seen.borrow_mut().push(format!("remove:{:x}", a[0]));
            Ret::default()
        });
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });


        e.register(CLASS_CHAIN_CONTAINS, |e, a| {
            let found = e.mem.u32(a[2] + 4) == a[0] || a[2] == a[0];
            e.mem.set_u8(a[1], u8::from(found));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let _log = log;
            let this = resource(e);
            e.mem.set_u32(this + offset, 0xaaa0);
args![this, 0xbbb0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpprojectilegun {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::forward_ops;
    const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;
    const ENTITY_FN_C9C140: u32 = 0x00c9_c140;
    const ENTITY_FN_C9C540: u32 = 0x00c9_c540;
    const FIRST_PERSON_GUN_CONSTRUCTOR: u32 = 0x00e4_6660;
    const FIRST_PERSON_GUN_COPY: u32 = 0x00e4_66a0;
    const FIRST_PERSON_GUN_DESTRUCTOR: u32 = 0x00e4_66e0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TURN_EPSILON: u32 = 0x0107_18c0;
    const TURN_SCALE: u32 = 0x0107_2f80;
    const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;
    const WORLD_REMOVE_ENTITY: u32 = 0x00c9_1620;

    const ALLOCATOR_TABLE: u32 = 0x0900_0380;
    const GUN_TABLE: u32 = 0x0900_0300;
    const PROJECTILE_TABLE: u32 = 0x0900_0340;
    const SECOND_BASE_TABLE: u32 = 0x0900_03c0;
    const SLOT_AGE: u32 = 0x0900_010c;
    const SLOT_FIRE: u32 = 0x0900_0100;
    const SLOT_FIRST: u32 = 0x0900_0108;
    const SLOT_FREE: u32 = 0x0900_0110;
    const SLOT_SECOND: u32 = 0x0900_0114;
    const SLOT_STEP: u32 = 0x0900_0104;
    fn gun_with(e: &mut Engine, projectiles: &[(u8, f32)]) -> (u32, Vec<u32>) {
        let gun = e.mem.alloc(0x60);
        e.mem.set_u32(gun, GUN_TABLE);
        let array = e.mem.alloc(4 * projectiles.len().max(1) as u32);
        let mut list = vec![];
        for (index, (flags, age)) in projectiles.iter().enumerate() {
            let projectile = e.mem.alloc(0x30);
            e.mem.set_u32(projectile, PROJECTILE_TABLE);
            e.mem.set_u8(projectile + 0xc, *flags);
            e.mem.set_f32(projectile + 0x14, *age);
            e.mem.set_u32(array + 4 * index as u32, projectile);
            list.push(projectile);
        }
        e.mem.set_u32(gun + 0x2c, array);
        e.mem.set_u32(gun + 0x30, projectiles.len() as u32);
        (gun, list)
    }
    #[test]
    fn hkp_projectile_gun_reset() {
        Diff::new(entry!(
            0x00e4_4f50,
            forward_ops::hkpprojectilegun::hkp_projectile_gun_reset(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_1000,
                0x0101_6000,
                0x0101_7000,
                0x0107_1000,
                0x0107_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(ZERO_F32, 0.0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.mem.set_f32(DEFAULT_RELOAD_TIME, 0.3);
            e.mem.set_f32(TURN_EPSILON, 1.0e-5);
            e.mem.set_f64(TURN_SCALE, -5.0);
            e.put_vtable(
                GUN_TABLE,
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, SLOT_FIRE, SLOT_STEP],
            );
            e.put_vtable(PROJECTILE_TABLE, &[0, 0, 0, SLOT_FIRST, 0, SLOT_AGE]);
            e.put_vtable(ALLOCATOR_TABLE, &[0, 0, 0, 0, SLOT_FREE]);
            e.put_vtable(SECOND_BASE_TABLE, &[0, 0, 0, 0, SLOT_SECOND]);
            for address in [
                SLOT_FIRE,
                SLOT_STEP,
                SLOT_FIRST,
                SLOT_AGE,
                SLOT_FREE,
                SLOT_SECOND,
                REMOVE_REFERENCE,
                WORLD_ADD_ENTITY,
                WORLD_REMOVE_ENTITY,
                ENTITY_FN_C9C540,
                ENTITY_FN_C9C140,
                FIRST_PERSON_GUN_CONSTRUCTOR,
                FIRST_PERSON_GUN_COPY,
                FIRST_PERSON_GUN_DESTRUCTOR,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_TABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let (gun, _list) = gun_with(e, &[(0x00, 0.0), (0x01, 0.0)]);
            args![gun, 0u32].to_vec()
        })
        .goes_by_address(&[0x00e4_4eb0])
        .run()
        .assert_same();
    }
}

mod signedquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{forward_ops, HAVOK};

    #[test]
    fn the_float_copies_quiet_a_signalling_nan_1() {
        Diff::new(entry!(
            0x00e5_2860,
            forward_ops::signedquaternion::the_float_copies_quiet_a_signalling_nan_1(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let source = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            let words = [0x3f80_0000u32, 0x7f80_0001, 0xbf00_0000, 0x7fc0_0000];
            for (lane, word) in words.into_iter().enumerate() {
                e.mem.set_u32(source + 4 * lane as u32, word);
            }
            args![source, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_float_copies_quiet_a_signalling_nan_2() {
        Diff::new(entry!(
            0x00e5_2ef0,
            forward_ops::signedquaternion::the_float_copies_quiet_a_signalling_nan_2(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let source = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            let words = [0x3f80_0000u32, 0x7f80_0001, 0xbf00_0000, 0x7fc0_0000];
            for (lane, word) in words.into_iter().enumerate() {
                e.mem.set_u32(source + 4 * lane as u32, word);
            }
            args![source, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
