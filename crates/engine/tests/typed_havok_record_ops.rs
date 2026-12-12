//! Profiling streams start full to exclude host clock readings from memory comparisons.
//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::{BhkNiCollisionObject, BhkPickData, BhkWorld};
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn new_collision_object(e: &mut Engine, flags: u16, world_object: u32) -> u32 {
        let object = e.mem.alloc(0x14);
        e.mem.set_u16(object + 0xc, flags);
        e.mem.set_u32(object + 0x10, world_object);
        object
    }
    fn new_request(e: &mut Engine, words: [u32; 5]) -> u32 {
        let request = e.mem.alloc(0x14);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(request + 4 * index as u32, *word);
        }
        request
    }
    fn object_with_slots(e: &mut Engine, slots: &[u32]) -> u32 {
        let table = e.mem.alloc(0x100);
        for slot in slots {
            e.mem.set_u32(table + slot, 0x7000_0000 + slot);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        object
    }
    fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn body_in_world(e: &mut Engine) -> (u32, u32, u32) {
        let havok_object = e.mem.alloc(0x100);
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 8, havok_object);
        let world_object = object_with_slots(e, &[0x40]);
        e.register_double(0x7000_0040, move |_, _| Ret {
            eax: body,
            ..Ret::default()
        });
        let collision_object = new_collision_object(e, 0, world_object);
        (collision_object, body, havok_object)
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
    const GLOBAL_PICK_LIMIT_ALTERNATE: u32 = 0x011a_fe78;
    const GLOBAL_PICK_LIMIT_NORMAL: u32 = 0x011a_fe74;
    const GLOBAL_PICK_LIMIT_SELECTOR: u32 = 0x0126_77cc;
    const GLOBAL_PROFILE_SLOT: u32 = 0x0126_835c;
    const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
    const PICK_CALC_TO: u32 = 0x0045_8840;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn pick_fixture(e: &mut Engine, world: u32) -> (Ptr<BhkWorld>, u32, u32) {
        let this = world_with(e, world);
        let pick = e.mem.alloc(0xb0);
        e.set_global(GLOBAL_PICK_COUNT_OVERRIDE, 0u8);
        e.set_global(GLOBAL_PICK_LIMIT_SELECTOR, 0u8);
        e.set_global(GLOBAL_PICK_LIMIT_NORMAL, 1.0f32);
        e.set_global(GLOBAL_WORLD_FLOAT, 0.5f32);
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(GLOBAL_PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a, [3]);
            ret(stream)
        });
        quiet(e, &[PICK_CALC_TO]);
        (this, pick, stream)
    }
    fn quiet(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
    }
    fn world_with(e: &mut Engine, hk_world: u32) -> Ptr<BhkWorld> {
        let this: Ptr<BhkWorld> = e.new_object();
        let mut slots = vec![0; 0x30];
        slots[0x94 / 4] = GETTER;
        e.put_vtable(0x0400_0000, &slots);
        e.mem.set_u32(this.addr(), 0x0400_0000);
        e.mem.set_u32(this.addr() + 0x98, hk_world);
        e.register_double(GETTER, |e, a| ret(e.mem.u32(a[0] + 0x98)));
        this
    }
    const GETTER: u32 = 0x0400_0094;

    #[test]
    fn sets_the_reset_flag() {
        Diff::new(entry!(
            0x00c6_6250,
            record_ops::bhkworld::sets_the_reset_flag(Ptr<BhkNiCollisionObject>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collision_object = new_collision_object(e, 0x8001, 0);
            args![collision_object, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_or_clears_the_active_flag() {
        Diff::new(entry!(
            0x00c6_6260,
            record_ops::bhkworld::sets_or_clears_the_active_flag(Ptr<BhkNiCollisionObject>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collision_object = new_collision_object(e, 0x8040, 0);
            let request = new_request(e, [0, 0, 0, 5, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_slot_b0_with_the_value_zero_and_the_flag() {
        Diff::new(entry!(
            0x00c6_6280,
            record_ops::bhkworld::calls_slot_b0_with_the_value_zero_and_the_flag(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collision_object = object_with_slots(e, &[0xb0]);
            let _log = recording_double(e, 0x7000_00b0, 0x99);
            let request = new_request(e, [0, 0, 0, 7, 9]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_slot_c0_with_the_flag() {
        Diff::new(entry!(
            0x00c6_62b0,
            record_ops::bhkworld::calls_slot_c0_with_the_flag(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collision_object = object_with_slots(e, &[0xc0]);
            let _log = recording_double(e, 0x7000_00c0, 0x98);
            let request = new_request(e, [0, 0, 0, 3, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_link() {
        Diff::new(entry!(
            0x00c6_6de0,
            record_ops::bhkworld::bhk_world_link(Ptr<BhkWorld>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            let world = e.mem.alloc(0x354);
            let table = 0x0400_0000;
            let mut slots = vec![0; 0x26];
            slots[0x94 / 4] = 0x0400_0094;
            e.put_vtable(table, &slots);
            e.mem.set_u32(this.addr(), table);
            e.register_double(0x0400_0094, move |_, _| ret(world));
            e.register_double(0x00c8_7c90, move |_, _| Ret::default());
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_has_active_items() {
        Diff::new(entry!(
            0x00c6_6f90,
            record_ops::bhkworld::bhk_world_has_active_items(Ptr<BhkWorld>) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            let world = e.mem.alloc(0x30);
            let mut slots = vec![0; 0x26];
            slots[0x94 / 4] = 0x0400_0094;
            e.put_vtable(0x0400_0000, &slots);
            e.mem.set_u32(this.addr(), 0x0400_0000);
            e.mem.set_u32(world + 0x2c, 3);
            e.register_double(0x0400_0094, move |_, _| ret(world));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_pick_data_get_hk_rigid_body() {
        Diff::new(entry!(
            0x00c6_6fd0,
            record_ops::bhkworld::bhk_pick_data_get_hk_rigid_body(Ptr<BhkPickData>) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkPickData> = e.new_object();
            let collidable = e.mem.alloc(0x20);
            e.set(this, BhkPickData::rootCollidable, Ptr::new(collidable));
            e.mem.set_u8(collidable + 0x18, 1);
            e.mem.set_i8(collidable + 0x10, 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_slot_a0_of_the_world_object() {
        Diff::new(entry!(
            0x00c6_7110,
            record_ops::bhkworld::calls_slot_a0_of_the_world_object(Ptr<BhkNiCollisionObject>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let world_object = object_with_slots(e, &[0xa0]);
            let _log = recording_double(e, 0x7000_00a0, 0);
            let _with_world = new_collision_object(e, 0, world_object);
            let without_world = new_collision_object(e, 0, 0);
            args![without_world, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hands_the_flag_to_the_world_object() {
        Diff::new(entry!(
            0x00c6_7130,
            record_ops::bhkworld::hands_the_flag_to_the_world_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = recording_double(e, 0x00c8_5d20, 0);
            let _with_world = new_collision_object(e, 0, 0x6000);
            let without_world = new_collision_object(e, 0, 0);
            let request = new_request(e, [0, 0, 0, 4, 0]);
            args![without_world, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_float_to_offset_94_of_the_havok_object() {
        Diff::new(entry!(
            0x00c6_7150,
            record_ops::bhkworld::copies_the_float_to_offset_94_of_the_havok_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (collision_object, _, _havok_object) = body_in_world(e);
            let request = new_request(e, [0, 0, 0, 1.5f32.to_bits(), 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_float_to_offset_90_of_the_havok_object() {
        Diff::new(entry!(
            0x00c6_7180,
            record_ops::bhkworld::copies_the_float_to_offset_90_of_the_havok_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (collision_object, _, _havok_object) = body_in_world(e);
            let request = new_request(e, [0, 0, 0, 2.5f32.to_bits(), 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hands_the_flag_to_the_body() {
        Diff::new(entry!(
            0x00c6_71b0,
            record_ops::bhkworld::hands_the_flag_to_the_body(Ptr<BhkNiCollisionObject>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = recording_double(e, 0x0056_1580, 0);
            let (collision_object, _, _) = body_in_world(e);
            let request = new_request(e, [0, 0, 0, 6, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn leaves_an_empty_scene_object_and_a_null_scene_object_alone() {
        Diff::new(entry!(
            0x00c6_71f0,
            record_ops::bhkworld::leaves_an_empty_scene_object_and_a_null_scene_object_alone(
                Ptr<BhkNiCollisionObject>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let scene_object = e.mem.alloc(0x40);
            let collision_object = new_collision_object(e, 0, 0);
            e.mem.set_u32(collision_object + 8, scene_object);
            args![collision_object, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hands_the_value_to_the_world_object() {
        Diff::new(entry!(
            0x00c6_7240,
            record_ops::bhkworld::hands_the_value_to_the_world_object(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = recording_double(e, 0x00c8_5ce0, 0);
            let _with_world = new_collision_object(e, 0, 0x6000);
            let without_world = new_collision_object(e, 0, 0);
            let request = new_request(e, [0, 0, 0, 0x1234, 0]);
            args![without_world, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn without_a_havok_object_only_clears_the_request_byte() {
        Diff::new(entry!(
            0x00c6_7260,
            record_ops::bhkworld::without_a_havok_object_only_clears_the_request_byte(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (collision_object, body, _) = body_in_world(e);
            e.mem.set_u32(body + 8, 0);
            let _log = recording_double(e, 0x00c9_bff0, 0);
            let request = new_request(e, [0, 1, 0, 5, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn without_a_havok_object_only_updates_the_filter() {
        Diff::new(entry!(
            0x00c6_72a0,
            record_ops::bhkworld::without_a_havok_object_only_updates_the_filter(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let world_object = object_with_slots(e, &[0xc4]);
            let _update = recording_double(e, 0x7000_00c4, 0);
            let _lock = recording_double(e, 0x00a2_9680, 0);
            let collision_object = new_collision_object(e, 0, world_object);
            let request = new_request(e, [0, 0, 0, 0, 5]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_or_clears_bit_6_of_the_body_flags() {
        Diff::new(entry!(
            0x00c6_8990,
            record_ops::bhkworld::sets_or_clears_bit_6_of_the_body_flags(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (collision_object, body, _) = body_in_world(e);
            e.mem.set_u32(body + 0x10, 0x8000_0001);
            let request = new_request(e, [0, 0, 0, 1, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn needs_a_world_object_and_a_body() {
        Diff::new(entry!(
            0x00c6_89c0,
            record_ops::bhkworld::needs_a_world_object_and_a_body(Ptr<BhkNiCollisionObject>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let without_world = new_collision_object(e, 0, 0);
            args![without_world, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_set_debug_object_color() {
        Diff::new(entry!(
            0x00c6_8e30,
            record_ops::bhkworld::bhk_world_set_debug_object_color(Ptr<BhkWorld>, Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this: Ptr<BhkWorld> = e.new_object();
            let array = this.addr() + 0x7c;
            let wrapper = e.mem.alloc(0x40);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 8, wrapper);
            let allocator = 0x0766_0000;
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 0x8000_0002);
            args![this, object, 0xff00_00ffu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_pick_object() {
        Diff::new(entry!(
            0x00c6_96d0,
            record_ops::bhkworld::bhk_world_pick_object(Ptr<BhkWorld>, Ptr) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, pick, _stream) = pick_fixture(e, 0);
            e.set_global(GLOBAL_WORLD_FLOAT, 2.0f32);
            e.set_global(GLOBAL_PICK_LIMIT_ALTERNATE, 5.0f32);
            for offset in [0x70, 0x80] {
                e.mem.set_u32(pick + offset, 5);
            }
            args![this, pick].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkNiCollisionObject;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1010;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const ROTATION_EPSILON: u32 = 0x0101_7d00;
    const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
    fn collision_object(e: &mut Engine) -> Ptr<BhkNiCollisionObject> {
        e.new_object::<BhkNiCollisionObject>()
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_IS_EQUAL: u32 = 0x00a8_1060;
    const BASE_CONSTRUCTOR: u32 = 0x00a8_0fa0;
    const BASE_CONSTRUCTOR_WITH_SCENE_OBJECT: u32 = 0x00a8_10d0;
    const BASE_SAVE_BINARY: u32 = 0x00a8_1040;
    fn stream_fixture(e: &mut Engine) -> (u32, u32) {
        let stream = object_with_slots(e, 0x300, &[(0x30, 0x7000_0030)]);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, 0x7000_0008);
        e.mem.set_u32(io + 0xc, 0x7000_000c);
        (stream, io)
    }
    const BASE_ADD_VIEWER_STRINGS: u32 = 0x00a8_1160;
    const CLASS_RTTI: u32 = 0x0126_7b70;
    const FORMAT_TEXT: u32 = 0x0040_6d00;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
    const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const THREAD_CONTEXT: u32 = 0x2b4;
    #[test]
    fn bhk_ni_collision_object_register_streamables() {
        Diff::new(entry!(
            0x00c6_b730,
            record_ops::bhknicollisionobject::bhk_ni_collision_object_register_streamables(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
                -> u8
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(0x7000_0054, |_, _| ret(0));
            e.register(BASE_REGISTER_STREAMABLES, |_, _| ret(1));
            let body = object_with_slots(e, 0x20, &[(0x54, 0x7000_0054)]);
            let this = collision_object(e);
            e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
            args![this, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_is_equal() {
        Diff::new(entry!(
            0x00c6_b760,
            record_ops::bhknicollisionobject::bhk_ni_collision_object_is_equal(
                Ptr<BhkNiCollisionObject>,
                Ptr<BhkNiCollisionObject>,
            ) -> u8
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(BASE_IS_EQUAL, |_, _| ret(0));
            let this = collision_object(e);
            let other = collision_object(e);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn both_constructors_set_vtable_flags_and_count() {
        Diff::new(entry!(
            0x00c6_b910,
            record_ops::bhknicollisionobject::both_constructors_set_vtable_flags_and_count(
                Ptr<BhkNiCollisionObject>,
            )
                -> Ptr<
                BhkNiCollisionObject,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(BASE_CONSTRUCTOR, |_, _| ret(0));
            e.register(BASE_CONSTRUCTOR_WITH_SCENE_OBJECT, |_, _| ret(0));
            e.mem.set_u32(OBJECT_COUNT, 5);
            let this = collision_object(e);
            e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x77));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_q_keyframe() {
        Diff::new(entry!(
            0x00c6_c1d0,
            record_ops::bhknicollisionobject::bhk_ni_collision_object_q_keyframe(
                Ptr<BhkNiCollisionObject>,
            )
                -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let this = collision_object(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_save_binary() {
        Diff::new(entry!(
            0x00c6_c380,
            record_ops::bhknicollisionobject::bhk_ni_collision_object_save_binary(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(BASE_SAVE_BINARY, |_, _| ret(0));
            e.register(0x7000_000c, |_, _| ret(2));
            e.register(0x7000_0030, |_, _| ret(0));
            let (stream, _io) = stream_fixture(e);
            let this = collision_object(e);
            e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x4242));
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_collision_object_add_viewer_strings() {
        Diff::new(entry!(
            0x00c6_c430,
            record_ops::bhknicollisionobject::bhk_ni_collision_object_add_viewer_strings(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(OBJECT_COUNT, 0x20);
            e.map(EMPTY_FIXED_STRING, 4);
            e.map(ROTATION_EPSILON, 4);
            e.map(TRANSLATION_EPSILON, 4);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let context = e.tls() + THREAD_CONTEXT;
            e.mem.set_u32(context, 0x31);
            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_ADD_VIEWER_STRINGS, |_, _| ret(0));
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(FORMAT_TEXT, |_, _| ret(0));
            e.register(NI_GET_VIEWER_STRING_TEXT, |_, _| ret(0xb000));

            e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| ret(a[0]));
            e.register(STRINGS_GROW, |_, _| ret(0));
            let stored = Rc::new(RefCell::new(Vec::new()));
            let seen = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[2]));
                ret(0)
            });
            e.register(0x7000_00b4, |_, _| ret(1));
            let scene = e.mem.alloc(0x100);
            e.mem.set_f32(scene + 0x80, -0.5);
            let this = object_with_slots(e, 0x14, &[(0xb4, 0x7000_00b4)]);
            let this = Ptr::<BhkNiCollisionObject>::new(this);
            e.set(this, BhkNiCollisionObject::m_uFlags, 0x45);
            e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(scene));
            e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x6000));
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 20);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkpcollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkNiCollisionObject;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOX_FACTOR: u32 = 0x0101_2054;
    const CLASS_RTTI: u32 = 0x0126_8168;
    const HALF: u32 = 0x0101_6248;
    const HAVOK_SCALE: u32 = 0x0126_8170;
    const LOCK: u32 = 0x0126_7b80;
    fn collision_object(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiCollisionObject> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const REFRESH_LOCAL_TRANSFORM: u32 = 0x00a6_8bf0;
    const BASE_CONSTRUCTOR: u32 = 0x00c6_b910;
    const BASE_COPY_MEMBERS: u32 = 0x00c6_ba30;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_ADD_VIEWER_STRINGS: u32 = 0x00c6_c430;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_p_collision_object_hk_to_ni_transform() {
        Diff::new(entry!(
            0x00c8_8020,
            record_ops::bhkpcollisionobject::bhk_p_collision_object_hk_to_ni_transform(
                Ptr<BhkNiCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.register(0x7000_00b8, |_, _| Ret::default());
            let this = collision_object(e, &[(0xb8, 0x7000_00b8)]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_ni_to_hk_transform() {
        Diff::new(entry!(
            0x00c8_80f0,
            record_ops::bhkpcollisionobject::bhk_p_collision_object_ni_to_hk_transform(
                Ptr<BhkNiCollisionObject>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.register(REFRESH_LOCAL_TRANSFORM, |_, _| Ret::default());
            let this = collision_object(e, &[]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_create_clone() {
        Diff::new(entry!(
            0x00c8_8210,
            record_ops::bhkpcollisionobject::bhk_p_collision_object_create_clone(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
                -> Ptr<
                BhkNiCollisionObject,
            >
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.register(BASE_CONSTRUCTOR, |_, _| Ret::default());
            e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
            let block = e.mem.alloc(0x14);
            e.register_double(OPERATOR_NEW, move |_, _| ret(block));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let this = collision_object(e, &[]);
            args![this, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_p_collision_object_add_viewer_strings() {
        Diff::new(entry!(
            0x00c8_82c0,
            record_ops::bhkpcollisionobject::bhk_p_collision_object_add_viewer_strings(
                Ptr<BhkNiCollisionObject>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c6_c430])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HALF, 4);
            e.map(HAVOK_SCALE, 4);
            e.map(BOX_FACTOR, 4);
            e.map(LOCK, 8);
            e.map(CLASS_RTTI, 4);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f32(HAVOK_SCALE, 0.25);
            e.mem.set_f32(BOX_FACTOR, -1.0);

            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            e.register(BASE_ADD_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = stored.clone();
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            let this = collision_object(e, &[]);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem.set_u16(strings + 0xa, 1);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbody {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkRigidBody;
    use engine_typed::havok::{record_ops, HAVOK};
    const WORLD_OBJECT_IS_EQUAL: u32 = 0x00c8_5800;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }
    fn set_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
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

    const COORDINATE_JACK_SIZE: u32 = 0x0105_0c48;
    const CREATE_COORDINATE_JACK: u32 = 0x00c5_9200;
    const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
    const WORLD_OBJECT_CREATE_DISPLAY_GEOMETRY: u32 = 0x00c8_5d70;
    #[test]
    fn bhk_rigid_body_is_equal() {
        Diff::new(entry!(
            0x00c8_ccc0,
            record_ops::bhkrigidbody::bhk_rigid_body_is_equal(
                Ptr<BhkRigidBody>,
                Ptr<BhkRigidBody>,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let a = e.new_object::<BhkRigidBody>();
            let b = e.new_object::<BhkRigidBody>();
            e.set(a, BhkRigidBody::iFlags, 0x44);
            e.set(b, BhkRigidBody::iFlags, 0x44);
            e.register(WORLD_OBJECT_IS_EQUAL, |_, _| ret(1));
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_get_transform() {
        Diff::new(entry!(
            0x00c8_d280,
            record_ops::bhkrigidbody::bhk_rigid_body_get_transform(Ptr<BhkRigidBody>, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, hk) = rigid_body(e, &[]);
            let out = e.mem.alloc(0x40);
            for row in 0..4 {
                set_vector(e, hk + 0xf0 + 0x10 * row, [row as f32; 4]);
            }
            args![body, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_create_display_geometry() {
        Diff::new(entry!(
            0x00c8_d2f0,
            record_ops::bhkrigidbody::bhk_rigid_body_create_display_geometry(
                Ptr<BhkRigidBody>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _) = rigid_body(e, &[(0xec, 0x0900_00ec)]);
            e.register(0x0900_00ec, |e, a| {
                set_vector(e, a[1], [1.0, 2.0, 3.0, 9.0]);
                Ret::default()
            });
            e.register(NI_POINT3_FROM_VECTOR, |e, a| {
                for lane in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, value);
                }
                Ret::default()
            });
            e.set_global(COORDINATE_JACK_SIZE, 6.0f32);
            let jack = e.mem.alloc(0x80);
            e.register_double(CREATE_COORDINATE_JACK, move |_, _| ret(jack));
            e.register(0x0900_00dc, |_, _| Ret::default());
            let _node = object(e, &[(0xdc, 0x0900_00dc)]);
            e.register(WORLD_OBJECT_CREATE_DISPLAY_GEOMETRY, |_, _| ret(0));
            args![body, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdebugdisplay {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkDebugDisplay;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const DISPLAY_LINE: u32 = 0x00c9_86c0;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const TRANSFORM_POINT: u32 = 0x00c7_f7a0;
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
    fn install_transform(e: &mut Engine, address: u32) {
        e.register(address, |e, a| {
            let marker = e.mem.f32(a[1]);
            let mut v = load_vec(e, a[2]);
            v[0] += marker;
            store_vec(e, a[0], v);
            Ret::default()
        });
    }
    fn record_lines(e: &mut Engine, address: u32) -> Lines {
        let lines: Lines = Rc::default();
        let kept = Rc::clone(&lines);
        e.register_double(address, move |e, a| {
            kept.borrow_mut()
                .push((a.to_vec(), load_vec(e, a[1]), load_vec(e, a[2])));
            Ret::default()
        });
        lines
    }
    fn transform_with_marker(e: &mut Engine, marker: f32) -> u32 {
        let at = aligned(e, 0x40);
        e.mem.set_f32(at, marker);
        at
    }
    fn vector_at(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = aligned(e, 0x10);
        store_vec(e, at, v);
        at
    }
    type Line = (Vec<u32>, [f32; 4], [f32; 4]);
    type Lines = Rc<RefCell<Vec<Line>>>;
    const SLOTS: u32 = 0x4a00_0000;
    fn aligned(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const DISPLAY_AXES: u32 = 0x00c9_8b60;
    type Axes = Rc<RefCell<Vec<(Vec<u32>, [f32; 4])>>>;
    fn record_axes(e: &mut Engine) -> Axes {
        let seen: Axes = Rc::default();
        let kept = Rc::clone(&seen);
        e.register_double(DISPLAY_AXES, move |e, a| {
            kept.borrow_mut().push((a.to_vec(), load_vec(e, a[1])));
            Ret::default()
        });
        seen
    }
    const TRANSFORM_POINT_BY_ROWS: u32 = 0x00c7_f640;
    #[test]
    fn the_transformed_line_puts_both_points_through_the_transform() {
        Diff::new(entry!(0x00c9_8780, record_ops::hkdebugdisplay::the_transformed_line_puts_both_points_through_the_transform(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                install_transform(e, TRANSFORM_POINT);
                let _lines = record_lines(e, DISPLAY_LINE);
                let transform = transform_with_marker(e, 10.0);
                let from = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                let to = vector_at(e, [5.0, 6.0, 7.0, 8.0]);
                args![this, transform, from, to, 0xffu32, 3u32, 4u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_axes_cross_runs_a_line_through_the_centre_along_each_axis() {
        Diff::new(entry!(0x00c9_8b60, record_ops::hkdebugdisplay::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(Ptr<HkDebugDisplay>, u32, f32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                let _lines = record_lines(e, DISPLAY_LINE);
                let centre = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                args![this, centre, 0.5f32, 0xabu32, 1u32, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_transformed_axes_draw_the_axes_through_the_transformed_point() {
        Diff::new(entry!(0x00c9_8be0, record_ops::hkdebugdisplay::the_transformed_axes_draw_the_axes_through_the_transformed_point(Ptr<HkDebugDisplay>, u32, u32, f32, u32, u32, u32)))

            .goes_by_address(&[0x00c9_8b60]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                install_transform(e, TRANSFORM_POINT);
                let _seen = record_axes(e);
                let transform = transform_with_marker(e, 10.0);
                let point = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                args![this, transform, point, 0.25f32, 0xcdu32, 5u32, 6u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_row_transformed_axes_use_the_other_transform_routine() {
        Diff::new(entry!(0x00c9_8c30, record_ops::hkdebugdisplay::the_row_transformed_axes_use_the_other_transform_routine(Ptr<HkDebugDisplay>, u32, u32, f32, u32, u32, u32)))

            .goes_by_address(&[0x00c7_f640,0x00c9_8b60]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (this, _, _) = display_with(e, 0);
                install_transform(e, TRANSFORM_POINT_BY_ROWS);
                e.register(TRANSFORM_POINT, |_, _| {
                    panic!("the wrong transform routine")
                });
                let _seen = record_axes(e);
                let transform = transform_with_marker(e, 20.0);
                let point = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
                args![this, transform, point, 0.5f32, 0xefu32, 7u32, 8u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn removing_the_last_handler_just_lowers_the_count() {
        Diff::new(entry!(
            0x00c9_9590,
            record_ops::hkdebugdisplay::removing_the_last_handler_just_lowers_the_count(
                Ptr<HkDebugDisplay>,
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

            let (this, _, handlers) = display_with(e, 3);
            args![this, handlers[2]].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpboxshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpBoxShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn extents(e: &mut Engine, v: [u32; 4]) -> u32 {
        let address = e.mem.alloc(0x10);
        for (lane, word) in v.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, word);
        }
        address
    }
    const CORNER_SIGNS: u32 = 0x010c_7030;
    const HALF_EXTENTS: u32 = 0x20;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SIGN_MASK: u32 = 0x010c_44d0;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    const SIGNS: [[f32; 4]; 8] = [
        [1.0, 1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [-1.0, -1.0, -1.0, 1.0],
    ];
    fn the_box(e: &mut Engine) -> Ptr<HkpBoxShape> {
        let this = e.new_object::<HkpBoxShape>();
        store_vec(e, this.addr() + HALF_EXTENTS, [1.0, 2.0, 3.0, 4.0]);
        e.set(this, HkpBoxShape::m_radius, 0.5);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }
    fn bits(values: [f32; 4]) -> [u32; 4] {
        values.map(f32::to_bits)
    }
    #[test]
    fn hkp_box_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00c9_db60,
            record_ops::hkpboxshape::hkp_box_shape_calc_content_statistics(
                Ptr<HkpBoxShape>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.new_object::<HkpBoxShape>();
            args![this, 0x1111u32, 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn half_extent_setter_follows_the_flag_tests_for_nan() {
        Diff::new(entry!(
            0x00c9_db90,
            record_ops::hkpboxshape::half_extent_setter_follows_the_flag_tests_for_nan(
                Ptr<HkpBoxShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.new_object::<HkpBoxShape>();
            let nan = 0x7f80_0001;
            let _nan_bits = 0x7fc0_0001;

            let half = extents(e, [1.0f32.to_bits(), nan, 0.5f32.to_bits(), 0]);
            args![this, half].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00c9_dbf0,
            record_ops::hkpboxshape::hkp_box_shape_get_first_vertex(Ptr<HkpBoxShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let out = e.mem.alloc(16);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00c9_dcb0,
            record_ops::hkpboxshape::hkp_box_shape_get_centre_impl(Ptr<HkpBoxShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let out = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(
            0x00c9_dcd0,
            record_ops::hkpboxshape::hkp_box_shape_convert_vertex_ids_to_vertices_impl(
                Ptr<HkpBoxShape>,
                Ptr,
                i32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let ids = e.mem.alloc(8);
            e.mem.set_u16(ids, 5);
            e.mem.set_u16(ids + 2, 0);
            let out = e.mem.alloc(32);
            args![this, ids, 2i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_get_collision_spheres_impl() {
        Diff::new(entry!(
            0x00c9_dd30,
            record_ops::hkpboxshape::hkp_box_shape_get_collision_spheres_impl(
                Ptr<HkpBoxShape>,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (i, signs) in SIGNS.iter().enumerate() {
                store_vec(e, CORNER_SIGNS + 0x10 * i as u32, *signs);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.set_global(MINUS_ONE, -1.0f32);

            let this = the_box(e);
            let out = e.mem.alloc(0x80);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_box_shape_construct() {
        Diff::new(entry!(
            0x00c9_ddb0,
            record_ops::hkpboxshape::hkp_box_shape_construct(
                Ptr<HkpBoxShape>,
                Ptr,
                f32,
            ) -> Ptr<HkpBoxShape>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = e.new_object::<HkpBoxShape>();
            let half = extents(e, bits([3.0, 1.5, 2.0, 7.0]));
            args![this, half, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollpenetrationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkRagdollPenetrationUtil;
    use engine_typed::havok::{record_ops, HAVOK};

    #[test]
    fn construction_empties_the_util_and_keeps_its_group() {
        Diff::new(entry!(0x00ca_0dc0, record_ops::bhkragdollpenetrationutil::construction_empties_the_util_and_keeps_its_group(Ptr<BhkRagdollPenetrationUtil>) -> Ptr<BhkRagdollPenetrationUtil>))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let util = e.new_object::<BhkRagdollPenetrationUtil>();
                for offset in (0..0x30).step_by(4) {
                    e.mem.set_u32(util.addr() + offset, 0xaaaa_aaaa);
                }
                e.mem.set_u32(util.addr() + 8, 0);
                args![util].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{record_ops, HAVOK};
    fn shape_with_data(e: &mut Engine) -> (u32, u32) {
        let shape = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(shape + 0x84, data);
        (shape, data)
    }
    #[test]
    fn hk_packed_ni_tri_strips_shape_get_collision_filter_info() {
        Diff::new(entry!(0x00ca_3670, record_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_get_collision_filter_info(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[7,0x0100_0005,0x0200_0000,0xff00_0000])]).setup(|e,c|{let key=c.word(0);
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (shape, data) = shape_with_data(e);
                let sub_parts = e.mem.alloc(0x24);
                e.mem.set_u16(data + 0x10, 2);
                e.mem.set_u32(data + 0x24, sub_parts);
                e.mem.set_u32(sub_parts, 0x11);
                e.mem.set_u32(sub_parts + 0xc, 0x22);
                let container = shape + 0x10;
                args![container, key].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::TriStripsShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONSTRUCT_TRIANGLE_SHAPE: u32 = 0x00ca_39a0;
    const DATA_STRIP_COUNT: u32 = 0x44;
    const DATA_STRIP_LENGTHS: u32 = 0x48;
    const DATA_VERTICES: u32 = 0x20;
    const GET_STRIP_LISTS: u32 = 0x00a7_5f10;
    const VERTEX_SCALE: u32 = 0x0126_82c8;
    fn constructor_double(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(vec![]));
        let sink = calls.clone();
        e.register_double(CONSTRUCT_TRIANGLE_SHAPE, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        calls
    }
    fn setup(e: &mut Engine, lists: &[u16]) -> Ptr<TriStripsShape> {
        e.map(0x0126_8000, 0x1000);
        e.set_global(VERTEX_SCALE, 2.0f32);
        let this: Ptr<TriStripsShape> = e.new_object();
        let table = e.mem.alloc(16);
        e.mem.set_u32(table + 12, 0xabcd);
        let data = e.mem.alloc(0x60);
        e.mem.set_u32(table + 8, data);
        e.set(this, TriStripsShape::m_entries, Ptr::new(table));
        e.set(this, TriStripsShape::m_scale_x, 1.0);
        e.set(this, TriStripsShape::m_scale_y, 10.0);
        e.set(this, TriStripsShape::m_scale_z, 100.0);
        e.set(this, TriStripsShape::m_scale_w, 5.0);
        e.set(this, TriStripsShape::m_radius, 0.25);
        let vertices = e.mem.alloc(12 * 8);
        for k in 0..8u32 {
            e.mem.set_f32(vertices + 12 * k, k as f32);
            e.mem.set_f32(vertices + 12 * k + 4, k as f32 + 0.5);
            e.mem.set_f32(vertices + 12 * k + 8, -(k as f32));
        }
        e.mem.set_u32(data + DATA_VERTICES, vertices);
        e.mem.set_u16(data + DATA_STRIP_COUNT, 2);
        let lengths = e.mem.alloc(4);
        e.mem.set_u16(lengths, 5);
        e.mem.set_u16(lengths + 2, 4);
        e.mem.set_u32(data + DATA_STRIP_LENGTHS, lengths);
        let strips = e.mem.alloc(2 * lists.len() as u32);
        for (i, index) in lists.iter().enumerate() {
            e.mem.set_u16(strips + 2 * i as u32, *index);
        }
        e.mem.set_u32(data + 0x4c, strips);
        e.register(GET_STRIP_LISTS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x4c),
            ..Ret::default()
        });
        this
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn a_triangle_of_the_first_strip_is_scaled_into_the_shape() {
        Diff::new(entry!(0x00ca_45b0, record_ops::support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape::a_triangle_of_the_first_strip_is_scaled_into_the_shape(Ptr<TriStripsShape>, u32, Ptr) -> Ptr))

            .goes_by_address(&[0x00ca_39a0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = setup(e, &[0, 1, 2, 3, 4, 5, 6, 7, 1]);
                let _calls = constructor_double(e);
                let shape = e.mem.alloc(0x60);

                let key = 0x0010_0001u32;
                args![this, key, shape].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_second_word_of_the_record_is_picked_by_the_top_bits() {
        Diff::new(entry!(0x00ca_4780, record_ops::support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape::the_second_word_of_the_record_is_picked_by_the_top_bits(Ptr<TriStripsShape>, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = setup(e, &[0; 9]);
                let key = 0x0010_0005u32;
                args![this, key].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhkpackednitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkPackedNiTriStripsShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DISPLAY_SCALE: u32 = 0x011b_1864;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_82d8;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    const UNIT_SCALE: u32 = 0x0101_2068;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPackedNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
    fn shape(e: &mut Engine) -> Ptr<BhkPackedNiTriStripsShape> {
        e.new_object::<BhkPackedNiTriStripsShape>()
    }
    const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
    fn havok_with_parts(e: &mut Engine, parts: &[(u32, u32, u32)]) -> (u32, u32) {
        let havok = e.mem.alloc(0xb0);
        let data = e.mem.alloc(0x40);
        let table = e.mem.alloc(12 * parts.len() as u32 + 12);
        for (index, (word, vertices, material)) in parts.iter().enumerate() {
            let record = table + 12 * index as u32;
            e.mem.set_u32(record, *word);
            e.mem.set_u32(record + 4, *vertices);
            e.mem.set_u32(record + 8, *material);
        }
        e.mem.set_u16(data + 0x10, parts.len() as u16);
        e.mem.set_u32(data + 0x24, table);
        e.mem.set_u32(havok + 0x84, data);
        (havok, data)
    }
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const CLASS_RTTI: u32 = 0x0126_82dc;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
    const NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
    const PART_ADD_VIEWER_STRINGS: u32 = 0x00c8_49b0;
    const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
    fn install_string_array_doubles(e: &mut Engine) {
        e.register(STRINGS_GROW, |_, _| ret(0));
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            let data = e.mem.u32(a[0] + 4);
            e.mem.set_u32(data + 4 * a[1], text);
            e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
            let count = e.mem.u16(a[0] + 0xc);
            e.mem.set_u16(a[0] + 0xc, count + u16::from(text != 0));
            ret(0)
        });
    }
    fn strings_fixture(e: &mut Engine, capacity: u16) -> u32 {
        let strings = e.mem.alloc(0x10);
        let data = e.mem.alloc(4 * u32::from(capacity) + 4);
        e.mem.set_u32(strings + 4, data);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xe, 4);
        strings
    }
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    #[test]
    fn bhk_packed_ni_tri_strips_shape_copy_members() {
        Diff::new(entry!(
            0x00ca_5460,
            record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_copy_members(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(UNIT_SCALE, 4);
            e.map(DISPLAY_SCALE, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_f32(UNIT_SCALE, 1.0);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(SHAPE_COPY_MEMBERS, |_, _| ret(0));
            let cinfo = aligned_block(e, 0x30);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(cinfo + 0x10 + 4 * lane as u32, value);
            }
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 0.5);
            args![this, 0x4000u32, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_register_streamables() {
        Diff::new(entry!(0x00ca_54c0, record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_register_streamables(Ptr<BhkPackedNiTriStripsShape>, Ptr) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(OBJECT_COUNT, 0x10);
                e.map(UNIT_SCALE, 4);
                e.map(DISPLAY_SCALE, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_f32(UNIT_SCALE, 1.0);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                e.register(OBJECT_REGISTER_STREAMABLES, |_, _| ret(1));
                e.register(0x7000_0054, |_, _| ret(0));
                let data = object_with_slots(e, 0x40, &[(0x54, 0x7000_0054)]);
                let havok = e.mem.alloc(0xb0);
                e.mem.set_u32(havok + 0x84, data);
                let this = shape(e);
                e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_is_equal() {
        Diff::new(entry!(
            0x00ca_54f0,
            record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_is_equal(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr<BhkPackedNiTriStripsShape>,
            )
                -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(UNIT_SCALE, 4);
            e.map(DISPLAY_SCALE, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_f32(UNIT_SCALE, 1.0);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(SHAPE_IS_EQUAL, |_, _| ret(1));
            let (first_havok, _) = havok_with_parts(e, &[]);
            let (second_havok, _) = havok_with_parts(e, &[]);
            let this = shape(e);
            let other = shape(e);
            e.set(
                this,
                BhkPackedNiTriStripsShape::phkObject,
                Ptr::new(first_havok),
            );
            e.set(
                other,
                BhkPackedNiTriStripsShape::phkObject,
                Ptr::new(second_havok),
            );
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_q_sub_material() {
        Diff::new(entry!(0x00ca_5540, record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_q_sub_material(Ptr<BhkPackedNiTriStripsShape>, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,0x0100_0abc,0x0200_0000,u32::MAX])]).setup(|e,c|{let index=c.word(0);
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(OBJECT_COUNT, 0x10);
                e.map(UNIT_SCALE, 4);
                e.map(DISPLAY_SCALE, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_f32(UNIT_SCALE, 1.0);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                let (havok, _) = havok_with_parts(e, &[(0, 4, 0x21), (0, 4, 0x22)]);
                let this = shape(e);
                e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
                e.set(this, BhkPackedNiTriStripsShape::eMaterial, 0x1234_5645);
                args![this, index].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_save_binary() {
        Diff::new(entry!(
            0x00ca_59d0,
            record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_save_binary(
                Ptr<BhkPackedNiTriStripsShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(UNIT_SCALE, 4);
            e.map(DISPLAY_SCALE, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_f32(UNIT_SCALE, 1.0);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(SHAPE_SAVE_BINARY, |_, _| ret(0));
            e.register(0x7000_00b4, |e, a| {
                e.mem.set_u8(a[1], 1);
                ret(0)
            });
            e.register(0x7000_00a4, |_, _| ret(0));
            e.register(0x7000_0030, |_, _| ret(0));
            let written = Rc::new(RefCell::new(Vec::new()));
            let sink = written.clone();
            e.register_double(0x7000_000c, move |e, a| {
                sink.borrow_mut()
                    .push((a[2], e.mem.u32(a[1]), e.mem.u32(a[3])));
                ret(a[2])
            });
            let stream = object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
            let io = e.mem.alloc(0x20);
            e.mem.set_u32(io + 0xc, 0x7000_000c);
            e.mem.set_u32(io + 4, 10);
            e.mem.set_u32(stream + 0x250, io);
            let (havok, _data) = havok_with_parts(e, &[]);
            e.mem.set_u32(havok + 0xa0, 0x7f80_0001);
            e.mem.set_u32(havok + 0x90, 0x1234);
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
            e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_packed_ni_tri_strips_shape_get_viewer_strings() {
        Diff::new(entry!(0x00ca_5b20, record_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_get_viewer_strings(Ptr<BhkPackedNiTriStripsShape>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(OBJECT_COUNT, 0x10);
                e.map(UNIT_SCALE, 4);
                e.map(DISPLAY_SCALE, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_f32(UNIT_SCALE, 1.0);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x33);
                e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
                install_string_array_doubles(e);
                e.register(SHAPE_GET_VIEWER_STRINGS, |_, _| ret(0));
                e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
                e.register(NI_GET_VIEWER_STRING_NUMBER, |_, a| ret(a[0] + a[1]));
                e.register(NI_GET_VIEWER_STRING_MATERIAL, |_, a| {
                    ret(a[0] + a[1] + 0x1000)
                });
                let part_words = Rc::new(RefCell::new(Vec::new()));
                let seen_words = part_words.clone();
                e.register_double(PART_ADD_VIEWER_STRINGS, move |e, a| {
                    seen_words.borrow_mut().push(e.mem.u32(a[0]));
                    ret(0)
                });
                let parts: Vec<(u32, u32, u32)> =
                    (0..7).map(|index| (0xa0 + index, 3, index)).collect();
                let (havok, _) = havok_with_parts(e, &parts);
                let this = shape(e);
                e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
                let strings = strings_fixture(e, 40);
                args![this, strings].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn link_object_stores_the_linked_object_as_a_counted_pointer() {
        Diff::new(entry!(0x00cc_c3b0, record_ops::bhkpackednitristripsshape::link_object_stores_the_linked_object_as_a_counted_pointer(Ptr<BhkPackedNiTriStripsShape>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(OBJECT_COUNT, 0x10);
                e.map(UNIT_SCALE, 4);
                e.map(DISPLAY_SCALE, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_f32(UNIT_SCALE, 1.0);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                e.register(0x7000_0004, |_, _| ret(0));
                e.register(SHAPE_LINK_OBJECT, |_, _| ret(0));
                let old = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
                e.mem.set_u32(old + 4, 1);
                let object = e.mem.alloc(0x10);
                e.mem.set_u32(object + 4, 1);
                e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| ret(object));
                let cinfo = e.mem.alloc(0x30);
                e.mem.set_u32(cinfo + 4, old);
                e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
                let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
                args![this, 0x6000u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkNiTriStripsShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_DESTRUCTOR_BODY: u32 = 0x00cd_2de0;
    const CINFO_FLOAT: u32 = 0x010c_72c0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LOGGER: u32 = 0x0126_8360;
    const OBJECT_COUNT: u32 = 0x0126_82e4;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape(e: &mut Engine) -> Ptr<BhkNiTriStripsShape> {
        e.new_object::<BhkNiTriStripsShape>()
    }
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiTriStripsShape> {
        Ptr::new(object_with_slots(e, 0x14, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    const OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
    fn havok_with_parts(e: &mut Engine, parts: &[(u32, u32)]) -> u32 {
        let havok = e.mem.alloc(0xb0);
        let array = e.mem.alloc(8 * parts.len() as u32 + 8);
        for (index, (data, word)) in parts.iter().enumerate() {
            e.mem.set_u32(array + 8 * index as u32, *data);
            e.mem.set_u32(array + 8 * index as u32 + 4, *word);
        }
        e.mem.set_u32(havok + 0x98, array);
        e.mem.set_u32(havok + 0xa0, parts.len() as u32);
        havok
    }
    const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const NI_TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
    const NI_TRI_STRIPS_RTTI: u32 = 0x011f_4a70;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const PREPARE_DEBUG_GEOMETRY: u32 = 0x00c8_11f0;
    const SET_NAME: u32 = 0x00a5_b950;
    const STRING_BLOCK: u32 = 0x7800_0000;
    const STRING_HANDLE: u32 = STRING_BLOCK + 8;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
    const OPERATOR_DELETE: u32 = 0x00aa_10f0;
    const CLASS_RTTI: u32 = 0x0126_82e8;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
    const NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
    const PART_ADD_VIEWER_STRINGS: u32 = 0x00c8_49b0;
    const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    fn install_string_array_doubles(e: &mut Engine) {
        e.register(STRINGS_GROW, |_, _| ret(0));
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            let data = e.mem.u32(a[0] + 4);
            e.mem.set_u32(data + 4 * a[1], text);
            e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
            let count = e.mem.u16(a[0] + 0xc);
            e.mem.set_u16(a[0] + 0xc, count + u16::from(text != 0));
            ret(0)
        });
    }
    fn strings_fixture(e: &mut Engine, capacity: u16) -> u32 {
        let strings = e.mem.alloc(0x10);
        let data = e.mem.alloc(4 * u32::from(capacity) + 4);
        e.mem.set_u32(strings + 4, data);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xe, 4);
        strings
    }
    fn strips_data(e: &mut Engine, material: u16, extra: u16) -> u32 {
        let data = e.mem.alloc(0x20);
        e.mem.set_u16(data + 0xc, (material << 6) | extra);
        data
    }
    const ARRAY_SET_AT: u32 = 0x00ca_49a0;
    const ARRAY_SET_SIZE: u32 = 0x00ca_47f0;
    const OBJECT_LINKED: u32 = 0x00a6_7000;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const STREAM_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
    fn cinfo_fixture(e: &mut Engine) -> u32 {
        let cinfo = e.mem.alloc(0x40);
        e.mem.set_u32(cinfo + 0x1c, 1);
        cinfo
    }
    fn install_entry_array_doubles(e: &mut Engine) {
        e.register(ARRAY_SET_SIZE, |e, a| {
            let data = e.mem.alloc(8 * a[1] + 8);
            let old = e.mem.u32(a[0] + 4);
            let size = e.mem.u32(a[0] + 0xc);
            for word in 0..2 * size.min(a[1]) {
                let value = e.mem.u32(old + 4 * word);
                e.mem.set_u32(data + 4 * word, value);
            }
            e.mem.set_u32(a[0] + 4, data);
            e.mem.set_u32(a[0] + 8, a[1]);
            ret(0)
        });
        e.register(ARRAY_SET_AT, |e, a| {
            let data = e.mem.u32(a[0] + 4);
            let first = e.mem.u32(a[2]);
            let second = e.mem.u32(a[2] + 4);
            e.mem.set_u32(data + 8 * a[1], first);
            e.mem.set_u32(data + 8 * a[1] + 4, second);
            e.mem.set_u32(a[0] + 0xc, a[1] + 1);
            ret(0)
        });
    }
    fn install_link_objects(e: &mut Engine, objects: &[u32]) {
        let objects = RefCell::new(Vec::from(objects).into_iter());
        e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
            ret(objects.borrow_mut().next().unwrap())
        });
        e.register(OBJECT_LINKED, |_, _| ret(0));
        e.register(SHAPE_LINK_OBJECT, |_, _| ret(0));
        e.register(STREAM_NUMBER_OF_LINK_IDS, |_, _| ret(2));
    }
    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }
    const ARRAY_CLEAR: u32 = 0x00ca_4b20;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    #[test]
    fn bhk_ni_tri_strips_shape_destructor() {
        Diff::new(entry!(
            0x00ca_6590,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_destructor(
                Ptr<BhkNiTriStripsShape>,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(SERIALIZABLE_KILL, |_, _| ret(0));
            e.register(BASE_DESTRUCTOR_BODY, |_, _| ret(0));
            e.mem.set_u32(OBJECT_COUNT, 4);
            let this = shape(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn radius_is_read_from_the_havok_object_or_one() {
        Diff::new(entry!(0x00ca_6620, record_ops::bhknitristripsshape::radius_is_read_from_the_havok_object_or_one(Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(0x0126_82e0, 0x20);
                e.map(CINFO_FLOAT, 4);
                e.map(LOGGER, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                let this = shape(e);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_copy_members() {
        Diff::new(entry!(
            0x00ca_6720,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_copy_members(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let cinfo = e.mem.alloc(0x40);
            for (offset, value) in [(0x20, 1.0f32), (0x24, 2.0), (0x28, 3.0), (0x2c, 4.0)] {
                e.mem.set_f32(cinfo + offset, value);
            }
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            e.register(SHAPE_COPY_MEMBERS, |_, _| ret(0));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 2.5);
            args![this, 0x5000u32, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_register_streamables() {
        Diff::new(entry!(
            0x00ca_6810,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_register_streamables(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
                -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(0x7000_0054, |_, _| ret(0));
            e.register(OBJECT_REGISTER_STREAMABLES, |_, _| ret(1));
            let first = object_with_slots(e, 0x20, &[(0x54, 0x7000_0054)]);
            let second = object_with_slots(e, 0x20, &[(0x54, 0x7000_0054)]);
            let havok = havok_with_parts(e, &[(first, 0), (0, 0), (second, 0)]);
            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
            args![this, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_is_equal() {
        Diff::new(entry!(
            0x00ca_6880,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_is_equal(
                Ptr<BhkNiTriStripsShape>,
                Ptr<BhkNiTriStripsShape>,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(SHAPE_IS_EQUAL, |_, _| ret(0));
            let this = shape(e);
            let other = shape(e);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_q_sub_material() {
        Diff::new(entry!(
            0x00ca_68d0,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_q_sub_material(
                Ptr<BhkNiTriStripsShape>,
                u32,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::eMaterial, 0x25);
            args![this, 0xffff_ffffu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_get_sub_material_var_type() {
        Diff::new(entry!(0x00ca_6920, record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_get_sub_material_var_type(Ptr<BhkNiTriStripsShape>, u32, u32) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(SHAPE_COUNT, 4);
                e.map(0x0126_82e0, 0x20);
                e.map(CINFO_FLOAT, 4);
                e.map(LOGGER, 4);
                e.map(0x0109_b220, 4);
                e.mem.set_u32(0x0109_b220, 0x9000);
                e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
                e.register(INTERLOCKED_INCREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_add(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });
                e.register(0x00fd_f1c4, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    ret(value)
                });

                let this = shape(e);
                e.set(this, BhkNiTriStripsShape::eMaterial, 0x6);
                args![this, 0xffff_ffffu32, 0x2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_build_display_geometry() {
        Diff::new(entry!(
            0x00ca_6b60,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_build_display_geometry(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00ca_6620, 0x00c8_11f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.map(STRING_BLOCK, 0x20);
            e.mem.set_u32(STRING_BLOCK, 5);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);

            let strips_class = e.mem.alloc(8);
            let outer = e.mem.alloc(8);
            e.mem.set_u32(strips_class + 4, NI_TRI_STRIPS_RTTI);
            e.mem.set_u32(outer + 4, strips_class);
            let other_class = e.mem.alloc(8);
            e.register_double(0x7000_0008, move |e, a| {
                ret(if e.mem.u32(a[0] + 0x1c) == 1 {
                    outer
                } else {
                    other_class
                })
            });
            let strips = object_with_slots(e, 0x40, &[(8, 0x7000_0008)]);
            e.mem.set_u32(strips + 0x1c, 1);
            e.mem.set_u16(strips + 0xc, 5 << 6);
            let plain = object_with_slots(e, 0x40, &[(8, 0x7000_0008)]);
            let havok = havok_with_parts(e, &[(strips, 0), (plain, 0), (0, 0)]);
            e.mem.set_f32(havok + 0x80, -2.0);
            let display = e.mem.alloc(0xd0);
            e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
            e.register_double(NI_TRI_STRIPS_CONSTRUCT, move |_, _| ret(display));
            e.register(FIXED_STRING_CREATE, |_, _| ret(STRING_HANDLE));
            e.register(SET_NAME, |_, _| ret(0));
            e.register(PREPARE_DEBUG_GEOMETRY, |_, _| ret(0));
            e.register(0x7000_00dc, |_, _| ret(0));
            let node = object_with_slots(e, 0x40, &[(0xdc, 0x7000_00dc)]);
            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
            args![this, node, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_create_cinfo() {
        Diff::new(entry!(
            0x00ca_6d40,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_create_cinfo(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let raw = e.mem.alloc(0x60);
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| ret(raw));
            let this = shape(e);
            let created = e.mem.alloc(4);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_kill_cinfo() {
        Diff::new(entry!(
            0x00ca_6e60,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_kill_cinfo(
                Ptr<BhkNiTriStripsShape>,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            e.register(OPERATOR_DELETE, |_, _| ret(0));
            e.register(MEMORY_MANAGER_FREE, |_, _| ret(0));
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            let block = e.mem.alloc(0x60);
            let cinfo = block + 9;
            e.mem.set_u8(cinfo - 1, 9);
            e.mem.set_u32(cinfo + 0xc, 0x5151);
            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::pInfo, Ptr::new(cinfo));
            args![this, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00ca_6f10,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_get_viewer_strings(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x33);
            e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
            install_string_array_doubles(e);
            e.register(SHAPE_GET_VIEWER_STRINGS, |_, _| ret(0));
            e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
            e.register(NI_GET_VIEWER_STRING_NUMBER, |_, a| ret(a[0] + a[1]));
            e.register(NI_GET_VIEWER_STRING_MATERIAL, |_, a| {
                ret(a[0] + a[1] + 0x1000)
            });
            let part_words = Rc::new(RefCell::new(Vec::new()));
            let seen_words = part_words.clone();
            e.register_double(PART_ADD_VIEWER_STRINGS, move |e, a| {
                seen_words.borrow_mut().push(e.mem.u32(a[0]));
                ret(0)
            });
            let parts: Vec<(u32, u32)> = (0..9u16)
                .map(|index| (strips_data(e, index, 0), 0xa0 + u32::from(index)))
                .collect();
            let havok = havok_with_parts(e, &parts);
            let this = shape(e);
            e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
            let strings = strings_fixture(e, 40);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_link_object() {
        Diff::new(entry!(
            0x00ca_76b0,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_link_object(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            install_entry_array_doubles(e);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            install_link_objects(e, &[first, second]);
            let cinfo = cinfo_fixture(e);
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
            let (stream, _) = stream_fixture(e, 1, 0, 0);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ni_tri_strips_shape_save_binary() {
        Diff::new(entry!(
            0x00ca_77f0,
            record_ops::bhknitristripsshape::bhk_ni_tri_strips_shape_save_binary(
                Ptr<BhkNiTriStripsShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(SHAPE_COUNT, 4);
            e.map(0x0126_82e0, 0x20);
            e.map(CINFO_FLOAT, 4);
            e.map(LOGGER, 4);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0x9000);
            e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });

            install_entry_array_doubles(e);
            e.register(ARRAY_CLEAR, |_, _| ret(0));
            e.register(OPERATOR_DELETE, |_, _| ret(0));
            e.register(SHAPE_SAVE_BINARY, |_, _| ret(0));
            e.register(0x7000_00a4, |_, _| ret(0));
            let cinfo = cinfo_fixture(e);
            e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
            let written = Rc::new(RefCell::new(Vec::new()));
            let log = written.clone();
            e.register_double(0x7000_000c, move |e, a| {
                log.borrow_mut().push(e.mem.u32(a[1]));
                ret(4)
            });
            let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
            let (stream, _) = stream_fixture(e, 5, 0, 0x7000_000c);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstringptr {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkStringPtr;
    use engine_typed::havok::{record_ops, HAVOK};
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    const EMPTY: u32 = 0x00ab_0010;
    #[test]
    fn hk_string_ptr_hk_string_ptr() {
        Diff::new(entry!(
            0x00cb_0a60,
            record_ops::hkstringptr::hk_string_ptr_hk_string_ptr(
                Ptr<HkStringPtr>,
            ) -> Ptr<HkStringPtr>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.set_global(EMPTY_STRING_WORD, EMPTY);

            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0x1234);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkMapBase;
    use engine_typed::havok::{record_ops, HAVOK};

    #[test]
    fn buffer_setup_marks_every_slot_empty() {
        Diff::new(entry!(
            0x00cb_1b80,
            record_ops::hkmap::buffer_setup_marks_every_slot_empty(Ptr<HkMapBase>, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.new_object::<HkMapBase>();
            let storage = e.mem.alloc(64);
            e.mem.write(storage, &[0u8; 64]);
            args![this, storage, 64u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkorienthingedbodyaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkOrientHingedBodyAction;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTION_COUNT: u32 = 0x0126_8118;
    const BASE_COPY_MEMBERS: u32 = 0x00c8_6800;
    const DEFAULT_FLOAT_30: u32 = 0x0101_6248;
    const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const OBJECT_COUNT: u32 = 0x0126_83e8;
    const SERIALIZABLE_COUNT: u32 = 0x0126_8154;
    const HAVOK_ACTION_CONSTRUCT: u32 = 0x00d2_acf0;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    const ALLOCATOR_ROUTER: u32 = 0x00c8_5750;
    fn action_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkOrientHingedBodyAction> {
        Ptr::new(object_with_slots(e, 0x10, slots))
    }
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
    const CLASS_RTTI: u32 = 0x0126_83ec;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    #[test]
    fn bhk_orient_hinged_body_action_copy_members() {
        Diff::new(entry!(
            0x00cb_8470,
            record_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_copy_members(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_orient_hinged_body_action_init() {
        Diff::new(entry!(
            0x00cb_88d0,
            record_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_init(
                Ptr<BhkOrientHingedBodyAction>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(SERIALIZABLE_COUNT, 4);
            e.map(ACTION_COUNT, 4);
            e.map(OBJECT_COUNT, 0x10);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(DEFAULT_FLOAT_30, 4);
            e.map(DEFAULT_FLOAT_34, 4);

            let allocator = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(ALLOCATOR_ROUTER, move |_, _| ret(router));
            let block = e.mem.alloc(0x60);
            e.register_double(0x7000_0004, move |_, _| ret(block));
            let made = e.mem.alloc(0x10);
            e.register_double(HAVOK_ACTION_CONSTRUCT, move |_, _| ret(made));
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            e.register(0x7000_008c, |_, _| Ret::default());
            e.register(0x7000_00bc, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x50);
            e.mem.set_u32(cinfo + 4, 0xabcd);
            e.mem.set_u32(cinfo + 0x30, 0x7f80_0003);
            e.mem.set_f32(cinfo + 0x34, 4.0);
            let this = action_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_orient_hinged_body_action_get_viewer_strings() {
        Diff::new(entry!(0x00cb_89c0, record_ops::bhkorienthingedbodyaction::bhk_orient_hinged_body_action_get_viewer_strings(Ptr<BhkOrientHingedBodyAction>, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(SERIALIZABLE_COUNT, 4);
                e.map(ACTION_COUNT, 4);
                e.map(OBJECT_COUNT, 0x10);
                e.map(DEFAULT_VECTOR, 0x10);
                e.map(DEFAULT_FLOAT_30, 4);
                e.map(DEFAULT_FLOAT_34, 4);

                e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
                e.register(BASE_GET_VIEWER_STRINGS, |_, _| Ret::default());
                e.register(NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
                e.register(STRINGS_GROW, |_, _| Ret::default());
                let stored = Rc::new(RefCell::new(Vec::new()));
                let seen = stored.clone();
                e.register_double(STRINGS_SET_AT, move |e, a| {
                    seen.borrow_mut().push((a[1], e.mem.u32(a[2])));
                    Ret::default()
                });
                let this = action_with_slots(e, &[]);
                let strings = e.mem.alloc(0x10);
                e.mem.set_u16(strings + 8, 4);
                e.mem.set_u16(strings + 0xa, 2);
                let word = e.tls() + 0x2b4;
                e.mem.set_u32(word, 0x42);
                args![this, strings].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkMemorySystemFrameInfo;
    use engine_typed::havok::{record_ops, HAVOK};

    #[test]
    fn hk_memory_system_frame_info_frame_info() {
        Diff::new(entry!(
            0x00cb_bfa0,
            record_ops::hkmemorysystem::hk_memory_system_frame_info_frame_info(
                Ptr<HkMemorySystemFrameInfo>,
            ) -> Ptr<
                HkMemorySystemFrameInfo,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let info: Ptr<HkMemorySystemFrameInfo> = e.new_object();
            e.mem.set_u32(info.addr(), 0xdead_beef);
            e.mem.set_u32(info.addr() + 4, 0xdead_beef);
            args![info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkliquidaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::BhkLiquidAction;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
    fn action_with_cinfo(e: &mut Engine, cinfo: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        let table = e.mem.alloc(0xc0);
        e.mem.set_u32(this, table);
        e.mem.set_u32(table + 0xb4, 0x0900_00b4);
        e.register_double(0x0900_00b4, move |e, a| {
            e.mem.set_u8(a[1], 1);
            ret(cinfo)
        });
        this
    }
    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }
    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    pub(crate) const ALLOCATE: u32 = 0x00aa_13e0;
    const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
    const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
    const CONSTRUCT: u32 = 0x00cb_c550;
    const UNARY_COPY_MEMBERS: u32 = 0x00c8_6800;
    const SCOPE: u32 = 0x2b4;
    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
    #[test]
    fn bhk_liquid_action_load_binary() {
        Diff::new(entry!(
            0x00cb_c650,
            record_ops::bhkliquidaction::bhk_liquid_action_load_binary(Ptr<BhkLiquidAction>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let cinfo = e.mem.alloc(0x20);
            let this = action_with_cinfo(e, cinfo);
            let stream = e.mem.alloc(0x300);
            for offset in [8, 0xc, 0x10, 0x14] {
                e.mem.set_u32(cinfo + offset, 0x0102_0304);
            }

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_liquid_action_create_clone() {
        Diff::new(entry!(
            0x00cb_ca20,
            record_ops::bhkliquidaction::bhk_liquid_action_create_clone(
                Ptr<BhkLiquidAction>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, CLONE_CRIT_LOCK, 0, &log);
            record(e, CLONE_CRIT_UNLOCK, 0, &log);
            record(e, ALLOCATE, 0x6000, &log);
            record(e, CONSTRUCT, 0x6001, &log);
            record(e, UNARY_COPY_MEMBERS, 0, &log);
            let word = e.tls() + SCOPE;
            e.mem.set_u32(word, 0x77);
            args![0x5000u32, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_liquid_action_create_cinfo() {
        Diff::new(entry!(
            0x00cb_cad0,
            record_ops::bhkliquidaction::bhk_liquid_action_create_cinfo(
                Ptr<BhkLiquidAction>,
                Ptr,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(0x0103_0020, 1.0f32);
            e.set_global(0x0101_e580, 2.0f32);
            e.set_global(0x0101_e6ec, 3.0f32);
            let block = e.mem.alloc(0x40) + 4;
            let log: Calls = Rc::default();
            record(e, POOL_ALLOCATE, block, &log);
            record(e, UNARY_COPY_CINFO, 0, &log);
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x14, 10.0);
            e.mem.set_f32(this + 0x18, 11.0);
            e.mem.set_f32(this + 0x1c, 12.0);
            e.mem.set_f32(this + 0x20, 13.0);
            let created = e.mem.alloc(4);
            let word = e.tls() + SCOPE;
            e.mem.set_u32(word, 0x77);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkprismaticconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::{BhkPrismaticConstraint, PrismaticCinfo};
    use engine_typed::havok::{record_ops, HAVOK};
    const BASE_COUNT: u32 = 0x0126_8188;
    const OBJECT_COUNT: u32 = 0x0126_8618;
    const BASE_INIT: u32 = 0x00c8_9dd0;
    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
    const DATA_SET_MOTOR: u32 = 0x00d4_f850;
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }
    fn clone_data_fixture(e: &mut Engine) -> (Ptr<PrismaticCinfo>, u32) {
        e.register(CINFO_CLONE_DATA, |_, _| Ret::default());
        e.register(DATA_SET_MOTOR, |_, _| Ret::default());
        e.register(HAVOK_RELEASE, |_, _| Ret::default());
        let this = e.new_object::<PrismaticCinfo>();
        let source = aligned_block(e, 0xd0);
        for word in 0..0x34 {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.set(this, PrismaticCinfo::data, Ptr::new(source));
        (this, source)
    }
    const DATA_CONSTRUCT: u32 = 0x00d4_fe80;
    const ALLOCATOR_ROUTER: u32 = 0x00c8_5750;
    fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const BASE_SET_CINFO: u32 = 0x00c8_9c80;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
    const CINFO_READ_MOTOR: u32 = 0x00c8_a330;
    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }
    #[test]
    fn initialises_the_cinfo_block() {
        Diff::new(entry!(
            0x00cc_7590,
            record_ops::bhkprismaticconstraint::initialises_the_cinfo_block(
                Ptr<PrismaticCinfo>,
            )
                -> Ptr<PrismaticCinfo>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            let block = e.mem.alloc(0x14);
            for offset in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(block + offset, 0x77);
            }
            args![block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_init() {
        Diff::new(entry!(
            0x00cc_75b0,
            record_ops::bhkprismaticconstraint::bhk_prismatic_constraint_init(
                Ptr<BhkPrismaticConstraint>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(BASE_INIT, |_, _| Ret::default());
            let this = e.new_object::<BhkPrismaticConstraint>();
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_clone_data() {
        Diff::new(entry!(
            0x00cc_7600,
            record_ops::bhkprismaticconstraint::bhk_prismatic_constraint_clone_data(
                Ptr<PrismaticCinfo>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            let (this, source) = clone_data_fixture(e);
            let target = aligned_block(e, 0xd0);

            for lane in 0..4 {
                e.mem.set_f32(source + 0x50 + 4 * lane, 1.0 + lane as f32);
                e.mem.set_f32(source + 0x90 + 4 * lane, 10.0 + lane as f32);
            }
            e.mem.set_f32(source + 0xc8, 3.0);
            e.mem.set_f32(source + 0xcc, 4.0);
            e.mem.set_u32(source + 0xb4, 0x7f80_0001);
            e.mem.set_u32(source + 0xac, 0);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 2.0);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this, target, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_create_data() {
        Diff::new(entry!(
            0x00cc_77e0,
            record_ops::bhkprismaticconstraint::bhk_prismatic_constraint_create_data(
                Ptr<PrismaticCinfo>,
            )
                -> u32
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            let allocator = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(ALLOCATOR_ROUTER, move |_, _| ret(router));
            let block = e.mem.alloc(0x20);
            e.register_double(0x7000_0004, move |_, _| ret(block));
            e.register_double(DATA_CONSTRUCT, move |_, a| ret(a[0] + 0x100));
            let this = e.new_object::<PrismaticCinfo>();
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_create_cinfo() {
        Diff::new(entry!(
            0x00cc_7970,
            record_ops::bhkprismaticconstraint::bhk_prismatic_constraint_create_cinfo(
                Ptr<BhkPrismaticConstraint>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(BASE_SET_CINFO, |_, _| Ret::default());
            let block = e.mem.alloc(0x14);
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| ret(block));
            let this = e.new_object::<BhkPrismaticConstraint>();
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42);
            let created = e.mem.alloc(4);
            args![this, created].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_load_binary() {
        Diff::new(entry!(
            0x00cc_7a40,
            record_ops::bhkprismaticconstraint::bhk_prismatic_constraint_load_binary(
                Ptr<PrismaticCinfo>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00d4_f850])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CINFO_LOAD_BINARY, |_, _| Ret::default());
            e.register(DATA_SET_MOTOR, |_, _| Ret::default());
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            e.register(CINFO_READ_MOTOR, |_, _| ret(0));
            let data = e.mem.alloc(0xd0);
            let this = e.new_object::<PrismaticCinfo>();
            e.set(this, PrismaticCinfo::data, Ptr::new(data));
            e.register(0x7000_0008, |_, _| ret(1));
            let (stream, _) = stream_fixture(e, 0x20, 0x7000_0008, 0x7000_000c);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpSphereShape;
    use engine_typed::havok::{record_ops, HAVOK};
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x0101_6410;
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const HUNDRED: u32 = 0x0101_7a40;
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;
    pub(crate) const ONES: u32 = 0x010c_7170;
    const ONES_RAY_UTIL: u32 = 0x010e_c7f0;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    const THREE_VECTOR: u32 = 0x010c_71c0;
    const X87_SQRT: u32 = 0x00ec_6040;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn sphere(e: &mut Engine, radius: f32) -> Ptr<HkpSphereShape> {
        let this = e.new_object::<HkpSphereShape>();
        e.set(this, HkpSphereShape::m_radius, radius);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    #[test]
    fn hkp_sphere_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00cd_8040,
            record_ops::hkpsphereshape::hkp_sphere_shape_calc_content_statistics(
                Ptr<HkpSphereShape>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let double_log = std::rc::Rc::clone(&log);
            e.register_double(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, move |_, a| {
                double_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![0x1000u32, 0x2000u32, 0x3000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(
            0x00cd_8060,
            record_ops::hkpsphereshape::hkp_sphere_shape_get_supporting_vertex_impl(
                Ptr<HkpSphereShape>,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = sphere(e, 1.0);
            let direction = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
            let out = vector_at(e, [9.0; 4]);
            args![this, direction, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00cd_80c0,
            record_ops::hkpsphereshape::hkp_sphere_shape_get_centre_impl(Ptr<HkpSphereShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = sphere(e, 1.0);
            let out = vector_at(e, [9.0; 4]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00cd_80e0,
            record_ops::hkpsphereshape::hkp_sphere_shape_get_first_vertex(Ptr<HkpSphereShape>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = sphere(e, 1.0);
            let out = vector_at(e, [9.0; 4]);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_shape_get_collision_spheres_impl() {
        Diff::new(entry!(
            0x00cd_8140,
            record_ops::hkpsphereshape::hkp_sphere_shape_get_collision_spheres_impl(
                Ptr<HkpSphereShape>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = sphere(e, 0.75);
            let out = e.mem.alloc(0x10);

            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_shape_construct() {
        Diff::new(entry!(
            0x00cd_8160,
            record_ops::hkpsphereshape::hkp_sphere_shape_construct(
                Ptr<HkpSphereShape>,
                f32,
            )
                -> Ptr<HkpSphereShape>
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(HUNDRED, 100.0f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, 100.0f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_RAY_UTIL + 4 * lane, 1.0);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_f32(THREE_VECTOR + 4 * lane, 3.0);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }
            e.register_double(X87_SQRT, |_, a| {
                let argument = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
                Ret {
                    st0: argument.sqrt(),
                    ..Ret::default()
                }
            });

            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234);
            args![this, f32::from_bits(0x7f80_0001)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplistshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpListShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_STATISTICS: u32 = 0x00d2_13e0;
    const BLOCK_QUERY: u32 = 0x00d0_6f80;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const SLOT_A: u32 = 0x0900_0011;
    const SLOT_B: u32 = 0x0900_0012;
    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32, result: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn hkp_list_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00cf_5440,
            record_ops::hkplistshape::hkp_list_shape_calc_content_statistics(
                Ptr<HkpListShape>,
                Ptr,
                u32,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            log_calls(e, BLOCK_QUERY, &log, 1, 0xabc);
            log_calls(e, SLOT_A, &log, 2, 0);
            log_calls(e, SLOT_B, &log, 3, 0);
            log_calls(e, BASE_CALC_STATISTICS, &log, 4, 0);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x14, SLOT_A);
            e.mem.set_u32(vtable + 0xc, SLOT_B);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, vtable);
            let this = e.mem.alloc(0x70);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(data, 0x111);
            e.mem.set_u32(data + 0x10, 0x222);
            e.mem.set_u32(this + 0x18, data);
            e.mem.set_u32(this + 0x1c, 2);
            e.mem.set_u32(this + 0x20, 4);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptransformshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpTransformShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REFERENCED_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Vec4 = [f32; 4];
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
    fn shape(e: &mut Engine, slot: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, CHILD_DOUBLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, vtable);
        let shape = e.mem.alloc(0x70);
        e.mem.set_u32(shape + 0x14, child);
        store_vec(e, shape + 0x30, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, shape + 0x40, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, shape + 0x50, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, shape + 0x60, [1.0, 2.0, 3.0, 0.0]);
        (shape, child)
    }
    const CHILD_DOUBLE: u32 = 0x0900_0200;
    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00cf_58c0,
            record_ops::hkptransformshape::calc_content_statistics(
                Ptr<HkpTransformShape>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let collector_slot = 0x0900_0300;
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, collector_slot);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            let _named = log_calls(e, collector_slot, 0);
            let _base = log_calls(e, REFERENCED_CALC_CONTENT_STATISTICS, 0);
            let shape = e.mem.alloc(0x70);
            e.mem.set_u32(shape + 0x14, 0x7777);
            args![shape, collector, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_container() {
        Diff::new(entry!(
            0x00cf_58f0,
            record_ops::hkptransformshape::get_container(Ptr<HkpTransformShape>) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            args![0x1000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb_impl() {
        Diff::new(entry!(
            0x00cf_59e0,
            record_ops::hkptransformshape::get_aabb_impl(Ptr<HkpTransformShape>, Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _child) = shape(e, 0x1c);
            let set_mul = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&set_mul);
            e.register_double(TRANSFORM_SET_MUL, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let seen = Rc::new(RefCell::new(Vec::new()));
            let child_log = Rc::clone(&seen);
            e.register_double(CHILD_DOUBLE, move |_, a| {
                child_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let transform = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            args![shape, transform, 0x7f80_0001u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_maximum_projection() {
        Diff::new(entry!(
            0x00cf_5a20,
            record_ops::hkptransformshape::get_maximum_projection(
                Ptr<HkpTransformShape>,
                Ptr,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _) = shape(e, 0xc);
            let local = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&local);
            e.register_double(CHILD_DOUBLE, move |e, a| {
                log.borrow_mut()
                    .extend((0..4).map(|i| e.mem.f32(a[1] + 4 * i)));
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                }
            });
            let direction = e.mem.alloc(16);
            store_vec(e, direction, [1.0, 2.0, 3.0, 0.0]);

            let _block = e.next_stack_local(0x30);
            args![shape, direction].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_impl() {
        Diff::new(entry!(
            0x00cf_5b20,
            record_ops::hkptransformshape::cast_ray_impl(
                Ptr<HkpTransformShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _child) = shape(e, 0x20);
            let seen = Rc::new(RefCell::new(Vec::new()));
            e.register_double(CHILD_DOUBLE, {
                let log = Rc::clone(&seen);
                move |e, a| {
                    let mut words = a.to_vec();
                    words.extend((0..12).map(|i| e.mem.u32(a[2] + 4 * i)));
                    words.push(e.mem.u32(a[3] + 0x40));
                    log.borrow_mut().push(words);
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                }
            });
            let rotated = Rc::new(RefCell::new(Vec::new()));
            let rotated_log = Rc::clone(&rotated);
            e.register_double(SET_ROTATED_DIR, move |e, a| {
                rotated_log.borrow_mut().push((a.to_vec(), e.mem.u32(a[2])));
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [2.0, 3.0, 4.0, 0.0]);
            store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 0.0]);
            e.mem.set_u32(input + 0x24, 0x1234);
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output, 0x3f80_0000);
            e.mem.set_u32(output + 0x40, 1);
            e.mem.set_u32(output + 0x20 + 4, 9);
            let result = e.mem.alloc(4);

            let block = e.next_stack_local(0x60);
            let _frame = (block + 0xf) & !0xf;
            args![shape, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray_with_collector_impl() {
        Diff::new(entry!(
            0x00cf_5cc0,
            record_ops::hkptransformshape::cast_ray_with_collector_impl(
                Ptr<HkpTransformShape>,
                Ptr,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, stream + 0x20);
            e.mem.set_u32(stream + 0xc, stream + 0x20);
            e.mem.set_u32(PROFILE_SLOT, 2);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            let (shape, _child) = shape(e, 0x24);
            let composed = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&composed);
            e.register_double(TRANSFORM_SET_MUL, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let seen = Rc::new(RefCell::new(Vec::new()));
            let child_log = Rc::clone(&seen);
            e.register_double(CHILD_DOUBLE, move |e, a| {
                let ray: Vec<f32> = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                child_log.borrow_mut().push((a.to_vec(), ray, record));
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [2.0, 3.0, 4.0, 0.0]);
            store_vec(e, input + 0x10, [3.0, 2.0, 1.0, 0.0]);
            let body = e.mem.alloc(0x10);
            let body_transform = e.mem.alloc(0x40);
            e.mem.set_u32(body + 8, body_transform);

            let block = e.next_stack_local(0xa0);
            let _frame = (block + 0xf) & !0xf;
            args![shape, input, body, 0x5555u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcollisiondispatcher {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpCollisionDispatcher;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    fn collector(e: &mut Engine, owned_only: bool) -> (u32, Calls, Calls) {
        e.put_vtable(
            COLLECTOR_VTABLE,
            &[0, 0, 0, REPORT_FACTORY_HANDLER, 0, REPORT_ARRAY_HANDLER],
        );
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, COLLECTOR_VTABLE);
        e.mem.set_u8(object + 0x10, !owned_only as u8);
        let factories: Calls = Rc::default();
        let arrays: Calls = Rc::default();
        let log = factories.clone();
        e.register_double(REPORT_FACTORY_HANDLER, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let log = arrays.clone();
        e.register_double(REPORT_ARRAY_HANDLER, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        (object, factories, arrays)
    }
    fn dispatcher(e: &mut Engine) -> Ptr<HkpCollisionDispatcher> {
        e.new_object::<HkpCollisionDispatcher>()
    }
    fn inheritance_array(
        e: &mut Engine,
        this: Ptr<HkpCollisionDispatcher>,
        entries: &[(u32, u32)],
        capacity: u32,
    ) {
        let data = e.mem.alloc(8 * capacity);
        for (index, (primary, alternate)) in entries.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *primary);
            e.mem.set_u32(data + 8 * index as u32 + 4, *alternate);
        }
        e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, data);
        e.set(
            this,
            HkpCollisionDispatcher::m_shapeInheritanceSize,
            entries.len() as i32,
        );
        e.set(
            this,
            HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
            capacity,
        );
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    const COLLECTOR_VTABLE: u32 = 0x0200_0200;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const REPORT_ARRAY_HANDLER: u32 = 0x0200_0214;
    const REPORT_FACTORY_HANDLER: u32 = 0x0200_0210;
    #[test]
    fn hkp_collision_dispatcher_calc_content_statistics() {
        Diff::new(entry!(0x00cf_bed0, record_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_calc_content_statistics(Ptr<HkpCollisionDispatcher>, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x0200_0000, 0x1000);

                e.register(GET_ALLOCATED_SIZE, |_, _| ret(0x77));
                let this = dispatcher(e);
                inheritance_array(e, this, &[(1, 2), (3, 4)], 4);
                e.mem.set_u32(this.addr() + 0xc + 8, 0x5000);
                let (object, _factories, _arrays) = collector(e, true);
                args![this, object, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpsimulationisland {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpSimulationIsland;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn island(e: &mut Engine) -> Ptr<HkpSimulationIsland> {
        e.new_object::<HkpSimulationIsland>()
    }
    fn make_array(e: &mut Engine, array: u32, capacity: u32, items: &[u32]) -> u32 {
        let words = (capacity & 0x3fff_ffff).max(items.len() as u32);
        let block = e.mem.alloc(4 * words + 4) + 4;
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        block
    }
    const CALC_NN_STATISTICS: u32 = 0x00d9_7130;
    const CALC_NN_STATISTICS_CONTACT_MGRS_ONLY: u32 = 0x00d9_7360;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    fn collector(e: &mut Engine, log: &EventLog) -> u32 {
        let mut slots = vec![0u32; 8];
        for slot in [0xc, 0x14, 0x18, 0x1c] {
            slots[slot / 4] = 0x0900_0000 + slot as u32;
            let slot_log = Rc::clone(log);
            e.register_double(0x0900_0000 + slot as u32, move |_, a| {
                let mut entry = vec![slot as u32];
                entry.extend_from_slice(a);
                slot_log.borrow_mut().push(entry);
                Ret::default()
            });
        }
        e.put_vtable(COLLECTOR_VTABLE, &slots);
        let collector = e.mem.alloc(0x40);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        collector
    }
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    const COLLECTOR_VTABLE: u32 = 0x0900_3000;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_growth(e: &mut Engine) -> GrowthLog {
        let log: GrowthLog = Rc::new(RefCell::new(Vec::new()));
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let grow_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            grow_log.borrow_mut().push(a.to_vec());
            let array = a[1];
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let block = e.mem.alloc(4 * capacity);
            for i in 0..size {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(block + 4 * i, word);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        log
    }
    type GrowthLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const ISLAND_WITH_ENTITY_ARRAY: u32 = 0x00d0_74c0;
    const LOCAL_ARRAY_CONSTRUCT: u32 = 0x00d2_7f70;
    #[test]
    fn merge_constraint_info_takes_the_larger_schema_and_adds_the_rest() {
        Diff::new(entry!(0x00d0_7180, record_ops::hkpsimulationisland::merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(Ptr<HkpSimulationIsland>, Ptr<HkpSimulationIsland>)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let this = island(e);
                let other = island(e);
                for (target, values) in [(this, [10, 1, 2, 3]), (other, [4, 10, 20, 30])] {
                    for (i, value) in values.iter().enumerate() {
                        e.mem.set_i32(target.addr() + 8 + 4 * i as u32, *value);
                    }
                }
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn remove_entity_moves_the_last_one_into_its_slot() {
        Diff::new(entry!(
            0x00d0_71b0,
            record_ops::hkpsimulationisland::remove_entity_moves_the_last_one_into_its_slot(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = island(e);
            let entities: Vec<u32> = (0..3).map(|_| e.mem.alloc(0xe0)).collect();
            for (i, entity) in entities.iter().enumerate() {
                e.mem.set_u16(entity + 0xa8, i as u16);
                e.mem.set_u32(entity + 0xcc, this.addr());
            }
            let _block = make_array(e, this.addr() + 0x48, 4, &entities);
            e.mem.set_u8(this.addr() + 0x25, 0xfe);
            args![this, entities[0]].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_island_calc_content_statistics() {
        Diff::new(entry!(
            0x00d0_7210,
            record_ops::hkpsimulationisland::hkp_simulation_island_calc_content_statistics(
                Ptr<HkpSimulationIsland>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[0x00d9_7360, 0x00d9_7130])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = new_log();
            let collector = collector(e, &log);
            log_calls(e, CALC_NN_STATISTICS_CONTACT_MGRS_ONLY, &log);
            log_calls(e, CALC_NN_STATISTICS, &log);
            e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
                eax: 0x1000 + a[1],
                ..Ret::default()
            });
            let island = e.mem.alloc(0x80);
            let world = e.mem.alloc(0x100);
            e.mem.set_u32(world + 0x78, 0x7800);
            e.mem.set_u32(island + 0x18, world);

            let entities = e.mem.alloc(0x10);
            let entity_0 = e.mem.alloc(0x100);
            let entity_1 = e.mem.alloc(0x100);
            e.mem.set_u32(entities, entity_0);
            e.mem.set_u32(entities + 4, entity_1);
            e.mem.set_u32(island + 0x48, entities);
            e.mem.set_u32(island + 0x4c, 2);
            e.mem.set_u32(island + 0x50, 0x4000_0002);
            let masters = e.mem.alloc(0x60);
            e.mem.set_u32(entity_0 + 0xac, masters);
            e.mem.set_u16(entity_0 + 0xb0, 2);
            e.mem.set_u16(entity_0 + 0xb2, 3);
            e.mem.set_u16(entity_1 + 0xb2, 0x8001);
            let instances = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
            let data = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
            for index in 0..2 {
                e.mem
                    .set_u32(masters + 0x30 * index, instances[index as usize]);
                e.mem
                    .set_u32(instances[index as usize] + 0xc, data[index as usize]);
            }
            e.mem.set_u16(instances[0] + 4, 0x0001);
            e.mem.set_u16(instances[1] + 4, 0x8000);
            e.mem.set_u16(data[1] + 4, 0x0002);

            let actions = e.mem.alloc(0x10);
            e.mem.set_u32(actions, 0x7900);
            e.mem.set_u32(island + 0x38, actions);
            e.mem.set_u32(island + 0x3c, 1);
            e.mem.set_u32(island + 0x40, 0x8000_0001);
            args![island, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simulation_island_internal_add_entity() {
        Diff::new(entry!(
            0x00d0_7420,
            record_ops::hkpsimulationisland::hkp_simulation_island_internal_add_entity(
                Ptr<HkpSimulationIsland>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_growth(e);
            let this = island(e);
            let existing = e.mem.alloc(0xe0);
            let _block = make_array(e, this.addr() + 0x48, 4, &[existing]);
            let entity = e.mem.alloc(0xe0);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_temporary_entity_array_is_made_on_the_stack_allocator() {
        Diff::new(entry!(0x00d0_77d0, record_ops::hkpsimulationisland::a_temporary_entity_array_is_made_on_the_stack_allocator(Ptr<HkpSimulationIsland>) -> u8))

            .goes_by_address(&[0x00c8_5750,0x00d0_74c0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, 0x0a00_0000);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let log = new_log();
                let construct_log = Rc::clone(&log);
                e.register_double(LOCAL_ARRAY_CONSTRUCT, move |e, a| {
                    construct_log.borrow_mut().push(vec![
                        a[0],
                        e.mem.u32(a[1]),
                        a[2],
                        e.mem.u32(router),
                    ]);
                    Ret::default()
                });
                let island_log = Rc::clone(&log);
                e.register_double(ISLAND_WITH_ENTITY_ARRAY, move |e, a| {
                    island_log
                        .borrow_mut()
                        .push(vec![a[0], a[1], e.mem.u32(router)]);
                    Ret {
                        eax: 0x1234_5601,
                        ..Ret::default()
                    }
                });
                let island = e.mem.alloc(0x80);
                e.mem.set_u32(island + 0x4c, 3);
                args![island].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkplinkedcollidable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpLinkedCollidable;
    use engine_typed::havok::{record_ops, HAVOK};

    #[test]
    fn hkp_linked_collidable_get_collision_entries_deterministic_unchecked() {
        Diff::new(entry!(0x00d0_81d0, record_ops::hkplinkedcollidable::hkp_linked_collidable_get_collision_entries_deterministic_unchecked(Ptr<HkpLinkedCollidable>) -> Ptr<HkArrayBase>))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x60);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcontinuoussimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops;
    use engine_typed::havok::record_ops::layouts::HkpContinuousSimulation;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EVENT_TIME: u32 = 0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
    const WORLD_COLLISION_INPUT: u32 = 0x78;
    const WORLD_SIMULATION: u32 = 8;
    const ALLOCATE_FN: u32 = 0x0400_2104;
    const ALLOCATOR: u32 = ROUTER_BLOCK + 0x40;
    const ALLOCATOR_VTABLE: u32 = 0x0400_2000;
    const CAN_ALLOCATE_FN: u32 = 0x0400_2124;
    const DELETE_FN: u32 = 0x0400_2108;
    const FREE_FN: u32 = 0x0400_2110;
    const ROUTER_BLOCK: u32 = 0x0400_1000;
    const STACK_BASE: u32 = 0x0500_0000;
    const STREAM: u32 = 0x0400_3000;
    const STREAM_RECORDS: u32 = 0x0400_3100;
    fn event_at(e: &Engine, this: Ptr<HkpContinuousSimulation>, index: i32) -> u32 {
        e.get(this, HkpContinuousSimulation::event_data) + index as u32 * TOI_EVENT_SIZE
    }
    fn events(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, count: i32) -> u32 {
        let data = e.mem.alloc(TOI_EVENT_SIZE * count.max(1) as u32);
        e.set(this, HkpContinuousSimulation::event_data, data);
        e.set(this, HkpContinuousSimulation::event_count, count);
        e.set(
            this,
            HkpContinuousSimulation::event_capacity,
            0x8000_0000 | count as u32,
        );
        data
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn simulation(e: &mut Engine, world: u32) -> Ptr<HkpContinuousSimulation> {
        let this: Ptr<HkpContinuousSimulation> = e.new_object();
        e.set(this, HkpContinuousSimulation::world, Ptr::new(world));
        e.mem.set_u32(world + WORLD_SIMULATION, this.addr());
        this
    }
    fn world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0x400);
        let input = e.mem.alloc(0x100);
        e.mem.set_u32(world + WORLD_COLLISION_INPUT, input);
        let dispatcher = e.mem.alloc(0x2000);
        e.mem
            .set_u32(world + WORLD_COLLISION_DISPATCHER, dispatcher);
        e.mem.set_u32(input, dispatcher);
        world
    }
    const ENTRY_CONTACT_MANAGER: u32 = 8;
    const EVENT_CONTACT_MANAGER: u32 = 0x14;
    const EVENT_ENTITY_A: u32 = 0xc;
    const EVENT_ENTITY_B: u32 = 0x10;
    fn set_event(e: &mut Engine, event: u32, time: f32, first: u32, second: u32, manager: u32) {
        e.mem.set_f32(event + EVENT_TIME, time);
        e.mem.set_u32(event + EVENT_ENTITY_A, first);
        e.mem.set_u32(event + EVENT_ENTITY_B, second);
        e.mem.set_u32(event + EVENT_CONTACT_MANAGER, manager);
    }
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
    const ENTITY_COLLIDABLE: u32 = 0x10;
    const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
    const ENTITY_STORAGE_INDEX: u32 = 0xa8;
    const ENTITY_UID: u32 = 0xd4;
    const ENTRIES_DETERMINISTIC_UNCHECKED: u32 = 0x00d0_81d0;
    const ENTRY_COLLIDABLE_A: u32 = 0x10;
    const ENTRY_COLLIDABLE_B: u32 = 0x14;
    const ENTRY_QUALITY_INDEX: u32 = 0xc;
    const MAP_CLEAR: u32 = 0x00cb_1a60;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const PROCESS_AGENT: u32 = 0x00cf_edd0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
    const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
    const WORLD_UNLOCK_CALLBACK_A: u32 = 0x00c9_1120;
    fn agent_entry(e: &mut Engine, manager: u32, quality: i8, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
        e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, quality);
        for (slot, body) in [(ENTRY_COLLIDABLE_A, first), (ENTRY_COLLIDABLE_B, second)] {
            let collidable = body + ENTITY_COLLIDABLE;

            e.mem.set_i8(
                collidable + COLLIDABLE_OWNER_OFFSET,
                -(ENTITY_COLLIDABLE as i8),
            );
            e.mem.set_u32(entry + slot, collidable);
        }
        entry
    }
    fn body(e: &mut Engine, motion_type: u8, uid: u32, storage_index: u16, island: u32) -> u32 {
        let body = e.mem.alloc(0x220);
        e.mem.set_u8(body + ENTITY_MOTION_TYPE, motion_type);
        e.mem.set_u32(body + ENTITY_UID, uid);
        e.mem.set_u16(body + ENTITY_STORAGE_INDEX, storage_index);
        e.mem.set_u32(body + ENTITY_SIMULATION_ISLAND, island);
        body
    }
    fn grow_double(e: &mut Engine) {
        e.register_double(ARRAY_GROW, |e, a| {
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            let data = e.mem.alloc(element * (capacity * 2).max(1));
            let old = e.mem.bytes(e.mem.u32(array), element * capacity);
            e.mem.write(data, &old);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, (capacity * 2).max(1));
            Ret::default()
        });
    }
    fn log(e: &mut Engine) {
        e.call_log = Some(vec![]);
    }
    fn pair_array(e: &mut Engine, pairs: &[(u32, u32)]) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(8 * pairs.len().max(1) as u32);
        for (i, (entry, other)) in pairs.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *entry);
            e.mem.set_u32(data + 8 * i as u32 + 4, *other);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, pairs.len() as u32);
        e.mem.set_u32(array + 8, 0x8000_0000 | pairs.len() as u32);
        array
    }
    fn quiet(e: &mut Engine, addresses: &[u32]) {
        for &address in addresses {
            e.register_double(address, |_, _| Ret::default());
        }
    }
    fn virtual_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hkp_continuous_simulation_warp_time() {
        Diff::new(entry!(
            0x00d0_bd00,
            record_ops::hkpcontinuoussimulation::hkp_continuous_simulation_warp_time(
                Ptr<HkpContinuousSimulation>,
                f32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(ROUTER_BLOCK, 0x1000);
            e.map(STREAM, 0x1000);
            e.map(STACK_BASE, 0x4_0000);
            e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
            e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[
                    0,
                    ALLOCATE_FN,
                    DELETE_FN,
                    0,
                    FREE_FN,
                    0,
                    0,
                    0,
                    0,
                    CAN_ALLOCATE_FN,
                ],
            );
            e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
            e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
            e.register_double(DELETE_FN, |_, _| Ret::default());
            e.register_double(FREE_FN, |_, _| Ret::default());
            e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
            e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
            e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register_double(TLS_GET_VALUE, |_, a| {
                assert_eq!(a, [5]);
                ret(STREAM)
            });

            let world = world(e);
            let real = simulation(e, world);
            events(e, real, 3);
            for (i, time) in [1.0f32, 2.5, -4.0].iter().enumerate() {
                e.mem
                    .set_f32(event_at(e, real, i as i32) + EVENT_TIME, *time);
            }

            let this: Ptr<HkpContinuousSimulation> = e.new_object();
            e.set(this, HkpContinuousSimulation::world, Ptr::new(world));
            args![this, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_remove_collision_information_for_agent() {
        Diff::new(entry!(0x00d0_bfc0, record_ops::hkpcontinuoussimulation::hkp_continuous_simulation_remove_collision_information_for_agent(Ptr<HkpContinuousSimulation>, u32)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.map(ROUTER_BLOCK, 0x1000);
                e.map(STREAM, 0x1000);
                e.map(STACK_BASE, 0x4_0000);
                e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
                e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.put_vtable(
                    ALLOCATOR_VTABLE,
                    &[
                        0,
                        ALLOCATE_FN,
                        DELETE_FN,
                        0,
                        FREE_FN,
                        0,
                        0,
                        0,
                        0,
                        CAN_ALLOCATE_FN,
                    ],
                );
                e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
                e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
                e.register_double(DELETE_FN, |_, _| Ret::default());
                e.register_double(FREE_FN, |_, _| Ret::default());
                e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
                e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
                e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
                e.set_global(PROFILE_SLOT, 5u32);
                e.register_double(TLS_GET_VALUE, |_, a| {
                    assert_eq!(a, [5]);
                    ret(STREAM)
                });

                let world = world(e);
                let this = simulation(e, world);
                events(e, this, 5);
                let (m, x, y) = (0x7001u32, 0x7002u32, 0x7003u32);
                for (i, manager) in [m, x, m, y, m].iter().enumerate() {
                    let event = event_at(e, this, i as i32);
                    set_event(e, event, i as f32, 0, 0, *manager);
                }
                let entry = e.mem.alloc(0x20);
                e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, m);
                args![this, entry].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_continuous_simulation_collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(
    ) {
        Diff::new(entry!(0x00d0_de70, record_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(Ptr<HkpContinuousSimulation>, u32, u32)))

            .goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00cf_edd0,0x00c9_1120]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.map(ROUTER_BLOCK, 0x1000);
                e.map(STREAM, 0x1000);
                e.map(STACK_BASE, 0x4_0000);
                e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
                e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.put_vtable(
                    ALLOCATOR_VTABLE,
                    &[
                        0,
                        ALLOCATE_FN,
                        DELETE_FN,
                        0,
                        FREE_FN,
                        0,
                        0,
                        0,
                        0,
                        CAN_ALLOCATE_FN,
                    ],
                );
                e.register_double(MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
                e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
                e.register_double(DELETE_FN, |_, _| Ret::default());
                e.register_double(FREE_FN, |_, _| Ret::default());
                e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
                e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
                e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
                e.set_global(PROFILE_SLOT, 5u32);
                e.register_double(TLS_GET_VALUE, |_, a| {
                    assert_eq!(a, [5]);
                    ret(STREAM)
                });

                grow_double(e);
                e.set_global(TOI_TIME_NOT_SET, 123.0f32);
                let world = world(e);
                let this = simulation(e, world);
                let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
                let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);

                e.mem.set_u32(dispatcher + 0x1c70, 0x22);
                e.mem.set_u8(dispatcher + 0x1c74, 1);
                let island_1 = 0x1111u32;
                let island_z = 0x9999u32;
                let first = body(e, 1, 1, 0, island_1);
                let second = body(e, 5, 2, 1, 0x2222);
                let z = body(e, 1, 3, 2, island_z);
                e.mem.set_f32(first + ENTITY_INV_DELTA_TIME, 1.0);
                let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
                let entry_1 = agent_entry(e, manager, 0, first, z);
                let entry_2 = agent_entry(e, manager, 1, second, z);
                let entry_3 = agent_entry(e, manager, 1, first, z);
                let first_entries = pair_array(e, &[(entry_1, 0), (entry_3, 0)]);
                let second_entries = pair_array(e, &[(entry_1, 0), (entry_2, 0)]);
                e.register_double(ENTRIES_DETERMINISTIC_UNCHECKED, move |_, a| {
                    ret(if a[0] == first + ENTITY_COLLIDABLE {
                        first_entries
                    } else {
                        second_entries
                    })
                });

                let map = e.mem.alloc(12);
                let slots = e.mem.alloc(8 * 4);
                for k in 0..4 {
                    e.mem.set_u32(slots + 8 * k, 0xffff_ffff);
                }
                e.mem.set_u32(slots + 8, 1);
                e.mem.set_u32(slots + 12, first);
                e.mem.set_u32(slots + 24, 2);
                e.mem.set_u32(slots + 28, second);
                e.mem.set_u32(map, slots);
                e.mem.set_i32(map + 8, 3);
                let visited = Rc::new(RefCell::new(vec![]));
                let visited_in = visited.clone();
                e.register_double(MAP_INSERT, move |_, a| {
                    visited_in.borrow_mut().push(a[2]);
                    Ret::default()
                });
                let visited_in = visited.clone();
                e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                    ret(u32::from(visited_in.borrow().contains(&a[1])))
                });
                quiet(
                    e,
                    &[
                        MAP_RESERVE,
                        MAP_CLEAR,
                        MAP_CLEAR_AND_DEALLOCATE,
                        MAP_DESTRUCTOR,
                        REMOVE_REFERENCE,
                        WORLD_UNLOCK_CALLBACK_A,
                        0x0600_0018,
                    ],
                );
                e.mem.set_u32(world + WORLD_PENDING_OPERATIONS_COUNT, 1);
                let processed = Rc::new(RefCell::new(vec![]));
                let processed_in = processed.clone();
                e.register_double(PROCESS_AGENT, move |e, a| {
                    processed_in.borrow_mut().push((a[0], e.mem.u32(a[2] + 4)));

                    if a[0] == entry_2 {
                        e.mem.set_u32(a[2], a[2] + 0x40);
                    }
                    Ret::default()
                });
                log(e);
                args![this, input, map].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpcharactermotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpCharacterMotion;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGULAR_VELOCITY: u32 = 0xe0;
    const CENTER_OF_MASS: u32 = 0x60;
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const LINEAR_VELOCITY: u32 = 0xd0;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn matrix(e: &mut Engine, diagonal: [f32; 3]) -> Ptr {
        let address = e.mem.alloc(0x30);
        for (row, value) in diagonal.into_iter().enumerate() {
            e.mem.set_f32(address + 0x14 * row as u32, value);
        }
        Ptr::new(address)
    }
    fn motion(e: &mut Engine) -> Ptr<HkpCharacterMotion> {
        let this = e.new_object::<HkpCharacterMotion>();
        let me = this.addr();
        store_vec(e, me + CENTER_OF_MASS, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, me + INERTIA_AND_MASS_INV, [0.5, 0.25, 0.125, 2.0]);
        store_vec(e, me + LINEAR_VELOCITY, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, me + ANGULAR_VELOCITY, [0.5, 0.5, 0.5, 0.5]);
        this
    }
    fn vector_at(e: &mut Engine, v: Vec4) -> Ptr {
        let address = e.mem.alloc(16);
        store_vec(e, address, v);
        Ptr::new(address)
    }
    fn recording_vtable(
        e: &mut Engine,
        this: Ptr<HkpCharacterMotion>,
    ) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut slots = vec![0u32; 0x58 / 4];
        slots[0x50 / 4] = 0x0100_2000;
        slots[0x54 / 4] = 0x0100_2004;
        e.put_vtable(0x0100_1000, &slots);
        e.set(this, HkpCharacterMotion::vtable, 0x0100_1000);
        for address in [0x0100_2000u32, 0x0100_2004] {
            let shared = Rc::clone(&calls);
            e.register_double(address, move |e, a| {
                let mut words = vec![address];
                words.extend_from_slice(a);

                words.extend((0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)));
                shared.borrow_mut().push(words);
                Ret::default()
            });
        }
        calls
    }
    #[test]
    fn hkp_character_motion_set_inertia_local() {
        Diff::new(entry!(
            0x00d1_ed40,
            record_ops::hkpcharactermotion::hkp_character_motion_set_inertia_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let input = matrix(e, [2.0, 8.0, 4.0]);
            args![this, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_set_inertia_inv_local() {
        Diff::new(entry!(
            0x00d1_edd0,
            record_ops::hkpcharactermotion::hkp_character_motion_set_inertia_inv_local(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let input = matrix(e, [2.0, 0.5, 4.0]);
            args![this, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_apply_angular_impulse() {
        Diff::new(entry!(
            0x00d1_ef50,
            record_ops::hkpcharactermotion::hkp_character_motion_apply_angular_impulse(
                Ptr<HkpCharacterMotion>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let impulse = vector_at(e, [2.0, 4.0, 8.0, 1.0]);
            args![this, impulse].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_apply_force_ov2() {
        Diff::new(entry!(
            0x00d1_efd0,
            record_ops::hkpcharactermotion::hkp_character_motion_apply_force_ov2(
                Ptr<HkpCharacterMotion>,
                f32,
                Ptr,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let _calls = recording_vtable(e, this);
            let force = vector_at(e, [1.0, 2.0, 3.0, 4.0]);
            let point = vector_at(e, [9.0, 9.0, 9.0, 9.0]);
            args![this, 0.5f32, force, point].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_character_motion_apply_torque() {
        Diff::new(entry!(
            0x00d1_f010,
            record_ops::hkpcharactermotion::hkp_character_motion_apply_torque(
                Ptr<HkpCharacterMotion>,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let this = motion(e);
            let _calls = recording_vtable(e, this);
            let torque = vector_at(e, [2.0, 4.0, 6.0, 8.0]);
            args![this, 0.5f32, torque].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkptriangleshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpTriangleShape;
    use engine_typed::havok::{record_ops, HAVOK};
    type Vec4 = [f32; 4];
    const ALL_ONES: u32 = 0x010c_e1c0;
    const BUNDLE_THRESHOLD_FACTOR: u32 = 0x010c_e1e0;
    const EDGE_THRESHOLD_FACTOR: u32 = 0x010c_b430;
    const EXTRUSION: u32 = 0x50;
    const EXTRUSION_FACTOR_TABLE: u32 = 0x011b_3b20;
    const ONES_CAST_RAY: u32 = 0x010e_c7f0;
    const ONE_THIRD: u32 = 0x0106_c2e0;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const VERTEX_C: u32 = 0x40;
    const VERTEX_INDEX_TABLE: u32 = 0x011b_3b4c;
    fn triangle(e: &mut Engine, extruded: bool) -> Ptr<HkpTriangleShape> {
        let this = e.new_object::<HkpTriangleShape>();
        e.set(this, HkpTriangleShape::m_radius, 0.1);
        e.set(this, HkpTriangleShape::m_isExtruded, extruded as u8);
        let base = this.addr();
        store_vec(e, base + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + VERTEX_C, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + EXTRUSION, [0.0, 0.0, -1.0, 0.0]);
        this
    }
    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const LANE_BITS: u32 = 0x010c_92e0;

    pub(crate) const ONES: u32 = 0x010c_7170;
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
        std::array::from_fn(|lane| f(a[lane], b[lane]))
    }
    #[test]
    fn hkp_triangle_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00d1_fee0,
            record_ops::hkptriangleshape::hkp_triangle_shape_calc_content_statistics(
                Ptr<HkpTriangleShape>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            e.register(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                Ret::default()
            });
            args![this, 0x1111u32, 0x2222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_get_num_collision_spheres_impl() {
        Diff::new(entry!(
            0x00d1_ff10,
            record_ops::hkptriangleshape::hkp_triangle_shape_get_num_collision_spheres_impl(
                Ptr<HkpTriangleShape>,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let plain = triangle(e, false);
            let _prism = triangle(e, true);
            args![plain].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00d1_ff20,
            record_ops::hkptriangleshape::hkp_triangle_shape_get_first_vertex(
                Ptr<HkpTriangleShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            store_vec(e, this.addr() + VERTEX_A, [1.0, 2.0, 3.0, 4.0]);
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00d1_ff40,
            record_ops::hkptriangleshape::hkp_triangle_shape_get_centre_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, false);
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_triangle_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d2_0050,
            record_ops::hkptriangleshape::hkp_triangle_shape_get_aabb_impl(
                Ptr<HkpTriangleShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ONE_THIRD, 1.0f32 / 3.0);
            e.set_global(EDGE_THRESHOLD_FACTOR, -0.0001f64);
            e.set_global(BUNDLE_THRESHOLD_FACTOR, -0.0001f32);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_f32(ONES_CAST_RAY + 4 * lane, 1.0);
                e.mem.set_u32(ALL_ONES + 4 * lane, u32::MAX);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(LANE_BITS + 4 * lane, 1 << lane);
            }

            for (index, corner) in [0u32, 1, 2, 0, 1, 2, 0].into_iter().enumerate() {
                e.mem.set_u32(VERTEX_INDEX_TABLE + 4 * index as u32, corner);
            }
            for (index, factor) in [0.0f32, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(EXTRUSION_FACTOR_TABLE + 4 * index as u32, factor);
            }

            let this = triangle(e, true);
            e.register_double(SET_TRANSFORMED_POS, |e, a| {
                let moved = zip_with(load_vec(e, a[2]), [10.0, 0.0, 0.0, 0.0], |p, q| p + q);
                store_vec(e, a[0], moved);
                Ret::default()
            });
            let transform = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            args![this, transform, 0.15f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmultisphereshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpMultiSphereShape;
    use engine_typed::havok::{record_ops, HAVOK};
    const BOUND_MAX_START: u32 = 0x0104_e148;
    const BOUND_MIN_START: u32 = 0x0104_da48;
    const FOUR: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_1588;
    const ONES: u32 = 0x010e_c7f0;
    const SPHERES: u32 = 0x20;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn shape(e: &mut Engine, spheres: &[Vec4]) -> Ptr<HkpMultiSphereShape> {
        let this = e.new_object::<HkpMultiSphereShape>();
        e.set(
            this,
            HkpMultiSphereShape::m_numSpheres,
            spheres.len() as i32,
        );
        for (i, sphere) in spheres.iter().enumerate() {
            store_vec(e, this.addr() + SPHERES + 0x10 * i as u32, *sphere);
        }
        this
    }
    fn transform(e: &mut Engine) -> Ptr {
        let address = e.mem.alloc(0x40);
        store_vec(e, address, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, address + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, address + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, address + 0x30, [10.0, 20.0, 30.0, 0.0]);
        Ptr::new(address)
    }
    const OUT_HIT_FRACTION: u32 = 0x10;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn ray(e: &mut Engine, from: Vec4, to: Vec4) -> Ptr {
        let input = e.mem.alloc(0x20);
        store_vec(e, input, from);
        store_vec(e, input + 0x10, to);
        Ptr::new(input)
    }
    #[test]
    fn hkp_multi_sphere_shape_get_num_collision_spheres_impl() {
        Diff::new(entry!(0x00d2_a5f0, record_ops::hkpmultisphereshape::hkp_multi_sphere_shape_get_num_collision_spheres_impl(Ptr<HkpMultiSphereShape>) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                store_vec(e, ONES, [1.0; 4]);
                e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
                e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
                e.set_global(FOUR, 4.0f64);
                e.set_global(HALF, 0.5f64);

                let this = shape(e, &[[0.0; 4]; 3]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_shape_construct() {
        Diff::new(entry!(
            0x00d2_a760,
            record_ops::hkpmultisphereshape::hkp_multi_sphere_shape_construct(
                Ptr<HkpMultiSphereShape>,
                u32,
                i32,
            ) -> Ptr<
                HkpMultiSphereShape,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let source = e.mem.alloc(0x30);
            store_vec(e, source, [1.0, 2.0, 3.0, 0.5]);
            store_vec(e, source + 0x10, [4.0, 5.0, 6.0, 0.75]);
            store_vec(e, source + 0x20, [7.0, 8.0, 9.0, 1.0]);
            let this = e.new_object::<HkpMultiSphereShape>();
            e.mem.set_u32(this.addr() + 8, 0xdead);
            args![this, source, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d2_a7c0,
            record_ops::hkpmultisphereshape::hkp_multi_sphere_shape_get_aabb_impl(
                Ptr<HkpMultiSphereShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            store_vec(e, ONES, [1.0; 4]);
            e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
            e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
            e.set_global(FOUR, 4.0f64);
            e.set_global(HALF, 0.5f64);

            let this = shape(e, &[[1.0, 2.0, 3.0, 1.0], [-1.0, 0.0, 0.0, 2.0]]);
            let matrix = transform(e);
            let out = e.mem.alloc(0x20);
            args![this, matrix, 0.5f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00d2_a920, record_ops::hkpmultisphereshape::hkp_multi_sphere_shape_get_collision_spheres_impl(Ptr<HkpMultiSphereShape>, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                store_vec(e, ONES, [1.0; 4]);
                e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
                e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
                e.set_global(FOUR, 4.0f64);
                e.set_global(HALF, 0.5f64);

                let this = shape(e, &[[1.0, 2.0, 3.0, 0.5]]);
                let out = e.mem.alloc(0x10);

                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_multi_sphere_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00d2_ab90,
            record_ops::hkpmultisphereshape::hkp_multi_sphere_shape_cast_ray_impl(
                Ptr<HkpMultiSphereShape>,
                Ptr,
                Ptr,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            store_vec(e, ONES, [1.0; 4]);
            e.set_global(BOUND_MIN_START, f32::from_bits(0x7f7f_ffee));
            e.set_global(BOUND_MAX_START, f32::from_bits(0xff7f_ffee));
            e.set_global(FOUR, 4.0f64);
            e.set_global(HALF, 0.5f64);

            profile_stream(e);
            let this = shape(e, &[[0.0, 0.0, 0.0, 1.0], [0.0, 3.0, 0.0, 1.0]]);
            let input = ray(e, [0.0, -5.0, 0.0, 0.0], [0.0, 5.0, 0.0, 0.0]);
            let output = e.mem.alloc(0x50);
            e.mem.set_f32(output + OUT_HIT_FRACTION, 1.0);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstdiostreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkStdioStreamWriter;
    use engine_typed::havok::{record_ops, HAVOK};
    const CRT_FFLUSH: u32 = 0x00ec_da70;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn writer(e: &mut Engine, file: u32, closes: bool) -> u32 {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record + 8, file);
        e.mem.set_u8(record + 0xc, u8::from(closes));
        record
    }
    const CRT_FTELL: u32 = 0x00ec_b562;
    #[test]
    fn hk_stdio_stream_writer_flush() {
        Diff::new(entry!(
            0x00d2_bec0,
            record_ops::hkstdiostreamwriter::hk_stdio_stream_writer_flush(
                Ptr<HkStdioStreamWriter>,
            ) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            answer(e, CRT_FFLUSH, 0xffff_fffe);
            let this = writer(e, 0x7000, true);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stdio_stream_writer_is_ok() {
        Diff::new(entry!(
            0x00d2_bed0,
            record_ops::hkstdiostreamwriter::hk_stdio_stream_writer_is_ok(
                Ptr<HkStdioStreamWriter>,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let out = e.mem.alloc(4);
            let open = writer(e, 0x7000, true);
            args![open, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_stdio_stream_writer_tell() {
        Diff::new(entry!(
            0x00d2_bf20,
            record_ops::hkstdiostreamwriter::hk_stdio_stream_writer_tell(
                Ptr<HkStdioStreamWriter>,
            ) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            answer(e, CRT_FTELL, 1234);
            let this = writer(e, 0x7000, true);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpExtendedMeshShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
    const LANE_MASK: u32 = 0x010c_4c10;
    const TRIANGLE_RADIUS: u32 = 0x011b_153c;
    fn new_shape(e: &mut Engine, triangle_subparts: u32) -> u32 {
        let shape = e.mem.alloc(0x100);
        e.mem.set_u32(shape + 0xb0, 8);
        e.mem.set_u32(shape + 0xb8, triangle_subparts);
        put(
            e,
            shape + 0x80,
            &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x3f80_0000],
        );
        e.mem.set_u8(shape + 0xd8, 3);
        e.mem.set_u32(shape + 0xdc, 0xf1f1);
        e.mem.set_u32(shape + 0xe4, 0x3dcc_cccd);
        shape
    }
    fn put(e: &mut Engine, address: u32, words: &[u32]) {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * i as u32, *word);
        }
    }
    const IS_DEGENERATE: u32 = 0x00ce_b8d0;
    fn container(
        e: &mut Engine,
        shape_type: u32,
        degenerate: Vec<bool>,
    ) -> (u32, Rc<RefCell<Vec<Vec<u32>>>>) {
        let shape = new_shape(e, 0);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, CHILD_DOUBLE);
        e.mem.set_u32(vtable + 0xc, NEXT_DOUBLE);
        e.mem.set_u32(shape + 0x10, vtable);
        let triangle = e.mem.alloc(0x60);
        e.mem.set_u32(triangle + 0xc, shape_type);
        let asked = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&asked);
        e.register_double(CHILD_DOUBLE, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: triangle,
                ..Ret::default()
            }
        });
        e.register_double(NEXT_DOUBLE, |_, _| Ret {
            eax: 0x4242,
            ..Ret::default()
        });
        let flag = e.mem.alloc(4);
        let answers = RefCell::new(degenerate.into_iter());
        e.register_double(IS_DEGENERATE, move |e, a| {
            let answer = answers
                .borrow_mut()
                .next()
                .expect("unexpected isDegenerate");
            e.mem.set_u8(flag, u8::from(answer));
            assert_eq!(a[1..4], [triangle + 0x20, triangle + 0x30, triangle + 0x40]);
            assert_eq!(a[4], 0x33d6_bf95);
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
        (shape + 0x10, asked)
    }
    const CHILD_DOUBLE: u32 = 0x0900_0400;
    const NEXT_DOUBLE: u32 = 0x0900_0410;
    #[test]
    fn get_mesh_material() {
        Diff::new(entry!(
            0x00d5_5530,
            record_ops::hkpextendedmeshshape::get_mesh_material(
                Ptr<HkpExtendedMeshShape>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
            e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
            for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
            }

            let shape = new_shape(e, 1);

            let table = e.mem.alloc(0x10);
            put(e, table, &[0x0303_0201]);
            e.mem.set_u8(shape + 0x21, 1);
            e.mem.set_u16(shape + 0x22, 4);
            e.mem.set_u32(shape + 0x24, table);
            e.mem.set_u16(shape + 0x28, 1);
            e.mem.set_u32(shape + 0x2c, 0x1000);
            args![shape, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collision_filter_info_falls_back_to_the_default() {
        Diff::new(entry!(0x00d5_55d0, record_ops::hkpextendedmeshshape::collision_filter_info_falls_back_to_the_default(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
                e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
                for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                    e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
                }

                let shape = new_shape(e, 1);
                let table = e.mem.alloc(0x10);
                put(e, table, &[0x77]);
                e.mem.set_u8(shape + 0x21, 1);
                e.mem.set_u32(shape + 0x24, 0);
                e.mem.set_u16(shape + 0x28, 1);
                args![shape + 0x10, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn first_key_is_the_first_child_unless_it_is_degenerate() {
        Diff::new(entry!(0x00d5_5b40, record_ops::hkpextendedmeshshape::first_key_is_the_first_child_unless_it_is_degenerate(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
                e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
                for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                    e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
                }

                let (this, _asked) = container(e, 3, vec![false, true]);
                e.mem.set_u32(this - 0x10 + 0xb8, 1);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn next_key_walks_children_subparts_then_convex_shapes() {
        Diff::new(entry!(0x00d5_5bd0, record_ops::hkpextendedmeshshape::next_key_walks_children_subparts_then_convex_shapes(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
                e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
                for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
                    e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
                }

                let (this, _asked) = container(e, 3, vec![false, false, true, false, false, false]);
                let shape = this - 0x10;
                let subparts = e.mem.alloc(0xc0);
                e.mem.set_u32(shape + 0xb4, subparts);
                e.mem.set_u32(shape + 0xb8, 2);
                e.mem.set_u32(subparts + 0x14, 2);
                e.mem.set_u32(subparts + 0x60 + 0x14, 1);
                let convex = e.mem.alloc(0x80);
                e.mem.set_u32(shape + 0xc0, convex);
                e.mem.set_u32(convex + 0x18, 2);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkpconvextransformshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpConvexTransformShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
    const TRANSFORM: u32 = 0x20;
    fn fake(slot: u32) -> u32 {
        FAKE_BASE + slot
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape(e: &mut Engine) -> (Ptr<HkpConvexTransformShape>, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let slots: Vec<u32> = (0..24).map(|index| fake(4 * index)).collect();
        e.put_vtable(CHILD_VTABLE, &slots);
        let child = e.mem.alloc(0x40);
        e.mem.set_u32(child, CHILD_VTABLE);
        let this = e.new_object::<HkpConvexTransformShape>();
        e.set(this, HkpConvexTransformShape::m_childShape, child);
        let base = this.addr() + TRANSFORM;
        store_vec(e, base, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, base + 0x10, [-1.0, 0.0, 0.0, 0.0]);
        store_vec(e, base + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, base + 0x30, [10.0, 20.0, 30.0, 0.0]);
        e.call_log = Some(vec![]);
        (this, child)
    }
    const CHILD_VTABLE: u32 = 0x0200_0000;
    const FAKE_BASE: u32 = 0x7000_0000;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const SET_MUL: u32 = 0x00cb_2240;
    const SLOT_AABB: u32 = 0x1c;
    const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SLOT_CAST_RAY: u32 = 0x20;
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }
    pub(crate) const OUT_SHAPE_KEYS: u32 = 0x20;
    pub(crate) const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
    const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
    const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
    const SLOT_CENTRE: u32 = 0x44;
    const SLOT_FIRST_VERTEX: u32 = 0x34;
    const SLOT_COLLISION_SPHERES: u32 = 0x30;
    const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
    #[test]
    fn hkp_convex_transform_shape_get_num_collision_spheres_impl() {
        Diff::new(entry!(0x00d5_d720, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_num_collision_spheres_impl(Ptr<HkpConvexTransformShape>) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_NUM_COLLISION_SPHERES), |_, _| ret(5));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_calc_content_statistics() {
        Diff::new(entry!(0x00d5_d730, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_calc_content_statistics(Ptr<HkpConvexTransformShape>, u32, u32)))

            .goes_by_address(&[0x00c9_0360]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(0xc), |_, _| Ret::default());
                e.register_double(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                    Ret::default()
                });
                let collector = e.mem.alloc(0x10);
                e.mem.set_u32(collector, CHILD_VTABLE);
                args![this, collector, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_container() {
        Diff::new(entry!(
            0x00d5_d760,
            record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_container(
                Ptr<HkpConvexTransformShape>,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn transform_setter_copies_four_vectors_bit_for_bit() {
        Diff::new(entry!(0x00d5_d770, record_ops::hkpconvextransformshape::transform_setter_copies_four_vectors_bit_for_bit(Ptr<HkpConvexTransformShape>, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = shape(e);
                let source = e.mem.alloc(0x40);
                for word in 0..16u32 {
                    e.mem.set_u32(source + 4 * word, 0x7fc0_0000 + word);
                }
                args![this, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d5_d800,
            record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_aabb_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00cb_2240])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _child) = shape(e);
            e.register_double(SET_MUL, |_, _| Ret::default());
            e.register_double(fake(SLOT_AABB), |_, _| Ret::default());
            let transform = e.mem.alloc(0x40);
            let out = e.mem.alloc(0x20);
            args![this, transform, 0.5f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_maximum_projection() {
        Diff::new(entry!(0x00d5_d840, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_maximum_projection(Ptr<HkpConvexTransformShape>, Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                let seen = Rc::new(RefCell::new(None));
                let record = Rc::clone(&seen);
                e.register_double(fake(SLOT_MAXIMUM_PROJECTION), move |e, a| {
                    *record.borrow_mut() = Some(load_vec(e, a[1]));
                    Ret {
                        st0: 2.0,
                        ..Ret::default()
                    }
                });
                let direction = vector_at(e, [1.0, 2.0, 3.0, 0.0]);
                args![this, direction].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00d5_d940,
            record_ops::hkpconvextransformshape::hkp_convex_transform_shape_cast_ray_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                Ptr,
                Ptr,
            )
                -> Ptr
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            let _stream = profile_stream(e);
            let seen = Rc::new(RefCell::new(None));
            let record = Rc::clone(&seen);
            e.register_double(fake(SLOT_CAST_RAY), move |e, a| {
                let depth = e.mem.u32(a[3] + OUT_SHAPE_KEY_INDEX);
                *record.borrow_mut() = Some((load_vec(e, a[2]), load_vec(e, a[2] + 0x10), depth));
                store_vec(e, a[3], [1.0, 0.0, 0.0, 0.0]);
                e.mem.set_u8(a[1], 1);
                Ret::default()
            });
            let rotations = Rc::new(RefCell::new(Vec::new()));
            let rotated = Rc::clone(&rotations);
            e.register_double(SET_ROTATED_DIR, move |e, a| {
                rotated.borrow_mut().push((a[0], a[1], load_vec(e, a[2])));
                store_vec(e, a[0], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [10.0, 20.0, 31.0, 0.0]);
            store_vec(e, input + 0x10, [11.0, 20.0, 30.0, 0.0]);
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output + OUT_SHAPE_KEY_INDEX, 1);
            e.mem.set_u32(output + OUT_SHAPE_KEYS + 4, 0xffff_ffff);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(0x00d5_dae0, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_cast_ray_with_collector_impl(Ptr<HkpConvexTransformShape>, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00cb_2240]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                let _stream = profile_stream(e);
                let motion = e.mem.alloc(0x40);
                let cd_body = e.mem.alloc(0x10);
                e.mem.set_u32(cd_body + 8, motion);
                e.register_double(SET_MUL, |_, _| Ret::default());
                let seen = Rc::new(RefCell::new(None));
                let record = Rc::clone(&seen);
                e.register_double(fake(SLOT_CAST_RAY_WITH_COLLECTOR), move |e, a| {
                    let body: [u32; 4] =
                        std::array::from_fn(|word| e.mem.u32(a[2] + 4 * word as u32));
                    *record.borrow_mut() =
                        Some((load_vec(e, a[1]), load_vec(e, a[1] + 0x10), body, a[3]));
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                store_vec(e, input, [10.0, 20.0, 31.0, 0.0]);
                store_vec(e, input + 0x10, [11.0, 20.0, 30.0, 0.0]);
                let collector = e.mem.alloc(0x10);
                args![this, input, cd_body, collector].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(0x00d5_dc70, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_supporting_vertex_impl(Ptr<HkpConvexTransformShape>, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = shape(e);
                let seen = Rc::new(RefCell::new(None));
                let record = Rc::clone(&seen);
                e.register_double(fake(SLOT_SUPPORTING_VERTEX), move |e, a| {
                    *record.borrow_mut() = Some(load_vec(e, a[1]));
                    store_vec(e, a[2], [1.0, 0.0, 0.0, 0.5]);
                    Ret::default()
                });
                let direction = vector_at(e, [1.0, 2.0, 3.0, 0.0]);
                let out = e.mem.alloc(0x10);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(0x00d5_dd40, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl(Ptr<HkpConvexTransformShape>, Ptr, i32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_CONVERT_VERTEX_IDS), |e, a| {
                    for index in 0..a[2] {
                        store_vec(e, a[3] + 0x10 * index, [index as f32, 0.0, 0.0, 7.0]);
                    }
                    Ret::default()
                });
                let ids = e.mem.alloc(8);
                let out = e.mem.alloc(0x40);
                args![this, ids, 2i32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00d5_de40,
            record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_centre_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            e.register_double(fake(SLOT_CENTRE), |e, a| {
                store_vec(e, a[1], [1.0, 0.0, 0.0, 0.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00d5_dea0,
            record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_first_vertex(
                Ptr<HkpConvexTransformShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            e.register_double(fake(SLOT_FIRST_VERTEX), |e, a| {
                store_vec(e, a[1], [0.0, 1.0, 0.0, 0.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00d5_df10, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_get_collision_spheres_impl(Ptr<HkpConvexTransformShape>, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = shape(e);
                let source = e.mem.alloc(0x20);
                store_vec(e, source, [1.0, 0.0, 0.0, 0.5]);
                store_vec(e, source + 0x10, [0.0, 1.0, 0.0, 0.75]);
                e.register_double(fake(SLOT_COLLISION_SPHERES), move |_, _| ret(source));
                e.register_double(fake(SLOT_NUM_COLLISION_SPHERES), |_, _| ret(2));
                let out = e.mem.alloc(0x20);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_calc_size_for_spu() {
        Diff::new(entry!(0x00d5_e020, record_ops::hkpconvextransformshape::hkp_convex_transform_shape_calc_size_for_spu(Ptr<HkpConvexTransformShape>, u32, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| ret(0x30));
                args![this, 7u32, 0x200u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_slot_10_gives_the_field_address_or_null {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::ConvexListShape;
    use engine_typed::havok::{record_ops, HAVOK};
    const SUPPORT_START: u32 = 0x0104_e148;
    const SLOT_COLLISION_SPHERES: u32 = 0x30;
    const SLOT_VERTEX_COUNT: u32 = 0x2c;
    fn counting_child(e: &mut Engine, n: u32, tag: u32) -> u32 {
        let count_fn = 0x00bc_0000 + tag * 2;
        let spheres_fn = count_fn + 1;
        e.register_double(count_fn, move |_, _| Ret {
            eax: n,
            ..Ret::default()
        });
        e.register_double(spheres_fn, move |e, a| {
            e.mem.set_u32(a[1], tag);
            Ret::default()
        });
        child_with(
            e,
            &[
                (SLOT_VERTEX_COUNT, count_fn),
                (SLOT_COLLISION_SPHERES, spheres_fn),
            ],
        )
    }
    fn list_of(e: &mut Engine, children: &[u32]) -> Ptr<ConvexListShape> {
        let this = e.new_object::<ConvexListShape>();
        let array = e.mem.alloc(4 * children.len().max(1) as u32);
        for (i, c) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.set(this, ConvexListShape::children, array);
        e.set(this, ConvexListShape::child_count, children.len() as i32);
        this
    }
    fn child_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    const HALVES: u32 = 0x010c_71d0;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const SMALLEST_FLOAT: u32 = 0x0104_e148;
    const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    fn vertex_child(e: &mut Engine, vertex: Vec4, tag: u32) -> u32 {
        let handler = 0x00bd_0000 + tag;
        e.register_double(handler, move |e, a| {
            store_vec(e, a[2], vertex);
            Ret::default()
        });
        child_with(e, &[(SLOT_SUPPORTING_VERTEX, handler)])
    }
    const SLOT_GET_AABB: u32 = 0x1c;
    fn box_child(e: &mut Engine, low: Vec4, high: Vec4, tag: u32) -> u32 {
        let handler = 0x00be_0000 + tag;
        e.register_double(handler, move |e, a| {
            assert_eq!(a[2], 0.5f32.to_bits());
            store_vec(e, a[3], low);
            store_vec(e, a[3] + 0x10, high);
            Ret::default()
        });
        child_with(e, &[(SLOT_GET_AABB, handler)])
    }
    #[test]
    fn slot_10_gives_the_field_address_or_null() {
        Diff::new(entry!(0x00d5_e0f0, record_ops::support_94_slot_10_gives_the_field_address_or_null::slot_10_gives_the_field_address_or_null(Ptr<ConvexListShape>) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                args![0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn slot_2c_sums_the_children() {
        Diff::new(entry!(0x00d5_e190, record_ops::support_94_slot_10_gives_the_field_address_or_null::slot_2c_sums_the_children(Ptr<ConvexListShape>) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = counting_child(e, 3, 1);
                let b = counting_child(e, 4, 2);
                let this = list_of(e, &[a, b]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn collision_spheres_follow_each_other() {
        Diff::new(entry!(0x00d5_e1c0, record_ops::support_94_slot_10_gives_the_field_address_or_null::collision_spheres_follow_each_other(Ptr<ConvexListShape>, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = counting_child(e, 2, 1);
                let b = counting_child(e, 1, 2);
                let this = list_of(e, &[a, b]);
                let out = e.mem.alloc(0x40);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_children_or_flag() {
        Diff::new(entry!(0x00d5_e210, record_ops::support_94_slot_10_gives_the_field_address_or_null::without_children_or_flag(Ptr, u8)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
                e.mem.set_u32(SMALLEST_FLOAT, 0xff7f_ffee);
                for lane in 0..4 {
                    e.mem.set_f32(HALVES + lane * 4, 0.5);
                }

                let this = e.mem.alloc(0x80);
                e.mem.set_f32(this + 0x30, 5.0);
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn supporting_vertex_takes_the_best_child_and_tags_its_index() {
        Diff::new(entry!(0x00d5_e300, record_ops::support_94_slot_10_gives_the_field_address_or_null::supporting_vertex_takes_the_best_child_and_tags_its_index(Ptr<ConvexListShape>, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = vertex_child(e, [1.0, 0.0, 0.0, 0.0], 1);
                let b = vertex_child(e, [0.0, 3.0, 1.0, 0.0], 2);
                let c = vertex_child(e, [0.0, 3.0, 1.0, 0.0], 3);
                let this = list_of(e, &[a, b, c]);
                let direction = e.mem.alloc(16);
                store_vec(e, direction, [1.0, 1.0, 1.0, 0.0]);
                let out = e.mem.alloc(16);
                e.mem.set_u32(out + 0xc, 0xffff_ffff);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn aabb_merges_the_childrens_boxes() {
        Diff::new(entry!(0x00d5_e3c0, record_ops::support_94_slot_10_gives_the_field_address_or_null::aabb_merges_the_childrens_boxes(Ptr<ConvexListShape>, Ptr, f32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = box_child(e, [0.0, -1.0, 2.0, 0.0], [1.0, 1.0, 3.0, 0.0], 1);
                let b = box_child(e, [-2.0, 0.0, 2.5, 0.0], [0.5, 4.0, 2.5, 0.0], 2);
                let this = list_of(e, &[a, b]);
                let out = e.mem.alloc(0x20);
                args![this, 0x1000u32, 0.5f32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hksystemmemoryblockserver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkSystemMemoryBlockServer;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn server(e: &mut Engine, recommended: u32, used: u32, limit: u32) -> (u32, Calls) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 4, recommended);
        e.mem.set_u32(this + 8, used);
        e.mem.set_u32(this + 0xc, limit);
        e.mem.set_u32(this + 0x10, allocator);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for (slot, answer) in [(ALLOCATE_SLOT, 0x7000u32), (FREE_SLOT, 0x7100)] {
            let log = Rc::clone(&calls);
            e.register_double(slot, move |_, a| {
                log.borrow_mut().push((slot, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        (this, calls)
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0080;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const FREE_SLOT: u32 = 0x0900_0081;
    #[test]
    fn hk_system_memory_block_server_recommend_size() {
        Diff::new(entry!(0x00d6_03f0, record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_recommend_size(Ptr<HkSystemMemoryBlockServer>, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,0xffff,0x10000,0x10001,0x20000,0x2ffff])]).setup(|e,c|{let size=c.word(0);
                let (this, _) = server(e, 0x10000, 0, 0);
                args![this, size].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_allocate() {
        Diff::new(entry!(
            0x00d6_0420,
            record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_allocate(
                Ptr<HkSystemMemoryBlockServer>,
                u32,
                Ptr,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _calls) = server(e, 0x10000, 0x100, 0);
            let granted = e.mem.alloc(4);
            args![this, 0x40u32, granted].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_free() {
        Diff::new(entry!(
            0x00d6_0460,
            record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_free(
                Ptr<HkSystemMemoryBlockServer>,
                Ptr,
                u32,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _calls) = server(e, 0x10000, 0x300, 0);
            args![this, 0x5000u32, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_get_total_available_memory() {
        Diff::new(entry!(0x00d6_0480, record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_get_total_available_memory(Ptr<HkSystemMemoryBlockServer>) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (unlimited, _) = server(e, 0, 0x300, 0);
                args![unlimited].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_set_memory_limit() {
        Diff::new(entry!(0x00d6_04a0, record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_set_memory_limit(Ptr<HkSystemMemoryBlockServer>, Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = server(e, 0, 0x300, 0);
                let result = e.mem.alloc(4);
                args![this, result, 0x2ffu32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_system_memory_block_server_critical_alloc() {
        Diff::new(entry!(0x00d6_04e0, record_ops::hksystemmemoryblockserver::hk_system_memory_block_server_critical_alloc(Ptr<HkSystemMemoryBlockServer>, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _calls) = server(e, 0x10000, 0x300, 0x400);
                args![this, 0x40u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstringbuf {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops;
    use engine_typed::havok::record_ops::layouts::HkStringBuf;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_CPY: u32 = 0x00cb_1260;
    const STR_LEN: u32 = 0x00cb_10d0;
    fn buffer(e: &mut Engine) -> u32 {
        e.mem.alloc(0x8c)
    }
    fn install(e: &mut Engine) {
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, TEMP_ALLOCATOR);
        answer(e, GET_MEMORY_ROUTER, router);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(MEM_CPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let block = e.mem.alloc(count);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size.min(count) {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    const TEMP_ALLOCATOR: u32 = 0x00a1_10c0;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    #[test]
    fn hk_string_buf_hk_string_buf() {
        Diff::new(entry!(
            0x00d6_1a50,
            record_ops::hkstringbuf::hk_string_buf_hk_string_buf(
                Ptr<HkStringBuf>,
                Ptr,
            ) -> Ptr<HkStringBuf>
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let this = buffer(e);
            let first = put_string(e, b"hello world");
            args![this, first].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_constructor_allocates_a_block_for_a_large_buffer() {
        Diff::new(entry!(
            0x00d6_1b80,
            record_ops::hkstringbuf::copy_constructor_allocates_a_block_for_a_large_buffer(
                Ptr<HkStringBuf>,
                Ptr<HkStringBuf>,
            )
                -> Ptr<
                HkStringBuf,
            >
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);

            let allocator_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(allocator_vtable + 0xc, 0x0900_0040);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, allocator_vtable);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 0xc, allocator);
            answer(e, GET_MEMORY_ROUTER, router);
            let block = e.mem.alloc(0x400);
            let requests = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&requests);
            e.register_double(0x0900_0040, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[1]));
                e.mem.set_u32(a[1], 1024);
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });

            let other = buffer(e);
            let data = e.mem.alloc(200);
            for i in 0..200 {
                e.mem.set_u8(data + i, (i % 251) as u8);
            }
            e.mem.set_u32(other, data);
            e.mem.set_u32(other + 4, 200);
            let this = buffer(e);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgpconvexhull {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkgpConvexHull;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const FTOL: u32 = 0x00ec_62c0;
    const GRID_MAX_DOUBLE: u32 = 0x010d_3698;
    const GRID_MAX_FLOAT: u32 = 0x010d_3690;
    const GRID_MIN_DOUBLE: u32 = 0x010d_3688;
    const GRID_MIN_FLOAT: u32 = 0x010d_3694;
    const GRID_ROUND_DOWN: u32 = 0x0102_295c;
    const HALF_FLOAT: u32 = 0x0101_6248;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }
    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }
    fn vertex_list(e: &mut Engine, imp: u32, positions: &[[f32; 4]]) -> Vec<u32> {
        let nodes: Vec<u32> = positions.iter().map(|_| e.mem.alloc(0x30)).collect();
        for (index, position) in positions.iter().enumerate() {
            put_vec(e, nodes[index] + 0x10, *position);
            let next = nodes.get(index + 1).copied().unwrap_or(0);
            e.mem.set_u32(nodes[index], next);
        }
        e.mem
            .set_u32(imp + 0x24, nodes.first().copied().unwrap_or(0));
        e.mem.set_i32(imp + 0x28, positions.len() as i32);
        nodes
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    #[test]
    fn finds_a_vertex_in_the_grid_cell() {
        Diff::new(entry!(
            0x00d7_5fc0,
            record_ops::hkgpconvexhull::finds_a_vertex_in_the_grid_cell(
                Ptr<HkgpConvexHull>,
                Ptr,
            ) -> bool
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f64(GRID_MAX_DOUBLE, 8191.0);
            e.mem.set_f32(GRID_MAX_FLOAT, 8191.0);
            e.mem.set_f64(GRID_MIN_DOUBLE, -8192.0);
            e.mem.set_f32(GRID_MIN_FLOAT, -8192.0);
            e.mem.set_f32(GRID_ROUND_DOWN, -0.5);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let ftol_log = Rc::clone(&log);
            e.register_double(FTOL, move |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                ftol_log.borrow_mut().push((FTOL, a.to_vec()));
                Ret {
                    eax: value as i32 as u32,
                    ..Ret::default()
                }
            });
            let (hull, imp) = hull_with_impl(e);
            put_vec(e, imp + 0xf0, [0.0; 4]);
            put_vec(e, imp + 0x100, [1.0; 4]);
            let nodes = vertex_list(e, imp, &[[0.0; 4]; 2]);
            for (node, (x, y)) in nodes.iter().zip([(8, 8), (3, 5)]) {
                e.mem.set_i32(node + 0x20, x);
                e.mem.set_i32(node + 0x24, y);
            }
            let point = e.mem.alloc(0x10);
            put_vec(e, point, [3.2, 4.7, 9.9, 0.0]);
            args![hull, point].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstringmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops;
    use engine_typed::havok::record_ops::layouts::HkCachedHashMap;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const STR_CMP: u32 = 0x00cb_0fa0;

    fn insert(e: &mut Engine, map: u32, key: u32, value: u32) {
        e.call(0x00d8_74d0, &args![map, key, value]);
    }
    fn install(e: &mut Engine) -> Blocks {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let freed: Blocks = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        freed
    }
    fn new_map(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x10);
        assert_eq!(e.call(0x00d8_7790, &args![this, 0u32]).u32(), this);
        this
    }
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 4);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0050;
    type Blocks = Rc<RefCell<Vec<(u32, i32)>>>;
    const FREE_SLOT: u32 = 0x0900_0051;
    #[test]
    fn hk_cached_hash_map_clear() {
        Diff::new(entry!(
            0x00d8_7760,
            record_ops::hkstringmap::hk_cached_hash_map_clear(Ptr<HkCachedHashMap>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let map = new_map(e);
            for name in [b"x", b"y", b"z"] {
                let key = put_string(e, name);
                insert(e, map, key, 1);
            }
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectnative {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::{
        HkDataArrayNative, HkDataObjectNative, HkDataWorldNative,
    };
    use engine_typed::havok::{record_ops, HAVOK};
    #[allow(clippy::too_many_arguments)] // Fields of the native array fixture.
    fn array_native(
        e: &mut Engine,
        world: u32,
        data: u32,
        count: u32,
        stride: u32,
        member_type: u32,
        class: u32,
        tuple_size: u32,
    ) -> u32 {
        let this = e.mem.alloc(0x2c);
        for (offset, value) in [
            (0xc, world),
            (0x10, data),
            (0x14, count),
            (0x18, stride),
            (0x1c, member_type),
            (0x20, class),
            (0x28, tuple_size),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        this
    }
    #[test]
    fn hk_data_world_native_get_type() {
        Diff::new(entry!(
            0x00db_b610,
            record_ops::hkdataobjectnative::hk_data_world_native_get_type(
                Ptr<HkDataWorldNative>,
                Ptr,
            ) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let out = e.mem.alloc(8);

            args![0x1000u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn two_shared_getters_read_the_fields() {
        Diff::new(entry!(
            0x00db_bc00,
            record_ops::hkdataobjectnative::two_shared_getters_read_the_fields(
                Ptr<HkDataArrayNative>,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 0x14, 0x1414);
            e.mem.set_u32(this + 0x24, 0x2424);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_as_vec() {
        Diff::new(entry!(
            0x00db_bc50,
            record_ops::hkdataobjectnative::hk_data_array_native_as_vec(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let array = array_native(e, 0, 0x7000, 10, 12, 0, 0, 0);
            args![array, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_as_string() {
        Diff::new(entry!(
            0x00db_bc60,
            record_ops::hkdataobjectnative::hk_data_array_native_as_string(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let data = e.mem.alloc(16);
            e.mem.set_u32(data + 4, 0x9001);
            let array = array_native(e, 0, data, 2, 4, 0x1d, 0, 0);
            args![array, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_as_real() {
        Diff::new(entry!(
            0x00db_bca0,
            record_ops::hkdataobjectnative::hk_data_array_native_as_real(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let data = e.mem.alloc(16);
            e.mem.set_f32(data, 1.5);
            e.mem.set_u32(data + 4, 0x7f80_0001);
            e.mem.set_u16(data + 8, 0x3fc0);
            e.mem.set_u16(data + 10, 0xbf80);
            let float_array = array_native(e, 0, data, 2, 4, 0xb, 0, 0);
            args![float_array, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_as_int64() {
        Diff::new(entry!(
            0x00db_bd70,
            record_ops::hkdataobjectnative::hk_data_array_native_as_int64(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u64
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let data = e.mem.alloc(16);
            e.mem.set_u64(data + 8, 0x1122_3344_5566_7788);
            let array = array_native(e, 0, data, 2, 8, 9, 0, 0);
            args![array, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_next_member() {
        Diff::new(entry!(
            0x00dc_9520,
            record_ops::hkdataobjectnative::hk_data_object_native_get_next_member(
                Ptr<HkDataObjectNative>,
                i32,
            )
                -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            args![0x1000u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstructurelayout {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkStructureLayout;
    use engine_typed::havok::{record_ops, HAVOK};
    const DEFAULT_LAYOUT_RULES: u32 = 0x011b_7b88;
    #[test]
    fn hk_structure_layout_hk_structure_layout() {
        Diff::new(entry!(
            0x00dc_1670,
            record_ops::hkstructurelayout::hk_structure_layout_hk_structure_layout(
                Ptr<HkStructureLayout>,
            )
                -> Ptr<
                HkStructureLayout,
            >
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x011b_7000, 0x1000);
            e.set_global(DEFAULT_LAYOUT_RULES, 0x0100_0104u32);
            let this = e.mem.alloc(4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::{ArrayOfTuplesImplementation, HkDataClassDict};
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SRC: u32 = 0x0900_4000;
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let object = e.mem.alloc(size);
        let vtable = stub_vtable(e, base);
        e.mem.set_u32(object, vtable);
        object
    }
    fn view_world(e: &mut Engine) -> (u32, u32, u32) {
        let tuples = stub_object(e, TUP, 0x28);
        let elements = stub_object(e, ELS, 0x20);
        let vtable = stub_vtable(e, VWS);
        e.mem.set_u32(tuples + 0xc, vtable);
        e.mem.set_u32(tuples + 0x18, tuples);
        e.mem.set_u32(tuples + 0x20, elements);
        e.mem.set_u32(tuples + 0x24, 3);
        e.mem.set_i32(tuples + 0x1c, 10);
        (tuples + 0xc, tuples, elements)
    }
    const ELS: u32 = 0x0900_2000;
    const TUP: u32 = 0x0900_1000;
    const VWS: u32 = 0x0900_3000;
    fn stub_vtable(e: &mut Engine, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| Ret::default());
        }
        vtable
    }
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;
    pub const ARRAY_GROW: u32 = 0x00c9_0940;
    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub const MEM_COPY: u32 = 0x00cb_1260;
    pub const MEM_SET: u32 = 0x00ec_61c0;
    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    pub const STRING_DUP: u32 = 0x00cb_1410;
    pub const STRING_FREE: u32 = 0x00cb_13c0;
    pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
    pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;
    pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
    pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
    pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
    pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
    pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }
    fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(class + 0xc, world);

        let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
        for (i, (name, handle, member_type)) in members.iter().enumerate() {
            let record = data + 0x18 * i as u32;
            e.mem.set_u32(record, *name);
            e.mem.set_u32(record + 4, *handle);
            e.mem.set_u32(record + 0x10, *member_type);
        }
        e.mem.set_u32(class + 0x28, data);
        e.mem.set_u32(class + 0x2c, members.len() as u32);
        e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
        class
    }
    fn make_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x0c);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }
    fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
        maps.borrow_mut()
            .entry(map)
            .or_default()
            .push((key.to_string(), pointer, value));
    }
    fn string_maps(e: &mut Engine) -> StringMaps {
        let state: StringMaps = Rc::default();
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
            let key = read_text(e, a[1]);
            let found = maps
                .borrow()
                .get(&a[0])
                .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
            ret(found.unwrap_or(a[2]))
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            let key = read_text(e, a[1]);
            let mut maps = maps.borrow_mut();
            let entries = maps.entry(a[0]).or_default();
            match entries.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) => {
                    entry.1 = a[1];
                    entry.2 = a[2];
                }
                None => entries.push((key, a[1], a[2])),
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_REMOVE, move |e, a| {
            let key = read_text(e, a[1]);
            if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
                entries.retain(|entry| entry.0 != key);
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
            let key = read_text(e, a[1]);
            let maps = maps.borrow();
            let entries = maps.get(&a[0]);
            let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
            ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
        });
        e.register(STRING_MAP_GET_ITERATOR, |_, _| ret(0));
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
            e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
            ret(maps.borrow()[&a[0]][a[1] as usize].2)
        });
        e.register(STRING_MAP_GET_NEXT, |_, a| ret(a[1] + 1));
        for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
            e.register(address, |_, _| Ret::default());
        }
        state
    }
    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }
    const ALLOCATE: u32 = 0x0900_e004;
    const BUFFER_FREE: u32 = 0x0900_e010;
    const FREE: u32 = 0x0900_e008;
    type StringMaps = Rc<RefCell<std::collections::HashMap<u32, Vec<(String, u32, u32)>>>>;
    const TEMP_ALLOCATE: u32 = 0x0900_e10c;
    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;
    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }
    fn two_level_classes(e: &mut Engine) -> (u32, u32, u32, u32, Vec<u32>) {
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let names: Vec<u32> = ["p1", "p2", "c1"]
            .iter()
            .map(|name| {
                let pointer = text(e, name);
                put_entry(&maps, tracker + 0x4c, name, pointer, pointer);
                pointer
            })
            .collect();
        let handle = e.mem.alloc(0x10);
        let parent =
            class_with_methods(e, world, &[(names[0], handle, 1), (names[1], handle, 2)], 0);
        let child = class_with_methods(e, world, &[(names[2], handle, 3)], parent);
        (world, tracker, parent, child, names)
    }
    fn class_with_methods(
        e: &mut Engine,
        world: u32,
        members: &[(u32, u32, u32)],
        parent: u32,
    ) -> u32 {
        e.register(SLOT_C, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
        let class = class_with_slots(e, world, &[(0x18, SLOT_C), (0x24, 0x00dc_ad80)]);
        let donor = class_dict(e, world, members);
        for offset in [0x28u32, 0x2c, 0x30] {
            let word = e.mem.u32(donor + offset);
            e.mem.set_u32(class + offset, word);
        }
        e.mem.set_u32(class + 0x18, parent);
        class
    }
    const SLOT_C: u32 = 0x0900_b008;
    fn class_with_slots(e: &mut Engine, world: u32, slots: &[(u32, u32)]) -> u32 {
        let class = class_dict(e, world, &[]);
        let prototype = object_with(e, 8, slots);
        let vtable = e.mem.u32(prototype);
        e.mem.set_u32(class, vtable);
        class
    }
    fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, ANY_SLOT);
        }
        e.register(ANY_SLOT, |_, _| Ret::default());
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    const ANY_SLOT: u32 = 0x0900_f000;
    #[test]
    fn array_of_tuples_implementation_set_array() {
        Diff::new(entry!(
            0x00dc_8a80,
            record_ops::hkdataobjectdict::array_of_tuples_implementation_set_array(
                Ptr<ArrayOfTuplesImplementation>,
                i32,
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

            let (_view, tuples, _) = view_world(e);
            let source = stub_object(e, SRC, 0x20);
            e.register(SRC + 4, |_, _| ret(1));
            e.register(SRC + 0x40, |_, _| ret(0x33));
            args![tuples, 3i32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_dict_get_declared_member_info() {
        Diff::new(entry!(
            0x00dc_ac20,
            record_ops::hkdataobjectdict::hk_data_class_dict_get_declared_member_info(
                Ptr<HkDataClassDict>,
                i32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let maps = string_maps(e);
            let (world, tracker) = make_world(e);
            let kind = text(e, "K");
            put_entry(&maps, tracker, "K", kind, 0xc1);
            let handle = e.mem.alloc(0x10);
            e.mem.set_u32(handle + 8, kind);
            let class = class_dict(e, world, &[(0xa0, 0, 1), (0xb0, handle, 6)]);
            let record = e.mem.u32(class + 0x28) + 0x18;
            e.mem.set_u32(record + 0x14, 0x77);
            let out = e.mem.alloc(0x14);
            args![class, 1i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_class_dict_get_member_info() {
        Diff::new(entry!(
            0x00dc_ae30,
            record_ops::hkdataobjectdict::hk_data_class_dict_get_member_info(
                Ptr<HkDataClassDict>,
                i32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let index = c.word(0);
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let (_, _, _parent, child, _names) = two_level_classes(e);
            let out = e.mem.alloc(0x14);
            args![child, index, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvextranslateshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkpConvexTranslateShape;
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];
    const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
    const TRANSLATION: u32 = 0x20;
    fn fake(slot: u32) -> u32 {
        FAKE_BASE + slot
    }
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    fn shape(e: &mut Engine) -> (Ptr<HkpConvexTranslateShape>, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        let slots: Vec<u32> = (0..24).map(|index| fake(4 * index)).collect();
        e.put_vtable(CHILD_VTABLE, &slots);
        let child = e.mem.alloc(0x40);
        e.mem.set_u32(child, CHILD_VTABLE);
        let this = e.new_object::<HkpConvexTranslateShape>();
        e.set(this, HkpConvexTranslateShape::m_childShape, child);
        store_vec(e, this.addr() + TRANSLATION, [1.0, 2.0, 3.0, 0.0]);
        e.call_log = Some(vec![]);
        (this, child)
    }
    const CHILD_VTABLE: u32 = 0x0200_0000;
    const FAKE_BASE: u32 = 0x7000_0000;
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
    const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
    fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
        let address = e.mem.alloc(0x10);
        store_vec(e, address, v);
        address
    }
    const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
    const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
    const SLOT_CENTRE: u32 = 0x44;
    const SLOT_FIRST_VERTEX: u32 = 0x34;
    const SLOT_COLLISION_SPHERES: u32 = 0x30;
    const SLOT_AABB: u32 = 0x1c;
    const SLOT_CAST_RAY: u32 = 0x20;
    fn profile_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| ret(stream));
        stream
    }
    pub(crate) const OUT_SHAPE_KEYS: u32 = 0x20;
    pub(crate) const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

    pub(crate) const PROFILE_SLOT: u32 = 0x0126_835c;
    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;
    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    const SET_MUL: u32 = 0x00cb_2240;
    const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
    fn load_bits_of(e: &Engine, address: u32) -> [u32; 4] {
        std::array::from_fn(|lane| e.mem.u32(address + 4 * lane as u32))
    }
    #[test]
    fn hkp_convex_translate_shape_calc_size_for_spu() {
        Diff::new(entry!(0x00dd_5e10, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_calc_size_for_spu(Ptr<HkpConvexTranslateShape>, u32, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| ret(0x30));
                args![this, 7u32, 0x200u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_num_collision_spheres_impl() {
        Diff::new(entry!(0x00dd_5e60, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_num_collision_spheres_impl(Ptr<HkpConvexTranslateShape>) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_NUM_COLLISION_SPHERES), |_, _| ret(7));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_calc_content_statistics() {
        Diff::new(entry!(0x00dd_5e70, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_calc_content_statistics(Ptr<HkpConvexTranslateShape>, u32, u32)))

            .goes_by_address(&[0x00c9_0360]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(0xc), |_, _| Ret::default());
                e.register_double(REFERENCED_OBJECT_CALC_CONTENT_STATISTICS, |_, _| {
                    Ret::default()
                });
                let collector = e.mem.alloc(0x10);
                e.mem.set_u32(collector, CHILD_VTABLE);
                args![this, collector, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_container() {
        Diff::new(entry!(
            0x00dd_5ea0,
            record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_container(
                Ptr<HkpConvexTranslateShape>,
            )
                -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_maximum_projection() {
        Diff::new(entry!(0x00dd_5eb0, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_maximum_projection(Ptr<HkpConvexTranslateShape>, Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_MAXIMUM_PROJECTION), |_, _| Ret {
                    st0: 2.5,
                    ..Ret::default()
                });
                let direction = vector_at(e, [0.0, 1.0, 2.0, 0.0]);
                args![this, direction].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_supporting_vertex_impl() {
        Diff::new(entry!(0x00dd_5f10, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_supporting_vertex_impl(Ptr<HkpConvexTranslateShape>, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_SUPPORTING_VERTEX), |e, a| {
                    store_vec(e, a[2], [10.0, 20.0, 30.0, 0.5]);
                    Ret::default()
                });
                let direction = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
                let out = e.mem.alloc(0x10);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(0x00dd_5f50, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl(Ptr<HkpConvexTranslateShape>, Ptr, i32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                e.register_double(fake(SLOT_CONVERT_VERTEX_IDS), |e, a| {
                    for index in 0..a[2] {
                        store_vec(e, a[3] + 0x10 * index, [index as f32, 0.0, 0.0, 1.0]);
                    }
                    Ret::default()
                });
                let ids = e.mem.alloc(8);
                let out = e.mem.alloc(0x40);
                args![this, ids, 3i32, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00dd_5fa0,
            record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_centre_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            e.register_double(fake(SLOT_CENTRE), |e, a| {
                store_vec(e, a[1], [0.5, 0.5, 0.5, 0.25]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00dd_5fd0,
            record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_first_vertex(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            e.register_double(fake(SLOT_FIRST_VERTEX), |e, a| {
                store_vec(e, a[1], [-1.0, -2.0, -3.0, 1.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00dd_6000, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_collision_spheres_impl(Ptr<HkpConvexTranslateShape>, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _) = shape(e);
                let source = e.mem.alloc(0x20);
                store_vec(e, source, [1.0, 1.0, 1.0, 0.5]);
                store_vec(e, source + 0x10, [2.0, 2.0, 2.0, 0.75]);
                e.register_double(fake(SLOT_COLLISION_SPHERES), move |_, _| ret(source));
                e.register_double(fake(SLOT_NUM_COLLISION_SPHERES), |_, _| ret(2));
                let out = e.mem.alloc(0x20);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00dd_6060,
            record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_get_aabb_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _child) = shape(e);
            e.register_double(fake(SLOT_AABB), |e, a| {
                store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
                store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
                Ret::default()
            });

            let transform = e.mem.alloc(0x40);
            store_vec(e, transform, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, transform + 0x10, [-1.0, 0.0, 0.0, 0.0]);
            store_vec(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
            let out = e.mem.alloc(0x20);
            args![this, transform, 0.25f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_cast_ray_impl() {
        Diff::new(entry!(
            0x00dd_60e0,
            record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_cast_ray_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                Ptr,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _) = shape(e);
            let _stream = profile_stream(e);
            let seen = Rc::new(RefCell::new(None));
            let record = Rc::clone(&seen);
            e.register_double(fake(SLOT_CAST_RAY), move |e, a| {
                let depth = e.mem.u32(a[3] + OUT_SHAPE_KEY_INDEX);
                *record.borrow_mut() = Some((load_vec(e, a[2]), load_vec(e, a[2] + 0x10), depth));
                e.mem.set_u8(a[1], 1);
                Ret::default()
            });
            let input = e.mem.alloc(0x30);
            store_vec(e, input, [5.0, 5.0, 5.0, 0.0]);
            store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 1.0]);
            store_vec(e, input + 0x20, [9.0, 9.0, 9.0, 9.0]);
            let output = e.mem.alloc(0x50);
            e.mem.set_u32(output + OUT_SHAPE_KEY_INDEX, 2);
            e.mem.set_u32(output + OUT_SHAPE_KEYS + 8, 0xffff_ffff);
            let result = e.mem.alloc(8);
            args![this, result, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_translate_shape_cast_ray_with_collector_impl() {
        Diff::new(entry!(0x00dd_61b0, record_ops::hkpconvextranslateshape::hkp_convex_translate_shape_cast_ray_with_collector_impl(Ptr<HkpConvexTranslateShape>, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00cb_2240]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _child) = shape(e);
                let motion = e.mem.alloc(0x40);
                let cd_body = e.mem.alloc(0x10);
                e.mem.set_u32(cd_body + 8, motion);
                let transforms = Rc::new(RefCell::new(Vec::new()));
                let record = Rc::clone(&transforms);
                e.register_double(SET_MUL, move |e, a| {
                    record
                        .borrow_mut()
                        .push((a[1], load_vec(e, a[2]), load_vec(e, a[2] + 0x30)));
                    Ret::default()
                });
                let seen = Rc::new(RefCell::new(None));
                let body = Rc::clone(&seen);
                e.register_double(fake(SLOT_CAST_RAY_WITH_COLLECTOR), move |e, a| {
                    *body.borrow_mut() = Some((
                        load_vec(e, a[1]),
                        load_vec(e, a[1] + 0x10),
                        load_bits_of(e, a[2]),
                        a[3],
                    ));
                    Ret::default()
                });
                let input = e.mem.alloc(0x30);
                store_vec(e, input, [5.0, 5.0, 5.0, 0.0]);
                store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 1.0]);
                let collector = e.mem.alloc(0x10);
                args![this, input, cd_body, collector].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkiarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::HkIArchive;
    use engine_typed::havok::{record_ops, HAVOK};
    fn archive(e: &mut Engine, swap: bool) -> u32 {
        e.put_vtable(0x7100_0000, &[0, 0, 0, IS_OK_DOUBLE, READ_DOUBLE]);
        e.register(READ_DOUBLE, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        e.register(IS_OK_DOUBLE, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x7100_0000);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, reader);
        e.mem.set_u8(this + 0xc, u8::from(swap));
        e.call_log = Some(vec![]);
        this
    }
    const IS_OK_DOUBLE: u32 = 0x7100_000c;
    const READ_DOUBLE: u32 = 0x7100_0010;
    #[test]
    fn hk_i_archive_read_array_generic() {
        Diff::new(entry!(
            0x00dd_8fe0,
            record_ops::hkiarchive::hk_i_archive_read_array_generic(Ptr<HkIArchive>, u32, u32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = archive(e, true);
            let buffer = e.mem.alloc(0x40);
            e.mem.write(buffer, &[1, 2, 3, 4, 5, 6, 7, 8]);
            args![this, buffer, 3u32, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_i_archive_read_raw() {
        Diff::new(entry!(
            0x00dd_90d0,
            record_ops::hkiarchive::hk_i_archive_read_raw(Ptr<HkIArchive>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = archive(e, false);
            let _reader = e.mem.u32(this + 8);
            args![this, 0x5000u32, 12u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_i_archive_is_ok() {
        Diff::new(entry!(
            0x00dd_90e0,
            record_ops::hkiarchive::hk_i_archive_is_ok(Ptr<HkIArchive>, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = archive(e, false);
            let flag = e.mem.alloc(4);
            args![this, flag].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplinearparametriccurve {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::record_ops::layouts::{HkArrayBase, HkpLinearParametricCurve};
    use engine_typed::havok::{record_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLOAT_TO_INT: u32 = 0x00cb_fef0;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const JUST_BEFORE: u32 = 0x0106_682c;
    const JUST_PAST: u32 = 0x0101_3ea4;
    type Lanes = [f32; 4];
    const ONE: u32 = 0x0101_2068;
    const ONES: u32 = 0x010e_c7f0;
    const PARALLEL_LIMIT: u32 = 0x010d_5378;
    const QUARTER: u32 = 0x0101_622c;
    const QUARTER_DOUBLE: u32 = 0x0102_90b0;
    const THREE: u32 = 0x0101_7718;
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr.wrapping_add(4 * lane as u32), *value);
        }
    }
    fn curve(e: &mut Engine, points: &[Lanes]) -> Ptr<HkpLinearParametricCurve> {
        let this = e.new_object::<HkpLinearParametricCurve>();
        let data = e.mem.alloc(16 * points.len() as u32);
        for (index, lanes) in points.iter().enumerate() {
            store(e, data + 16 * index as u32, *lanes);
        }
        e.mem.set_u32(this.addr() + 0x20, data);
        e.mem.set_u32(this.addr() + 0x24, points.len() as u32);
        e.mem.set_u32(this.addr() + 0x28, points.len() as u32);
        this
    }
    fn tangent_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        let this = curve(
            e,
            &[
                [0.0; 4],
                [10.0, 0.0, 0.0, 0.0],
                [10.0, 10.0, 0.0, 0.0],
                [10.0, 10.0, 10.0, 0.0],
            ],
        );
        e.mem.set_f32(this.addr() + 8, 0.5);
        this
    }
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn corner_curve(e: &mut Engine) -> Ptr<HkpLinearParametricCurve> {
        curve(
            e,
            &[[0.0; 4], [10.0, 0.0, 0.0, 0.0], [10.0, 10.0, 0.0, 0.0]],
        )
    }
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> Log {
        let frees: Log = Rc::new(RefCell::new(vec![]));
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_BY_VALUE, 0, ALLOCATE_BY_POINTER, FREE],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_VALUE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(ALLOCATE_BY_POINTER, |e, a| {
            let size = e.mem.u32(a[1]) + 8;
            e.mem.set_u32(a[1], size);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let sink = frees.clone();
        e.register_double(FREE, move |_, a| {
            sink.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        frees
    }
    const ALLOCATE_BY_POINTER: u32 = 0x0900_0102;
    const ALLOCATE_BY_VALUE: u32 = 0x0900_0101;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0000;
    const FREE: u32 = 0x0900_0103;
    #[test]
    fn hkp_linear_parametric_curve_is_closed_loop() {
        Diff::new(entry!(
            0x00e4_7400,
            record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_is_closed_loop(
                Ptr<HkpLinearParametricCurve>,
                Ptr,
            )
                -> Ptr
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = curve(e, &[]);
            let out = e.mem.alloc(8);
            e.mem.set_u8(this.addr() + 0xc, 1);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_start() {
        Diff::new(entry!(
            0x00e4_7410,
            record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_get_start(
                Ptr<HkpLinearParametricCurve>,
            )
                -> f32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = curve(e, &[]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_point() {
        Diff::new(entry!(
            0x00e4_7440,
            record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_get_point(
                Ptr<HkpLinearParametricCurve>,
                f32,
                Ptr,
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = curve(
                e,
                &[[0.0; 4], [10.0, 20.0, 30.0, 40.0], [1.0, 2.0, 3.0, 4.0]],
            );
            let out = e.mem.alloc(16);
            args![this, 0.25f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_end() {
        Diff::new(entry!(
            0x00e4_7c20,
            record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_get_end(
                Ptr<HkpLinearParametricCurve>,
            )
                -> f64
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = tangent_curve(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_transform_points() {
        Diff::new(entry!(
            0x00e4_7e50,
            record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_transform_points(
                Ptr<HkpLinearParametricCurve>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(THREE, 3.0f32);
            e.set_global(HALF, 0.5f32);
            e.set_global(ONE, 1.0f32);
            e.set_global(JUST_PAST, 0.01f32);
            e.set_global(JUST_BEFORE, 0.99f32);
            e.set_global(QUARTER, 0.25f32);
            e.set_global(QUARTER_DOUBLE, 0.25f64);
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
            store(e, ONES, [1.0; 4]);
            e.register(FLOAT_TO_INT, |_, a| Ret {
                eax: f32::from_bits(a[0]).floor() as i32 as u32,
                ..Ret::default()
            });

            let this = corner_curve(e);
            let log: Log = Rc::new(RefCell::new(vec![]));
            let sink = log.clone();
            e.register_double(SET_TRANSFORMED_POS, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let transform = e.mem.alloc(0x40);
            args![this, transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_linear_parametric_curve_get_points_to_draw() {
        Diff::new(entry!(0x00e4_7fa0, record_ops::hkplinearparametriccurve::hkp_linear_parametric_curve_get_points_to_draw(Ptr<HkpLinearParametricCurve>, Ptr<HkArrayBase>)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(THREE, 3.0f32);
                e.set_global(HALF, 0.5f32);
                e.set_global(ONE, 1.0f32);
                e.set_global(JUST_PAST, 0.01f32);
                e.set_global(JUST_BEFORE, 0.99f32);
                e.set_global(QUARTER, 0.25f32);
                e.set_global(QUARTER_DOUBLE, 0.25f64);
                e.set_global(HALF_DOUBLE, 0.5f64);
                e.set_global(PARALLEL_LIMIT, 0.98f32 as f64);
                store(e, ONES, [1.0; 4]);
                e.register(FLOAT_TO_INT, |_, a| Ret {
                    eax: f32::from_bits(a[0]).floor() as i32 as u32,
                    ..Ret::default()
                });

                let _frees = install_allocator(e);
                let this = corner_curve(e);
                let out = e.mem.alloc(12);

                let old = e.mem.alloc(16);
                e.mem.set_u32(out, old);
                e.mem.set_u32(out + 8, 1);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
