//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{viewer_ops, HAVOK};
    const OBJECT_RECORD: u32 = 0x00c4_3490;
    const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
    fn record_requests(e: &mut Engine, kind: u32, reply: u32) -> u32 {
        let sink = e.mem.alloc(0x40);
        let double = 0x0400_8000 + kind * 4;
        e.mem.set_u32(REQUEST_CALLBACK_TABLE + kind * 4, double);
        e.register_double(double, move |e, a| {
            let bytes = e.mem.bytes(a[1], 0x1c);
            e.mem.write(sink, &bytes);
            e.mem.set_u32(sink + 0x20, a[0]);
            let count = e.mem.u32(sink + 0x24);
            e.mem.set_u32(sink + 0x24, count + 1);
            if reply != 0 {
                e.mem.set_u32(a[1] + 0xc, reply);
            }
            Ret::default()
        });
        sink
    }
    fn registered(e: &mut Engine, bits: u32) {
        let record = e.mem.alloc(0x20);
        e.mem.set_u32(record + 0xc, bits);
        e.register_double(OBJECT_RECORD, move |_, _| ret(record));
    }
    fn visitable_object(e: &mut Engine) -> u32 {
        visitable_object_with(e, 0, FOUND)
    }
    const FOUND: u32 = 0x0abc_0001;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn visitable_object_with(e: &mut Engine, id: u32, found: u32) -> u32 {
        let base = 0x0400_c000 + id * 0x1000;
        vtable_at(e, base, &[(0xc, base + 0x800)]);
        vtable_at(e, base + 0x400, &[(0x38, base + 0x804)]);
        e.register_double(base + 0x800, |_, _| Ret::default());
        e.register_double(base + 0x804, move |_, _| ret(found));
        let object = e.mem.alloc(0xb0);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(object, base);
        e.mem.set_u32(object + 0x1c, holder);
        e.mem.set_u32(holder, base + 0x400);
        object
    }
    fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
        let mut table = vec![0u32; 0x80];
        for &(offset, target) in slots {
            table[(offset / 4) as usize] = target;
        }
        e.put_vtable(address, &table);
    }
    #[test]
    fn bhk_world_remove_objects() {
        Diff::new(
            entry!(0x00c6_9ee0, viewer_ops::bhkworld::bhk_world_remove_objects(Ptr, u8, u8) -> u8),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let object = visitable_object(e);
            registered(e, 2);
            record_requests(e, 1, 0);
            args![object, 1, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_update_position() {
        Diff::new(entry!(0x00c6_9f50, viewer_ops::bhkworld::bhk_world_update_position(Ptr, u8, u8) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let object = visitable_object(e); registered(e, 2); record_requests(e, 2, 0);
args![object, 1, 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_world_adjust_force_add_count() {
        Diff::new(entry!(0x00c6_9fc0, viewer_ops::bhkworld::bhk_world_adjust_force_add_count(Ptr, u8, u8, u8) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let object = visitable_object(e); registered(e, 2); record_requests(e, 0xd, 0);
args![object, 5, 1, 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_world_set_disabled() {
        Diff::new(entry!(0x00c6_a200, viewer_ops::bhkworld::bhk_world_set_disabled(Ptr, u8, u8, u8) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let object = visitable_object(e); registered(e, 2); record_requests(e, 0x11, 0);
args![object, 1, 1, 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_world_activate() {
        Diff::new(
            entry!(0x00c6_a270, viewer_ops::bhkworld::bhk_world_activate(Ptr, u8, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let object = visitable_object(e);
            registered(e, 2);
            record_requests(e, 0xc, 0);
            args![object, 0x101, 1, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_kill_havok() {
        Diff::new(
            entry!(0x00c6_a2e0, viewer_ops::bhkworld::bhk_world_kill_havok(Ptr, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            let object = visitable_object(e);
            registered(e, 2);
            record_requests(e, 4, 0);
            args![object, 1, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_set_motion() {
        Diff::new(entry!(0x00c6_a350, viewer_ops::bhkworld::bhk_world_set_motion(Ptr, u32, u8, u8, u8) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
         let object = visitable_object(e); registered(e, 2); record_requests(e, 5, 0);
args![object, 0x1234_5678, 1, 0, 0x1ff].to_vec()
}).run().assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{viewer_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const HEAP_FREE: u32 = 0x00aa_10f0;
    const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn map_doubles(e: &mut Engine, log: &CallLog) {
        recorder(e, log, MAP_REMOVE_ALL, 0);
        recorder(e, log, HEAP_FREE, 0);
        recorder(e, log, MEMORY_DEALLOCATE, 0);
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
    fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage() {
        Diff::new(entry!(0x00c7_5cc0, viewer_ops::bhkragdollcontroller::map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4c64,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn derived_map_destructors_run_both_levels() {
        Diff::new(entry!(
            0x00c7_5d90,
            viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_derived, _base) = (0x010c_4c84, 0x010c_4c64);

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&seen);
            e.register_double(MAP_REMOVE_ALL, move |e, a| {
                kept.borrow_mut().push(e.mem.u32(a[0]));
                Ret::default()
            });
            let log = CallLog::default();
            recorder(e, &log, HEAP_FREE, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x4321);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov2() {
        Diff::new(entry!(0x00c7_5e00, viewer_ops::bhkragdollcontroller::map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov2(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4ca4,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn derived_map_destructors_run_both_levels_ov2() {
        Diff::new(entry!(
            0x00c7_5ed0,
            viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels_ov2(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_derived, _base) = (0x010c_4cc4, 0x010c_4ca4);

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&seen);
            e.register_double(MAP_REMOVE_ALL, move |e, a| {
                kept.borrow_mut().push(e.mem.u32(a[0]));
                Ret::default()
            });
            let log = CallLog::default();
            recorder(e, &log, HEAP_FREE, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x4321);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov3() {
        Diff::new(entry!(0x00c7_5f80, viewer_ops::bhkragdollcontroller::map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov3(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4cf8,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn derived_map_destructors_run_both_levels_ov3() {
        Diff::new(entry!(
            0x00c7_5fa0,
            viewer_ops::bhkragdollcontroller::derived_map_destructors_run_both_levels_ov3(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_derived, _base) = (0x010c_4d18, 0x010c_4cf8);

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&seen);
            e.register_double(MAP_REMOVE_ALL, move |e, a| {
                kept.borrow_mut().push(e.mem.u32(a[0]));
                Ret::default()
            });
            let log = CallLog::default();
            recorder(e, &log, HEAP_FREE, 0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x4321);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn map_scalar_deleting_destructors_delete_only_on_bit_zero() {
        Diff::new(entry!(0x00c7_6030, viewer_ops::bhkragdollcontroller::map_scalar_deleting_destructors_delete_only_on_bit_zero(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4c64,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn map_scalar_deleting_destructors_delete_only_on_bit_zero_ov2() {
        Diff::new(entry!(0x00c7_6070, viewer_ops::bhkragdollcontroller::map_scalar_deleting_destructors_delete_only_on_bit_zero_ov2(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4ca4,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn map_scalar_deleting_destructors_delete_only_on_bit_zero_ov3() {
        Diff::new(entry!(0x00c7_60b0, viewer_ops::bhkragdollcontroller::map_scalar_deleting_destructors_delete_only_on_bit_zero_ov3(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( 0x010c_4cf8,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            map_doubles(e, &log);
            let this = e.mem.alloc(0x20);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array() {
        Diff::new(entry!(0x00c7_a630, viewer_ops::bhkragdollcontroller::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( vtable,) = ( 0x010c_4db8u32,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, 0x0900_00f0, 0);
            e.mem.set_u32(vtable + 8, 0x0900_00f0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2() {
        Diff::new(entry!(0x00c7_a660, viewer_ops::bhkragdollcontroller::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( vtable,) = ( 0x010c_4ce4,);

        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, 0x0900_00f0, 0);
            e.mem.set_u32(vtable + 8, 0x0900_00f0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, 0);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpshapecollectionagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::viewer_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn hkp_shape_collection_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_6990,
            viewer_ops::hkpshapecollectionagent::hkp_shape_collection_agent_static_get_penetrations(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d3_4790])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (target,) = (0x00d3_4790,);

            let log: Log = Rc::new(RefCell::new(vec![]));
            let sink = log.clone();
            e.register_double(target, move |_, a| {
                sink.borrow_mut().push(("target", a.to_vec()));
                Ret::default()
            });
            args![1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkserverprocesshandler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::viewer_ops;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FREE: u32 = 0x0040_1030;
    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;
    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;
    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;
    const MAP_CLEANUP: u32 = 0x00a2_9680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;
    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;
    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;
    const PROCESS_VTABLE: u32 = 0x010d_1508;
    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;
    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;
    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;
    const ROUTER_REGISTER: u32 = 0x00dd_9600;
    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];
    const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;
    #[test]
    fn hk_process_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d6_0bb0, viewer_ops::hkserverprocesshandler::hk_process_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( PROCESS_VTABLE,);

        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

            let this = e.mem.alloc(0x20);

args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_process_handler_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d6_0bd0, viewer_ops::hkserverprocesshandler::hk_process_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( _vtable,) = ( PROCESS_HANDLER_VTABLE,);

        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

            let this = e.mem.alloc(0x20);

args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkptoicontactpointviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::viewer_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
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
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    pub(crate) type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base() {
        Diff::new(entry!(0x00d6_8270, viewer_ops::hkptoicontactpointviewer::the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( callee,) = ( 0x00c9_3a20,);

        e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, callee, 5);
args![0x120u32, 0x5000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base_ov2() {
        Diff::new(entry!(0x00d6_82a0, viewer_ops::hkptoicontactpointviewer::the_listener_calls_forward_this_plus_eight_or_zero_for_a_null_base_ov2(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let ( callee,) = ( 0x00c9_1a20,);

        e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            log_double(e, &log, callee, 5);
args![0x120u32, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod support_99_add_geometry_replaces_word_four {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{viewer_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    const TAG: u32 = 0x7777;
    #[test]
    fn add_geometry_replaces_word_four() {
        Diff::new(entry!(0x00dd_c8e0, viewer_ops::support_99_add_geometry_replaces_word_four::add_geometry_replaces_word_four(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_geometry_instance_replaces_word_four() {
        Diff::new(entry!(0x00dd_c900, viewer_ops::support_99_add_geometry_replaces_word_four::add_geometry_instance_replaces_word_four(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn second_display_geometry_replaces_word_five() {
        Diff::new(entry!(0x00dd_c920, viewer_ops::support_99_add_geometry_replaces_word_four::second_display_geometry_replaces_word_five(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn first_display_geometry_replaces_word_four() {
        Diff::new(entry!(0x00dd_c940, viewer_ops::support_99_add_geometry_replaces_word_four::first_display_geometry_replaces_word_four(Ptr, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn set_geometry_color_replaces_word_three() {
        Diff::new(entry!(0x00dd_c960, viewer_ops::support_99_add_geometry_replaces_word_four::set_geometry_color_replaces_word_three(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn update_geometry_replaces_word_three() {
        Diff::new(entry!(0x00dd_c980, viewer_ops::support_99_add_geometry_replaces_word_four::update_geometry_replaces_word_three(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn remove_geometry_replaces_word_two() {
        Diff::new(entry!(0x00dd_c9a0, viewer_ops::support_99_add_geometry_replaces_word_four::remove_geometry_replaces_word_two(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_point_replaces_word_four() {
        Diff::new(entry!(0x00dd_ca10, viewer_ops::support_99_add_geometry_replaces_word_four::display_point_replaces_word_four(Ptr, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_line_replaces_word_five() {
        Diff::new(entry!(0x00dd_ca30, viewer_ops::support_99_add_geometry_replaces_word_four::display_line_replaces_word_five(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_triangle_replaces_word_six() {
        Diff::new(entry!(0x00dd_ca50, viewer_ops::support_99_add_geometry_replaces_word_four::display_triangle_replaces_word_six(Ptr, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32, 102u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_text_replaces_word_four() {
        Diff::new(entry!(0x00dd_ca70, viewer_ops::support_99_add_geometry_replaces_word_four::display_text_replaces_word_four(Ptr, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn display_3d_text_replaces_word_five() {
        Diff::new(entry!(0x00dd_ca90, viewer_ops::support_99_add_geometry_replaces_word_four::display_3d_text_replaces_word_five(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        e.map(0x0126_8000, 0x2000);
        e.set_global(PROCESS_ID, TAG);
        let handler = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x60);
        let process = e.mem.alloc(0x40);
        let this = process + 0x20;
        e.mem.set_u32(this - 8, handler);
        e.mem.set_u32(handler, vtable);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for slot in (0..0x48).step_by(4) {
            e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
            let seen = seen.clone();
            e.register_double(0x0900_0000 + slot, move |_, words| {
                let mut entry = vec![slot];
                entry.extend_from_slice(words);
                seen.borrow_mut().push(entry);
                Ret {
                    eax: 0xabcd,
                    ..Ret::default()
                }
            });
        }
        let ( this, _handler, _seen) = (this, handler, seen);
args![this, 17u32, 34u32, 51u32, 68u32, 85u32].to_vec()
}).run().assert_same();
    }
}
