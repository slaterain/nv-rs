//! Setups with doubles for other family members isolate the entry under test.
//! Profiling streams are full so host timestamps do not enter the compared memory.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod bhkrefobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const SHAPE_BASE_CONSTRUCT: u32 = 0x004b_5120;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
    const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
    const REF_OBJECT_RTTI: u32 = 0x0126_8160;
    const SCOPE_WORD: u32 = 0x2b4;
    const SPRINTF_BOUNDED: u32 = 0x0040_6d00;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    fn new_log() -> Log {
        Log::default()
    }
    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = std::rc::Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }
    type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;
    fn install_viewer(e: &mut Engine, log: &Log) -> u32 {
        for address in [
            NI_OBJECT_GET_VIEWER_STRINGS,
            NI_GET_VIEWER_STRING,
            NI_GET_VIEWER_STRING_TEXT,
            NI_GET_VIEWER_STRING_INT,
            SPRINTF_BOUNDED,
        ] {
            let kept = std::rc::Rc::clone(log);
            e.register_double(address, move |e, a| {
                kept.borrow_mut().push((address, a.to_vec()));
                let made = e.mem.u32(0x0900_0000);
                e.mem.set_u32(0x0900_0000, made + 1);
                Ret {
                    eax: made,
                    ..Ret::default()
                }
            });
        }
        e.register_double(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(STRINGS_SET_AT, |e, a| {
            let table = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(table + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let array = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(array + 4, table);
        e.mem.set_u16(array + 8, 1);
        e.mem.set_u16(array + 0xe, 2);
        array
    }
    #[test]
    fn shape_constructor_runs_the_base_stores_the_vtable_and_counts() {
        Diff::new(entry!(0x0056_e6f0, sdk::bhkrefobject::shape_constructor_runs_the_base_stores_the_vtable_and_counts(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        let log = new_log();
        returning(e, &log, SHAPE_BASE_CONSTRUCT, 0);
        e.set_global(COUNT_SHAPE, 41u32);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x10, 0x99);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ref_object_set_hk_object() {
        Diff::new(entry!(
            0x00c8_7c50,
            sdk::bhkrefobject::bhk_ref_object_set_hk_object(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = new_log();
            returning(e, &log, 0x0900_0090, 0);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x90, 0x0900_0090);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 8, 0x1111);
            args![this, 0x1111u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ref_object_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_7de0,
            sdk::bhkrefobject::bhk_ref_object_get_viewer_strings(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0900_0000, 0x1000);
            e.mem.set_u32(0x0900_0000, 0x100);
            let log = new_log();
            let array = install_viewer(e, &log);
            e.set_global(REF_OBJECT_RTTI, 0x7777u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 3);
            let object = e.mem.alloc(0x10);
            e.mem.set_i16(object + 6, -2);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, object);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
    const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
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
    #[test]
    fn bhk_world_set_update_mode() {
        Diff::new(entry!(
            0x00c6_61d0,
            sdk::bhkworld::bhk_world_set_update_mode(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 4, u32::MAX])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            args![c.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_reset_step_accumulators() {
        Diff::new(entry!(
            0x00c6_6210,
            sdk::bhkworld::bhk_world_reset_step_accumulators()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(GLOBAL_WORLD_INTEGER, 17u32);
            e.set_global(GLOBAL_WORLD_FLOAT, 1.25f32);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_set_pick_count_override() {
        Diff::new(entry!(
            0x00c6_6230,
            sdk::bhkworld::bhk_world_set_pick_count_override(u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            args![0x1ffu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn runs_the_off_or_on_step_on_the_blend_object() {
        Diff::new(entry!(
            0x00c6_62d0,
            sdk::bhkworld::runs_the_off_or_on_step_on_the_blend_object(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let collision_object = object_with_slots(e, &[0x3c]);
            recording_double(e, 0x7000_003c, 0x8000);
            let _off = recording_double(e, 0x00c8_1b40, 0);
            let _on = recording_double(e, 0x00c8_1ae0, 0);
            let request = new_request(e, [0, 0, 0, 0, 0]);
            args![collision_object, request].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_world_accumulate_step() {
        Diff::new(entry!(
            0x00c6_6760,
            sdk::bhkworld::bhk_world_accumulate_step(u32, u8, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(0x010c_3c28, 166.66667f32);
            e.set_global(0x010c_3c24, 0.008333334f32);
            e.set_global(0x0126_77b8, 2u32);
            e.set_global(0x0126_77b0, 0.0f32);
            args![-1.0f32, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_collision_agent_update_shape_transform() {
        Diff::new(entry!(
            0x00c6_7320,
            sdk::bhkworld::bhk_collision_agent_update_shape_transform(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let agent = e.mem.alloc(0x14);
            let transform = e.mem.alloc(0x10);
            let mut slots = vec![0; 0x10];
            slots[0x3c / 4] = 0x0400_0100;
            e.put_vtable(0x0400_0000, &slots);
            e.mem.set_u32(agent, 0x0400_0000);
            e.register_double(0x0400_0100, move |_, _| ret(0));
            args![agent, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknicollisionobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const ROTATION_EPSILON: u32 = 0x0101_7d00;
    const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
    const WORLD_OBJECT_SET_FLAG: u32 = 0x00c8_5d20;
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
    #[test]
    fn world_object_flag_call_needs_a_collision_object_with_a_world_object() {
        Diff::new(entry!(0x00c6_c0e0, sdk::bhknicollisionobject::world_object_flag_call_needs_a_collision_object_with_a_world_object(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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


        e.register(0x7000_0038, |e, a| {
            ret(if e.mem.u32(a[0] + 0x10) == 0xdead {
                0
            } else {
                a[0]
            })
        });
        e.register(WORLD_OBJECT_SET_FLAG, |_, _| ret(0));
        let collision = object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);
        let node = e.mem.alloc(0x40);
        e.mem.set_u32(node + 0x1c, collision);
args![node, 1u32].to_vec()
}).run().assert_same();
    }
}

mod support_21_an_unset_slot_takes_the_value {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const HALF: u32 = 0x0101_1588;
    const UNSET_SLOT: u32 = 0x0102_efc4;
    #[test]
    fn an_unset_slot_takes_the_value() {
        Diff::new(entry!(
            0x00c6_c720,
            sdk::support_21_an_unset_slot_takes_the_value::an_unset_slot_takes_the_value(
                Ptr, u32, f32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0102_e000, 0x1000);
            e.map(0x0101_1000, 0x1000);
            e.set_global(UNSET_SLOT, f32::MIN_POSITIVE);
            e.set_global(HALF, 0.5f64);

            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x50 + 8, f32::MIN_POSITIVE);
            args![this, 2u32, 3.5f32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_the_wind_setter_scales_the_strength_by_the_limit {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const WIND_STRENGTH_LIMIT: u32 = 0x011b_02dc;
    #[test]
    fn the_wind_setter_scales_the_strength_by_the_limit() {
        Diff::new(entry!(0x00c7_4550, sdk::support_21_the_wind_setter_scales_the_strength_by_the_limit::the_wind_setter_scales_the_strength_by_the_limit(f32, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(WIND_STRENGTH_LIMIT, 4.0f32);
args![0.5f32, 3.25f32].to_vec()
}).run().assert_same();
    }
}

mod support_21_float_store_quiets_a_signalling_nan {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn float_store_quiets_a_signalling_nan() {
        Diff::new(entry!(0x00c7_4870, sdk::support_21_float_store_quiets_a_signalling_nan::float_store_quiets_a_signalling_nan(u32, u32, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x300);
args![this, 1u32, 2.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pair_store_writes_both_floats() {
        Diff::new(entry!(
            0x00c7_48d0,
            sdk::support_21_float_store_quiets_a_signalling_nan::pair_store_writes_both_floats(
                u32, u32, f32, f32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x400);
            args![this, 2u32, 1.5f32, f32::from_bits(0xff80_0002)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkragdollcontroller {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
    const ANGLE_LIMIT_HARD: u32 = 0x0126_7d30;
    const ANGLE_LIMIT_SOFT: u32 = 0x0126_7d24;
    const ARC_COSINE_ONE: u32 = 0x0101_2068;
    const ARC_COSINE_PI: u32 = 0x0102_b3c8;
    const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
    const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
    const ROOT_HALF: u32 = 0x0101_6248;
    const ROOT_THREE: u32 = 0x0101_7718;
    const SIGN_LANES: u32 = 0x010c_44d0;
    const VECTOR_FILL: u32 = 0x0101_1d78;
    const POINT_COPY: u32 = 0x0045_8620;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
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
    fn floats(e: &Engine, address: u32, count: u32) -> Vec<f32> {
        (0..count).map(|i| e.mem.f32(address + 4 * i)).collect()
    }
    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }
    fn settings_setup(e: &mut Engine) -> (u32, u32, u32) {
        e.set_global(0x0102_90d0, 2.0f64);
        e.set_global(0x0101_ffa0, 3.0f64);
        e.set_global(0x0101_2060, 0.5f64);
        e.set_global(0x0102_90b0, 10.0f64);
        e.set_global(0x0109_9378, 4294967296.0f32);
        let this = e.mem.alloc(0x300);
        let owner = e.mem.alloc(0x40);
        let settings = e.mem.alloc(0x60);
        let target = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x2a4, owner);
        e.mem.set_u32(owner + 0x18, settings);
        e.mem.set_u32(this + 0x4c, holder);
        e.mem.set_u32(holder, target);
        put_floats(e, settings + 0xc, &[2.0, 1.5]);
        e.mem.set_f32(settings + 0x18, 4.0);
        e.mem.set_u32(settings + 0x38, 7);
        e.mem.set_u32(settings + 0x3c, 0xffff_fff0);
        (this, settings, target)
    }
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
    fn assign_setup(e: &mut Engine, log: &CallLog) -> (u32, u32) {
        recorder(e, log, 0x0900_0004, 0x5000);
        recorder(e, log, 0x0900_0008, 0);
        recorder(e, log, 0x005e_f6a0, 0);
        let destination = object_with_vtable(e, &[(4, 0x0900_0004), (8, 0x0900_0008)]);
        let vtable = e.mem.u32(destination);
        let record = e.mem.alloc(0x100);
        e.mem.set_u32(record + 0x40, vtable);
        let source = e.mem.alloc(0x100);
        let values = e.mem.alloc(0x10);
        for (index, value) in [7u16, 8, 9].into_iter().enumerate() {
            e.mem.set_u16(values + 2 * index as u32, value);
        }
        e.mem.set_u32(source + 0x44, values);
        e.mem.set_u32(source + 0x48, 3);
        e.mem.set_u8(source, 0x21);
        for index in 1..=13u32 {
            e.mem.set_f32(source + 4 * index, index as f32);
        }
        e.mem.set_u32(source + 0x38, 0x38);
        e.mem.set_u32(source + 0x3c, 0x3c);
        e.mem.set_u32(source + 0x4c, 3);
        (record, source)
    }
    fn world_setup(e: &mut Engine, log: &CallLog, holder_set: bool) -> (u32, [u32; 2]) {
        recorder(e, log, 0x00c6_b320, 0);
        recorder(e, log, 0x00c6_8d50, 0);
        let this = e.mem.alloc(0x300);
        let list = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10);
        let entries = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        e.mem.set_u32(array, entries[0]);
        e.mem.set_u32(array + 4, entries[1]);
        if holder_set {
            e.mem.set_u32(entries[0] + 8, 0x4000);
        }
        e.mem.set_u32(list + 0x14, array);
        e.mem.set_i32(list + 0x18, 2);
        let worlds = e.mem.alloc(0x10);
        let world = e.mem.alloc(0x20);
        let world_object = e.mem.alloc(0x400);
        e.mem.set_u32(world_object + 0x350, 0x9999);
        e.mem.set_u32(world + 8, world_object);
        e.mem.set_u32(worlds, world);
        e.mem.set_u32(list + 8, worlds);
        e.mem.set_u32(this + 0x48, list);
        (this, entries)
    }
    #[test]
    fn hka_raycast_interface_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_4e70, sdk::bhkragdollcontroller::hka_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        recorder(e, &log, MEMORY_DEALLOCATE, 0);
        let this = e.mem.alloc(0x10);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear() {
        Diff::new(entry!(0x00c7_5580, sdk::bhkragdollcontroller::the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(Ptr, u8))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ARC_COSINE_ONE, 1.0f32);
        e.set_global(ARC_COSINE_PI, std::f32::consts::PI);
        e.set_global(QUATERNION_TOLERANCE, 0.001f32);
        e.set_global(ROOT_THREE, 3.0f32);
        e.set_global(ROOT_HALF, 0.5f32);
        e.set_global(VECTOR_FILL, 0.0f32);
        e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
        e.set_global(ANGLE_LIMIT_SOFT, 10.0f32);
        e.set_global(ANGLE_LIMIT_HARD, 90.0f32);
        for lane in 0..4 {
            e.mem.set_u32(QUATERNION_ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_LANES + 4 * lane, 0x8000_0000);
        }
        for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
            e.mem.set_f32(0x010c_71b0 + 4 * lane as u32, value);
        }
        e.register(CRT_ARC_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).acos(),
            ..Ret::default()
        });

        let this = e.mem.alloc(0x200);
        e.mem.set_u8(this + 0xb1, 1);
args![this, 1u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_get_eye_offset() {
        Diff::new(entry!(0x00c7_57b0, sdk::bhkragdollcontroller::bhk_ragdoll_controller_get_eye_offset(Ptr, Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let eye = e.mem.alloc(0x10);
        put_floats(e, eye, &[1.0, 2.0, 3.0, 4.0]);
        recorder(e, &log, 0x00cd_a8e0, eye);
        recorder(e, &log, 0x00cd_a180, 0xb0e);
        recorder(e, &log, POINT_COPY, 0);
        let copies = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&copies);
        e.register_double(0x00c7_f7a0, move |e, a| {
            kept.borrow_mut().push((a.to_vec(), floats(e, a[0], 4)));
            Ret::default()
        });
        let this = e.mem.alloc(0x200);
        let skeleton = e.mem.alloc(0x40);
        let flags = e.mem.alloc(0x40);
        let records = e.mem.alloc(0x40);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xf0, 0x4242);
        e.mem.set_u32(this + 0x88, skeleton);
        e.mem.set_u32(skeleton + 0x1c, flags);
        e.mem.set_u32(skeleton + 0x10, records);
        e.mem.set_u16(this + 0x144, 2);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn scales_three_floats_and_the_two_counters() {
        Diff::new(entry!(
            0x00c7_5910,
            sdk::bhkragdollcontroller::scales_three_floats_and_the_two_counters(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _settings, _target) = settings_setup(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_floats_quietly_and_scales_the_counters() {
        Diff::new(entry!(
            0x00c7_59f0,
            sdk::bhkragdollcontroller::copies_the_floats_quietly_and_scales_the_counters(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, settings, _target) = settings_setup(e);
            e.mem.set_u32(settings + 0x10, 0x7f80_0001);
            e.mem.set_f32(settings + 4, 9.0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn installs_the_settings_and_copies_twelve_floats() {
        Diff::new(entry!(
            0x00c7_5ad0,
            sdk::bhkragdollcontroller::installs_the_settings_and_copies_twelve_floats(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x300);
            let owner = e.mem.alloc(0x40);
            let settings = e.mem.alloc(0x40);
            let target = e.mem.alloc(0x40);
            let holder = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x2a4, owner);
            e.mem.set_u32(this + 0x4c, holder);
            e.mem.set_u32(holder, target);
            e.mem.set_u8(settings, 0x5a);
            for offset in (4..0x38).step_by(4) {
                e.mem.set_f32(settings + offset, offset as f32);
            }
            e.mem.set_u32(settings + 0x1c, 0x7f80_0001);
            args![this, settings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_reset_pose() {
        Diff::new(entry!(
            0x00c7_5c00,
            sdk::bhkragdollcontroller::bhk_ragdoll_controller_reset_pose(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            for address in [0x00a5_9c60, 0x00c6_a350, 0x00c8_0330] {
                recorder(e, &log, address, 0);
            }
            let objects = [e.mem.alloc(0x80), e.mem.alloc(0x80)];
            let elements = e.mem.alloc(0x38 * 2);
            for (index, object) in objects.into_iter().enumerate() {
                let element = elements + 0x38 * index as u32;
                e.mem.set_u32(element, object);
                for word in 0..9 {
                    e.mem
                        .set_u32(element + 4 + 4 * word, 0x100 * (index as u32 + 1) + word);
                }
                for word in 0..3 {
                    e.mem.set_u32(
                        element + 0x28 + 4 * word,
                        0x900 + 0x10 * index as u32 + word,
                    );
                }
            }
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array + 4, elements);
            e.mem.set_u32(array + 8, 2);
            let world = 0x7777u32;
            args![world, array, 0x100u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn item_pointer_setter_without_a_change_only_drops_the_extra_reference() {
        Diff::new(entry!(0x00c7_5ce0, sdk::bhkragdollcontroller::item_pointer_setter_without_a_change_only_drops_the_extra_reference(u32, Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let (item, _, new) = reference_setup(e, &log, 5);
        e.mem.set_u32(item + 8, new);
args![VCALL_THIS, item, 7u32, new].to_vec()
}).run().assert_same();
    }

    #[test]
    fn small_stdcall_helpers_store_and_allocate() {
        Diff::new(entry!(0x00c7_5f40, sdk::bhkragdollcontroller::small_stdcall_helpers_store_and_allocate(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        recorder(e, &log, MEMORY_ALLOCATE, 0x3333);
        recorder(e, &log, MEMORY_DEALLOCATE, 0);
args![0x5555u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn finds_a_record_with_an_enabled_bone() {
        Diff::new(entry!(0x00c7_8090, sdk::bhkragdollcontroller::finds_a_record_with_an_enabled_bone(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x300);
        let table = e.mem.alloc(0x40);
        let bones: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x40)).collect();
        for (index, bone) in bones.iter().enumerate() {
            e.mem.set_u32(table + 4 * index as u32, *bone);
            e.mem.set_u32(bone + 0x30, 2);
        }
        let records = e.mem.alloc(0xd0 * 2);
        let blocks = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        e.mem.set_u32(records, blocks[0]);
        e.mem.set_u32(records + 0xd0, blocks[1]);
        for block in blocks {
            e.mem.set_i16(block + 0x18, 0);
            e.mem.set_i16(block + 0x16, 1);
            e.mem.set_i16(block + 0x14, 2);
        }
        e.mem.set_i16(blocks[0] + 0x16, 0);
        e.mem.set_i16(blocks[0] + 0x14, 0);
        e.mem.set_u32(this + 0xa4, table);
        e.mem.set_u32(this + 0xa8, 3);
        e.mem.set_u32(this + 0x22c, records);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sets_the_flag_bits_and_notifies_the_handler() {
        Diff::new(entry!(
            0x00c7_9d60,
            sdk::bhkragdollcontroller::sets_the_flag_bits_and_notifies_the_handler(Ptr, u8, u8, u8)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, 0x0900_00dc, 0);
            recorder(e, &log, 0x0900_00e8, 0);
            let handler = object_with_vtable(e, &[(0xdc, 0x0900_00dc), (0xe8, 0x0900_00e8)]);
            recorder(e, &log, 0x0900_000c, handler);
            let owner = object_with_vtable(e, &[(0xc, 0x0900_000c)]);
            let this = e.mem.alloc(0x300);
            let object = e.mem.alloc(0x100);
            let entries = e.mem.alloc(0x10);
            let flagged: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x40)).collect();
            for (index, entry) in flagged.iter().enumerate() {
                e.mem.set_u32(entries + 4 * index as u32, *entry);
                e.mem.set_u32(entry + 0x30, 0x10 | 1);
            }
            e.mem.set_u32(object + 0xa0, entries);
            e.mem.set_u32(this + 0x84, object);
            e.mem.set_u32(this + 0x58, owner);
            args![this, 1u32, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bs_simple_array_bone_transf_allocate() {
        Diff::new(entry!(0x00c7_a5d0, sdk::bhkragdollcontroller::bs_simple_array_bone_transf_allocate(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        recorder(e, &log, MEMORY_ALLOCATE, 0x5555);
        recorder(e, &log, 0x00aa_4150, 0x6666);
args![0x7777u32, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn grows_the_array_and_copies_every_field() {
        Diff::new(entry!(
            0x00c7_a790,
            sdk::bhkragdollcontroller::grows_the_array_and_copies_every_field(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            let (record, source) = assign_setup(e, &log);
            let data = e.mem.alloc(0x10);
            recorder(e, &log, 0x0900_0004, data);
            e.mem.set_u32(source + 4, 0x7fc0_0001);
            e.mem.set_u32(source + 8, 0x7f80_0001);
            args![record, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_controller_enable_ragdoll_anim() {
        Diff::new(entry!(
            0x00c7_a8d0,
            sdk::bhkragdollcontroller::bhk_ragdoll_controller_enable_ragdoll_anim(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, 0x00cd_b3e0, 0);
            let (this, _entries) = world_setup(e, &log, true);
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x4c, object);
            e.mem.set_u8(this + 0x42, 1);
            e.mem.set_u8(this + 0x222, 1);
            e.mem.set_u8(this + 0x21d, 7);
            e.mem.set_u8(this + 0x43, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn allocates_twelve_bytes_and_clears_the_last_dword() {
        Diff::new(entry!(0x00c7_be90, sdk::bhkragdollcontroller::allocates_twelve_bytes_and_clears_the_last_dword() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = CallLog::default();
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block + 8, 0xff);
        recorder(e, &log, MEMORY_ALLOCATE, block);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_held_reference_and_deallocates_the_item() {
        Diff::new(entry!(
            0x00c7_beb0,
            sdk::bhkragdollcontroller::releases_the_held_reference_and_deallocates_the_item(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = CallLog::default();
            recorder(e, &log, INTERLOCKED_DECREMENT, 0);
            recorder(e, &log, MEMORY_DEALLOCATE, 0);
            recorder(e, &log, 0x0900_0004, 0);
            let held = object_with_vtable(e, &[(4, 0x0900_0004)]);
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(item + 8, held);
            args![VCALL_THIS, item].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkvector4 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    type Lanes = [f32; 4];
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    fn setup(e: &mut Engine) -> (u32, u32, u32) {
        let transform = e.mem.alloc(0x40);
        let columns: [Lanes; 4] = [
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
            [0.5, 0.25, 0.125, 2.0],
        ];
        for (i, c) in columns.iter().enumerate() {
            store(e, transform + 16 * i as u32, *c);
        }
        let vector = e.mem.alloc(0x10);
        store(e, vector, [1.0, 2.0, 3.0, 9.0]);
        let out = e.mem.alloc(0x10);
        (transform, vector, out)
    }
    #[test]
    fn set_transformed_inverse_pos() {
        Diff::new(entry!(
            0x00c7_f690,
            sdk::hkvector4::set_transformed_inverse_pos(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (t, v, out) = setup(e);
            args![out, t, v].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkutilfunctions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ALLOCATE: u32 = 0x00aa_13e0;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SIZED_FREE: u32 = 0x00aa_1460;
    const STIFF_SPRING_DESTRUCT: u32 = 0x00cc_58c0;
    const POOL_REALLOCATE: u32 = 0x00aa_4150;
    const CAST: u32 = 0x0065_3290;
    const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;
    const TYPE_CONSTRAINT: u32 = 0x0126_818c;
    const TYPE_ENTITY_HOLDER: u32 = 0x0126_81c0;
    const TYPE_HOLDER: u32 = 0x0120_43f8;
    const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;
    const QUIT_THREAD: u32 = 0x00cb_b990;
    const VTABLE_ARRAY: u32 = 0x010c_53b4;
    const POOL_FREE: u32 = 0x00aa_4060;
    const ATTACH_PROPERTY: u32 = 0x0043_9410;
    const MATERIAL_CONSTRUCT: u32 = 0x00a7_5650;
    const CAPSULE_CONSTRUCT: u32 = 0x0066_d6a0;
    const HALF: u32 = 0x0126_7e44;
    const RIGID_BODY_CINFO_CONSTRUCT: u32 = 0x00c8_f510;
    const RIGID_BODY_CONSTRUCT: u32 = 0x0056_d380;
    const TREE_DOUBLE: u32 = 0x0101_2070;
    const TREE_FLOAT: u32 = 0x0101_8180;
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    fn answer(e: &mut Engine, addr: u32, value: u32) {
        e.register_double(addr, move |_, _| ret(value));
    }
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const TRACKER_D: u32 = 0x0900_0404;
    fn install_cast(e: &mut Engine) {
        e.register(CAST, |e, a| match a[1] {
            TYPE_HOLDER | TYPE_ENTITY_HOLDER => ret(e.mem.u32(a[0] + 8)),
            TYPE_CONSTRAINT => ret(a[0]),
            _ => ret(0),
        });
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x200);
        e.mem.set_u32(object, vtable);
        object
    }
    const FREE_D: u32 = 0x0900_0104;
    const RECORD_D: u32 = 0x0900_0304;
    fn array_table(e: &mut Engine) {
        e.put_vtable(VTABLE_ARRAY, &[0, ALLOC_D, FREE_D, 0]);
    }
    const ALLOC_D: u32 = 0x0900_0100;
    fn tree_doubles(e: &mut Engine) {
        e.mem.set_u32(HALF, 0.5f32.to_bits());
        e.mem.set_u32(TREE_FLOAT, 0.75f32.to_bits());
        e.mem.set_f64(TREE_DOUBLE, 0.25);
        e.register(ALLOCATE, |e, a| {
            if a[0] == 0x14 && e.mem.u32(SAVED + 0x200) != 0 {
                return ret(0);
            }
            ret(e.mem.alloc(0x40))
        });
        e.register(CAPSULE_CONSTRUCT, |e, a| {
            let description = e.mem.bytes(a[1], 0x30);
            e.mem.write(SAVED, &description);
            e.mem.set_u32(a[0] + 8, 0x1234);
            ret(a[0])
        });
        e.register(RIGID_BODY_CINFO_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 0xd000);
            e.mem.set_u32(a[0] + 0x14, 3);
            Ret::default()
        });
        e.register(RIGID_BODY_CONSTRUCT, |e, a| {
            let cinfo = e.mem.bytes(a[1], 0xe0);
            e.mem.write(SAVED + 0x100, &cinfo);
            ret(a[0])
        });
        let allocator = object(e, &[(0x10, FREE_D)]);
        let router = e.mem.alloc(0x40);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        quiet(e, &[FREE_D]);
    }
    const SAVED: u32 = 0x0126_7f00;
    #[test]
    fn bhk_stiff_spring_constraint_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c7_fa70, sdk::bhkutilfunctions::bhk_stiff_spring_constraint_scalar_deleting_destructor(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        quiet(e, &[STIFF_SPRING_DESTRUCT, SIZED_FREE]);
        let this = e.mem.alloc(0x10);
args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn cinfo_constructor_sets_the_fields() {
        Diff::new(entry!(0x00c7_fb20, sdk::bhkutilfunctions::cinfo_constructor_sets_the_fields(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        let this = e.mem.alloc(0x20);
        for offset in [4, 8, 0xc, 0x10] {
            e.mem.set_u32(this + offset, 0xdead);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bs_simple_array_av_level_allocate() {
        Diff::new(entry!(0x00c7_fc20, sdk::bhkutilfunctions::bs_simple_array_av_level_allocate(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        answer(e, POOL_ALLOCATE, 0x1111);
        answer(e, POOL_REALLOCATE, 0x2222);
args![0x5555u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn activity_follows_the_tracker_or_the_first_child() {
        Diff::new(entry!(0x00c8_0090, sdk::bhkutilfunctions::activity_follows_the_tracker_or_the_first_child(Ptr) -> bool)).goes_by_address(&[0x00c9_bff0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        install_cast(e);
        e.register(TRACKER_D, |e, a| ret(e.mem.u32(a[0] + 0x40)));

        e.register(ENTITY_IS_ACTIVE, |e, a| ret(e.mem.u32(a[0] + 0x40)));
        let flag = e.mem.alloc(0x10);
        let body = e.mem.alloc(0x100);
        e.mem.set_u32(body + 0x40, flag);
        let entity = e.mem.alloc(0x40);
        e.mem.set_u32(entity + 8, body);
        let cast_from = e.mem.alloc(0x40);
        e.mem.set_u32(cast_from + 8, entity);
        let found = e.mem.alloc(0x40);
        e.mem.set_u32(found + 0x10, cast_from);
        let tracker = object(e, &[(0x38, TRACKER_D)]);
        e.mem.set_u32(tracker + 0x40, found);
        let target = e.mem.alloc(0x200);
        e.mem.set_u32(target + 0x1c, tracker);
args![target].to_vec()
}).run().assert_same();
    }

    #[test]
    fn do_thread_shutdown() {
        Diff::new(entry!(
            0x00c8_0240,
            sdk::bhkutilfunctions::do_thread_shutdown(Ptr)
        ))
        .goes_by_address(&[0x00cb_bfc0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            quiet(
                e,
                &[
                    FREE_D,
                    RECORD_D,
                    IMPORT_ENTER_CRITICAL_SECTION,
                    IMPORT_LEAVE_CRITICAL_SECTION,
                    QUIT_THREAD,
                ],
            );
            answer(e, IMPORT_GET_CURRENT_THREAD_ID, 0x1234);
            let allocator = object(e, &[(8, FREE_D)]);
            let system = object(e, &[(0x10, RECORD_D)]);
            answer(e, MEMORY_SYSTEM, system);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            let slot = e.mem.alloc(0x20);
            e.mem.set_u32(slot, router);
            e.mem.set_u32(slot + 4, 0xb10c);
            e.mem.set_u32(slot + 8, 0x1234);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn array_release_frees_the_data_and_clears_the_fields() {
        Diff::new(entry!(
            0x00c8_0630,
            sdk::bhkutilfunctions::array_release_frees_the_data_and_clears_the_fields(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            quiet(e, &[FREE_D]);
            array_table(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0xd47a);
            e.mem.set_u32(this + 8, 3);
            e.mem.set_u32(this + 0xc, 4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bs_simple_array_av_level_scalar_deleting_destructor() {
        Diff::new(entry!(0x00c8_0660, sdk::bhkutilfunctions::bs_simple_array_av_level_scalar_deleting_destructor(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        quiet(e, &[FREE_D, POOL_FREE]);
        array_table(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 4, 0xd47a);
args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_util_functions_prepare_debug_geom() {
        Diff::new(entry!(
            0x00c8_11f0,
            sdk::bhkutilfunctions::bhk_util_functions_prepare_debug_geom(u32, u32, u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            quiet(e, &[ATTACH_PROPERTY]);
            e.register(ALLOCATE, |e, _| ret(e.mem.alloc(0x60)));
            e.register(MATERIAL_CONSTRUCT, |_, a| ret(a[0]));
            let owner = object(e, &[(0xdc, RECORD_D)]);
            quiet(e, &[RECORD_D]);
            let colour = e.mem.alloc(0xc);
            for (index, word) in [0x3f80_0000u32, 0x4000_0000, 0x4040_0000]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(colour + 4 * index as u32, *word);
            }
            args![0x1000u32, owner, 0x2000u32, colour].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_util_functions_create_tree() {
        Diff::new(entry!(0x00c8_1380, sdk::bhkutilfunctions::bhk_util_functions_create_tree(f32, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_7000, 0x2000);
        e.map(0x0126_7000, 0x2000);


        tree_doubles(e);
args![4.0f32, 1.0f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bs_simple_array_bone_transf_deallocate() {
        Diff::new(entry!(
            0x00cb_9cb0,
            sdk::bhkutilfunctions::bs_simple_array_bone_transf_deallocate(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x2000);
            e.map(0x0126_7000, 0x2000);

            quiet(e, &[POOL_FREE]);
            args![0x5555u32, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn linked_objects(e: &mut Engine, flags: &[u32]) -> Vec<u32> {
        let vtable = e.mem.alloc(0xd0);
        e.mem.set_u32(vtable + 0xcc, 0x0900_0004);
        e.register_double(0x0900_0004, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x20),
            ..Ret::default()
        });
        let objects: Vec<u32> = flags.iter().map(|_| e.mem.alloc(0x40)).collect();
        for (i, object) in objects.iter().enumerate() {
            e.mem.set_u32(*object, vtable);
            e.mem.set_u32(*object + 0x10, flags[i]);
            if i + 1 < objects.len() {
                e.mem.set_u32(*object + 0x20, objects[i + 1]);
            }
        }
        objects
    }
    #[test]
    fn asks_the_object_unless_the_index_is_minus_one() {
        Diff::new(entry!(0x00c8_4f10, sdk::bhkshape::asks_the_object_unless_the_index_is_minus_one(Ptr, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let mut slots = vec![0u32; 0x34];
        slots[0xcc / 4] = 0x0090_5000;
        e.put_vtable(0x0090_2000, &slots);
        let mut object_slots = vec![0u32; 0x39];
        object_slots[0xe0 / 4] = 0x0090_5100;
        e.put_vtable(0x0090_3000, &object_slots);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, 0x0090_3000);
        e.register_double(0x0090_5000, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        e.register(0x0090_5100, |_, a| Ret {
            eax: a[1] + 100,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x0090_2000);
        e.mem.set_u32(this + 0x10, 0xffff_ffe7);
args![this, 5i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn tests_the_end_of_the_chain() {
        Diff::new(
            entry!(0x00c8_4f50, sdk::bhkshape::tests_the_end_of_the_chain(u32, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let objects = linked_objects(e, &[0, 0, 1]);
            args![objects[0], 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpallrayhitcollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const HIT_SIZE: u32 = 0x60;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SHAPE_KEYS_FROM_CD_BODY: u32 = 0x00cf_0860;
    fn setup(e: &mut Engine, size: u32, capacity: u32) -> (u32, u32, u32, u32) {
        let allocator = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SHAPE_KEYS_FROM_CD_BODY, |_, _| Ret::default());
        let collector = e.mem.alloc(0x40);
        let data = e.mem.alloc(HIT_SIZE * (capacity + 1));
        e.mem.set_u32(collector + 0x10, data);
        e.mem.set_u32(collector + 0x14, size);
        e.mem.set_u32(collector + 0x18, capacity);
        let hit = e.mem.alloc(0x20);
        for (i, bits) in [1.0f32, 2.0, 3.0, 4.0, 0.25]
            .iter()
            .map(|v| v.to_bits())
            .enumerate()
        {
            e.mem.set_u32(hit + 4 * i as u32, bits);
        }
        for (i, word) in [5u32, 6, 7].into_iter().enumerate() {
            e.mem.set_u32(hit + 0x14 + 4 * i as u32, word);
        }
        (allocator, collector, data, hit)
    }
    #[test]
    fn hkp_all_ray_hit_collector_add_ray_hit() {
        Diff::new(entry!(
            0x00c8_5520,
            sdk::hkpallrayhitcollector::hkp_all_ray_hit_collector_add_ray_hit(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cf_0860])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, collector, _data, hit) = setup(e, 1, 4);

            let root = e.mem.alloc(0x20);
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(parent + 0xc, root);
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 0xc, parent);
            args![collector, body, hit].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemoryrouter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn heap_router(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0000, 0x4500_0001]);
        let router = e.mem.alloc(8);
        e.mem.set_u32(router, 0x4400_0000);
        e.register(0x4500_0000, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0001, |_, _| Ret::default());
        router
    }
    #[test]
    fn hk_memory_router_aligned_alloc() {
        Diff::new(entry!(0x00c8_5620, sdk::hkmemoryrouter::hk_memory_router_aligned_alloc(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let router = heap_router(e);
args![router, 0x30u32, 0x40u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_router_hk_memory_router() {
        Diff::new(
            entry!(0x00c8_5770, sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let router = e.mem.alloc(0x30);
            e.mem.write(router, &[0xcd; 0x30]);
            args![router].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hkp_motion_get_mass() {
        Diff::new(entry!(0x00c8_6430, sdk::hkpmotion::hkp_motion_get_mass(Ptr) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let motion = e.mem.alloc(0x130);
                e.mem.set_f32(motion + 0xcc, 4.0);
                args![motion].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_motion_apply_linear_impulse() {
        Diff::new(entry!(
            0x00c8_64f0,
            sdk::hkpmotion::hkp_motion_apply_linear_impulse(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let motion = e.mem.alloc(0x130);
            let impulse = e.mem.alloc(0x10);
            e.mem.set_f32(motion + 0xcc, 0.5);
            for (lane, value) in [2.0f32, -4.0, 6.0, 8.0].into_iter().enumerate() {
                e.mem.set_f32(impulse + 4 * lane as u32, value);
                e.mem.set_f32(motion + 0xd0 + 4 * lane as u32, 1.0);
            }
            args![motion, impulse].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
    #[test]
    fn the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word() {
        Diff::new(entry!(0x00c8_7c30, sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(BASE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0xdead);
            e.mem.set_u32(a[0] + 8, 0xbeef);
            Ret::default()
        });
        let block = e.mem.alloc(0x10);
args![block].to_vec()
}).run().assert_same();
    }
}

mod weaponobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_constraint_info_starts_with_one_in_its_second_word() {
        Diff::new(entry!(0x00c8_8430, sdk::weaponobject::the_constraint_info_starts_with_one_in_its_second_word(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
        for offset in [4, 0xc, 0x10] {
            e.mem.set_u32(this + offset, 0x55);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkreferencedobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CLASS_CONTENTS_ALL: u32 = 0x00cf_6920;
    const HAS_CONTENTS: u32 = 0x00cf_6170;
    const LOCK_RECORD: u32 = 0x0126_81d4;
    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
    const LOCK: u32 = 0x0900_0000;
    fn object(e: &mut Engine, size: u16, count: u16) -> (u32, Rc<RefCell<Vec<u32>>>) {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, DESTRUCTOR_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u16(object + 4, size);
        e.mem.set_u16(object + 6, count);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(DESTRUCTOR_DOUBLE, move |_, a| {
            l.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        (object, log)
    }
    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0100;
    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00c9_0360,
            sdk::hkreferencedobject::calc_content_statistics(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register(HAS_CONTENTS, |e, a| {
                let has = e.mem.u32(a[1]) != 0;
                e.mem.set_u8(a[0], u8::from(has));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(ADD_CLASS_CONTENTS_ALL, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let with = e.mem.alloc(8);
            e.mem.set_u32(with, 1);
            let _without = e.mem.alloc(8);
            args![0x10u32, 0x20u32, with].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_reference_lock_unchecked() {
        Diff::new(entry!(
            0x00c9_03b0,
            sdk::hkreferencedobject::remove_reference_lock_unchecked(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            let (obj, _log) = object(e, 0x20, 2);
            args![obj].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_lock_mode() {
        Diff::new(entry!(
            0x00c9_0410,
            sdk::hkreferencedobject::set_lock_mode(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(LOCK, 0x100);
            e.mem.set_u32(LOCK_RECORD, LOCK);
            e.mem.set_u32(LOCK_TLS_INDEX, 3);

            args![2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_constructor_builds_the_section_and_sets_the_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
    const SUB_OBJECT_INIT: u32 = 0x00cf_6d30;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn constructor_builds_the_section_and_sets_the_words() {
        Diff::new(entry!(0x00c9_0830, sdk::support_90_constructor_builds_the_section_and_sets_the_words::constructor_builds_the_section_and_sets_the_words(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Rc::new(RefCell::new(Vec::new()));
        let section_log = Rc::clone(&log);
        e.register_double(CRITICAL_SECTION_CONSTRUCT, move |e, a| {

            let before = (e.mem.u32(a[0] - 0x18 + 0x10), e.mem.u16(a[0] - 0x18 + 0x14));
            section_log
                .borrow_mut()
                .push((1, a[0], a[1], before.0, u32::from(before.1)));
            Ret::default()
        });
        let init_log = Rc::clone(&log);
        e.register_double(SUB_OBJECT_INIT, move |e, a| {
            let flag = e.mem.u32(a[0] - 0x10 + 8);
            init_log.borrow_mut().push((2, a[0], flag, 0, 0));
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x77);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_deletes_the_section_and_frees_with_bit_zero() {
        Diff::new(entry!(0x00c9_0880, sdk::support_90_constructor_builds_the_section_and_sets_the_words::destructor_deletes_the_section_and_frees_with_bit_zero(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Rc::new(RefCell::new(Vec::new()));
        let section_log = Rc::clone(&log);
        e.register_double(DELETE_CRITICAL_SECTION, move |_, a| {
            section_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x30);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod support_90_constructor_writes_every_default_and_nothing_else {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SOURCES: [u32; 18] = [
        0x0101_1d78,
        0x010c_6370,
        0x0105_9ac8,
        0x0101_3d84,
        0x0101_8180,
        0x0104_da48,
        0x010c_636c,
        0x010c_6368,
        0x0101_e2bc,
        0x0101_df44,
        0x0101_7718,
        0x0101_e570,
        0x0101_7868,
        0x0102_d934,
        0x0102_226c,
        0x0102_09a0,
        0x0101_3ea4,
        0x0101_41cc,
    ];
    #[test]
    fn constructor_writes_every_default_and_nothing_else() {
        Diff::new(entry!(0x00c9_0b80, sdk::support_90_constructor_writes_every_default_and_nothing_else::constructor_writes_every_default_and_nothing_else(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        for (i, &at) in SOURCES.iter().enumerate() {
            e.mem.set_u32(at, 0x3f00_0000 + 0x1111 * (i as u32 + 1));
        }
        e.mem.set_u32(0x0101_8180, 0x7f80_0001);
        let _source = |e: &Engine, at: u32| e.mem.u32(at);
        let this = e.mem.alloc(0xe8);
        e.mem.write(this, &[0xaa; 0xe8]);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn half_extents_are_minus_and_plus_half_of_the_argument() {
        Diff::new(entry!(0x00c9_0db0, sdk::support_90_constructor_writes_every_default_and_nothing_else::half_extents_are_minus_and_plus_half_of_the_argument(Ptr, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f64(0x0101_1598, -0.5);
        e.mem.set_f64(0x0101_1588, 0.5);
        let this = e.mem.alloc(0x60);
args![this, 3.0f32].to_vec()
}).run().assert_same();
    }
}

mod hkpentity {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;
    const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;
    const ADD_CLASS_CONTENTS: u32 = 0x00cf_6580;
    const WORLD_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00cd_2b00;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;
    const ENTITY_DEFAULT_FRICTION: u32 = 0x0102_31a8;
    const ENTITY_DEFAULT_RESTITUTION: u32 = 0x0101_6248;
    const WORLD_OBJECT_CONSTRUCT: u32 = 0x00cd_2ce0;
    fn deactivate_scene(e: &mut Engine, island_flags: u8) -> DeactivateScene {
        e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
        let entity = e.mem.alloc(0x220);
        let world = e.mem.alloc(0x400);
        let island = e.mem.alloc(0x80);
        let members = [e.mem.alloc(0x220), e.mem.alloc(0x220)];
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, members[0]);
        e.mem.set_u32(list + 4, members[1]);
        e.mem.set_u32(island + 0x48, list);
        e.mem.set_u32(island + 0x4c, 2);
        e.mem.set_u8(island + 0x25, island_flags);
        e.mem.set_u8(island + 0x26, 0b0000_0100);
        e.mem.set_u32(entity + 8, world);
        e.mem.set_u32(entity + 0xcc, island);
        e.mem.set_u32(world + 0xb4, 0xabcd);
        DeactivateScene {
            entity,
            _world: world,
            _island: island,
            _members: members,
        }
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    struct DeactivateScene {
        entity: u32,
        _world: u32,
        _island: u32,
        _members: [u32; 2],
    }
    fn collector_scene(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0060);
        e.mem.set_u32(vtable + 0x14, 0x0900_0061);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, vtable);
        record(e, log, 0x0900_0060, 0);
        record(e, log, 0x0900_0061, 0);
        record(e, log, ADD_CLASS_CONTENTS, 0);
        record(e, log, WORLD_OBJECT_CALC_CONTENT_STATISTICS, 0);
        collector
    }
    fn make_small_array(e: &mut Engine, array: u32, items: &[u32], capacity: u16) {
        let data = e.mem.alloc(0x40);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + index as u32 * 4, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u16(array + 4, items.len() as u16);
        e.mem.set_u16(array + 6, capacity);
    }
    fn router_with_frees(e: &mut Engine) -> FreeLog {
        let frees: FreeLog = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, SMALL_FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, BIG_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        for (address, slot) in [(SMALL_FREE_DOUBLE, 8), (BIG_FREE_DOUBLE, 0x10)] {
            let sink = Rc::clone(&frees);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((slot, a[1], a[2]));
                Ret::default()
            });
        }
        frees
    }
    const ALLOCATOR_SLOT_DOUBLE: u32 = 0x0900_0030;
    const BIG_FREE_DOUBLE: u32 = 0x0900_0050;
    type FreeLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
    const SMALL_FREE_DOUBLE: u32 = 0x0900_0040;
    fn listener_scene(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(SMALL_ARRAY_GROW, |e, a| {
            let room = e.mem.alloc(16);
            e.mem.set_u32(a[0], room);
            e.mem.set_u16(a[0] + 6, 4);
            Ret::default()
        });
        e.mem.alloc(0x220)
    }
    #[test]
    fn hkp_entity_is_active() {
        Diff::new(entry!(0x00c9_bff0, sdk::hkpentity::hkp_entity_is_active(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let entity = e.mem.alloc(0x220);
                let out = e.mem.alloc(8);
                e.mem.set_u8(out, 0x77);
                args![entity, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_entity_deactivate() {
        Diff::new(entry!(
            0x00c9_c240,
            sdk::hkpentity::hkp_entity_deactivate(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let scene = deactivate_scene(e, 0x02);
            let log = new_log();
            let seen = Rc::clone(&log);
            e.register_double(SPLIT_SIMULATION_ISLAND, move |e, a| {
                seen.borrow_mut().push((
                    SPLIT_SIMULATION_ISLAND,
                    vec![
                        a[0],
                        a[1],
                        e.mem.u32(a[0] + 0xb4),
                        u32::from(e.mem.u8(a[1] + 0x25)),
                    ],
                ));
                Ret::default()
            });
            record(e, &log, MARK_ISLAND_INACTIVE, 0);
            args![scene.entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_calc_content_statistics() {
        Diff::new(entry!(
            0x00c9_c400,
            sdk::hkpentity::hkp_entity_calc_content_statistics(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00cd_2b00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let collector = collector_scene(e, &log);
            let entity = e.mem.alloc(0x220);
            e.mem.set_u32(entity + 0xb4, 0x1111);
            e.mem.set_u32(entity + 0xb8, 3);
            e.mem.set_u32(entity + 0xbc, 0xc000_0005);
            e.mem.set_u32(entity + 0x200, 0x2222);
            e.mem.set_u16(entity + 0x204, 2);
            e.mem.set_u16(entity + 0x206, 0x4006);
            e.mem.set_u32(entity + 0x1f8, 0x5555);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block + 8, 0x3333);
            e.mem.set_u16(block + 0xc, 1);
            e.mem.set_u16(block + 0xe, 0x0007);
            e.mem.set_u32(block, 0x4444);
            e.mem.set_u16(block + 4, 4);
            e.mem.set_u16(block + 6, 0x0008);
            e.mem.set_u32(entity + 0x214, block);
            args![entity, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_arrays_reuse_null_entries_and_grow_when_full() {
        Diff::new(entry!(
            0x00c9_c540,
            sdk::hkpentity::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            e.register_double(SMALL_ARRAY_GROW, |e, a| {
                let room = e.mem.alloc(0x40);
                e.mem.set_u32(a[0], room);
                e.mem.set_u16(a[0] + 6, 8);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            make_small_array(e, entity + 0x200, &[7, 0, 9], 3);
            args![entity, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_add_makes_the_block_and_reuses_null_entries() {
        Diff::new(entry!(
            0x00c9_c5b0,
            sdk::hkpentity::listener_add_makes_the_block_and_reuses_null_entries(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = listener_scene(e);
            args![entity, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_remove_writes_before_the_data_when_absent() {
        Diff::new(entry!(
            0x00c9_c670,
            sdk::hkpentity::listener_remove_writes_before_the_data_when_absent(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = listener_scene(e);
            let block = e.mem.alloc(0x10);
            let region = e.mem.alloc(0x10);
            e.mem.set_u32(region, 0xaaaa);
            e.mem.set_u32(region + 4, 5);
            e.mem.set_u32(block + 8, region + 4);
            e.mem.set_u16(block + 0xc, 1);
            e.mem.set_u32(entity + 0x214, block);
            args![entity, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_construct() {
        Diff::new(entry!(0x00c9_cce0, sdk::hkpentity::hkp_entity_construct(Ptr, u32) -> Ptr))
            .goes_by_address(&[0x00cd_2ce0])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log = new_log();
                record(e, &log, WORLD_OBJECT_CONSTRUCT, 0);
                e.mem.set_u32(ENTITY_DEFAULT_RESTITUTION, 0.5f32.to_bits());

                e.mem.set_u32(ENTITY_DEFAULT_FRICTION, 0x7fa0_0000);
                let entity = e.mem.alloc(0x220);
                e.mem.set_u32(entity + 0x214, 0xdead);
                args![entity, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_90_min_returns_a_only_when_b_is_greater {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    type Lanes = [f32; 4];
    const SIGN_MASK: u32 = 0x010c_44d0;
    #[test]
    fn min_returns_a_only_when_b_is_greater() {
        Diff::new(entry!(0x00c9_e0f0, sdk::support_90_min_returns_a_only_when_b_is_greater::min_returns_a_only_when_b_is_greater(f32, f32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,0x3f800000,0xbf800000,0x7fc00000]),engine_core::typed::diff::Input::Of(&[0,0x3f800000,0xbf800000,0x7fc00000])]).setup(|_,c|{


args![c.word(0), c.word(1)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn aabb_of_a_transformed_box_spreads_around_the_translation() {
        Diff::new(entry!(0x00c9_e120, sdk::support_90_min_returns_a_only_when_b_is_greater::aabb_of_a_transformed_box_spreads_around_the_translation(Ptr, Ptr, f32, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        let transform = e.mem.alloc(0x40);
        let columns: [Lanes; 4] = [
            [1.0, -2.0, 0.5, 0.0],
            [0.0, 3.0, -1.0, 0.0],
            [-1.0, 0.0, 2.0, 0.0],
            [10.0, 20.0, 30.0, 1.0],
        ];
        for (i, c) in columns.iter().enumerate() {
            for (lane, value) in c.iter().enumerate() {
                e.mem
                    .set_f32(transform + 16 * i as u32 + 4 * lane as u32, *value);
            }
        }
        let half = e.mem.alloc(0x10);
        for (lane, value) in [2.0f32, 1.0, 4.0, 0.0].iter().enumerate() {
            e.mem.set_f32(half + 4 * lane as u32, *value);
        }
        let out = e.mem.alloc(0x20);
args![transform, half, 0.25f32, out].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    const HALF: u32 = 0x0101_6248;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const SLOT_SUPPORT: u32 = 0x0a10_0003;
    fn shape(e: &mut Engine) -> u32 {
        let mut slots = vec![0u32; 0x40 / 4];
        slots[0x1c / 4] = SLOT_AABB;
        slots[0x20 / 4] = SLOT_CAST;
        slots[0x38 / 4] = SLOT_SUPPORT;
        e.put_vtable(VTABLE, &slots);
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape, VTABLE);
        shape
    }
    const SLOT_AABB: u32 = 0x0a10_0001;
    const SLOT_CAST: u32 = 0x0a10_0002;
    const VTABLE: u32 = 0x0a00_0000;
    #[test]
    fn hkp_convex_shape_get_maximum_projection() {
        Diff::new(entry!(0x00c9_e1f0, sdk::hkpconvexshape::hkp_convex_shape_get_maximum_projection(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = shape(e);
        e.mem.set_f32(this + 0x10, 0.5);
        let direction = e.mem.alloc(0x10);
        store_lanes(e, direction, [1.0, 2.0, 3.0, 0.0]);
        let seen = Rc::new(RefCell::new(vec![]));
        let log = Rc::clone(&seen);
        e.register_double(SLOT_SUPPORT, move |e, a| {
            log.borrow_mut().extend_from_slice(a);
            store_lanes(e, a[2], [4.0, 5.0, 6.0, 7.0]);
            Ret::default()
        });
args![this, direction].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00c9_e250,
            sdk::hkpconvexshape::hkp_convex_shape_get_centre_impl(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_6000, 0x1000);
            e.mem.set_f32(HALF, 0.5);
            let this = shape(e);
            let seen = Rc::new(RefCell::new(vec![]));
            let log = Rc::clone(&seen);
            e.register_double(SLOT_AABB, move |e, a| {
                log.borrow_mut().extend_from_slice(a);
                store_lanes(e, a[3], [1.0, 2.0, 3.0, 4.0]);
                store_lanes(e, a[3] + 0x10, [3.0, 4.0, 5.0, 6.0]);
                Ret::default()
            });
            let out = e.mem.alloc(0x10);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_transform_shape_base_ctor() {
        Diff::new(entry!(0x00c9_e340, sdk::hkpconvexshape::hkp_convex_transform_shape_base_ctor(Ptr, u32, f32, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        let child = e.mem.alloc(0x20);
        let calls = Rc::new(RefCell::new(vec![]));
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });
args![this, 0x55u32, f32::from_bits(0x7f80_0001), child, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkpphantomcallbackshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hkp_phantom_callback_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00c9_e3b0,
            sdk::hkpphantomcallbackshape::hkp_phantom_callback_shape_get_aabb_impl(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let out = e.mem.alloc(0x40);
            for i in 0..16 {
                e.mem.set_u32(out + i * 4, 0xdead_beef);
            }
            args![0x10u32, 0x20u32, 0x30u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PHANTOM_DEALLOCATE_INTERNAL_ARRAYS: u32 = 0x00d0_7e20;
    const ADD_PHANTOM_BP: u32 = 0x00cb_5b10;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const FIRE_PHANTOM_SHAPE_SET: u32 = 0x00d0_7bd0;
    const FIRE_WORLD_PHANTOM_SHAPE_SET: u32 = 0x00d0_08c0;
    const REMOVE_PHANTOM_BP: u32 = 0x00cb_5d00;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;
    const WORLD_UNLOCK_FIRST: u32 = 0x00c9_1120;
    const WORLD_UNLOCK_SECOND: u32 = 0x00c9_1140;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const PHANTOM_UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_calls(e: &mut Engine, address: u32, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn shape_setting(e: &mut Engine) -> (u32, u32, CallLog) {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            WORLD_QUEUE_OPERATION,
            REMOVE_PHANTOM_BP,
            ADD_PHANTOM_BP,
            FIRE_WORLD_PHANTOM_SHAPE_SET,
            FIRE_PHANTOM_SHAPE_SET,
            WORLD_UNLOCK_FIRST,
            WORLD_UNLOCK_SECOND,
        ] {
            log_calls(e, address, &log);
        }
        let world = e.mem.alloc(0x100);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 8, world);
        e.mem.set_u32(this + 0x10, 0x4444);
        (this, world, log)
    }
    fn phantom(e: &mut Engine, radius: f32) -> (u32, CallLog) {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        let mut slots = vec![0u32; 8];
        slots[0x1c / 4] = SHAPE_AABB;
        e.put_vtable(SHAPE_VTABLE, &slots);
        let shape = e.mem.alloc(0x10);
        e.mem.set_u32(shape, SHAPE_VTABLE);
        let owner = e.mem.alloc(0x20);
        e.mem.set_f32(owner + 8, radius);
        let collidable = e.mem.alloc(0x80);
        e.mem.set_u32(collidable + 0x78, owner);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 8, collidable);
        e.mem.set_u32(this + 0x10, shape);
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let aabb_log = Rc::clone(&log);
        e.register_double(SHAPE_AABB, move |_, a| {
            aabb_log.borrow_mut().push(vec![1, a[0], a[1], a[2]]);
            Ret::default()
        });
        let update_log = Rc::clone(&log);
        e.register_double(PHANTOM_UPDATE_BROAD_PHASE, move |_, a| {
            update_log.borrow_mut().push(vec![2, a[0], a[1]]);
            Ret::default()
        });
        (this, log)
    }
    const SHAPE_AABB: u32 = 0x0a10_0001;
    const SHAPE_VTABLE: u32 = 0x0a00_0000;
    #[test]
    fn hkp_shape_phantom_deallocate_internal_arrays() {
        Diff::new(entry!(
            0x00c9_e820,
            sdk::hkpshapephantom::hkp_shape_phantom_deallocate_internal_arrays(Ptr)
        ))
        .goes_by_address(&[0x00d0_7e20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: CallLog = Rc::new(RefCell::new(Vec::new()));
            log_calls(e, PHANTOM_DEALLOCATE_INTERNAL_ARRAYS, &log);
            args![0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_phantom_set_shape() {
        Diff::new(entry!(0x00c9_e830, sdk::hkpshapephantom::hkp_shape_phantom_set_shape(Ptr, u32) -> bool)).goes_by_address(&[0x00c9_1160]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, world, _log) = shape_setting(e);
        e.mem.set_u32(world + 0x94, 2);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let seen_in_double = Rc::clone(&seen);
        e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
            seen_in_double.borrow_mut().push((
                a[0],
                e.mem.u8(a[1]),
                e.mem.u32(a[1] + 4),
                e.mem.u32(a[1] + 8),
            ));
            Ret::default()
        });
args![this, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_shape_phantom_set_transform() {
        Diff::new(entry!(
            0x00c9_e910,
            sdk::hkpshapephantom::hkp_shape_phantom_set_transform(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _log) = phantom(e, 3.0);
            let transform = e.mem.alloc(0x40);
            for offset in (0..0x40).step_by(4) {
                e.mem.set_u32(transform + offset, 0x100 + offset);
            }
            args![this, transform].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_phantom_set_position() {
        Diff::new(entry!(
            0x00c9_e990,
            sdk::hkpshapephantom::hkp_shape_phantom_set_position(Ptr, Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _log) = phantom(e, 3.0);
            let position = e.mem.alloc(0x10);
            for offset in (0..0x10).step_by(4) {
                e.mem.set_u32(position + offset, 0x200 + offset);
            }
            args![this, position, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_shape_phantom_calc_aabb() {
        Diff::new(entry!(
            0x00c9_ea00,
            sdk::hkpshapephantom::hkp_shape_phantom_calc_aabb(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, log) = phantom(e, 3.0);
            let seen = Rc::clone(&log);
            e.register_double(SHAPE_AABB, move |_, a| {
                seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![this, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhknitristripsshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CINFO_FLOAT: u32 = 0x010c_72c0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const LOGGER: u32 = 0x0126_8360;
    const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
    const SHAPE_COUNT: u32 = 0x0126_86d0;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn bhk_ni_tri_strips_shape_can_share() {
        Diff::new(entry!(0x00ca_6610, sdk::bhknitristripsshape::bhk_ni_tri_strips_shape_can_share(Ptr, Ptr) -> u8)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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


        e.register(SHAPE_CAN_SHARE, |_, a| ret(u32::from(a[1] == 0x2000)));
args![0x1000u32, 0x2000u32].to_vec()
}).run().assert_same();
    }
}

mod bhkmalleableconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;
    #[test]
    fn answers_the_float_global_quieted() {
        Diff::new(entry!(0x00ca_98e0, sdk::bhkmalleableconstraint::answers_the_float_global_quieted() -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0104_d000, 0x1000);
        e.set_global(MAX_LINEAR_IMPULSE, 1.5f32);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn initialises_the_cinfo() {
        Diff::new(
            entry!(0x00ca_9a80, sdk::bhkmalleableconstraint::initialises_the_cinfo(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let cinfo = e.mem.alloc(0x14);
            for word in 0..5 {
                e.mem.set_u32(cinfo + 4 * word, 0xdead);
            }
            args![cinfo].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const MAP_CHARACTER: u32 = 0x00cb_0f30;
    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.iter().enumerate() {
            e.mem.set_u8(address + i as u32, *byte);
        }
        address
    }
    #[test]
    fn hk_string_str_casecmp() {
        Diff::new(entry!(0x00cb_0fe0, sdk::hkstring::hk_string_str_casecmp(u32, u32) -> i32))
            .goes_by_address(&[0x00cb_0f30])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.register(MAP_CHARACTER, |_, a| Ret {
                    eax: (a[0] as u8).to_ascii_lowercase() as u32,
                    ..Ret::default()
                });
                let hello = put_string(e, b"Hello");
                let shout = put_string(e, b"HELLO");
                let _longer = put_string(e, b"HELLOS");
                let _bigger = put_string(e, b"hellp");
                args![hello, shout].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkstreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn reader(e: &mut Engine, answers: Vec<u32>) -> (u32, Reads) {
        let vtable = e.mem.alloc(0x30);
        e.mem.set_u32(vtable + 0x10, READ_DOUBLE);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vtable);
        let log: Reads = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let mut remaining = answers.into_iter();
        e.register_double(READ_DOUBLE, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret {
                eax: remaining.next().unwrap_or(0),
                ..Ret::default()
            }
        });
        (this, log)
    }
    const READ_DOUBLE: u32 = 0x0900_0020;
    type Reads = Rc<RefCell<Vec<(u32, i32)>>>;
    #[test]
    fn hk_stream_reader_skip() {
        Diff::new(entry!(0x00cb_14f0, sdk::hkstreamreader::hk_stream_reader_skip(Ptr, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _log) = reader(e, vec![5]);
                args![this, 0i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn answers_minus_one_when_nothing_was_read() {
        Diff::new(entry!(0x00cb_1550, sdk::hkstreamreader::answers_minus_one_when_nothing_was_read(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _log) = reader(e, vec![0]);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkmap {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn slot_bytes_is_a_power_of_two_slot_count() {
        Diff::new(
            entry!(0x00cb_1810, sdk::hkmap::slot_bytes_is_a_power_of_two_slot_count(i32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 4, 5, 100])])
        .setup(|_, c| args![c.word(0)].to_vec())
        .run()
        .assert_same();
    }
}

mod hktransform {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    type Lanes = [f32; 4];
    const TRANSFORM_SIZE: u32 = 0x40;
    fn load_lanes(e: &Engine, addr: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    const SHIFTED: [Lanes; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const TURNED: [Lanes; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1.0, 2.0, 3.0, 1.0],
    ];
    fn product(e: &mut Engine, a: u32, b: u32) -> [Lanes; 4] {
        let out = e.mem.alloc(TRANSFORM_SIZE);
        e.call(0x00cb_2240, &args![out, a, b]);
        columns_of(e, out)
    }
    fn transform(e: &mut Engine, columns: [Lanes; 4]) -> u32 {
        let at = e.mem.alloc(TRANSFORM_SIZE);
        for (index, column) in columns.iter().enumerate() {
            store_lanes(e, at + 0x10 * index as u32, *column);
        }
        at
    }
    fn columns_of(e: &Engine, at: u32) -> [Lanes; 4] {
        std::array::from_fn(|index| load_lanes(e, at + 0x10 * index as u32))
    }
    #[test]
    fn hk_transform_set_mul_eq() {
        Diff::new(entry!(
            0x00cb_23e0,
            sdk::hktransform::hk_transform_set_mul_eq(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = transform(e, TURNED);
            let other = transform(e, SHIFTED);
            let same = transform(e, TURNED);
            let _want = product(e, same, other);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkrigidbodyt {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn bhk_rigid_body_t_get_r_t_t_i() {
        Diff::new(entry!(0x00cb_3060, sdk::bhkrigidbodyt::bhk_rigid_body_t_get_r_t_t_i() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|_, _| args![].to_vec())
            .run()
            .assert_same();
    }
}

mod hkpworldoperationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRE_CONSTRAINT_ADDED: u32 = 0x00d0_0960;
    const FIRE_CONSTRAINT_REMOVED: u32 = 0x00d0_0a00;
    const WORLD_CONSTRAINT_UTIL_ADD: u32 = 0x00d2_7ac0;
    const WORLD_CONSTRAINT_UTIL_REMOVE: u32 = 0x00d2_7820;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn hkp_world_operation_util_add_constraint_to_critical_locked_island() {
        Diff::new(entry!(0x00cb_3c80, sdk::hkpworldoperationutil::hkp_world_operation_util_add_constraint_to_critical_locked_island(Ptr, Ptr))).goes_by_address(&[0x00d0_0960]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        for address in [
            WORLD_CONSTRAINT_UTIL_ADD,
            FIRE_CONSTRAINT_ADDED,
            FIRE_CONSTRAINT_REMOVED,
            WORLD_CONSTRAINT_UTIL_REMOVE,
        ] {
            log_double(e, &log, address);
        }
args![0x1000u32, 0x2000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn island_goes_into_the_dirty_list_once_inside_the_critical_section() {
        Diff::new(entry!(0x00cb_5480, sdk::hkpworldoperationutil::island_goes_into_the_dirty_list_once_inside_the_critical_section(Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        log_double(e, &log, ENTER_CRITICAL_SECTION);
        log_double(e, &log, LEAVE_CRITICAL_SECTION);
        let allocator = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        log_double(e, &log, ARRAY_RESERVE_MORE);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0xc0, 0x7000);
        let list = e.mem.alloc(16);
        e.mem.set_u32(world + 0x40, list);
        e.mem.set_u32(world + 0x44, 2);
        e.mem.set_u32(world + 0x48, 0x8000_0004);
        let island = e.mem.alloc(0x80);
        e.mem.set_u8(island + 0x26, 0xff);
        e.mem.set_u16(island + 0x22, 0xffff);
args![world, island].to_vec()
}).run().assert_same();
    }

    #[test]
    fn owner_info_is_taken_off_the_owner_and_the_record() {
        Diff::new(entry!(
            0x00cb_7480,
            sdk::hkpworldoperationutil::owner_info_is_taken_off_the_owner_and_the_record(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let owner = e.mem.alloc(0x40);
            for (offset, value) in [(0xc, 100u32), (0x10, 200), (0x14, 300)] {
                e.mem.set_u32(owner + offset, value);
            }
            let info = e.mem.alloc(0x20);
            for (offset, value) in [(4, 5u32), (8, 6), (0xc, 7)] {
                e.mem.set_u32(info + offset, value);
            }
            let instance = e.mem.alloc(0x40);
            args![owner, instance, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MEMORY_SYSTEM_INSTANCE: u32 = 0x0126_8418;
    #[test]
    fn the_instance_setter_stores_its_argument_in_the_global() {
        Diff::new(entry!(
            0x00cb_bfb0,
            sdk::hkmemorysystem::the_instance_setter_stores_its_argument_in_the_global(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            args![0x0120_4410u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_memory_system_get_instance() {
        Diff::new(entry!(0x00cb_bfc0, sdk::hkmemorysystem::hk_memory_system_get_instance() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(MEMORY_SYSTEM_INSTANCE, 0x1234u32);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_21_the_registration_routine_stores_the_callback_address {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CALLBACK_WORD: u32 = 0x0126_8430;
    #[test]
    fn the_registration_routine_stores_the_callback_address() {
        Diff::new(entry!(0x00cb_d960, sdk::support_21_the_registration_routine_stores_the_callback_address::the_registration_routine_stores_the_callback_address())).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(CALLBACK_WORD, 4);
args![].to_vec()
}).run().assert_same();
    }
}

mod hkpworldraycaster {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn object_with(e: &mut Engine, log: &Log, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for &(slot, target) in slots {
            e.mem.set_u32(table + slot, target);
            let log = Rc::clone(log);
            e.register_double(target, move |_, a| {
                log.borrow_mut().push((target, a.to_vec()));
                Ret::default()
            });
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn set_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }
    #[test]
    fn hkp_world_ray_caster_cast_ray_group() {
        Diff::new(entry!(
            0x00cb_f950,
            sdk::hkpworldraycaster::hkp_world_ray_caster_cast_ray_group(
                Ptr, Ptr, Ptr, i32, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_f860])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let _stream = monitor_stream(e);
            let (size_hook, box_hook, cast_hook) = (0x0900_0004, 0x0900_0005, 0x0900_0006);
            let world = object_with(
                e,
                &log,
                &[(0x60, size_hook), (0x68, box_hook), (0x5c, cast_hook)],
            );
            e.register_double(size_hook, |_, _| Ret {
                eax: 0x30,
                ..Ret::default()
            });
            let boxes = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&boxes);
            e.register_double(box_hook, move |e, a| {
                let lanes: Vec<f32> = (0..8).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
                sink.borrow_mut().push((lanes, a[2]));
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            let stack = e.mem.alloc(0x400);
            e.mem.set_u32(router, stack);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x80);
            let rays = e.mem.alloc(0x30 * 3);
            let ray_data = [
                ([1.0, 5.0, 2.0, 0.0], [3.0, 4.0, 9.0, 0.0]),
                ([0.0, 6.0, 3.0, 1.0], [2.0, 2.0, 2.0, 2.0]),
                ([-1.0, 7.0, 0.0, 0.0], [4.0, 3.0, 5.0, 0.0]),
            ];
            for (i, (from, to)) in ray_data.iter().enumerate() {
                set_vec(e, rays + 0x30 * i as u32, *from);
                set_vec(e, rays + 0x30 * i as u32 + 0x10, *to);
            }
            let router_top_during_cast = Rc::new(RefCell::new(Vec::new()));
            let tops = Rc::clone(&router_top_during_cast);
            let results_seen = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&results_seen);
            e.register_double(cast_hook, move |e, a| {
                tops.borrow_mut().push(e.mem.u32(router));

                seen.borrow_mut().push((
                    e.mem.u32(a[2] + 4),
                    e.mem.u32(a[2] + 0xc),
                    e.mem.u32(a[1] + 0x1c),
                ));
                Ret::default()
            });
            args![this, world, rays, 3i32, 0x9000u32, 0x7000u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_ray_caster_cast_rays_from_single_point() {
        Diff::new(entry!(
            0x00cb_faa0,
            sdk::hkpworldraycaster::hkp_world_ray_caster_cast_rays_from_single_point(
                Ptr, Ptr, Ptr, u32, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let _stream = monitor_stream(e);
            let hook = 0x0900_0003;
            let world = object_with(e, &log, &[(0x5c, hook)]);
            let this = e.mem.alloc(0x80);
            let input = e.mem.alloc(0x40);
            set_vec(e, input, [1.0, 2.0, 3.0, 4.0]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(hook, move |e, a| {
                let words: Vec<u32> = (4..8).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                sink.borrow_mut().push(words);
                Ret::default()
            });
            args![this, world, input, 7u32, 0x9000u32, 0x1111u32, 0x2222u32, 0x30u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod class_name_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const FIND_CLASS: u32 = 0x00d4_7f90;
    const SOURCE_OBJECT: u32 = 0x0126_8b08;
    const NAME_SLOT_DOUBLE: u32 = 0x0900_0181;
    const SOURCE_SLOT_DOUBLE: u32 = 0x0900_00c1;
    #[test]
    fn dispatch_class_name() {
        Diff::new(entry!(
            0x00cc_0820,
            sdk::class_name_dispatch::dispatch_class_name(Ptr)
        ))
        .goes_by_address(&[0x00d4_7f90, 0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(SOURCE_SLOT_DOUBLE, move |_, a| {
                sink.borrow_mut().push((1, a.to_vec()));
                Ret {
                    eax: 0x111,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            let this = e.mem.alloc(0x10);
            let replacement = e.mem.alloc(0x40);
            e.register_double(FIND_CLASS, move |e, a| {
                e.mem.set_u32(this, replacement);
                sink.borrow_mut().push((2, a.to_vec()));
                Ret {
                    eax: 0x222,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                sink.borrow_mut().push((3, a.to_vec()));
                Ret {
                    eax: 0x333,
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(NAME_SLOT_DOUBLE, move |_, a| {
                sink.borrow_mut().push((4, a.to_vec()));
                Ret::default()
            });
            let source_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(source_vtable + 0xc, SOURCE_SLOT_DOUBLE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, source_vtable);
            e.set_global(SOURCE_OBJECT, source);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, NAME_SLOT_DOUBLE);

            e.mem.set_u32(this, vtable);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpworldagentutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
    const WARP_TIME_IN_AGENT: u32 = 0x00cf_dc90;
    fn block(e: &mut Engine, chunks: &[u32]) -> u32 {
        let b = e.mem.alloc(0x80);
        let array = e.mem.alloc(4 * chunks.len().max(1) as u32);
        for (i, c) in chunks.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.mem.set_u32(b + 0x5c, array);
        e.mem.set_i32(b + 0x60, chunks.len() as i32);
        b
    }
    #[test]
    fn hkp_world_agent_util_invalidate_tim() {
        Diff::new(entry!(
            0x00cc_0ea0,
            sdk::hkpworldagentutil::hkp_world_agent_util_invalidate_tim(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let container = e.mem.alloc(0x80);
            let elements = e.mem.alloc(0x20);
            for (i, agent) in [0x11u32, 0x22, 0x33].iter().enumerate() {
                e.mem.set_u32(elements + 8 * i as u32, *agent);
                e.mem.set_u32(elements + 8 * i as u32 + 4, 0xdead);
            }
            e.mem.set_u32(container + 0x60, elements);
            e.mem.set_u32(container + 0x64, 3);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(INVALIDATE_TIM_IN_AGENT, move |e, a| {
                sink.borrow_mut().push(a.to_vec());
                if a[0] == 0x22 {
                    e.mem.set_u32(container + 0x64, 2);
                }
                Ret::default()
            });
            args![container, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_agent_util_warp_time() {
        Diff::new(entry!(
            0x00cc_0ed0,
            sdk::hkpworldagentutil::hkp_world_agent_util_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let first_chunk = e.mem.alloc(0x200);
            let last_chunk = e.mem.alloc(0x200);

            for i in 0..4 {
                e.mem.set_u8(first_chunk + 0x80 * i + 3, 0x80);
            }
            e.mem.set_u8(last_chunk + 3, 0x10);
            e.mem.set_u8(last_chunk + 0x10 + 3, 0x20);
            let island = block(e, &[first_chunk, last_chunk]);
            e.mem.set_u32(island + 0x58, 0x30);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(WARP_TIME_IN_AGENT, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![island, f32::from_bits(0x7f80_0001), 2.5f32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkdashpotaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const BINARY_ACTION_SAVE_BINARY: u32 = 0x00c8_aac0;
    fn action(e: &mut Engine) -> u32 {
        let this = object(
            e,
            &[
                (0xb4, 0x0900_0100),
                (0xd0, 0x0900_0101),
                (0x8c, 0x0900_0103),
                (0xbc, 0x0900_0104),
            ],
        );
        e.register(0x0900_0100, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        quiet(e, &[0x0900_0101, 0x0900_0103, 0x0900_0104]);
        this
    }
    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x200);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, vtable);
        object
    }
    fn quiet(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register(*addr, |_, _| Ret::default());
        }
    }
    #[test]
    fn bhk_dashpot_action_save_binary() {
        Diff::new(entry!(
            0x00cc_3c50,
            sdk::bhkdashpotaction::bhk_dashpot_action_save_binary(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(BINARY_ACTION_SAVE_BINARY, |e, a| {
                let cinfo = e.mem.u32(a[0] + 0xc);
                let seen = e.mem.u32(cinfo + 0x10);
                e.mem.set_u32(cinfo + 0x3c, seen);
                Ret::default()
            });
            let this = action(e);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            for offset in (0x10..=0x34).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0x0102_0300 + offset);
            }
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkprismaticconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const BASE_COUNT: u32 = 0x0126_8188;
    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
    const OBJECT_COUNT: u32 = 0x0126_8618;
    #[test]
    fn the_thunk_forwards_both_words() {
        Diff::new(entry!(
            0x00cc_5080,
            sdk::bhkprismaticconstraint::the_thunk_forwards_both_words(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CINFO_GET_VIEWER_STRINGS, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkfixedconstraint {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn block_initialiser_sets_the_generic_cinfo_block() {
        Diff::new(entry!(0x00cc_7f10, sdk::bhkfixedconstraint::block_initialiser_sets_the_generic_cinfo_block(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 4, 0xdead);
args![block].to_vec()
}).run().assert_same();
    }
}

mod hkfreelistmemorysystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const THREAD_MEMORY_CACHED_SIZE: u32 = 0x00d2_c350;
    fn zeroed_system(e: &mut Engine) -> u32 {
        e.mem.alloc(0x3400)
    }
    #[test]
    fn hk_free_list_memory_system_get_memory_statistics() {
        Diff::new(entry!(
            0x00cd_06f0,
            sdk::hkfreelistmemorysystem::hk_free_list_memory_system_get_memory_statistics(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(THREAD_MEMORY_CACHED_SIZE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x100),
                ..Ret::default()
            });
            let system = zeroed_system(e);
            for (index, cached, held) in [(0u32, 7u32, 100u32), (5, 9, 40), (6, 1000, 1000)] {
                let record = system + 0xc6c + index * 0x138;
                e.mem.set_u32(record + 0x100, cached);
                e.mem.set_u32(record + 0x130, held);

                e.mem.set_u8(record + 0x12c, u8::from(index != 6));
            }
            let stats = e.mem.alloc(0x10);
            e.mem.set_u32(stats, 1);
            e.mem.set_u32(stats + 4, 2);
            e.mem.set_u32(stats + 8, 0x55);
            args![system, stats].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkvisualdebugger {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;
    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;
    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;
    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_INT: u32 = 0x00cc_0280;
    const OSTREAM_TEXT: u32 = 0x00cc_01c0;
    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }
    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;
    const ALLOCATOR_TABLE: u32 = 0x0062_1000;
    const DOUBLES: u32 = 0x0067_0000;
    const HANDLER_TABLE: u32 = 0x0061_0000;
    const WRITER_TABLE: u32 = 0x0064_0000;
    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn the_key_removal_calls_the_listeners_only_when_it_found_the_key() {
        Diff::new(entry!(
            0x00cd_10a0,
            sdk::hkvisualdebugger::the_key_removal_calls_the_listeners_only_when_it_found_the_key(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _listener_a = log_calls_to(e, 0x0069_0000);
            let _listener_b = log_calls_to(e, 0x0069_0010);
            let this = e.mem.alloc(0x50);
            let entries = e.mem.alloc(48);
            for (index, key) in [0x5u32, 0x6, 0x7].iter().enumerate() {
                e.mem.set_u32(entries + 12 * index as u32, *key);
                e.mem.set_u32(entries + 12 * index as u32 + 4, 0x100 + *key);
                e.mem.set_u32(entries + 12 * index as u32 + 8, 0x200 + *key);
            }
            e.mem.set_u32(this + 0x28, entries);
            e.mem.set_u32(this + 0x2c, 3);
            let functions = e.mem.alloc(8);
            e.mem.set_u32(functions, 0x0069_0000);
            e.mem.set_u32(functions + 4, 0x0069_0010);
            let users = e.mem.alloc(8);
            e.mem.set_u32(users, 0xa1);
            e.mem.set_u32(users + 4, 0xa2);
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 2);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 2);
            args![this, 0x9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_listener_removal_takes_the_function_and_its_user_word() {
        Diff::new(entry!(
            0x00cd_1140,
            sdk::hkvisualdebugger::the_listener_removal_takes_the_function_and_its_user_word(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x50);
            let functions = e.mem.alloc(12);
            let users = e.mem.alloc(12);
            for index in 0..3u32 {
                e.mem.set_u32(functions + 4 * index, 0x10 + index);
                e.mem.set_u32(users + 4 * index, 0x20 + index);
            }
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 3);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 3);
            args![this, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_registration_is_stored_and_announced_to_the_listeners() {
        Diff::new(entry!(
            0x00cd_1330,
            sdk::hkvisualdebugger::a_registration_is_stored_and_announced_to_the_listeners(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_world(e, &events);
            let _grown = log_calls_to(e, ARRAY_RESERVE_MORE);
            let _listener = log_calls_to(e, 0x0069_0000);
            let this = e.mem.alloc(0x90);
            let entries = e.mem.alloc(64);
            e.mem.set_u32(this + 0x28, entries);
            e.mem.set_u32(this + 0x2c, 1);
            e.mem.set_u32(this + 0x30, 0x4000_0004);
            let functions = e.mem.alloc(4);
            e.mem.set_u32(functions, 0x0069_0000);
            let users = e.mem.alloc(4);
            e.mem.set_u32(users, 0xb1);
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 1);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 1);
            args![this, 0x11u32, 0x22u32, 0x33u32, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_listener_is_added_with_its_user_word() {
        Diff::new(entry!(
            0x00cd_13c0,
            sdk::hkvisualdebugger::a_listener_is_added_with_its_user_word(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_world(e, &events);
            let _grown = log_calls_to(e, ARRAY_RESERVE_MORE);
            let this = e.mem.alloc(0x90);
            let functions = e.mem.alloc(16);
            let users = e.mem.alloc(16);
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x3c, 4);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x48, 4);
            args![this, 0x1234u32, 0x5678u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpworldobject {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const COLLIDABLE_CONSTRUCT: u32 = 0x00cd_2d80;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    fn object_with_properties(e: &mut Engine, entries: &[(u32, u32, u32)], room: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        let data = e.mem.alloc(16 * room.max(1));
        for (i, &(key, a, b)) in entries.iter().enumerate() {
            let at = data + 16 * i as u32;
            e.mem.set_u32(at, key);
            e.mem.set_u32(at + 8, a);
            e.mem.set_u32(at + 0xc, b);
        }
        e.mem.set_u32(object + 0x78, data);
        e.mem.set_u32(object + 0x7c, entries.len() as u32);
        e.mem.set_u32(object + 0x80, room);
        object
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn hkp_world_object_remove_property() {
        Diff::new(entry!(
            0x00cd_2a50,
            sdk::hkpworldobject::hkp_world_object_remove_property(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let object =
                object_with_properties(e, &[(1, 10, 11), (2, 20, 21), (3, 30, 31), (4, 40, 41)], 4);
            let out = e.mem.alloc(8);
            args![object, out, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_object_calc_content_statistics() {
        Diff::new(entry!(
            0x00cd_2b00,
            sdk::hkpworldobject::hkp_world_object_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let (name_hook, size_hook) = (0x0900_0001, 0x0900_0002);
            log_double(e, &log, name_hook, 0);
            log_double(e, &log, size_hook, 0);
            log_double(e, &log, GET_ALLOCATED_SIZE, 0x333);
            log_double(e, &log, ADD_NORMAL_CHUNK, 0);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0xc, name_hook);
            e.mem.set_u32(table + 0x14, size_hook);
            let collector = e.mem.alloc(0x40);
            e.mem.set_u32(collector, table);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x10, 0x5000);

            e.mem.set_u32(this + 0x68, 0x8000_0000);
            e.mem.set_u32(this + 0x80, 0x8000_0000);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_object_add_property() {
        Diff::new(entry!(
            0x00cd_2be0,
            sdk::hkpworldobject::hkp_world_object_add_property(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let allocator = e.mem.alloc(0x40);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);

            let sink = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let old = e.mem.u32(a[1]);
                let bigger = e.mem.alloc(16 * 4);
                let bytes = e.mem.bytes(old, 16 * 2);
                e.mem.write(bigger, &bytes);
                e.mem.set_u32(a[1], bigger);
                e.mem.set_u32(a[1] + 8, 0x8000_0000 | 4);
                Ret::default()
            });
            let object = object_with_properties(e, &[(1, 10, 11)], 2);
            args![object, 1u32, 99u32, 98u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_object_construct() {
        Diff::new(entry!(0x00cd_2ce0, sdk::hkpworldobject::hkp_world_object_construct(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        log_double(e, &log, COLLIDABLE_CONSTRUCT, 0);
        log_double(e, &log, STRING_PTR_CONSTRUCT, 0);
        log_double(e, &log, ADD_REFERENCE, 0);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x80, 0x1234);
args![this, 0x5000u32, 7u32].to_vec()
}).run().assert_same();
    }
}

mod support_21_stores_the_default_value_the_count_and_the_vtable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const DEFAULT_VALUE: u32 = 0x0101_3970;
    #[test]
    fn stores_the_default_value_the_count_and_the_vtable() {
        Diff::new(entry!(0x00cd_3f90, sdk::support_21_stores_the_default_value_the_count_and_the_vtable::stores_the_default_value_the_count_and_the_vtable(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(DEFAULT_VALUE, 4);
        e.mem.set_u32(DEFAULT_VALUE, 0x7f80_0001);
        let this = e.mem.alloc(0x20);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_21_stores_the_count_and_the_vtable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn stores_the_count_and_the_vtable() {
        Diff::new(entry!(0x00cd_4260, sdk::support_21_stores_the_count_and_the_vtable::stores_the_count_and_the_vtable(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_21_stores_the_count_and_the_vtable_group_44 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn stores_the_count_and_the_vtable() {
        Diff::new(entry!(0x00cd_44c0, sdk::support_21_stores_the_count_and_the_vtable_group_44::stores_the_count_and_the_vtable(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_21_stores_the_count_the_vtable_and_the_flag_byte {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn stores_the_count_the_vtable_and_the_flag_byte() {
        Diff::new(entry!(0x00cd_47e0, sdk::support_21_stores_the_count_the_vtable_and_the_flag_byte::stores_the_count_the_vtable_and_the_flag_byte(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkmatrix3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }
    type Lanes = [f32; 4];
    const ABS_MASK: u32 = 0x0101_7d10;
    const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;
    const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;
    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;
    const ONE_F32: u32 = 0x0101_2068;
    const ONE_F64: u32 = 0x0101_2070;
    const SAMPLE: [[f32; 3]; 3] = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
    fn matrix(e: &mut Engine, columns: [[f32; 3]; 3]) -> u32 {
        let m = e.mem.alloc(0x30);
        for (i, c) in columns.iter().enumerate() {
            store_lanes(e, m + 16 * i as u32, [c[0], c[1], c[2], 9.0]);
        }
        m
    }
    fn setup_constants(e: &mut Engine) {
        setup_mask(e);
        e.mem.set_u32(NEGATIVE_ZERO_F32, 0x8000_0000);
        e.mem.set_f32(ONE_F32, 1.0);
        e.mem.set_f64(ONE_F64, 1.0);
        e.mem.set_u32(DETERMINANT_FLOOR_F32, 0x1d00_0000);
        e.mem.set_u64(DETERMINANT_FLOOR_F64, 0x3ba0_0000_0000_0000);
    }
    fn setup_mask(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
    }
    const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    #[test]
    fn columns_scaled_by_lane_zero_of_a_vector() {
        Diff::new(entry!(
            0x00cd_4c70,
            sdk::hkmatrix3::columns_scaled_by_lane_zero_of_a_vector(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let m = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 2.0);
            e.mem.set_f32(scale + 4, 100.0);
            args![m, scale].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_set_cross_skew_symmetric() {
        Diff::new(entry!(
            0x00cd_4cc0,
            sdk::hkmatrix3::hk_matrix3_set_cross_skew_symmetric(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            setup_constants(e);
            let vector = e.mem.alloc(16);
            for (lane, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * lane as u32, v);
            }
            let m = e.mem.alloc(0x30);
            args![m, vector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_set_mul() {
        Diff::new(entry!(
            0x00cd_4d40,
            sdk::hkmatrix3::hk_matrix3_set_mul(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let b = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 3.0);
            let this = e.mem.alloc(0x30);
            args![this, scale, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_mul_adds_the_scaled_columns() {
        Diff::new(entry!(
            0x00cd_4d90,
            sdk::hkmatrix3::add_mul_adds_the_scaled_columns(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let b = matrix(e, SAMPLE);
            let scale = e.mem.alloc(16);
            e.mem.set_f32(scale, 3.0);
            let this = matrix(e, IDENTITY);
            args![this, scale, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_matrix3_add() {
        Diff::new(entry!(
            0x00cd_5140,
            sdk::hkmatrix3::hk_matrix3_add(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = matrix(e, SAMPLE);
            let b = matrix(e, IDENTITY);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkafootplacementiksolver {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const VECTOR_GLOBAL: u32 = 0x0126_7e30;
    fn set_vector_global(e: &mut Engine) -> [u32; 4] {
        let words = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        for (lane, word) in words.iter().enumerate() {
            e.mem.set_u32(VECTOR_GLOBAL + 4 * lane as u32, *word);
        }
        words
    }
    #[test]
    fn the_first_constructor_is_reachable_through_the_uniform_form() {
        Diff::new(entry!(0x00cd_8820, sdk::hkafootplacementiksolver::the_first_constructor_is_reachable_through_the_uniform_form(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        set_vector_global(e);
        let source = e.mem.alloc(0x80);
        let this = e.mem.alloc(0x100);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod support_90_sets_every_word_to_one_and_flags_the_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn sets_every_word_to_one_and_flags_the_object() {
        Diff::new(entry!(0x00cd_9fe0, sdk::support_90_sets_every_word_to_one_and_flags_the_object::sets_every_word_to_one_and_flags_the_object(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let owner = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, owner);
        e.mem.set_u32(this + 0x1c, table);
        e.mem.set_u8(this + 0x29, 7);
        for i in 0..4 {
            e.mem.set_u32(table + 4 * i, 0xaaaa_aaaa);
        }
        e.mem.set_u32(owner + 0x1c, 3);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_90_initialises_four_empty_arrays_and_runs_the_setup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SETUP: u32 = 0x00cd_b150;
    #[test]
    fn initialises_four_empty_arrays_and_runs_the_setup() {
        Diff::new(entry!(0x00cd_b2f0, sdk::support_90_initialises_four_empty_arrays_and_runs_the_setup::initialises_four_empty_arrays_and_runs_the_setup(Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(SETUP, move |e, a| {
            let array = (e.mem.u32(a[3]), e.mem.u32(a[3] + 4), e.mem.u32(a[3] + 8));
            sink.borrow_mut().push((a[..4].to_vec(), array));
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.write(this, &[0xcc; 0x40]);
args![this, 0x11u32, 0x22u32, 0x33u32, 0x44u32].to_vec()
}).run().assert_same();
    }
}

mod support_90_constructor_writes_the_defaults {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn constructor_writes_the_defaults() {
        Diff::new(entry!(0x00cd_f560, sdk::support_90_constructor_writes_the_defaults::constructor_writes_the_defaults(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x010c_b790, 0xc974_2400);
        e.mem.set_u32(0x0108_cb00, 0x4974_2400);
        e.mem.set_u32(0x0103_0ff0, 0x7f80_0001);
        e.mem.set_u32(0x0101_62c0, 0x4000_0000);
        let this = e.mem.alloc(0x30);
        e.mem.write(this, &[0xaa; 0x30]);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }
}

mod hkppositionconstraintmotor {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SLOT_ALLOCATE: u32 = 0x0900_0301;
    #[test]
    fn hkp_position_constraint_motor_clone() {
        Diff::new(entry!(0x00cd_f5b0, sdk::hkppositionconstraintmotor::hkp_position_constraint_motor_clone(Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 4, SLOT_ALLOCATE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(SLOT_ALLOCATE, |e, a| {
            assert_eq!(a[1], 0x24);
            Ret {
                eax: e.mem.alloc(0x24),
                ..Ret::default()
            }
        });

        let motor = e.mem.alloc(0x24);
        e.mem.set_u8(motor + 8, 1);
        let values: [u32; 6] = [
            1.5f32.to_bits(),
            (-2.25f32).to_bits(),
            0x7f80_0001,
            0xff80_1234,
            0x7fc0_0000,
            0.0f32.to_bits(),
        ];
        for (index, value) in values.iter().enumerate() {
            e.mem.set_u32(motor + 0xc + 4 * index as u32, *value);
        }
args![motor].to_vec()
}).run().assert_same();
    }
}

mod hkpmalleableconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
    const SET_OWNER: u32 = 0x00d2_1ce0;
    const BUILD_JACOBIAN_ATOMS: u32 = 0x00d6_f460;
    const BUILD_JACOBIAN_ATOM_0X16: u32 = 0x00d7_2190;
    const SLOT_DOUBLE: u32 = 0x0900_0011;
    fn malleable(e: &mut Engine, wrapped: u32) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, wrapped);
        this
    }
    fn wrapped_with_slot(e: &mut Engine, slot: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, SLOT_DOUBLE);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_calls(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    #[test]
    fn hkp_malleable_constraint_data_get_constraint_info() {
        Diff::new(entry!(
            0x00cd_f620,
            sdk::hkpmalleableconstraintdata::hkp_malleable_constraint_data_get_constraint_info(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register_double(SLOT_DOUBLE, |e, a| {
                e.mem.set_u32(a[1] + 0x10, 0x5555);
                e.mem.set_u32(a[1] + 0x14, 0x6666);
                e.mem.set_u32(a[1], 0x7777);
                Ret::default()
            });
            let wrapped = wrapped_with_slot(e, 0x3c);
            let this = malleable(e, wrapped);
            let info = e.mem.alloc(0x20);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_malleable_constraint_data_get_runtime_info() {
        Diff::new(entry!(
            0x00cd_f650,
            sdk::hkpmalleableconstraintdata::hkp_malleable_constraint_data_get_runtime_info(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            log_calls(e, SLOT_DOUBLE, &log, 0);
            let wrapped = wrapped_with_slot(e, 0x24);
            let vtable = e.mem.u32(wrapped);
            e.mem.set_u32(vtable + 0x1c, SLOT_DOUBLE);
            let this = malleable(e, wrapped);
            args![this, 7u32, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constructor_wraps_references_and_sets_the_owner() {
        Diff::new(entry!(0x00cd_f710, sdk::hkpmalleableconstraintdata::the_constructor_wraps_references_and_sets_the_owner(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(DEFAULT_STRENGTH, 0.01);
        let log: Log = Rc::default();
        log_calls(e, ADD_REFERENCE, &log, 1);
        log_calls(e, SET_OWNER, &log, 2);
        let this = e.mem.alloc(0x40);
args![this, 0x4321u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_malleable_constraint_data_build_jacobian() {
        Diff::new(entry!(
            0x00cd_f7c0,
            sdk::hkpmalleableconstraintdata::hkp_malleable_constraint_data_build_jacobian(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            for (addr, tag) in [(BUILD_JACOBIAN_ATOM_0X16, 1u32), (BUILD_JACOBIAN_ATOMS, 2)] {
                let sink = Rc::clone(&log);
                e.register_double(addr, move |e, a| {
                    let copy = if tag == 1 { a[1] } else { a[2] };
                    let mut row = vec![tag];
                    row.extend_from_slice(a);
                    row.push(e.mem.u32(copy));
                    row.push(e.mem.u32(copy + 0x24));
                    row.push(e.mem.u32(copy + 0x7c));
                    sink.borrow_mut().push(row);
                    Ret::default()
                });
            }
            let atoms = e.mem.alloc(0x20);
            e.register_double(SLOT_DOUBLE, move |e, a| {
                e.mem.set_u32(a[1] + 0x10, atoms);
                e.mem.set_u32(a[1] + 0x14, 0x30);
                Ret::default()
            });
            let wrapped = wrapped_with_slot(e, 0x3c);
            let this = malleable(e, wrapped);
            e.mem.set_f32(this + 0x1c, 0.5);
            let parameters = e.mem.alloc(0x80);
            e.mem.set_u32(parameters, 0xaaaa);
            e.mem.set_f32(parameters + 0x24, 8.0);
            e.mem.set_u32(parameters + 0x7c, 0xbbbb);
            e.mem.set_u16(atoms, 0x16);
            args![this, parameters, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_passes_both_floats_on_and_returns_the_result {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    #[test]
    fn passes_both_floats_on_and_returns_the_result() {
        Diff::new(entry!(0x00ce_00f0, sdk::support_90_passes_both_floats_on_and_returns_the_result::passes_both_floats_on_and_returns_the_result(f32, f32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                st0: 0.75,
                ..Ret::default()
            }
        });
args![1.5f32, -2.0f32].to_vec()
}).run().assert_same();
    }
}

mod support_90_initialiser_writes_words_array_and_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn initialiser_writes_words_array_and_vector() {
        Diff::new(entry!(0x00ce_14b0, sdk::support_90_initialiser_writes_words_array_and_vector::initialiser_writes_words_array_and_vector(Ptr, u16, u16, u16, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x30);
        e.mem.write(this, &[0xaa; 0x30]);
        let vector = e.mem.alloc(0x10);
        for (i, word) in [0x11u32, 0x22, 0x33, 0x44].into_iter().enumerate() {
            e.mem.set_u32(vector + 4 * i as u32, word);
        }
args![this, 0x1_0001u32, 0x2_0002u32, 0x3_0003u32, vector].to_vec()
}).run().assert_same();
    }
}

mod hkaragdollinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const POSE_FROM_RIGID_BODIES: u32 = 0x00ce_1760;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NOT_OWNED: u32 = 0x8000_0000;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const ASSIGN_BODIES_AND_CONSTRAINTS: u32 = 0x00ce_22c0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_calls(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn heap(e: &mut Engine, log: &Log) -> Heap {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let arena = e.mem.alloc(0x400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, arena);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            l.borrow_mut().push((ALLOCATE_DOUBLE, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let l = Rc::clone(log);
        e.register_double(SIZED_ALLOCATE_DOUBLE, move |e, a| {
            let size = e.mem.u32(a[1]);
            l.borrow_mut()
                .push((SIZED_ALLOCATE_DOUBLE, vec![a[0], size]));
            let rounded = (size + 15) & !15;
            e.mem.set_u32(a[1], rounded);
            Ret {
                eax: e.mem.alloc(rounded),
                ..Ret::default()
            }
        });
        log_calls(e, log, FREE_DOUBLE);
        Heap {
            _allocator: allocator,
            _arena: arena,
            _router: router,
        }
    }
    fn put_array(e: &mut Engine, words: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (k, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *word);
        }
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        array
    }
    const ALLOCATE_DOUBLE: u32 = 0x0900_0004;
    const FREE_DOUBLE: u32 = 0x0900_0010;
    struct Heap {
        _allocator: u32,
        _arena: u32,
        _router: u32,
    }
    const SIZED_ALLOCATE_DOUBLE: u32 = 0x0900_000c;
    fn words_of(e: &Engine, data: u32, count: u32) -> Vec<u32> {
        (0..count).map(|k| e.mem.u32(data + 4 * k)).collect()
    }
    #[test]
    fn the_current_pose_is_the_pose_over_the_root_transform() {
        Diff::new(entry!(
            0x00ce_18d0,
            sdk::hkaragdollinstance::the_current_pose_is_the_pose_over_the_root_transform(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = Log::default();
            log_calls(e, &log, POSE_FROM_RIGID_BODIES);
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn assigning_bodies_and_constraints_grows_the_arrays_and_takes_references() {
        Diff::new(entry!(0x00ce_22c0, sdk::hkaragdollinstance::assigning_bodies_and_constraints_grows_the_arrays_and_takes_references(Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Log::default();
        let _heap = heap(e, &log);
        log_calls(e, &log, ADD_REFERENCE);
        log_calls(e, &log, REMOVE_REFERENCE);
        let instance = e.mem.alloc(0x40);
        let old_bodies = e.mem.alloc(4);
        for (offset, word) in [
            (0x8, old_bodies),
            (0xc, 1),
            (0x10, 1),
            (0x14, 0),
            (0x18, 0),
            (0x1c, NOT_OWNED),
            (0x2c, 0x7001),
        ] {
            e.mem.set_u32(instance + offset, word);
        }
        let bodies = put_array(e, &[0xb1, 0, 0xb3]);
        let constraints = put_array(e, &[0xc1]);
args![instance, bodies, constraints, 0x7002u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_ragdoll_instance_constructor() {
        Diff::new(entry!(0x00ce_2510, sdk::hkaragdollinstance::hka_ragdoll_instance_constructor(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00ce_22c0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log = Log::default();
        let _heap = heap(e, &log);
        let snapshot: Rc<RefCell<Vec<u32>>> = Rc::default();
        let s = Rc::clone(&snapshot);
        let l = Rc::clone(&log);
        e.register_double(ASSIGN_BODIES_AND_CONSTRAINTS, move |e, a| {
            l.borrow_mut()
                .push((ASSIGN_BODIES_AND_CONSTRAINTS, a.to_vec()));
            *s.borrow_mut() = words_of(e, a[0], 12);
            Ret::default()
        });
        let instance = e.mem.alloc(0x40);
        for k in 0..16 {
            e.mem.set_u32(instance + 4 * k, 0xffff_ffff);
        }
        let mapping = put_array(e, &[7, 8]);
args![instance, 0x1000u32, 0x2000u32, 0x3000u32, mapping].to_vec()
}).run().assert_same();
    }
}

mod support_90_initialiser_writes_the_defaults {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ONE: u32 = 0x0101_2068;
    const UNIT_W_VECTOR: u32 = 0x010c_71b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RELEASE_FIELD: u32 = 0x00c9_05b0;
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0101;
    #[test]
    fn initialiser_writes_the_defaults() {
        Diff::new(entry!(0x00ce_5310, sdk::support_90_initialiser_writes_the_defaults::initialiser_writes_the_defaults(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(UNIT_W_VECTOR + 12, 0x3f80_0000);
        e.mem.set_u32(ONE, 0x3f80_0000);
        let this = e.mem.alloc(0x70);
        e.mem.write(this, &[0xaa; 0x70]);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destructor_frees_owned_arrays_and_releases_the_pointers() {
        Diff::new(entry!(0x00ce_5370, sdk::support_90_initialiser_writes_the_defaults::destructor_frees_owned_arrays_and_releases_the_pointers(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            sink.borrow_mut().push((1, a[1], a[2]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(RELEASE_FIELD, move |_, a| {
            sink.borrow_mut().push((2, a[0], 0));
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, 0x111);
        e.mem.set_u32(this + 4, 0x222);
        for (offset, data, capacity) in [
            (0x8u32, 0x5000u32, 3u32),
            (0x14, 0x6000, 0x4000_0002),
            (0x20, 0x7000, 0x8000_0004),
        ] {
            e.mem.set_u32(this + offset, data);
            e.mem.set_u32(this + offset + 4, 9);
            e.mem.set_u32(this + offset + 8, capacity);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_90_copies_the_third_vector_of_each_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn copies_the_third_vector_of_each_record() {
        Diff::new(entry!(0x00ce_9840, sdk::support_90_copies_the_third_vector_of_each_record::copies_the_third_vector_of_each_record(Ptr, Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x30 * 3);
        let destination = e.mem.alloc(0x30 * 3);
        for i in 0..36 {
            e.mem.set_u32(source + 4 * i, 0x100 + i);
            e.mem.set_u32(destination + 4 * i, 0x900 + i);
        }
args![destination, source, 2i32].to_vec()
}).run().assert_same();
    }
}

mod bhkstream {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SWAP_WORDS: u32 = 0x00a6_2150;
    #[test]
    fn bhk_stream_swap_hk_array() {
        Diff::new(entry!(
            0x00cf_0930,
            sdk::bhkstream::bhk_stream_swap_hk_array(u32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: RecordedCalls = Rc::default();
            let array = e.mem.alloc(0x10);
            for (offset, value) in [(0, 0x11u32), (4, 0x22), (8, 0x33)] {
                e.mem.set_u32(array + offset, value);
            }

            let spoil = Rc::clone(&log);
            e.register_double(SWAP_WORDS, move |e, a| {
                spoil.borrow_mut().push((SWAP_WORDS, a.to_vec()));
                let calls = spoil.borrow().iter().filter(|c| c.0 == SWAP_WORDS).count();
                if calls == 1 {
                    e.mem.set_u32(array + 4, 0x99);
                } else {
                    e.mem.set_u32(array, 0xaa);
                    e.mem.set_u32(array + 8, 0xbb);
                }
                Ret::default()
            });
            args![0x5000u32, 14u32, array].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkswepttransformutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const EIGHTH_F64: u32 = 0x0109_24a8;
    const EPSILON_F32: u32 = 0x0104_da4c;
    const HALF_F32: u32 = 0x0101_6248;
    const HALF_F64: u32 = 0x0101_1588;
    type Lanes = [f32; 4];
    const ONES_F32X4: u32 = 0x010e_c7f0;
    const ONE_F64: u32 = 0x0101_2070;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const THREE_F32: u32 = 0x0101_7718;
    const THREE_HALVES_F64: u32 = 0x0101_6ff0;
    const THREE_QUARTERS_F64: u32 = 0x0101_de30;
    const XYZ_MASK: u32 = 0x010c_bfc0;
    const ZERO_F32: u32 = 0x0101_1d78;
    fn load_lanes(e: &Engine, address: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }
    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }
    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }
    #[test]
    fn hk_swept_transform_util_set_centre_of_rotation_local() {
        Diff::new(entry!(
            0x00cf_14a0,
            sdk::hkswepttransformutil::hk_swept_transform_util_set_centre_of_rotation_local(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let seen: Rc<RefCell<Vec<(u32, Lanes)>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(SET_ROTATED_DIR, move |e, a| {
                let v = load_lanes(e, a[2]);
                log.borrow_mut().push((a[1], v));
                store_lanes(e, a[0], v.map(|x| x * 2.0));
                Ret::default()
            });
            let state = motion_state(e);
            let centre = record(e, 0x10, &[(0, [3.0, 5.0, 7.0, 9.0])]);
            args![centre, state].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_swept_transform_util_warp_to_ov2() {
        Diff::new(entry!(
            0x00cf_2020,
            sdk::hkswepttransformutil::hk_swept_transform_util_warp_to_ov2(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            e.register_double(QUATERNION_SET, |e, a| {
                store_lanes(e, a[0], [0.5, 0.25, 0.125, 1.0]);
                Ret::default()
            });
            let state = motion_state(e);
            e.mem.set_u32(state + 0x4c, 0x7f80_0001);
            let transform = record(
                e,
                0x40,
                &[
                    (0x00, [0.0, 1.0, 0.0, 0.0]),
                    (0x10, [-1.0, 0.0, 0.0, 0.0]),
                    (0x20, [0.0, 0.0, 1.0, 0.0]),
                    (0x30, [100.0, 200.0, 300.0, 1.0]),
                ],
            );
            args![transform, state].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_90_masks_the_first_vector_and_copies_the_second {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MASK_010C4C10: u32 = 0x010c_4c10;
    #[test]
    fn masks_the_first_vector_and_copies_the_second() {
        Diff::new(entry!(0x00cf_2280, sdk::support_90_masks_the_first_vector_and_copies_the_second::masks_the_first_vector_and_copies_the_second(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x010c_4000, 0x1000);
        for (i, word) in [0xffff_ffffu32, 0xffff_ffff, 0xffff_ffff, 0]
            .iter()
            .enumerate()
        {
            e.mem.set_u32(MASK_010C4C10 + 4 * i as u32, *word);
        }
        let first = e.mem.alloc(16);
        let second = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_u32(first + 4 * i, 0x1111_1111 * (i + 1));
            e.mem.set_u32(second + 4 * i, 0xa000_0000 + i);
        }
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x44, 0x1234);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(first),
                Ptr::<()>::new(second)].to_vec()
}).run().assert_same();
    }
}

mod support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INIT_PART: u32 = 0x00cf_2280;
    const INIT_SELF: u32 = 0x00cb_2d90;
    #[test]
    fn the_record_takes_the_vector_the_unit_float_and_a_zero_vector() {
        Diff::new(entry!(0x00cf_2410, sdk::support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(Ptr, Ptr, Ptr))).goes_by_address(&[0x00cf_2280,0x00cb_2d90]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls: RecordedCalls = Rc::new(RefCell::new(Vec::new()));
        for address in [INIT_PART, INIT_SELF] {
            let sink = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0xb0);
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_f32(first + 4 * i, 1.5 + i as f32);
            e.mem.set_u32(this + 0x90 + 4 * i, 0xffff_ffff);
        }
args![this, first, second].to_vec()
}).run().assert_same();
    }
}

mod hkpaabbphantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;
    const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00d0_7cf0;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const FIRE_COLLIDABLE_ADDED: u32 = 0x00ca_94c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUICK_SORT_RECURSIVE: u32 = 0x00cf_2ed0;
    const BASE_DEALLOCATE_INTERNAL_ARRAYS: u32 = 0x00d0_7e20;
    fn phantom_with(e: &mut Engine, collidables: &[u32]) -> (u32, u32, u32) {
        let phantom = e.mem.alloc(0xe0);
        let world = e.mem.alloc(0x100);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(world + 0x7c, filter);
        e.mem.set_u32(phantom + 8, world);
        let data = e.mem.alloc(4 * collidables.len() as u32 + 4);
        for (i, collidable) in collidables.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *collidable);
        }
        e.mem.set_u32(phantom + 0xd0, data);
        e.mem.set_u32(phantom + 0xd4, collidables.len() as u32);
        e.mem.set_u32(phantom + 0xd8, collidables.len() as u32);
        (phantom, world, filter)
    }
    const SHAPE_RAY_DOUBLE: u32 = 0x0900_0032;
    fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }
    fn ray_input(e: &mut Engine, flag: u8) -> u32 {
        let input = e.mem.alloc(0x30);
        for (i, v) in [2.0f32, 3.0, 4.0, 0.0, 3.0, 4.0, 5.0, 0.0]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(input + 4 * i as u32, *v);
        }
        e.mem.set_u8(input + 0x20, flag);
        e.mem.set_u32(input + 0x24, 0xabcd);
        input
    }
    fn transform(e: &mut Engine) -> u32 {
        let t = e.mem.alloc(0x40);
        let values: [[f32; 4]; 4] = [
            [1.0, 2.0, 3.0, 0.0],
            [4.0, 5.0, 6.0, 0.0],
            [7.0, 8.0, 9.0, 10.0],
            [1.0, 1.0, 1.0, 0.0],
        ];
        for (column, lanes) in values.iter().enumerate() {
            for (lane, value) in lanes.iter().enumerate() {
                e.mem
                    .set_f32(t + 16 * column as u32 + 4 * lane as u32, *value);
            }
        }
        t
    }
    fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }
    const DISPATCH_FIRST: u32 = 0x0900_0041;
    const DISPATCH_SECOND: u32 = 0x0900_0042;
    const FILTER_DOUBLE: u32 = 0x0900_0033;
    const STATISTICS_DOUBLE: u32 = 0x0900_0034;
    fn install(e: &mut Engine, base: u32) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let base_log = Rc::clone(&log);
        e.register_double(base, move |_, a| {
            base_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    const FREE_SIZED_SLOT_DOUBLE: u32 = 0x0900_0023;
    #[test]
    fn hkp_aabb_phantom_calc_aabb() {
        Diff::new(entry!(
            0x00cf_2470,
            sdk::hkpaabbphantom::hkp_aabb_phantom_calc_aabb(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let phantom = e.mem.alloc(0xe0);
            let out = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem.set_u32(phantom + 0xb0 + 4 * i, 0x100 + i);
            }
            args![phantom, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_set_aabb() {
        Diff::new(entry!(
            0x00cf_24a0,
            sdk::hkpaabbphantom::hkp_aabb_phantom_set_aabb(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(UPDATE_BROAD_PHASE, |_, _| Ret::default());
            let phantom = e.mem.alloc(0xe0);
            let aabb = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem.set_u32(aabb + 4 * i, 0x200 + i);
            }
            args![phantom, aabb].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_is_overlapping_collidable_added() {
        Diff::new(entry!(0x00cf_24d0, sdk::hkpaabbphantom::hkp_aabb_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let (phantom, _, _) = phantom_with(e, &[0x11, 0x22, 0x33]);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 9);
args![phantom, out, 0x33u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_cast_ray() {
        Diff::new(entry!(
            0x00cf_26b0,
            sdk::hkpaabbphantom::hkp_aabb_phantom_cast_ray(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = monitor_stream(e);
            e.register_double(SET_ROTATED_DIR, |_, _| Ret::default());
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);

            let count = Rc::new(RefCell::new(0u32));
            e.register_double(SHAPE_RAY_DOUBLE, move |e, a| {
                let local: Vec<u32> = (0..10).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                log.borrow_mut().push([vec![a[0], a[3]], local].concat());
                let mut n = count.borrow_mut();
                *n += 1;
                if *n == 2 {
                    e.mem.set_u8(a[1], 1);
                } else if *n == 1 {
                    e.mem.set_u8(a[1], 0);
                }
                Ret::default()
            });
            let shape_vtable = vtable(e, &[(0x20, SHAPE_RAY_DOUBLE)]);
            let shape = object(e, 0x10, shape_vtable);
            let t = transform(e);
            let mut collidables = Vec::new();
            for _ in 0..3 {
                let c = e.mem.alloc(0x20);
                e.mem.set_u32(c, shape);
                e.mem.set_u32(c + 8, t);
                collidables.push(c);
            }
            let (phantom, _, _filter) = phantom_with(e, &collidables);
            let input = ray_input(e, 1);
            let output = e.mem.alloc(0x60);
            args![phantom, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_linear_cast() {
        Diff::new(entry!(
            0x00cf_2880,
            sdk::hkpaabbphantom::hkp_aabb_phantom_linear_cast(Ptr, u32, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = monitor_stream(e);

            let world_input = e.mem.alloc(0x80);
            for i in 0..0x20u32 {
                e.mem.set_u32(world_input + 4 * i, 0x5000 + i);
            }
            let dispatcher = e.mem.alloc(0x1000);
            let filter = e.mem.alloc(0x40);
            let disabled = e.mem.alloc(0x20);
            let filter_vtable = vtable(e, &[(4, FILTER_DOUBLE)]);
            e.mem.set_u32(filter + 8, filter_vtable);
            e.register_double(FILTER_DOUBLE, move |e, a| {
                e.mem.set_u8(a[1], u8::from(a[3] != disabled));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });

            let casting_shape = e.mem.alloc(0x20);
            e.mem.set_u32(casting_shape + 0xc, 1);
            let shape_two = e.mem.alloc(0x20);
            e.mem.set_u32(shape_two + 0xc, 2);
            let shape_three = e.mem.alloc(0x20);
            e.mem.set_u32(shape_three + 0xc, 3);
            let t = transform(e);
            let cast_collidable = e.mem.alloc(0x20);
            e.mem.set_u32(cast_collidable, casting_shape);
            e.mem.set_u32(cast_collidable + 8, t);
            let shapeless = e.mem.alloc(0x20);
            let first = e.mem.alloc(0x20);
            e.mem.set_u32(first, shape_two);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second, shape_three);
            let (phantom, world, _) =
                phantom_with(e, &[shapeless, cast_collidable, first, disabled, second]);
            e.mem.set_u32(disabled, shape_two);
            e.mem.set_u32(world + 0x78, world_input);
            e.mem.set_u32(world + 0x7c, filter);
            e.mem.set_u32(world + 0x80, dispatcher);

            e.mem.set_u8(dispatcher + (1 + 0xd) * 0x20 + 2, 1);
            e.mem.set_u8(dispatcher + (1 + 0xd) * 0x20 + 3, 2);
            e.mem.set_u32(dispatcher + 0x9ac + 0x14, DISPATCH_FIRST);
            e.mem.set_u32(dispatcher + 0x9ac + 0x28, DISPATCH_SECOND);
            let inputs: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            for double in [DISPATCH_FIRST, DISPATCH_SECOND] {
                let log = Rc::clone(&inputs);
                e.register_double(double, move |e, a| {
                    let input: Vec<u32> = (0..0x1c).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    log.borrow_mut().push([a.to_vec(), input].concat());
                    Ret::default()
                });
            }
            let cast_input = e.mem.alloc(0x20);
            for (i, v) in [5.0f32, 6.0, 7.0, 8.0, 2.5, 9.5].iter().enumerate() {
                e.mem.set_f32(cast_input + 4 * i as u32, *v);
            }
            args![phantom, cast_collidable, cast_input, 0x111u32, 0x222u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_remove_overlapping_collidable() {
        Diff::new(entry!(
            0x00cf_2a60,
            sdk::hkpaabbphantom::hkp_aabb_phantom_remove_overlapping_collidable(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(FIRE_COLLIDABLE_REMOVED, |_, _| Ret::default());
            let (phantom, _, _) = phantom_with(e, &[0x11, 0x22, 0x33]);
            args![phantom, 0x11u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_calc_content_statistics() {
        Diff::new(entry!(
            0x00cf_2ae0,
            sdk::hkpaabbphantom::hkp_aabb_phantom_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00d0_7cf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(GET_ALLOCATED_SIZE, |_, _| Ret {
                eax: 0x40,
                ..Ret::default()
            });
            e.register_double(BASE_CALC_CONTENT_STATISTICS, |_, _| Ret::default());
            e.register_double(STATISTICS_DOUBLE, |_, _| Ret::default());
            let collector_vtable = vtable(e, &[(0x14, STATISTICS_DOUBLE)]);
            let collector = object(e, 0x20, collector_vtable);
            let (phantom, _, _) = phantom_with(e, &[1, 2, 3]);
            e.mem.set_u32(phantom + 0xd8, 0x4000_0008);
            let _data = e.mem.u32(phantom + 0xd0);
            args![phantom, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_add_overlapping_collidable() {
        Diff::new(entry!(
            0x00cf_2b50,
            sdk::hkpaabbphantom::hkp_aabb_phantom_add_overlapping_collidable(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install(e, 0x00cf_2bf0);
            e.register_double(FIRE_COLLIDABLE_ADDED, |_, a| Ret {
                eax: u32::from(a[1] == 0xdead),
                ..Ret::default()
            });
            e.register_double(ARRAY_RESERVE_MORE, |e, a| {
                let data = e.mem.alloc(16);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            let phantom = e.mem.alloc(0xe0);
            e.mem.set_u32(phantom + 0xd8, 0x8000_0000);
            args![phantom, 0x11u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_ensure_deterministic_order() {
        Diff::new(entry!(
            0x00cf_2bb0,
            sdk::hkpaabbphantom::hkp_aabb_phantom_ensure_deterministic_order(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(QUICK_SORT_RECURSIVE, |_, _| Ret::default());
            let (phantom, _, _) = phantom_with(e, &[1, 2, 3]);
            let _data = e.mem.u32(phantom + 0xd0);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_deallocate_internal_arrays() {
        Diff::new(entry!(0x00cf_2c50, sdk::hkpaabbphantom::hkp_aabb_phantom_deallocate_internal_arrays(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        e.register_double(BASE_DEALLOCATE_INTERNAL_ARRAYS, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        e.register_double(FREE_SIZED_SLOT_DOUBLE, |_, _| Ret::default());
        let allocator_vtable = vtable(e, &[(0x10, FREE_SIZED_SLOT_DOUBLE)]);
        let router = e.mem.alloc(0x20);
        let allocator = object(e, 0x10, allocator_vtable);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let (phantom, _, _) = phantom_with(e, &[1, 2]);
        let _data = e.mem.u32(phantom + 0xd0);
args![phantom].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintinstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REMOVE_CONSTRAINT_IMMEDIATELY: u32 = 0x00cb_3dd0;
    const PIVOT_A: u32 = 0x00d8_4ca0;
    const PIVOT_B: u32 = 0x00d8_4d30;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const ADD_MODIFIER: u32 = 0x00d2_7960;
    const FIND_MODIFIER: u32 = 0x00d2_77c0;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn entity_removed_callback() {
        Diff::new(entry!(
            0x00cf_3090,
            sdk::hkpconstraintinstance::entity_removed_callback(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = log_calls(e, &[REMOVE_CONSTRAINT_IMMEDIATELY]);
            let this = e.mem.alloc(0x40);
            let entity = e.mem.alloc(0x20);
            e.mem.set_u32(entity + 8, 0x7777);
            args![this, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn transform_pivots() {
        Diff::new(entry!(
            0x00cf_3c90,
            sdk::hkpconstraintinstance::transform_pivots(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d8_4ca0, 0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let first_vector = e.mem.alloc(0x10);
            let second_vector = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(first_vector + 4 * word, 1 + word);
                e.mem.set_u32(second_vector + 4 * word, 5 + word);
            }
            e.register_double(PIVOT_A, move |_, _| Ret {
                eax: first_vector,
                ..Ret::default()
            });
            e.register_double(PIVOT_B, move |_, _| Ret {
                eax: second_vector,
                ..Ret::default()
            });
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(SET_TRANSFORMED_POS, move |e, a| {
                sink.borrow_mut()
                    .push((a[0], a[1], e.mem.u32(a[2]), e.mem.u32(a[2] + 0xc)));
                Ret::default()
            });
            let first_entity = e.mem.alloc(0x40);
            let second_entity = e.mem.alloc(0x40);
            e.mem.set_u32(first_entity + 0x18, 0x1111);
            e.mem.set_u32(second_entity + 0x18, 0x2222);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, 0x4000);
            e.mem.set_u32(this + 0x14, first_entity);
            e.mem.set_u32(this + 0x18, second_entity);
            args![this, 0xa000u32, 0xb000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_modifier_vectors() {
        Diff::new(entry!(
            0x00cf_3d00,
            sdk::hkpconstraintinstance::set_modifier_vectors(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d2_77c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = log_calls(e, &[ADD_MODIFIER]);
            let record = e.mem.alloc(0x60);
            let sink = Rc::clone(&log);
            e.register_double(FIND_MODIFIER, move |_, a| {
                sink.borrow_mut().push((FIND_MODIFIER, a.to_vec()));
                Ret {
                    eax: record,
                    ..Ret::default()
                }
            });
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            for word in 0..4 {
                e.mem.set_u32(first + 4 * word, 0x10 + word);
                e.mem.set_u32(second + 4 * word, 0x20 + word);
            }
            let this = e.mem.alloc(0x20);
            args![this, first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_empty_instance() {
        Diff::new(entry!(0x00cf_3f40, sdk::hkpconstraintinstance::construct_empty_instance(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = log_calls(e, &[STRING_PTR_CONSTRUCT]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x99);
        e.mem.set_u32(this + 0x14, 0x98);
args![this, 4u32].to_vec()
}).run().assert_same();
    }
}

mod support_21_stores_the_constants_the_flags_and_the_vtable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const VALUE_AT_0C: u32 = 0x010c_b790;
    const VALUE_AT_10: u32 = 0x0108_cb00;
    const VALUE_AT_14: u32 = 0x0103_0ff0;
    #[test]
    fn stores_the_constants_the_flags_and_the_vtable() {
        Diff::new(entry!(0x00cf_43b0, sdk::support_21_stores_the_constants_the_flags_and_the_vtable::stores_the_constants_the_flags_and_the_vtable(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for (address, bits) in [
            (VALUE_AT_0C, 0x4000_0000u32),
            (VALUE_AT_10, 0x7f80_0001),
            (VALUE_AT_14, 0x3e80_0000),
        ] {
            e.map(address, 4);
            e.mem.set_u32(address, bits);
        }
        let this = e.mem.alloc(0x30);
        e.mem.set_u8(this + 0x1c, 7);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintchaininstance {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    fn install(e: &mut Engine, addresses: &[u32]) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for &address in addresses {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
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
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        for slot in [FREE_SLOT, BUFFER_FREE_SLOT] {
            let sink = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                sink.borrow_mut().push((slot, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0001;
    const BUFFER_FREE_SLOT: u32 = 0x0900_0003;
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const FREE_SLOT: u32 = 0x0900_0002;
    fn make_world(
        e: &mut Engine,
        counter: u32,
        locked: u8,
        pending_a: u32,
        mode: u32,
        pending_b: u32,
    ) -> u32 {
        let world = e.mem.alloc(0xb0);
        e.mem.set_u32(world + 0x94, counter);
        e.mem.set_u8(world + 0x9c, locked);
        e.mem.set_u32(world + 0x8c, pending_a);
        e.mem.set_u32(world + 0xa4, mode);
        e.mem.set_u32(world + 0x90, pending_b);
        world
    }
    fn make_chain(e: &mut Engine, size: u32, capacity_flags: u32) -> u32 {
        let chain = e.mem.alloc(0x50);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(chain + 0x38, data);
        e.mem.set_u32(chain + 0x3c, size);
        e.mem.set_u32(chain + 0x40, capacity_flags);
        chain
    }
    #[test]
    fn hkp_constraint_chain_instance_action_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cf_4eb0, sdk::hkpconstraintchaininstance::hkp_constraint_chain_instance_action_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e, &[]);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(0x00cb_0c00, move |e, a| {
            sink.borrow_mut().push((a[0], e.mem.u32(a[0] - 0x14)));
            Ret::default()
        });
        let action = e.mem.alloc(0x20);
        e.mem.set_u16(action + 4, 0x1c);
args![action, 0xfeu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_constraint_chain_instance_entity_removed_callback() {
        Diff::new(entry!(
            0x00dd_0460,
            sdk::hkpconstraintchaininstance::hkp_constraint_chain_instance_entity_removed_callback(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c9_7510])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen = Rc::new(RefCell::new(0));
            let sink = Rc::clone(&seen);
            install(e, &[0x00c9_7510, 0x00c9_1120, 0x00c9_1140]);
            e.register_double(0x00cb_3da0, move |e, a| {
                *sink.borrow_mut() = e.mem.u32(a[0] + 0x94);
                Ret::default()
            });
            let instance = e.mem.alloc(0x50);
            let entity = e.mem.alloc(0x10);
            let world = make_world(e, 6, 1, 0, 0, 0);
            e.mem.set_u32(entity + 8, world);
            args![instance, entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short() {
        Diff::new(entry!(0x00dd_04d0, sdk::hkpconstraintchaininstance::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e, &[ADD_REFERENCE, 0x00c9_0940]);
        let chain = make_chain(e, 0, 0x8000_0004);
        let first = e.mem.alloc(8);
        let _second = e.mem.alloc(8);
args![chain, first].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_makes_the_action() {
        Diff::new(entry!(0x00dd_0530, sdk::hkpconstraintchaininstance::the_constructor_makes_the_action(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00cf_3f40,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = install(e, &[0x00cf_3f40, ADD_REFERENCE, 0x00cb_0a60]);
        let chain = e.mem.alloc(0x50);
        e.mem.set_u32(chain + 0x14, 0x77);
        let data = e.mem.alloc(8);
args![chain, data].to_vec()
}).run().assert_same();
    }
}

mod support_90_copying_the_words_recounts_the_clear_bits {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const COUNT_SET_BITS: u32 = 0x00d8_6680;
    #[test]
    fn copying_the_words_recounts_the_clear_bits() {
        Diff::new(entry!(0x00cf_4f70, sdk::support_90_copying_the_words_recounts_the_clear_bits::copying_the_words_recounts_the_clear_bits(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register_double(COUNT_SET_BITS, |e, a| {
            let set: u32 = (0..a[1])
                .map(|i| e.mem.u32(a[0] + 4 * i).count_ones())
                .sum();
            Ret {
                eax: set,
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 0x1c, 40);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, 0xff);
        e.mem.set_u32(data + 4, 0x0f);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 2);
args![this, array].to_vec()
}).run().assert_same();
    }
}

mod support_90_block_copy_places_four_vectors_and_a_float {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUATERNION_SET: u32 = 0x00cb_26e0;
    fn source(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x50);
        for i in 0..20 {
            e.mem.set_u32(at + 4 * i, 0x100 + i);
        }
        at
    }
    #[test]
    fn block_copy_places_four_vectors_and_a_float() {
        Diff::new(entry!(0x00cf_5f80, sdk::support_90_block_copy_places_four_vectors_and_a_float::block_copy_places_four_vectors_and_a_float(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let from = source(e);
        e.mem.set_u32(from + 4, 0x7f80_0001);
        let this = e.mem.alloc(0xa0);
        e.mem.write(this, &[0xaa; 0xa0]);
args![this, from].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vector_copy_and_quaternion_set() {
        Diff::new(entry!(0x00cf_5fc0, sdk::support_90_block_copy_places_four_vectors_and_a_float::vector_copy_and_quaternion_set(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(QUATERNION_SET, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let from = source(e);
        let this = e.mem.alloc(0x40);
args![this, from].to_vec()
}).run().assert_same();
    }
}

mod hkpsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SLOT_DOUBLES: u32 = 0x0900_1000;
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    fn simulation(e: &mut Engine, world: u32) -> u32 {
        let table = 0x0900_0f00;
        let slots: Vec<u32> = (0..16).map(|slot| SLOT_DOUBLES + 4 * slot).collect();
        e.put_vtable(table, &slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 0xc, world);
        this
    }
    const CLEAR_COLLISION_STATE: u32 = 0x00d1_a300;
    const COLLIDE_ROUTINE: u32 = 0x00cf_9480;
    #[test]
    fn hkp_simulation_step_delta_time() {
        Diff::new(entry!(0x00cf_8730, sdk::hkpsimulation::hkp_simulation_step_delta_time(Ptr, f32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let world = e.mem.alloc(0x400);
        let this = simulation(e, world);
        for slot in [0x10, 0x14, 0x18] {
            noop(e, SLOT_DOUBLES + slot);
        }
args![this, 0.25f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simulation_reset_collision_information_for_entities() {
        Diff::new(entry!(
            0x00cf_a430,
            sdk::hkpsimulation::hkp_simulation_reset_collision_information_for_entities(
                Ptr, u32, i32, u32, u8
            )
        ))
        .goes_by_address(&[0x00d1_a300])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x100);
            e.mem.set_u32(world + 0x78, 0x300);
            noop(e, COLLIDE_ROUTINE);
            noop(e, CLEAR_COLLISION_STATE);
            let entities = 0x100u32;
            args![0x40u32, entities, 2i32, world, 6u8].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_copies_the_listed_fields_and_nothing_else {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn copies_the_listed_fields_and_nothing_else() {
        Diff::new(entry!(0x00cf_a7d0, sdk::support_91_copies_the_listed_fields_and_nothing_else::copies_the_listed_fields_and_nothing_else(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x74);
        let target = e.mem.alloc(0x74);
        for offset in (0..0x74).step_by(4) {
            e.mem.set_u32(source + offset, 0x1000_0000 + offset);
            e.mem.set_u32(target + offset, 0xdddd_dddd);
        }
args![Ptr::<()>::new(target), Ptr::<()>::new(source)].to_vec()
}).run().assert_same();
    }
}

mod hkpworldlinearcaster {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DISPATCH: u32 = 0x0a00_1000;
    fn caster(e: &mut Engine, accepts: bool) -> (u32, u32, u32, u32) {
        let this = e.mem.alloc(0x40);
        let handle = e.mem.alloc(0x40);
        let collidable = handle + 0x10;
        e.mem.set_i8(handle + 5, 0x10);
        let shape = e.mem.alloc(0x20);
        e.mem.set_u32(shape + 0xc, 3);
        e.mem.set_u32(collidable, shape);
        let filter = e.mem.alloc(0x10);
        let filter_table = e.mem.alloc(0x10);
        e.mem.set_u32(filter, filter_table);
        e.mem.set_u32(filter_table + 4, FILTER_SLOT);
        let answer = e.mem.alloc(4);
        e.mem.set_u8(answer, accepts as u8);
        e.register_double(FILTER_SLOT, move |e, a| {
            assert_eq!(e.mem.u32(a[1]), a[3] - 0x10);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let output = e.mem.alloc(0x10);
        e.mem.set_f32(output + 4, 1.5);
        let table = e.mem.alloc(0xa00);
        e.mem.set_u8(table + 15 * 32 + 3, 2);
        e.mem.set_u32(table + 2 * 0x14 + 0x9ac, DISPATCH);
        e.mem.set_u32(this + 8, filter);
        e.mem.set_u32(this + 0xc, output);
        e.mem.set_u32(this + 0x10, 0x4242);
        e.mem.set_u32(this + 0x14, 0x7777);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x20, table);
        (this, handle, collidable, output)
    }
    const FILTER_SLOT: u32 = 0x0a00_0004;
    #[test]
    fn hkp_world_linear_caster_add_broad_phase_handle() {
        Diff::new(entry!(0x00cf_ae50, sdk::hkpworldlinearcaster::hkp_world_linear_caster_add_broad_phase_handle(Ptr, u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, handle, _collidable, _output) = caster(e, true);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(DISPATCH, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
args![this, handle, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_91_no_object_gives_zero {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn no_object_gives_zero() {
        Diff::new(entry!(
            0x00d0_1b40,
            sdk::support_91_no_object_gives_zero::no_object_gives_zero(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let holder = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            e.mem.set_u8(out, 0xee);
            args![holder, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmultithreadedsimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn set_multithread_config() {
        Diff::new(entry!(
            0x00d0_21f0,
            sdk::hkpmultithreadedsimulation::set_multithread_config(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let sim = e.mem.alloc(0x100);
            let config = e.mem.alloc(4);
            e.mem.set_u32(config, 0x1234_5678);
            args![sim, config, 0xdeadu32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkwin32semaphore {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOSE_HANDLE: u32 = 0x00fd_f07c;
    const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
    const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
    const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
    fn imports(e: &mut Engine) -> RecordedCalls {
        let log = Rc::new(RefCell::new(Vec::new()));
        for slot in [
            CREATE_SEMAPHORE_A,
            CLOSE_HANDLE,
            WAIT_FOR_SINGLE_OBJECT,
            RELEASE_SEMAPHORE,
        ] {
            let log = log.clone();
            e.register_double(slot, move |_, a| {
                log.borrow_mut().push((slot, a.to_vec()));
                Ret {
                    eax: 0x1234,
                    ..Ret::default()
                }
            });
        }
        log
    }
    #[test]
    fn hk_semaphore_hk_semaphore() {
        Diff::new(entry!(0x00d0_4350, sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(Ptr, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = imports(e);
        let this = e.mem.alloc(8);
args![this, 2u32, 5u32].to_vec()
}).run().assert_same();
    }
}

mod support_91_passes_the_semaphore_and_count_on {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_4390;
    #[test]
    fn passes_the_semaphore_and_count_on() {
        Diff::new(entry!(0x00d0_43c0, sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(SEMAPHORE_RELEASE, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
args![0x1234u32, 3u32].to_vec()
}).run().assert_same();
    }
}

mod hkpphysicssystem {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ACTIONS: u32 = 0x20;
    const BODIES: u32 = 0x08;
    const CONSTRAINTS: u32 = 0x14;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const PHANTOMS: u32 = 0x2c;
    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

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

    #[test]
    fn assignment_copies_the_arrays_the_name_and_the_trailing_fields() {
        Diff::new(entry!(
            0x00d0_6290,
            sdk::hkpphysicssystem::assignment_copies_the_arrays_the_name_and_the_trailing_fields(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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
            let other = e.mem.alloc(0x44);

            fill_array(e, system + BODIES, &[], 8);
            let _kept = e.mem.u32(system + BODIES);
            fill_array(e, other + BODIES, &[1, 2], 2);
            fill_array(e, other + PHANTOMS, &[3, 4, 5], 3);
            fill_array(e, other + CONSTRAINTS, &[6], 1);
            fill_array(e, other + ACTIONS, &[7, 8], 2);
            e.mem.set_u32(system + PHANTOMS + 8, DONT_DEALLOCATE);
            e.mem.set_u32(system + CONSTRAINTS + 8, DONT_DEALLOCATE);
            fill_array(e, system + ACTIONS, &[9], 1);
            let _old_actions = e.mem.u32(system + ACTIONS);
            e.mem.set_u32(other + 0x3c, 0x1234_5678);
            e.mem.set_u8(other + 0x40, 7);
            e.register(STRING_PTR_ASSIGN, |_, _| Ret::default());
            args![system, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstatisticscollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hk_statistics_collector_get_referenced_object_size() {
        Diff::new(entry!(0x00d0_6d90, sdk::hkstatisticscollector::hk_statistics_collector_get_referenced_object_size(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);

        let sized = e.mem.alloc(0x10);
        e.mem.set_u16(sized + 4, 0x8040);
args![this, sized].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_statistics_collector_constructor() {
        Diff::new(entry!(0x00d0_6f50, sdk::hkstatisticscollector::hk_statistics_collector_constructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
        e.mem.set_u8(this + 0x10, 9);
args![this, 0xf1deu32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimulationisland {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_CONSTRAINT_TO_CRITICAL_LOCKED_ISLAND: u32 = 0x00cb_3c80;
    const REMOVE_CONSTRAINT_FROM_CRITICAL_LOCKED_ISLAND: u32 = 0x00cb_3da0;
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
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn entity_with_records(e: &mut Engine, objects: &[(u8, u16, i8)]) -> u32 {
        let entity = e.mem.alloc(0x100);
        let records = e.mem.alloc(8 * objects.len().max(1) as u32);
        for (i, (kind, id, adjust)) in objects.iter().enumerate() {
            let block = e.mem.alloc(0x400);
            let record = block + 0x100;
            e.mem.set_u8(record + 0x10, *adjust as u8);
            let target = record.wrapping_add(*adjust as u32);
            e.mem.set_u8(target + 0xe8, *kind);
            e.mem.set_u16(target + 0xa8, *id);
            e.mem.set_u32(records + 8 * i as u32 + 4, record);
        }
        e.mem.set_u32(entity + 0x60, records);
        e.mem.set_u32(entity + 0x64, objects.len() as u32);
        entity
    }
    fn island(e: &mut Engine, entities: &[u32], slots: &[u32]) -> u32 {
        let this = e.mem.alloc(0x60);
        let entity_data = e.mem.alloc(4 * entities.len().max(1) as u32);
        for (i, entity) in entities.iter().enumerate() {
            e.mem.set_u32(entity_data + 4 * i as u32, *entity);
        }
        e.mem.set_u32(this + 0x48, entity_data);
        e.mem.set_u32(this + 0x4c, entities.len() as u32);
        let slot_data = e.mem.alloc(4 * slots.len().max(1) as u32);
        for (i, slot) in slots.iter().enumerate() {
            e.mem.set_u32(slot_data + 4 * i as u32, *slot);
        }
        e.mem.set_u32(this + 0x38, slot_data);
        e.mem.set_u32(this + 0x3c, slots.len() as u32);

        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        this
    }
    fn stop_context(e: &mut Engine, trigger: u32) -> (u32, PairLog) {
        let context = e.mem.alloc(8);
        let first = e.mem.alloc(4);
        let second = e.mem.alloc(4);
        e.mem.set_u32(context, first);
        e.mem.set_u32(first, second);
        e.mem.set_u32(second, 1);
        let log: PairLog = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(0x00d2_8030, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            if sink.borrow().len() as u32 == trigger {
                e.mem.set_u32(second, 0);
            }
            Ret::default()
        });
        (context, log)
    }
    type PairLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkp_simulation_island_add_constraint_to_critical_locked_island() {
        Diff::new(entry!(0x00d0_70c0, sdk::hkpsimulationisland::hkp_simulation_island_add_constraint_to_critical_locked_island(Ptr, Ptr))).goes_by_address(&[0x00cb_3c80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        log_calls(e, ADD_CONSTRAINT_TO_CRITICAL_LOCKED_ISLAND, &log);
        log_calls(e, REMOVE_CONSTRAINT_FROM_CRITICAL_LOCKED_ISLAND, &log);
        let constraint = e.mem.alloc(0x40);
        let owner = e.mem.alloc(0x10);
        e.mem.set_u32(constraint + 0x14, owner);
        e.mem.set_u32(owner + 8, 0x7700);
args![0x1234u32, constraint].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pairs_entity_indexes_with_ids_in_the_first_pass() {
        Diff::new(entry!(0x00d0_74c0, sdk::hkpsimulationisland::pairs_entity_indexes_with_ids_in_the_first_pass(u32, u32) -> bool)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let entity_zero = entity_with_records(e, &[(1, 11, 0x20), (5, 12, 0)]);
        let entity_one = entity_with_records(e, &[(2, 21, -0x20)]);
        let this = island(e, &[entity_zero, entity_one], &[]);
        let (context, _log) = stop_context(e, 0);
args![this, context].to_vec()
}).run().assert_same();
    }
}

mod hkpphantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const WORLD_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00cd_2b00;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn make_list(e: &mut Engine, phantom: u32, offset: u32, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len().max(1) as u32 + 8);
        for (index, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 + 4 * index as u32, *entry);
        }

        e.mem.set_u32(phantom + offset, data + 4);
        e.mem.set_i32(phantom + offset + 4, entries.len() as i32);
        e.mem.set_u32(phantom + offset + 8, entries.len() as u32);
        data
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn statistics_collector(e: &mut Engine, log: &CallLog, borrowed_too: bool) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x14, LISTENER_SLOT + 0x300);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, vtable);
        e.mem.set_u8(collector + 0x10, u8::from(borrowed_too));
        record(e, log, LISTENER_SLOT + 0x300, 0);
        record(e, log, WORLD_OBJECT_CALC_CONTENT_STATISTICS, 0);
        record(e, log, GET_ALLOCATED_SIZE, 0x99);
        collector
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const LISTENER_SLOT: u32 = 0x0900_0010;
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    fn heap_router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        record(e, log, ALLOCATOR_FREE_SLOT, 0);
        allocator
    }
    const ALLOCATOR_FREE_SLOT: u32 = 0x0900_0011;
    #[test]
    fn remove_listener_shifts_the_rest_down() {
        Diff::new(entry!(
            0x00d0_7c10,
            sdk::hkpphantom::remove_listener_shifts_the_rest_down(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[7, 8, 9]);
            args![phantom, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_remove_phantom_overlap_listener() {
        Diff::new(entry!(
            0x00d0_7c80,
            sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x8c, &[7, 8, 9]);
            args![phantom, 8u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_calc_content_statistics() {
        Diff::new(entry!(
            0x00d0_7cf0,
            sdk::hkpphantom::hkp_phantom_calc_content_statistics(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00cd_2b00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let collector = statistics_collector(e, &log, false);
            let phantom = e.mem.alloc(0xa4);
            let _overlap_block = make_list(e, phantom, 0x8c, &[3, 4]);
            e.mem.set_u32(phantom + 0x94, 6);
            let _phantom_block = make_list(e, phantom, 0x98, &[5]);
            args![phantom, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_listener_grows_a_full_array_first() {
        Diff::new(entry!(
            0x00d0_7da0,
            sdk::hkpphantom::add_listener_grows_a_full_array_first(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let allocator = e.mem.alloc(0x10);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x98, &[4, 5]);

            let grow_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                grow_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let room = e.mem.alloc(32);
                for index in 0..2 {
                    let old = e.mem.u32(e.mem.u32(a[1]) + 4 * index);
                    e.mem.set_u32(room + 4 * index, old);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![phantom, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_add_phantom_overlap_listener() {
        Diff::new(entry!(
            0x00d0_7de0,
            sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = heap_router(e, &log);
            let phantom = e.mem.alloc(0xa4);
            make_list(e, phantom, 0x8c, &[4, 5]);
            let grow_log = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                grow_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let room = e.mem.alloc(32);
                for index in 0..2 {
                    let old = e.mem.u32(e.mem.u32(a[1]) + 4 * index);
                    e.mem.set_u32(room + 4 * index, old);
                }
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, 8);
                Ret::default()
            });
            args![phantom, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_phantom_deallocate_internal_arrays() {
        Diff::new(entry!(
            0x00d0_7e20,
            sdk::hkpphantom::hkp_phantom_deallocate_internal_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let _allocator = heap_router(e, &log);
            let phantom = e.mem.alloc(0xa4);
            let _overlap_block = make_list(e, phantom, 0x8c, &[]);
            e.mem.set_u32(phantom + 0x94, 4);
            make_list(e, phantom, 0x98, &[1, 2]);
            args![phantom].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpaabbtreeworldmanager {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_TREE_QUERY: u32 = 0x00d9_a2a0;
    const KD_TREE_QUERY: u32 = 0x00d9_84b0;
    const QUERY_MARGIN: u32 = 0x0104_da4c;
    const SIGNALLING_NAN: u32 = 0x7fa0_0000;
    type Words = Rc<RefCell<Vec<u32>>>;
    fn manager(e: &mut Engine) -> u32 {
        e.mem.alloc(0x80)
    }
    #[test]
    fn queries_both_trees_with_stack_objects() {
        Diff::new(entry!(
            0x00d0_8740,
            sdk::hkpaabbtreeworldmanager::queries_both_trees_with_stack_objects(
                Ptr, u32, u32, u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_u32(QUERY_MARGIN, SIGNALLING_NAN);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            for (address, tag) in [(KD_TREE_QUERY, 1), (AABB_TREE_QUERY, 2)] {
                let seen = Rc::clone(&seen);
                e.register_double(address, move |e, a| {
                    let q = a[0];
                    seen.borrow_mut().extend([
                        tag,
                        e.mem.u32(q),
                        e.mem.u32(q + 4),
                        e.mem.u32(q + 0x24),
                    ]);
                    seen.borrow_mut().push(e.mem.u32(q + 0x80));
                    Ret::default()
                });
            }
            let mgr = manager(e);
            e.mem.set_u32(mgr + 0x10, 0x7000);
            e.mem.set_u32(mgr + 0xc, 0x8000);
            e.mem.set_u8(mgr + 0x24, 1);
            let _words: Vec<u32> = (1..=7).collect();
            args![mgr, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_91_multiple_inheritance_method_adjusts_its_pointers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const OBJECT_CALL_FIRST: u32 = 0x00c9_1750;
    const OBJECT_CALL_SECOND: u32 = 0x00c9_1a70;
    const PART_CALL: u32 = 0x00d9_e280;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    #[test]
    fn multiple_inheritance_method_adjusts_its_pointers() {
        Diff::new(entry!(0x00d0_ae30, sdk::support_91_multiple_inheritance_method_adjusts_its_pointers::multiple_inheritance_method_adjusts_its_pointers(Ptr, u32))).goes_by_address(&[0x00c9_1750,0x00c9_1a70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = Rc::new(RefCell::new(Vec::new()));
        for (address, name) in [
            (PART_CALL, "part"),
            (OBJECT_CALL_FIRST, "first"),
            (OBJECT_CALL_SECOND, "second"),
            (REMOVE_REFERENCE, "remove"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
args![0x1000u32, 0x77u32].to_vec()
}).run().assert_same();
    }
}

mod hkpcontinuoussimulation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ENTRY_COLLIDABLE_A: u32 = 0x10;
    const ENTRY_COLLIDABLE_B: u32 = 0x14;
    const ENTRY_CONTACT_MANAGER: u32 = 8;
    const ENTRY_QUALITY_INDEX: u32 = 0xc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OUTPUT_TOI_TIME: u32 = 0x3030;
    const PROCESS_AGENT: u32 = 0x00cf_edd0;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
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
    const VCALL_THIS: u32 = 0x7777_0000;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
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
    fn word_array(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, items.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    #[test]
    fn hkp_continuous_simulation_process_agent_nn_entries() {
        Diff::new(entry!(
            0x00d0_c9c0,
            sdk::hkpcontinuoussimulation::hkp_continuous_simulation_process_agent_nn_entries(
                u32, u32, i32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00cf_edd0])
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

            e.set_global(TOI_TIME_NOT_SET, 123.0f32);
            let dispatcher = e.mem.alloc(0x2000);
            let input = e.mem.alloc(0x100);
            e.mem.set_u32(input, dispatcher);

            e.mem.set_u32(dispatcher + 0x1c30 + 0x80, 0xaaaa);
            e.mem.set_u32(dispatcher + 0x1c30 - 0x40, 0xbbbb);
            let seen = Rc::new(RefCell::new(vec![]));
            let contact_seen = seen.clone();
            e.register_double(0x0600_0018, move |_, a| {
                contact_seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let manager_a = virtual_object(e, &[(0x18, 0x0600_0018)]);
            let manager_b = virtual_object(e, &[(0x18, 0x0600_0018)]);
            let entry_a = e.mem.alloc(0x20);
            let entry_b = e.mem.alloc(0x20);
            for (entry, manager, quality) in [(entry_a, manager_a, 2i8), (entry_b, manager_b, -1)] {
                e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
                e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, quality);
                e.mem.set_u32(entry + ENTRY_COLLIDABLE_A, entry + 0x100);
                e.mem.set_u32(entry + ENTRY_COLLIDABLE_B, entry + 0x200);
            }
            let processed = Rc::new(RefCell::new(vec![]));
            let processed_in = processed.clone();
            e.register_double(PROCESS_AGENT, move |e, a| {
                let output = a[2];
                processed_in.borrow_mut().push((
                    a.to_vec(),
                    e.mem.u32(a[1] + 0x60),
                    e.mem.u32(a[1] + 0x14),
                    e.mem.u32(output + 4),
                    e.mem.u32(output + OUTPUT_TOI_TIME),
                    e.mem.u32(output),
                    output,
                ));

                if e.mem.i8(a[0] + ENTRY_QUALITY_INDEX) == -1 {
                    e.mem.set_u32(output, output + 0x20);
                }
                Ret::default()
            });
            let entries = word_array(e, &[entry_a, entry_b], 2);
            let list = e.mem.u32(entries);
            args![VCALL_THIS, list, 2i32, input, 0x9999u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpentityentitybroadphaselistener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const FIND_AGENT: u32 = 0x00cf_dd70;
    const REMOVE_AGENT: u32 = 0x00cc_10b0;
    #[test]
    fn hkp_entity_entity_broad_phase_listener_remove_collision_pair() {
        Diff::new(entry!(0x00d1_0860, sdk::hkpentityentitybroadphaselistener::hkp_entity_entity_broad_phase_listener_remove_collision_pair(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let handle = e.mem.alloc(0x40);
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, handle);
        e.mem.set_u32(pair + 4, handle);
        e.register(FIND_AGENT, |_, _| 0u32.into_ret());
        e.register(REMOVE_AGENT, |_, _| panic!("no agent"));
args![0u32, pair].to_vec()
}).run().assert_same();
    }
}

mod support_92_resets_two_words_of_each_item {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn resets_two_words_of_each_item() {
        Diff::new(entry!(
            0x00d1_a300,
            sdk::support_92_resets_two_words_of_each_item::resets_two_words_of_each_item(Ptr, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let items = e.mem.alloc(0x10);
            let objects: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x50)).collect();
            for (index, object) in objects.iter().enumerate() {
                e.mem.set_u32(items + index as u32 * 4, *object);
                e.mem.set_u32(object + 0x30, 0xffff_ffff);
                e.mem.set_u32(object + 0x40, 0xffff_ffff);
                e.mem.set_u32(object + 0x34, 0x1234);
            }
            args![items, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_is_zero_inside_and_the_squared_distance_outside {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn store_lanes_00d1bad0(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x10);
        store_lanes_00d1bad0(e, at, lanes);
        at
    }
    #[test]
    fn is_zero_inside_and_the_squared_distance_outside() {
        Diff::new(entry!(0x00d1_bad0, sdk::support_92_is_zero_inside_and_the_squared_distance_outside::is_zero_inside_and_the_squared_distance_outside(u32, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let aabb = e.mem.alloc(0x20);
        store_lanes_00d1bad0(e, aabb, [0.0, 1.0, 2.0, 9.0]);
        store_lanes_00d1bad0(e, aabb + 0x10, [4.0, 5.0, 6.0, 9.0]);

        let inside = vector(e, [2.0, 3.0, 4.0, 100.0]);
args![aabb, inside].to_vec()
}).run().assert_same();
    }
}

mod hkpkeyframedrigidmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MOTION_CONSTRUCT: u32 = 0x00c8_6530;
    #[test]
    fn hkp_keyframed_rigid_motion_construct() {
        Diff::new(entry!(0x00d1_dfa0, sdk::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(MOTION_CONSTRUCT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x120);
        e.mem.write(this + 0xc0, &[0xff; 16]);
        e.mem.set_u32(this + 0x118, 0x1234);
        e.mem.set_u16(this + 0x11c, 9);
args![this, 5u32, 6u32].to_vec()
}).run().assert_same();
    }
}

mod hkpfixedrigidmotion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const KEYFRAMED_MOTION_CONSTRUCT: u32 = 0x00d1_dfa0;
    #[test]
    fn hkp_fixed_rigid_motion_construct() {
        Diff::new(entry!(0x00d1_e160, sdk::hkpfixedrigidmotion::hkp_fixed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d1_dfa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(KEYFRAMED_MOTION_CONSTRUCT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
args![this, 5u32, 6u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimpleshapephantom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const PHANTOM_CALC_CONTENT_STATISTICS: u32 = 0x00d0_7cf0;
    const FIRE_COLLIDABLE_ADDED: u32 = 0x00ca_94c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SHAPE_PHANTOM_DEALLOCATE_INTERNAL_ARRAYS: u32 = 0x00c9_e820;
    fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
        let array = e.mem.alloc(4 * items.len() as u32 + 4);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *item);
        }
        array
    }
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        e.put_vtable(
            ALLOCATOR_VTABLE,
            &[0, ALLOCATE_SLOT, 0, CHUNK_SLOT, FREE_SLOT],
        );
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocate_log = Rc::clone(log);
        e.register_double(ALLOCATE_SLOT, move |e, a| {
            allocate_log.borrow_mut().push(vec![4, a[1]]);
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let chunk_log = Rc::clone(log);
        e.register_double(CHUNK_SLOT, move |e, a| {
            let requested = e.mem.u32(a[1]);
            chunk_log.borrow_mut().push(vec![0xc, requested]);
            e.mem.set_u32(a[1], requested + 8);
            Ret {
                eax: e.mem.alloc(requested + 8),
                ..Ret::default()
            }
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_SLOT, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }
    const ALLOCATE_SLOT: u32 = 0x0900_0504;
    const ALLOCATOR_VTABLE: u32 = 0x0900_0500;
    const CHUNK_SLOT: u32 = 0x0900_050c;
    const FREE_SLOT: u32 = 0x0900_0510;
    #[test]
    fn hkp_simple_shape_phantom_is_overlapping_collidable_added() {
        Diff::new(entry!(0x00d1_f230, sdk::hkpsimpleshapephantom::hkp_simple_shape_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x180);
        let array = pointer_array(e, &[0x100, 0x200, 0x300]);
        e.mem.set_u32(this + 0x160, array);
        e.mem.set_u32(this + 0x164, 3);
        let result = e.mem.alloc(0x10);
args![this, result, 0x300u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_remove_overlapping_collidable() {
        Diff::new(entry!(
            0x00d1_f5a0,
            sdk::hkpsimpleshapephantom::hkp_simple_shape_phantom_remove_overlapping_collidable(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            log_calls(e, FIRE_COLLIDABLE_REMOVED, &log, 0);
            let this = e.mem.alloc(0x180);
            let collidables: Vec<u32> = (0..4)
                .map(|_| {
                    let collidable = e.mem.alloc(0x10);
                    e.mem.set_u32(collidable, 0x7000);
                    collidable
                })
                .collect();
            let array = pointer_array(e, &collidables[..3]);
            e.mem.set_u32(this + 0x160, array);
            e.mem.set_u32(this + 0x164, 3);

            let blank = e.mem.alloc(0x10);
            args![this, blank].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_calc_content_statistics() {
        Diff::new(entry!(
            0x00d1_f620,
            sdk::hkpsimpleshapephantom::hkp_simple_shape_phantom_calc_content_statistics(
                Ptr, u32, u32
            )
        ))
        .goes_by_address(&[0x00d0_7cf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            log_calls(e, PHANTOM_CALC_CONTENT_STATISTICS, &log, 0);
            e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
                eax: 0x1000 + a[1],
                ..Ret::default()
            });
            e.put_vtable(0x0900_3200, &[0, 0, 0, 0, 0, 0x0900_3214]);
            let report_log = Rc::clone(&log);
            e.register_double(0x0900_3214, move |_, a| {
                let mut entry = vec![0x14];
                entry.extend_from_slice(a);
                report_log.borrow_mut().push(entry);
                Ret::default()
            });
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, 0x0900_3200);
            let this = e.mem.alloc(0x180);
            e.mem.set_u32(this + 0x160, 0x5000);
            e.mem.set_u32(this + 0x164, 3);
            e.mem.set_u32(this + 0x168, 0x4000_0005);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_add_overlapping_collidable() {
        Diff::new(entry!(
            0x00d1_f690,
            sdk::hkpsimpleshapephantom::hkp_simple_shape_phantom_add_overlapping_collidable(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let _allocator = install_allocator(e, &log);
            let veto = Rc::new(std::cell::Cell::new(1u32));
            let event_veto = Rc::clone(&veto);
            e.register_double(FIRE_COLLIDABLE_ADDED, move |_, _| Ret {
                eax: event_veto.get(),
                ..Ret::default()
            });
            let this = e.mem.alloc(0x180);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x160, data);
            e.mem.set_u32(this + 0x168, 0x4000_0002);
            let collidable = e.mem.alloc(0x10);
            e.mem.set_u32(collidable, 0x7000);
            let blank = e.mem.alloc(0x10);
            args![this, blank].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_simple_shape_phantom_deallocate_internal_arrays() {
        Diff::new(entry!(
            0x00d1_f960,
            sdk::hkpsimpleshapephantom::hkp_simple_shape_phantom_deallocate_internal_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c9_e820])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            install_allocator(e, &log);
            log_calls(e, SHAPE_PHANTOM_DEALLOCATE_INTERNAL_ARRAYS, &log, 0);
            let this = e.mem.alloc(0x180);
            e.mem.set_u32(this + 0x160, 0x5000);
            e.mem.set_u32(this + 0x164, 2);
            e.mem.set_u32(this + 0x168, 0x4000_0004);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpshapecollection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MINIMUM_FLOAT: u32 = 0x0104_e148;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NO_KEY: u32 = 0xffff_ffff;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CHILD_PROJECTION: u32 = 0x0a10_0011;
    fn rig(e: &mut Engine, children: u32) -> (u32, u32) {
        e.map(0x0104_e000, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let mut slots = vec![0u32; 8];
        slots[8 / 4] = FIRST_KEY;
        slots[0xc / 4] = NEXT_KEY;
        slots[0x14 / 4] = GET_CHILD;
        e.put_vtable(CONTAINER_VTABLE, &slots);
        let mut child_slots = vec![0u32; 0x10];
        child_slots[0xc / 4] = CHILD_PROJECTION;
        child_slots[0x20 / 4] = CHILD_CAST;
        e.put_vtable(CHILD_VTABLE, &child_slots);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, CHILD_VTABLE);
        e.register_double(FIRST_KEY, move |_, _| Ret {
            eax: if children == 0 { NO_KEY } else { 0 },
            ..Ret::default()
        });

        e.register_double(NEXT_KEY, move |_, a| Ret {
            eax: if a[1] + 1 < children {
                a[1] + 1
            } else {
                NO_KEY
            },
            ..Ret::default()
        });
        e.register_double(GET_CHILD, move |_, _| Ret {
            eax: child,
            ..Ret::default()
        });

        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.mem.set_u32(MONITOR_SLOT, 3);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (this, stream)
    }
    const CHILD_CAST: u32 = 0x0a10_0012;
    const CHILD_VTABLE: u32 = 0x0a00_1000;
    const CONTAINER_VTABLE: u32 = 0x0a00_0000;
    const FIRST_KEY: u32 = 0x0a10_0001;
    const GET_CHILD: u32 = 0x0a10_0003;
    const NEXT_KEY: u32 = 0x0a10_0002;
    #[test]
    fn hkp_shape_collection_get_maximum_projection() {
        Diff::new(entry!(0x00d2_16e0, sdk::hkpshapecollection::hkp_shape_collection_get_maximum_projection(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _stream) = rig(e, 3);
        e.mem.set_f32(MINIMUM_FLOAT, -3.4e38);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        let values = [2.0f32, 5.0, 3.0];
        let next = Rc::new(RefCell::new(0usize));
        e.register_double(CHILD_PROJECTION, move |_, a| {
            log.borrow_mut().push(a[1]);
            let mut n = next.borrow_mut();
            let value = values[*n];
            *n += 1;
            Ret {
                st0: f64::from(value),
                ..Ret::default()
            }
        });
        let direction = e.mem.alloc(0x10);
args![this, direction].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn hkp_constraint_data_add_instance() {
        Diff::new(entry!(
            0x00d2_1a30,
            sdk::hkpconstraintdata::hkp_constraint_data_add_instance(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(0x00cb_1280, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![0x10u32, 0x20u32, 0u32, 0x40u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_calls_slot_0x30_with_both_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn calls_slot_0x30_with_both_words() {
        Diff::new(entry!(0x00d2_1cc0, sdk::support_92_calls_slot_0x30_with_both_words::calls_slot_0x30_with_both_words(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(vtable + 0x30, 0x0900_0005);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0005, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: 9,
                ..Ret::default()
            }
        });
args![object, 7u32, 8u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintatom {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn matrix_doubles(e: &mut Engine) -> (CallLog, Rc<RefCell<Vec<f32>>>) {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        let diagonal = Rc::new(RefCell::new(Vec::new()));
        for address in [0x00cd_4c70, 0x00cd_4bf0] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let sink = Rc::clone(&log);
        let mut multiplies = 0;
        e.register_double(0x00cd_55b0, move |e, a| {
            sink.borrow_mut().push((0x00cd_55b0, a.to_vec()));
            multiplies += 1;
            if multiplies == 1 {
                e.mem.set_f32(a[0], 2.0);
                e.mem.set_f32(a[0] + 0x14, 3.0);
                e.mem.set_f32(a[0] + 0x28, 4.0);
            }
            Ret::default()
        });
        let sink = Rc::clone(&log);
        let seen = Rc::clone(&diagonal);
        e.register_double(0x00cd_5610, move |e, a| {
            sink.borrow_mut().push((0x00cd_5610, a.to_vec()));
            seen.borrow_mut()
                .extend([0, 0x14, 0x28].map(|offset| e.mem.f32(a[1] + offset)));
            Ret::default()
        });
        (log, diagonal)
    }
    fn put_lanes(e: &mut Engine, addr: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback() {
        Diff::new(entry!(0x00d2_1e00, sdk::hkpconstraintatom::hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback(Ptr, u32, Ptr, u32, Ptr, u32))).goes_by_address(&[0x00cd_4c70]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let (_log, _diagonal) = matrix_doubles(e);
        let atom = e.mem.alloc(0x40);
        put_lanes(e, atom + 0x20, [1.0, 2.0, 3.0, 4.0]);
        put_lanes(e, atom + 0x30, [0.5, 0.5, 0.5, 2.0]);
        let body_a = e.mem.alloc(0x60);
        let body_b = e.mem.alloc(0x60);
        for body in [body_a, body_b] {
            put_lanes(e, body + 0x40, [1.0, 2.0, 3.0, 4.0]);
        }
        e.mem.set_u32(body_a + 0x50, 0xaaaa_0000);
args![atom, 0u32, body_a, 0u32, body_b, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn soft_contact_saves_the_vectors_and_blends_with_them() {
        Diff::new(entry!(
            0x00d2_1f10,
            sdk::hkpconstraintatom::soft_contact_saves_the_vectors_and_blends_with_them(
                Ptr, u32, u32, Ptr, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            put_lanes(e, 0x010e_c7f0, [1.0; 4]);
            let atom = e.mem.alloc(0x40);
            let source_a = e.mem.alloc(0x20);
            let source_b = e.mem.alloc(0x20);
            let rows = [
                [4.0, 8.0, 12.0, 16.0],
                [2.0, 4.0, 6.0, 8.0],
                [1.0, 3.0, 5.0, 7.0],
                [0.5, 1.5, 2.5, 3.5],
            ];
            put_lanes(e, source_a, rows[0]);
            put_lanes(e, source_a + 0x10, rows[1]);
            put_lanes(e, source_b, rows[2]);
            put_lanes(e, source_b + 0x10, rows[3]);
            args![atom, 0u32, 0u32, source_a, 0u32, source_b].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_subtracts_the_products_and_the_torques {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    type Lanes = [f32; 4];

    fn store_lanes_00d22160(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }
    fn scene(e: &mut Engine) -> Scene {
        let this = e.mem.alloc(0x40);
        put(e, this + 0x20, [1.0, 2.0, 3.0, 0.0]);
        put(e, this + 0x30, [0.0, 1.0, 0.0, 0.0]);
        let matrix_a = e.mem.alloc(0x30);
        for (row, v) in [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 10.0]]
            .iter()
            .enumerate()
        {
            put(e, matrix_a + row as u32 * 0x10, [v[0], v[1], v[2], 0.0]);
        }
        let matrix_b = e.mem.alloc(0x30);
        for (row, v) in [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]]
            .iter()
            .enumerate()
        {
            put(e, matrix_b + row as u32 * 0x10, [v[0], v[1], v[2], 0.0]);
        }
        let body_a = e.mem.alloc(0x60);
        e.mem.set_u32(body_a + 0x50, matrix_a);
        put(e, body_a, [100.0, 100.0, 100.0, 0.0]);
        let body_b = e.mem.alloc(0x60);
        e.mem.set_u32(body_b + 0x50, matrix_b);
        put(e, body_b, [10.0, 10.0, 10.0, 0.0]);
        let pair_a = e.mem.alloc(0x20);
        put(e, pair_a, [50.0, 50.0, 50.0, 0.0]);
        put(e, pair_a + 0x10, [1.0, 0.0, 0.0, 0.0]);
        let pair_b = e.mem.alloc(0x20);
        put(e, pair_b, [9.0, 9.0, 9.0, 0.0]);
        put(e, pair_b + 0x10, [0.0, 0.0, 1.0, 0.0]);
        Scene {
            this: Ptr::new(this),
            body_a: Ptr::new(body_a),
            pair_a: Ptr::new(pair_a),
            body_b: Ptr::new(body_b),
            pair_b: Ptr::new(pair_b),
        }
    }
    struct Scene {
        this: Ptr,
        body_a: Ptr,
        pair_a: Ptr,
        body_b: Ptr,
        pair_b: Ptr,
    }
    fn put(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_lanes_00d22160(e, at, v);
    }

    #[test]
    fn subtracts_the_products_and_the_torques() {
        Diff::new(entry!(0x00d2_2160, sdk::support_92_subtracts_the_products_and_the_torques::subtracts_the_products_and_the_torques(Ptr, u32, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let s = scene(e);
args![s.this, 0u32, s.body_a, s.pair_a, s.body_b, s.pair_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_the_torques_and_leaves_the_bodies() {
        Diff::new(entry!(0x00d2_2260, sdk::support_92_subtracts_the_products_and_the_torques::adds_the_torques_and_leaves_the_bodies(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let s = scene(e);
args![s.this, 0u32, 0u32, s.body_a, s.pair_a, s.body_b, s.pair_b].to_vec()
}).run().assert_same();
    }
}

mod hkdisplaycapsule {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn dirty_capsule(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x90);
        for offset in (0..0x90).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    fn endpoints(e: &mut Engine) -> (u32, u32) {
        let start = aligned_block(e, 16);
        let end = aligned_block(e, 16);
        for i in 0..4 {
            e.mem.set_f32(start + 4 * i, 1.0 + i as f32);
            e.mem.set_f32(end + 4 * i, 5.0 + i as f32);
        }
        (start, end)
    }
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    #[test]
    fn hk_display_capsule_construct() {
        Diff::new(entry!(0x00d2_2dc0, sdk::hkdisplaycapsule::hk_display_capsule_construct(Ptr, Ptr, Ptr, f32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = dirty_capsule(e);
        let (start, end) = endpoints(e);
args![this, start, end, 0.5f32, 0x1111u32, 0x2222u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsampledheightfieldshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CAST_RAY_INTERNAL: u32 = 0x00d2_4b50;
    fn cast_double(e: &mut Engine, ray_words: u32, collector_words: u32, found: u8) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(CAST_RAY_INTERNAL, move |e, a| {
            let mut record = a.to_vec();
            for word in 0..ray_words {
                record.push(e.mem.u32(a[1] + 4 * word));
            }
            for word in 0..collector_words {
                record.push(e.mem.u32(a[5] + 4 * word));
            }
            log.borrow_mut().push(record);
            e.mem.set_u8(a[5] + 8, found);
            Ret::default()
        });
        seen
    }
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hk_sampled_height_field_shape_cast_ray_impl() {
        Diff::new(entry!(0x00d2_6080, sdk::hkpsampledheightfieldshape::hk_sampled_height_field_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        cast_double(e, 0, 4, 1);
        let input = e.mem.alloc(0x20);
        let out = e.mem.alloc(4);
args![0x5000u32, out, 0x6000u32, input].to_vec()
}).run().assert_same();
    }
}

mod hkbufferedstreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const ALIGNED_ALLOC: u32 = 0x00c8_5620;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const SLOT_IS_OK: u32 = 0x0900_000c;
    fn inner_stream(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in [
            SLOT_IS_OK,
            SLOT_WRITE,
            SLOT_FLUSH,
            SLOT_SUPPORTED,
            SLOT_SEEK,
            SLOT_TELL,
        ] {
            e.mem.set_u32(vtable + (slot & 0xff), slot);
        }
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        stream
    }
    fn store_byte(e: &mut Engine, address: u32, value: u8) {
        e.register_double(address, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    fn writer(e: &mut Engine, stream: u32, position: u32, limit: u32) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(16);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, limit);
        (this, buffer)
    }
    const SLOT_FLUSH: u32 = 0x0900_0014;
    const SLOT_SEEK: u32 = 0x0900_001c;
    const SLOT_SUPPORTED: u32 = 0x0900_0018;
    const SLOT_TELL: u32 = 0x0900_0020;
    const SLOT_WRITE: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn router(e: &mut Engine) -> u32 {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        allocator
    }
    #[test]
    fn hk_buffered_stream_writer_is_ok() {
        Diff::new(entry!(0x00d2_7300, sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_is_ok(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let out = e.mem.alloc(4);
        store_byte(e, SLOT_IS_OK, 1);
        let (this, _) = writer(e, stream, 3, 16);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_seek_tell_supported() {
        Diff::new(entry!(0x00d2_7340, sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_seek_tell_supported(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let out = e.mem.alloc(4);
        store_byte(e, SLOT_SUPPORTED, 0);
        let (this, _) = writer(e, stream, 3, 16);
        e.mem.set_u8(out, 7);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_tell() {
        Diff::new(entry!(0x00d2_73f0, sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_tell(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let (this, _) = writer(e, stream, 10, 16);
        answer(e, SLOT_TELL, 100);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_calc_content_statistics() {
        Diff::new(entry!(
            0x00d2_7420,
            sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_calc_content_statistics(
                Ptr, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _buffer) = writer(e, 0x4444, 3, 16);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, 0x0900_0101);
            e.mem.set_u32(vtable + 0x14, 0x0900_0102);
            let visitor = e.mem.alloc(8);
            e.mem.set_u32(visitor, vtable);
            answer(e, 0x0900_0101, 0);
            answer(e, 0x0900_0102, 0);
            args![this, visitor, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_hk_buffered_stream_writer() {
        Diff::new(entry!(0x00d2_7460, sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c8_5620]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let _allocator = router(e);
        answer(e, ADD_REFERENCE, 0);
        answer(e, ALIGNED_ALLOC, 0x7000);
        let this = e.mem.alloc(0x20);
args![this, 0x4444u32, 0x100u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_writer_hk_buffered_stream_writer_ov2() {
        Diff::new(entry!(0x00d2_74c0, sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(Ptr, u32, u32, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(MEM_SET, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        e.mem.set_u8(this + 0x18, 9);
args![this, 0x4000u32, 0x100u32, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkpworldconstraintutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SIZE_TABLE: u32 = 0x010c_b7a8;
    const MEM_MOVE: u32 = 0x00cb_1270;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn atom(e: &mut Engine, kind: u16, size: u16) -> u32 {
        let atom = e.mem.alloc(0x20);
        e.mem.set_u16(atom, kind);
        e.mem.set_u16(atom + 0x10, size);
        atom
    }
    fn chain(e: &mut Engine, instance: u32, atoms: &[u32]) {
        let end = atom(e, 0x10, 0);
        for (i, &a) in atoms.iter().enumerate() {
            let next = atoms.get(i + 1).copied().unwrap_or(end);
            e.mem.set_u32(a + 0x14, next);
            let next_size = e.mem.u16(next + 0x10);
            e.mem.set_u16(a + 0x12, next_size);
        }
        e.mem.set_u32(instance + 0x10, atoms[0]);
    }
    fn instance_with_bodies(e: &mut Engine, a: u8, b: u8) -> u32 {
        let instance = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd2, a);
        e.mem.set_u8(body_b + 0xd2, b);
        e.mem.set_u32(instance + 0x14, body_a);
        e.mem.set_u32(instance + 0x18, body_b);
        instance
    }
    fn world(e: &mut Engine, log: &Log) -> u32 {
        let owner = object_with(e, &[(0x18, OWNER_HOOK)]);
        fn log_answer(e: &mut Engine, log: &Log, address: u32, answer: u32) {
            let log = Rc::clone(log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        log_answer(e, log, OWNER_HOOK, 0);
        let allocator = object_with(e, &[(8, FREE_HOOK)]);
        log_answer(e, log, FREE_HOOK, 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        log_answer(e, log, MEMORY_ROUTER, router);
        for index in 0..8u32 {
            e.mem.set_u16(SIZE_TABLE + 2 * index, 0x10 * index as u16);
        }
        owner
    }
    const FREE_HOOK: u32 = 0x0900_0002;
    const OWNER_HOOK: u32 = 0x0900_0001;
    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn body(e: &mut Engine) -> u32 {
        let body = e.mem.alloc(0x100);
        let records = e.mem.alloc(0x30 * 4);
        e.mem.set_u32(body + 0xac, records);
        e.mem.set_u16(body + 0xb2, 4);
        let block = e.mem.alloc(0x100);
        e.mem.set_u32(body + 0xc0, block);
        e.mem.set_u32(body + 0xc8, 0x100);
        let slaves = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xb4, slaves);
        e.mem.set_u32(body + 0xbc, 0x8000_0004);
        body
    }
    fn mem_move_double(e: &mut Engine, log: &Log) {
        let log = Rc::clone(log);
        e.register_double(MEM_MOVE, move |e, a| {
            log.borrow_mut().push((MEM_MOVE, a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }
    #[test]
    fn hkp_world_constraint_util_update_father_of_moved_atom() {
        Diff::new(entry!(
            0x00d2_75a0,
            sdk::hkpworldconstraintutil::hkp_world_constraint_util_update_father_of_moved_atom(
                Ptr, u32, u32, u16
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let instance = e.mem.alloc(0x40);
            let record = e.mem.alloc(0x40);

            e.mem.set_u32(instance + 0x30, record);
            args![instance, 0x1000u32, 0x2000u32, 0xffff_0007u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn record_search_xors_the_body_words_with_the_body() {
        Diff::new(entry!(0x00d2_7610, sdk::hkpworldconstraintutil::record_search_xors_the_body_words_with_the_body(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (_a, _c) = (0x1000u32, 0x3000u32);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
args![body_a, body_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_remove_and_delete_modifier() {
        Diff::new(entry!(
            0x00d2_7690,
            sdk::hkpworldconstraintutil::hkp_world_constraint_util_remove_and_delete_modifier(
                Ptr, Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let owner = world(e, &log);
            let instance = instance_with_bodies(e, 0, 0);
            let first = atom(e, 0x1a, 0x30);
            let second = atom(e, 0x1b, 0x40);
            let third = atom(e, 0x1c, 0x50);
            chain(e, instance, &[first, second, third]);
            args![instance, owner, 0x1du32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_find_modifier() {
        Diff::new(entry!(0x00d2_77c0, sdk::hkpworldconstraintutil::hkp_world_constraint_util_find_modifier(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let instance = e.mem.alloc(0x40);
args![instance, 0x1au32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_world_constraint_util_remove_constraint() {
        Diff::new(entry!(
            0x00d2_7820,
            sdk::hkpworldconstraintutil::hkp_world_constraint_util_remove_constraint(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            log_double(e, &log, REMOVE_REFERENCE);
            mem_move_double(e, &log);
            let master = body(e);
            let other = body(e);
            let owner = e.mem.alloc(0x40);
            e.mem.set_u8(owner + 0x25, 0xfe);
            e.mem.set_u32(owner + 0x1c, 3);
            for (offset, value) in [(0xc, 100u32), (0x10, 200), (0x14, 300)] {
                e.mem.set_u32(owner + offset, value);
            }

            let block = e.mem.u32(master + 0xc0);
            let records = e.mem.u32(master + 0xac);
            e.mem.set_u16(master + 0xb0, 3);
            e.mem.set_u32(master + 0xc4, 0x40);
            let mut instances = Vec::new();
            for i in 0..3u32 {
                let instance = e.mem.alloc(0x40);
                let record = records + 0x30 * i;
                e.mem.set_u32(record, instance);
                e.mem.set_u32(instance + 0x30, record);
                e.mem.set_u32(instance + 8, owner);

                e.mem.set_u8(record + 0x1a, 0);
                e.mem.set_u32(record + 4, master);
                e.mem.set_u32(record + 8, other);
                instances.push(instance);
            }
            for (i, (offset, size)) in [(0u32, 0x10u32), (0x10, 0x20), (0x30, 0x10)]
                .into_iter()
                .enumerate()
            {
                let record = records + 0x30 * i as u32;
                e.mem.set_u32(record + 0x1c, block + offset);
                e.mem.set_u16(record + 0x20, size as u16);
                e.mem.set_u16(record + 0x22, i as u16);
            }

            let slaves = e.mem.u32(other + 0xb4);
            for (i, instance) in instances.iter().enumerate() {
                e.mem.set_u32(slaves + 4 * i as u32, *instance);
            }
            e.mem.set_u32(other + 0xb8, 3);

            let doomed = instances[1];
            let doomed_record = records + 0x30;
            e.mem.set_u16(doomed_record + 0x14, 1);
            e.mem.set_u16(doomed_record + 0x16, 2);
            e.mem.set_u16(doomed_record + 0x18, 3);
            args![doomed].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_runs_the_string_steps_in_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn string_doubles(e: &mut Engine, found: u32) -> CallLog {
        let log: CallLog = Rc::new(RefCell::new(Vec::new()));
        for address in [
            0x00d6_1c10u32,
            0x00d6_1840,
            0x00d6_2190,
            0x00d6_1560,
            0x00d6_17d0,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: if address == 0x00d6_1560 { found } else { 0 },
                    ..Ret::default()
                }
            });
        }
        log
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn runs_the_string_steps_in_order() {
        Diff::new(entry!(0x00d2_b360, sdk::support_92_runs_the_string_steps_in_order::runs_the_string_steps_in_order(u32, u32) -> u32)).goes_by_address(&[0x00d6_1560]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = string_doubles(e, 0);
        let buffer = e.mem.alloc(0x10);
        e.mem.set_u32(buffer, 0x7000);
args![0x1234u32, buffer].to_vec()
}).run().assert_same();
    }
}

mod hksocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const NETWORK_INIT: u32 = 0x011b_3de8;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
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
    type Calls = Rc<RefCell<Vec<(u32, u32)>>>;
    #[test]
    fn hk_socket_reader_adapter_read() {
        Diff::new(
            entry!(0x00d2_b740, sdk::hksocket::hk_socket_reader_adapter_read(u32, u32, i32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (adapter, _calls) = socket_with_adapter(e, &[3, 5, 2]);
            args![adapter, 0x1000u32, 10i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_socket_writer_adapter_write() {
        Diff::new(entry!(0x00d2_b7b0, sdk::hksocket::hk_socket_writer_adapter_write(u32, u32, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (adapter, _calls) = socket_with_adapter(e, &[6, 0]);
args![adapter, 0x2000u32, 9i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_socket_constructor() {
        Diff::new(entry!(0x00d2_b850, sdk::hksocket::hk_socket_constructor(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x011b_3000, 0x1000);
                let this = e.mem.alloc(0x24);
                let started: Rc<RefCell<u32>> = Rc::new(RefCell::new(0));
                let count = Rc::clone(&started);
                e.register_double(0x0c20_0000, move |_, _| {
                    *count.borrow_mut() += 1;
                    Ret::default()
                });
                e.mem.set_u32(NETWORK_INIT, 0x0c20_0000);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_socket_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d2_b8c0, sdk::hksocket::hk_socket_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let freed: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&freed);
        e.register_double(0x0c30_0008, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0c30_0008);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x30);
        e.mem.set_u16(this + 4, 0x24);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }
}

mod hkbufferedstreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MEM_COPY: u32 = 0x00cb_1260;
    const MEM_MOVE: u32 = 0x00cb_1270;
    fn reader(e: &mut Engine, stream: u32, position: u32, end: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, SLOT_REFILL_DOUBLE);
        let this = e.mem.alloc(0x30);
        let buffer = e.mem.alloc(0x800);
        e.mem.write(buffer, b"ABCDEFGH");
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, end);
        e.mem.set_u32(this + 0x18, 8);
        e.mem.set_u32(this + 0x1c, 0xffff_ffff);
        e.mem.set_u32(this + 0x20, 0xffff_ffff);
        (this, buffer)
    }
    fn real_copies(e: &mut Engine) {
        for address in [MEM_COPY, MEM_MOVE] {
            e.register_double(address, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
        }
    }
    const SLOT_REFILL_DOUBLE: u32 = 0x0900_0030;
    const SLOT_IS_OK: u32 = 0x0900_000c;
    fn inner_stream(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in [SLOT_IS_OK, SLOT_READ, SLOT_SUPPORTED, SLOT_SEEK, SLOT_TELL] {
            e.mem.set_u32(vtable + (slot & 0xff), slot);
        }
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        stream
    }
    fn store_byte(e: &mut Engine, address: u32, value: u8) {
        e.register_double(address, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }
    const SLOT_READ: u32 = 0x0900_0010;
    const SLOT_SEEK: u32 = 0x0900_0028;
    const SLOT_SUPPORTED: u32 = 0x0900_0024;
    const SLOT_TELL: u32 = 0x0900_002c;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    #[test]
    fn hk_buffered_stream_reader_read() {
        Diff::new(entry!(0x00d2_ba00, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_read(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        real_copies(e);

        let (this, _) = reader(e, 0, 2, 6);
        let out = e.mem.alloc(16);
args![this, out, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_reader_skip() {
        Diff::new(entry!(0x00d2_ba80, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_skip(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let (this, _) = reader(e, 0, 2, 6);
args![this, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_reader_is_ok() {
        Diff::new(entry!(0x00d2_bad0, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_is_ok(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let out = e.mem.alloc(4);
        store_byte(e, SLOT_IS_OK, 0);
        let (this, _) = reader(e, stream, 2, 6);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_reader_seek_tell_supported() {
        Diff::new(entry!(0x00d2_bb60, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_seek_tell_supported(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        answer(e, SLOT_SUPPORTED, 0x1234);
        let (this, _) = reader(e, stream, 0, 0);
args![this, 0x5000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_reader_seek() {
        Diff::new(entry!(0x00d2_bb80, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_seek(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        answer(e, SLOT_SEEK, 0x77);
        let (this, _) = reader(e, stream, 3, 6);
        e.mem.set_u32(this + 0x1c, 1);
args![this, 40u32, 2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_buffered_stream_reader_tell() {
        Diff::new(entry!(0x00d2_bba0, sdk::hkbufferedstreamreader::hk_buffered_stream_reader_tell(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);
        let (this, _) = reader(e, stream, 2, 6);
        answer(e, SLOT_TELL, 100);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkstdiostreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn seekable(e: &mut Engine, position: u32, calls: &Calls) -> u32 {
        let log = Rc::clone(calls);
        e.register_double(0x0c50_002c, move |_, a| {
            log.borrow_mut().push((0x2c, a[1..].to_vec()));
            Ret {
                eax: position,
                ..Ret::default()
            }
        });
        let log = Rc::clone(calls);
        e.register_double(0x0c50_0028, move |_, a| {
            log.borrow_mut().push((0x28, a[1..].to_vec()));
            Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x28, 0x0c50_0028);
        e.mem.set_u32(vtable + 0x2c, 0x0c50_002c);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hk_seekable_stream_reader_set_mark() {
        Diff::new(entry!(0x00d2_bdd0, sdk::hkstdiostreamreader::hk_seekable_stream_reader_set_mark(Ptr, u32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let calls: Calls = Rc::new(RefCell::new(Vec::new()));

        let object = seekable(e, 0x77, &calls);
args![object, 0x100u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_seekable_stream_reader_rewind_to_mark() {
        Diff::new(entry!(0x00d2_bdf0, sdk::hkstdiostreamreader::hk_seekable_stream_reader_rewind_to_mark(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let calls: Calls = Rc::new(RefCell::new(Vec::new()));

        let object = seekable(e, 0, &calls);
        e.mem.set_u32(object + 8, 0x55);
args![object].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppbvtreestreamagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_SLOT: u32 = 0x0900_0011;
    #[test]
    fn hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d2_dc40, sdk::hkpmoppbvtreestreamagent::hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(FREE_SLOT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }
}

mod support_92_registers_the_three_groups {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn registers_the_three_groups() {
        Diff::new(entry!(
            0x00d2_dc70,
            sdk::support_92_registers_the_three_groups::registers_the_three_groups(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for index in 0..4 {
                    words.push(e.mem.u32(a[1] + index * 4));
                }
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CONSTRUCTOR: u32 = 0x00d2_f980;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    const BV_TREE_UPDATE_FILTER: u32 = 0x00d2_f760;
    const BV_TREE_GET_PENETRATIONS: u32 = 0x00d3_15f0;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    const VCALL_THIS: u32 = 0x7777_0000;
    #[test]
    fn the_constructor_runs_the_base_constructor_and_sets_the_vtable() {
        Diff::new(entry!(0x00d2_f220, sdk::hkpmoppagent::the_constructor_runs_the_base_constructor_and_sets_the_vtable(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        log_double(e, BASE_CONSTRUCTOR, &log, 1);
        let this = e.mem.alloc(0x40);
args![this, 0x55u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn three_entries_are_registered_with_their_types() {
        Diff::new(entry!(
            0x00d2_f2c0,
            sdk::hkpmoppagent::three_entries_are_registered_with_their_types(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut row = a.to_vec();
                row.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
                row.push(u32::from(e.mem.u8(a[1] + 0x10)));
                row.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(row);
                Ret::default()
            });
            args![0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter() {
        Diff::new(entry!(0x00d2_f3d0, sdk::hkpmoppagent::hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter(u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        log_double(e, BV_TREE_UPDATE_FILTER, &log, 1);
args![VCALL_THIS, 1u32, 2u32, 3u32, 4u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn get_penetrations_wraps_the_fourth_word_in_a_collector() {
        Diff::new(entry!(
            0x00d2_f3f0,
            sdk::hkpmoppagent::get_penetrations_wraps_the_fourth_word_in_a_collector(
                u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(BV_TREE_GET_PENETRATIONS, move |e, a| {
                sink.borrow_mut().push(vec![
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    e.mem.u32(a[4]),
                    u32::from(e.mem.u8(a[4] + 4)),
                    e.mem.u32(a[4] + 8),
                ]);
                Ret::default()
            });
            args![VCALL_THIS, 1u32, 2u32, 3u32, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_copies_the_float_through_the_x87_stack {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    #[test]
    fn copies_the_float_through_the_x87_stack() {
        Diff::new(entry!(0x00d2_f460, sdk::support_92_copies_the_float_through_the_x87_stack::copies_the_float_through_the_x87_stack(Ptr, u32, u32, Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(LARGE_FLOAT, 0x7f80_0001);
        let info = e.mem.alloc(0x70);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00d3_15a0, move |e, a| {
            log.borrow_mut().push(e.mem.u32(a[4] + 4));
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
args![this, 0u32, 0u32, info, 0u32, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexlistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_1N_STATISTICS: u32 = 0x00d9_7250;
    const UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00da_48e0;
    fn log_doubles(e: &mut Engine, doubles: &[(u32, u32)]) -> Calls {
        let log: Calls = Rc::new(RefCell::new(Vec::new()));
        for &(address, answer) in doubles {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
        }
        log
    }
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for &(offset, target) in slots {
            e.mem.set_u32(table + offset, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn numbered(e: &mut Engine, count: u32) -> u32 {
        let block = e.mem.alloc(4 * count);
        for word in 0..count {
            e.mem.set_u32(block + 4 * word, 1000 + word);
        }
        block
    }
    const INNER_ADD: u32 = 0x0900_0200;
    fn info_block(e: &mut Engine, first: u8, a: u8, second: u8, b: u8) -> u32 {
        let info = e.mem.alloc(0x40);
        e.mem.set_u8(info + 8, first);
        e.mem.set_u8(info + 9, second);
        for pair in 0..u32::from(first) {
            e.mem.set_u8(info + 1 + 2 * pair, a);
        }
        for pair in 0..u32::from(second) {
            e.mem.set_u8(info + 1 + 2 * (u32::from(first) + pair), b);
        }
        info
    }
    fn manager(e: &mut Engine, slot: u32, target: u32) -> (u32, Forwarded) {
        let seen: Forwarded = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(target, move |e, a| {
            let first: Vec<u32> = (0..4).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
            let second: Vec<u32> = (0..4).map(|word| e.mem.u32(a[2] + 4 * word)).collect();
            sink.borrow_mut().push((a.to_vec(), first, second));
            Ret {
                eax: 0x4321,
                ..Ret::default()
            }
        });
        let inner = object_with(e, &[(slot, target)]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, inner);
        (this, seen)
    }
    fn plain_body(e: &mut Engine, tag: u32) -> u32 {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, 5);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, 0x300 + tag);
        body
    }
    type Forwarded = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, Vec<u32>)>>>;
    const CHILD_FETCH: u32 = 0x0900_0100;
    const INNER_TOI: u32 = 0x0900_0300;
    fn list_body(e: &mut Engine, tag: u32) -> (u32, u32) {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, 0x16);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x14, CHILD_FETCH);
        e.mem.set_u32(shape + 0x14, table);
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, 0x300 + tag);
        (body, shape)
    }
    #[test]
    fn calc_statistics() {
        Diff::new(entry!(
            0x00d3_2ae0,
            sdk::hkpconvexlistagent3::calc_statistics(u32, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00d9_7250])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = log_doubles(
                e,
                &[(0x0900_0018, 0), (0x0900_001c, 0), (CALC_1N_STATISTICS, 0)],
            );
            let collector = object_with(e, &[(0x18, 0x0900_0018), (0x1c, 0x0900_001c)]);
            let entry = e.mem.alloc(0x40);
            args![0u32, entry, 0x7777u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d3_2c40,
            sdk::hkpconvexlistagent3::update_shape_collection_filter(
                u32, Ptr, u32, Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(UPDATE_SHAPE_COLLECTION_FILTER, move |e, a| {
                let words: Vec<u32> = (0..7).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
                sink.borrow_mut().push((a[0], words));
                Ret::default()
            });
            let _log = log_doubles(e, &[(0x0900_0010, 0xabcd)]);
            let object = object_with(e, &[(0x10, 0x0900_0010)]);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, object);
            let entry = e.mem.alloc(0x40);
            args![0u32, entry, 0x11u32, owner, 5u32, 6u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reserve_contact_points() {
        Diff::new(
            entry!(0x00d3_3220, sdk::hkpconvexlistagent3::reserve_contact_points(Ptr, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = log_doubles(
                e,
                &[
                    (0x0900_0010, 11),
                    (0x0900_0014, 12),
                    (0x0900_0018, 13),
                    (0x0900_0020, 14),
                    (0x0900_0024, 15),
                ],
            );
            let inner = object_with(
                e,
                &[
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                    (0x18, 0x0900_0018),
                    (0x20, 0x0900_0020),
                    (0x24, 0x0900_0024),
                ],
            );
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0xc, inner);
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_record() {
        Diff::new(entry!(0x00d3_3330, sdk::hkpconvexlistagent3::copy_record(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let source = numbered(e, 0x1c);
                let target = e.mem.alloc(0x70);
                args![target, source].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn add_contact_point() {
        Diff::new(entry!(0x00d3_3390, sdk::hkpconvexlistagent3::add_contact_point(Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _seen) = manager(e, 0xc, INNER_ADD);
        let a = plain_body(e, 1);
        let b = plain_body(e, 2);
        let info = info_block(e, 2, 4, 2, 9);
args![this, a, b, 0x10u32, 0x20u32, info, 0x30u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn add_toi() {
        Diff::new(entry!(0x00d3_34c0, sdk::hkpconvexlistagent3::add_toi(Ptr, Ptr, Ptr, u32, u32, u32, u32, Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _fetch = log_doubles(e, &[(CHILD_FETCH, 0x5555)]);
        let (this, _seen) = manager(e, 0x1c, INNER_TOI);
        let (a, _) = list_body(e, 1);
        let b = plain_body(e, 2);
        let info = info_block(e, 2, 4, 1, 9);
args![this,
                    a,
                    b,
                    1u32,
                    2u32,
                    0x7f80_0001u32,
                    3u32,
                    info,
                    4u32,
                    5u32].to_vec()
}).run().assert_same();
    }
}

mod hkpconvexlistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const SIGNALLING: u32 = 0x7f80_0001;
    #[test]
    fn hkp_simple_closest_contact_collector_reset() {
        Diff::new(entry!(
            0x00d3_4770,
            sdk::hkpconvexlistagent::hkp_simple_closest_contact_collector_reset(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(FAR_DISTANCE, SIGNALLING);
            let this = e.mem.alloc(0x40);
            e.mem.set_u8(this + 8, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkplistagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLEANUP_ENTRIES: u32 = 0x00da_42b0;
    const CALC_STATISTICS: u32 = 0x00d9_7250;
    const INVALIDATE_ENTRIES: u32 = 0x00da_3510;
    const WARP_ENTRIES: u32 = 0x00da_35f0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SLOT_DOUBLE: u32 = 0x0900_0011;
    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn record(e: &mut Engine, addr: u32) -> Calls {
        let calls: Calls = Rc::default();
        let sink = Rc::clone(&calls);
        e.register_double(addr, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        calls
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const DELETE_DOUBLE: u32 = 0x0900_0012;
    fn router_with_cursor(e: &mut Engine, cursor: u32) -> u32 {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, cursor);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        router
    }
    #[test]
    fn hkp_list_agent_cleanup() {
        Diff::new(entry!(
            0x00d3_6820,
            sdk::hkplistagent::hkp_list_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _cleanup = record(e, CLEANUP_ENTRIES);
            let _delete = record(e, SLOT_DOUBLE);
            let this = object_with_slot(e, 0, SLOT_DOUBLE);
            e.mem.set_u32(this + 8, 0x22);
            e.mem.set_u32(this + 0xc, 0x11);
            args![this, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_agent_invalidate_tim() {
        Diff::new(entry!(
            0x00d3_6850,
            sdk::hkplistagent::hkp_list_agent_invalidate_tim(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _invalidate = record(e, INVALIDATE_ENTRIES);
            let _statistics = record(e, CALC_STATISTICS);
            args![0x1000u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_agent_warp_time() {
        Diff::new(entry!(
            0x00d3_6870,
            sdk::hkplistagent::hkp_list_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _warp = record(e, WARP_ENTRIES);
            args![0x3000u32, 0x7fa0_0000u32, 0x3f80_0000u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_list_agent_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d3_6f50, sdk::hkplistagent::hkp_list_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _frees = record(e, SLOT_DOUBLE);
        let _deletes = record(e, DELETE_DOUBLE);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, DELETE_DOUBLE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = router_with_cursor(e, 0);
        e.mem.set_u32(router + 0x10, allocator);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 4, 0x30);
        e.mem.set_u32(this + 0x10, 0x1111);
        e.mem.set_u32(this + 0x14, 3);
        e.mem.set_u32(this + 0x18, 5);
args![this, 3u32].to_vec()
}).run().assert_same();
    }
}

mod hkpmultispheretriangleagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    type Shared<T> = Rc<RefCell<Vec<T>>>;
    #[test]
    fn registration_makes_two_records() {
        Diff::new(entry!(
            0x00d3_89f0,
            sdk::hkpmultispheretriangleagent::registration_makes_two_records(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen: Shared<Vec<u32>> = Rc::default();
            let log = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words = a.to_vec();
                words.extend((0..4).map(|word| e.mem.u32(a[1] + 4 * word)));
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                log.borrow_mut().push(words);
                Ret::default()
            });
            args![0x5555u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_frees_the_slot_that_holds_the_value {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn frees_the_slot_that_holds_the_value() {
        Diff::new(entry!(0x00d3_9030, sdk::support_92_frees_the_slot_that_holds_the_value::frees_the_slot_that_holds_the_value(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let record = e.mem.alloc(0x20);
        for (index, value) in [0x1111u16, 0x2222, 0x3333].into_iter().enumerate() {
            e.mem.set_u16(record + 2 * index as u32, value);
        }
args![0u32, record, 0xabcd_2222u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn fills_the_first_free_slot() {
        Diff::new(entry!(0x00d3_9060, sdk::support_92_frees_the_slot_that_holds_the_value::fills_the_first_free_slot(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let record = e.mem.alloc(0x20);
        for (index, value) in [0x1111u16, 0xffff, 0xffff].into_iter().enumerate() {
            e.mem.set_u16(record + 2 * index as u32, value);
        }
args![0u32, record, 0xabcd_7777u32].to_vec()
}).run().assert_same();
    }
}

mod support_92_registers_the_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn registers_the_group() {
        Diff::new(entry!(
            0x00d3_9840,
            sdk::support_92_registers_the_group::registers_the_group(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bd60, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..0x0c {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                for offset in [0x30, 0x31, 0x32] {
                    words.push(u32::from(e.mem.u8(a[1] + offset)));
                }
                *log.borrow_mut() = words;
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsphereboxagent {
    const HALF_F32: u32 = 0x0101_6248;
    const THREE_F32: u32 = 0x0101_7718;
    const SIGN_MASK: u32 = 0x010c_44d0;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    const AGENT_VTABLE: u32 = 0x0900_6100;
    const COLLECTOR_DOUBLE: u32 = 0x0900_6004;
    const COLLECTOR_VTABLE: u32 = 0x0900_6300;
    const CREATE_DOUBLE: u32 = 0x0900_600c;
    const DESTRUCTOR_DOUBLE: u32 = 0x0900_6000;
    const OWNER_VTABLE: u32 = 0x0900_6200;
    const REMOVE_DOUBLE: u32 = 0x0900_6014;
    fn agent(e: &mut Engine, id: u16) -> (u32, u32) {
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, OWNER_VTABLE);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, AGENT_VTABLE);
        e.mem.set_u32(this + 8, owner);
        e.mem.set_u16(this + 0xc, id);
        (this, owner)
    }
    fn noop(e: &mut Engine, addr: u32) {
        e.register_double(addr, |_, _| Ret::default());
    }
    type WordLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkp_sphere_box_agent_cleanup() {
        Diff::new(entry!(0x00d3_c3c0, sdk::hkpsphereboxagent::hkp_sphere_box_agent_cleanup(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
        e.mem.set_f32(THREE_F32, 3.0);
        e.mem.set_f32(HALF_F32, 0.5);
        e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
        e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
        e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

        e.register_double(DESTRUCTOR_DOUBLE, |_, a| Ret {
            eax: a[0] + 0x100,
            ..Ret::default()
        });
        noop(e, REMOVE_DOUBLE);
        let (this, _owner) = agent(e, 9);
args![this, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registry_entries_are_the_agent_function_tables() {
        Diff::new(entry!(
            0x00d3_cef0,
            sdk::hkpsphereboxagent::registry_entries_are_the_agent_function_tables(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                e.mem.set_u32(NEGATE_XYZ_MASK + 4 * lane, 0x8000_0000);
            }
            e.mem.set_u32(NEGATE_XYZ_MASK + 12, 0);
            e.mem.set_f32(THREE_F32, 3.0);
            e.mem.set_f32(HALF_F32, 0.5);
            e.put_vtable(AGENT_VTABLE, &[DESTRUCTOR_DOUBLE]);
            e.put_vtable(OWNER_VTABLE, &[0, 0, 0, CREATE_DOUBLE, 0, REMOVE_DOUBLE]);
            e.put_vtable(COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);

            let registered: WordLog = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&registered);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words: Vec<u32> = (0..4).map(|slot| e.mem.u32(a[1] + 4 * slot)).collect();
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                words.extend_from_slice(&a[2..]);
                kept.borrow_mut().push(words);
                Ret::default()
            });
            args![0x4242u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_92_answers_the_slot_count_when_the_value_is_not_there {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn slots_00d3fd60(e: &mut Engine, words: &[u16]) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u8(object + 0x21, words.len() as u8);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u16(object + 2 + 4 * index as u32, *word);
        }
        object
    }
    #[test]
    fn answers_the_slot_count_when_the_value_is_not_there() {
        Diff::new(entry!(0x00d3_fd60, sdk::support_92_answers_the_slot_count_when_the_value_is_not_there::answers_the_slot_count_when_the_value_is_not_there(Ptr, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let first = e.mem.alloc(8);
        e.mem.set_u8(first + 2, 5);
        let object = slots_00d3fd60(e, &[0x11, 0x22, 0x33]);
args![first, object, 0x44u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_into_the_first_free_slot() {
        Diff::new(entry!(0x00d3_fda0, sdk::support_92_answers_the_slot_count_when_the_value_is_not_there::stores_into_the_first_free_slot(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x40);
        for slot in 0..4 {
            e.mem.set_u16(object + 2 + slot * 4, 7);
        }
        e.mem.set_u8(object + 0x21, 4);
        e.mem.set_u16(object + 2 + 2 * 4, 0xffff);
        e.mem.set_u16(object + 2 + 3 * 4, 0xffff);
args![0u32, object, 0x1_0042u32].to_vec()
}).run().assert_same();
    }
}

mod support_93_registers_the_group_twice {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn record_with(e: &mut Engine, ids: &[u16]) -> u32 {
        let record = e.mem.alloc(0x40);
        e.mem.set_u8(record + 0xe, ids.len() as u8);
        for (i, id) in ids.iter().enumerate() {
            let entry = record + 0x10 + 8 * i as u32;
            e.mem.set_u8(entry, 0xaa);
            e.mem.set_u8(entry + 1, 0xaa);
            e.mem.set_u16(entry + 2, *id);
        }
        record
    }
    #[test]
    fn registers_the_group_twice() {
        Diff::new(entry!(
            0x00d4_1710,
            sdk::support_93_registers_the_group_twice::registers_the_group_twice(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Vec<u32>>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bd60, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..12 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                for offset in [0x30, 0x31, 0x32] {
                    words.push(u32::from(e.mem.u8(a[1] + offset)));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_into_the_first_free_entry() {
        Diff::new(entry!(0x00d4_17f0, sdk::support_93_registers_the_group_twice::stores_into_the_first_free_entry(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x60);
        e.mem.set_u8(object + 0xe, 3);
        for index in 0..3 {
            e.mem.set_u16(object + 0x12 + index * 8, 4);
        }
        e.mem.set_u16(object + 0x12 + 8, 0xffff);
args![0u32, object, 0x2_0033u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clears_the_first_entry_with_the_id() {
        Diff::new(entry!(0x00d4_1830, sdk::support_93_registers_the_group_twice::clears_the_first_entry_with_the_id(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let record = record_with(e, &[5, 7, 7]);
args![0u32, record, 0x1_0007u32].to_vec()
}).run().assert_same();
    }
}

mod support_93_a_non_zero_flag_builds_the_large_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GSKF_AGENT_CONSTRUCT: u32 = 0x00da_cbd0;
    const GSK_BASE_AGENT_CONSTRUCT: u32 = 0x00da_bf10;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn rig(e: &mut Engine, block: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOC_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ALLOC_SLOT_DOUBLE,
            GSKF_AGENT_CONSTRUCT,
            GSK_BASE_AGENT_CONSTRUCT,
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: block,
                    ..Ret::default()
                }
            });
        }
        log
    }
    const ALLOC_SLOT_DOUBLE: u32 = 0x0900_0004;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn a_non_zero_flag_builds_the_large_agent() {
        Diff::new(entry!(0x00d4_1f50, sdk::support_93_a_non_zero_flag_builds_the_large_agent::a_non_zero_flag_builds_the_large_agent(u32, u32, u32, u32) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let block = e.mem.alloc(0x100);
        let _log = rig(e, block);
args![5u32, 6u32, 7u32, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registers_the_record() {
        Diff::new(entry!(
            0x00d4_1fd0,
            sdk::support_93_a_non_zero_flag_builds_the_large_agent::registers_the_record(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<u32>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..5 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                *log.borrow_mut() = words;
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_finds_the_ends_of_both_chains {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn chain(e: &mut Engine, length: u32) -> Vec<u32> {
        let nodes: Vec<u32> = (0..length).map(|_| e.mem.alloc(0x20)).collect();
        for pair in nodes.windows(2) {
            e.mem.set_u32(pair[0] + 0xc, pair[1]);
        }
        nodes
    }
    #[test]
    fn finds_the_ends_of_both_chains() {
        Diff::new(entry!(0x00d4_2790, sdk::support_93_finds_the_ends_of_both_chains::finds_the_ends_of_both_chains(Ptr, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let first_chain = chain(e, 3);
        let second_chain = chain(e, 1);

        let first_head = e.mem.alloc(0x20);
        e.mem.set_u32(first_head + 0xc, 0x1111);
        let second_head = e.mem.alloc(0x20);
        e.mem.set_u32(second_head + 0xc, 0x2222);
        e.mem.set_u32(first_chain[0], first_head);
        e.mem.set_u32(second_chain[0], second_head);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, 0x5555);
args![this, first_chain[0], second_chain[0], 0x9999u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn registers_the_record_twice() {
        Diff::new(entry!(
            0x00d4_2960,
            sdk::support_93_finds_the_ends_of_both_chains::registers_the_record_twice(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Vec<u32>>::new()));
            let log = std::rc::Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..5 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_registers_the_two_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn registers_the_two_records() {
        Diff::new(entry!(
            0x00d4_4310,
            sdk::support_93_registers_the_two_records::registers_the_two_records(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..5 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmultisphereagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    #[test]
    fn registration_makes_two_records() {
        Diff::new(entry!(
            0x00d4_4d50,
            sdk::hkpmultisphereagent::registration_makes_two_records(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut words: Vec<u32> = a.to_vec();
                for slot in 0..4 {
                    words.push(e.mem.u32(a[1] + 4 * slot));
                }
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                log.borrow_mut().push(words);
                Ret::default()
            });
            args![0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkrefvariant {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const CLASS_FINDER_GLOBAL: u32 = 0x0126_9b10;
    #[test]
    fn hk_ref_variant_set() {
        Diff::new(entry!(
            0x00d4_7770,
            sdk::hkrefvariant::hk_ref_variant_set(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&log);
            e.register_double(ADD_REFERENCE, move |_, a| {
                seen.borrow_mut().push(("add", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                seen.borrow_mut().push(("remove", a[0]));
                Ret::default()
            });
            let this = e.mem.alloc(4);
            args![this, 0x10u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ref_variant_get_class() {
        Diff::new(entry!(0x00d4_77a0, sdk::hkrefvariant::hk_ref_variant_get_class(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0126_9000, 0x1000);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, 0x0900_0010);
                let finder = e.mem.alloc(0x10);
                e.mem.set_u32(finder, vtable);
                e.mem.set_u32(CLASS_FINDER_GLOBAL, finder);
                e.register(0x0900_0010, |_, a| Ret {
                    eax: a[1] + 1,
                    ..Ret::default()
                });
                let this = e.mem.alloc(4);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkbuiltintyperegistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_GET_NUM_INTERFACES: u32 = 0x00d4_6de0;
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
    const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
    const STRING_MAP_GET_KEY: u32 = 0x00d8_7430;
    const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
    const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
    const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RESERVE_MORE: u32 = 0x00c9_0940;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const VCALL_THIS: u32 = 0x7777_0000;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn global_registries(e: &mut Engine) -> (u32, u32, u32) {
        let names = object_with(e, &[(0x1c, DOUBLE_A), (0x24, 0x0900_0a06)]);
        let type_infos = object_with(e, &[(0xc, DOUBLE_B)]);
        let vtables = object_with(e, &[(0xc, DOUBLE_C)]);
        e.mem.set_u32(CLASS_NAME_REGISTRY, names);
        e.mem.set_u32(TYPE_INFO_REGISTRY, type_infos);
        e.mem.set_u32(VTABLE_CLASS_REGISTRY, vtables);
        (names, type_infos, vtables)
    }
    const DOUBLE_A: u32 = 0x0900_0a01;
    const DOUBLE_B: u32 = 0x0900_0a02;
    const DOUBLE_C: u32 = 0x0900_0a03;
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
    fn entry_with(e: &mut Engine, finish: u32, cleanup: u32) -> u32 {
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry + 4, finish);
        e.mem.set_u32(entry + 8, cleanup);
        entry
    }
    fn iterator_doubles(e: &mut Engine, first: u32, last: u32) {
        answer(e, STRING_MAP_GET_ITERATOR, first);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[2] <= last));
            Ret::default()
        });
        e.register_double(STRING_MAP_GET_NEXT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        e.register_double(STRING_MAP_GET_VALUE, |_, a| Ret {
            eax: a[1] * 100,
            ..Ret::default()
        });
        e.register_double(STRING_MAP_GET_KEY, |_, a| Ret {
            eax: a[1] * 1000,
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
    fn small_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(32);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        e.register_double(RESERVE_MORE, |e, a| {
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        array
    }
    const NO_KEY: u32 = 0xffff_ffff;
    const DOUBLE_FREE: u32 = 0x0900_0a04;
    #[test]
    fn hk_builtin_type_registry_add_type() {
        Diff::new(entry!(
            0x00d4_77c0,
            sdk::hkbuiltintyperegistry::hk_builtin_type_registry_add_type(u32, u32, u32)
        ))
        .goes_by_address(&[0x00d4_6d40, 0x00d4_6de0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (_names, _type_infos, _vtables) = global_registries(e);
            answer(e, CLASS_GET_NAME, 0x7000);
            answer(e, CLASS_GET_NUM_INTERFACES, 2);
            let type_info = e.mem.alloc(0x20);
            e.mem.set_u32(type_info + 0xc, 0x5555);
            args![VCALL_THIS, type_info, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_builtin_type_registry_waits_for_the_three_registries() {
        Diff::new(entry!(0x00d4_7820, sdk::hkbuiltintyperegistry::the_builtin_type_registry_waits_for_the_three_registries() -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        e.register(0x00c8_5750, |_, _| {
            panic!("no allocation while a registry is missing")
        });
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_type_info_registry_register_type_info() {
        Diff::new(entry!(
            0x00d4_78e0,
            sdk::hkbuiltintyperegistry::hk_type_info_registry_register_type_info(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            answer(e, STRING_MAP_INSERT, 0);
            let this = e.mem.alloc(0x20);
            let type_info = e.mem.alloc(0x10);
            e.mem.set_u32(type_info, 0x7777);
            args![this, type_info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_type_info_registry_finish_loaded_object() {
        Diff::new(entry!(0x00d4_7900, sdk::hkbuiltintyperegistry::hk_type_info_registry_finish_loaded_object(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, DOUBLE_A, 0);
        let entry = entry_with(e, DOUBLE_A, 0);
        answer(e, STRING_MAP_GET_WITH_DEFAULT, entry);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x18, 5);
args![this, 0x4444u32, 0x8888u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_type_info_registry_cleanup_loaded_object() {
        Diff::new(entry!(0x00d4_7940, sdk::hkbuiltintyperegistry::hk_type_info_registry_cleanup_loaded_object(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, DOUBLE_A, 0);
        let entry = entry_with(e, 0, DOUBLE_A);
        answer(e, STRING_MAP_GET_WITH_DEFAULT, entry);
        let this = e.mem.alloc(0x30);
args![this, 0x4444u32, 0x8888u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_type_info_registry_merge() {
        Diff::new(entry!(
            0x00d4_7970,
            sdk::hkbuiltintyperegistry::hk_type_info_registry_merge(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10, 11);
            answer(e, STRING_MAP_INSERT, 0);
            let this = e.mem.alloc(0x20);
            let other = e.mem.alloc(0x20);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_type_info_registry_get_type_info() {
        Diff::new(entry!(0x00d4_79e0, sdk::hkbuiltintyperegistry::hk_type_info_registry_get_type_info(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, STRING_MAP_GET_WITH_DEFAULT, 0x1234);
        let this = e.mem.alloc(0x20);
args![this, 0x8888u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_default_builtin_type_registry_get_type_info_registry() {
        Diff::new(entry!(0x00d4_7a00, sdk::hkbuiltintyperegistry::hk_default_builtin_type_registry_get_type_info_registry() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        e.mem.set_u32(TYPE_INFO_REGISTRY, 0x11);
        e.mem.set_u32(CLASS_NAME_REGISTRY, 0x22);
        e.mem.set_u32(VTABLE_CLASS_REGISTRY, 0x33);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_register_list() {
        Diff::new(entry!(
            0x00d4_7a50,
            sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_register_list(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = object_with(e, &[(0x1c, DOUBLE_A)]);
            let list = e.mem.alloc(16);
            e.mem.set_u32(list, 0xa);
            e.mem.set_u32(list + 4, 0xb);
            args![this, list].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_get_class_by_name() {
        Diff::new(entry!(0x00d4_7a80, sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_get_class_by_name(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, STRING_MAP_GET_WITH_DEFAULT, 0x4321);
        let this = e.mem.alloc(0x20);
args![this, 0x8888u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_register_class() {
        Diff::new(entry!(
            0x00d4_7aa0,
            sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_register_class(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            answer(e, STRING_MAP_INSERT, 0);
            answer(e, CLASS_GET_NAME, 0x7000);
            let this = e.mem.alloc(0x20);
            args![this, 0x6000u32, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_merge() {
        Diff::new(entry!(
            0x00d4_7ad0,
            sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_merge(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10, 11);
            let this = object_with(e, &[(0x1c, DOUBLE_A)]);
            let other = e.mem.alloc(0x20);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_get_classes() {
        Diff::new(entry!(
            0x00d4_7bb0,
            sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10, 12);
            let _allocator = router(e, &[]);
            let this = e.mem.alloc(0x20);
            let array = small_array(e, 2);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_vtable_class_registry_get_class_from_virtual_instance() {
        Diff::new(entry!(0x00d4_7c40, sdk::hkbuiltintyperegistry::hk_vtable_class_registry_get_class_from_virtual_instance(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, MAP_GET_WITH_DEFAULT, 0x4321);
        let this = e.mem.alloc(0x20);
        let instance = e.mem.alloc(8);
        e.mem.set_u32(instance, 0x010c_0000);
args![this, instance].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_vtable_class_registry_register_vtable() {
        Diff::new(entry!(
            0x00d4_7c60,
            sdk::hkbuiltintyperegistry::hk_vtable_class_registry_register_vtable(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            answer(e, MAP_INSERT, 0);
            let _allocator = router(e, &[]);
            let this = e.mem.alloc(0x20);
            args![this, 0x010c_0000u32, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_vtable_class_registry_get_classes() {
        Diff::new(entry!(
            0x00d4_7ce0,
            sdk::hkbuiltintyperegistry::hk_vtable_class_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            router(e, &[]);
            let this = e.mem.alloc(0x20);
            let entries = e.mem.alloc(32);
            for (index, (key, value)) in [(NO_KEY, 0u32), (5, 0x50), (NO_KEY, 0), (7, 0x70)]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(entries + 8 * index as u32, key);
                e.mem.set_u32(entries + 8 * index as u32 + 4, value);
            }
            e.mem.set_u32(this + 8, entries);
            e.mem.set_u32(this + 0x10, 3);
            let array = small_array(e, 8);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_merge_ov2() {
        Diff::new(entry!(
            0x00d4_7eb0,
            sdk::hkbuiltintyperegistry::hk_dynamic_class_name_registry_merge_ov2(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = object_with(e, &[(0x1c, DOUBLE_A)]);
            let _allocator = router(e, &[(0x10, DOUBLE_FREE)]);

            let block = e.mem.alloc(16);
            e.mem.write(block, &[0xa, 0, 0, 0, 0xb, 0, 0, 0]);
            let other = object_with(e, &[(0x14, DOUBLE_B)]);
            e.register_double(DOUBLE_B, move |e, a| {
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 4, 2);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkrootlevelcontainer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn container(e: &mut Engine, elements: &[(u32, u32, u32)]) -> u32 {
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, (name, class_name, object)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u32(at, *name);
            e.mem.set_u32(at + 4, *class_name);
            e.mem.set_u32(at + 8, *object);
        }
        let this = e.mem.alloc(0xc);
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }
    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s);
        at
    }
    #[test]
    fn hk_root_level_container_find_object_by_type() {
        Diff::new(entry!(0x00d4_8080, sdk::hkrootlevelcontainer::hk_root_level_container_find_object_by_type(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00d4_77a0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });

        e.register(REF_VARIANT_GET_CLASS, |_, _| Ret::default());
        let (n1, n2) = (text(e, b"a"), text(e, b"b"));
        let (c1, c2) = (text(e, b"Alpha"), text(e, b"Beta"));

        let this = container(
            e,
            &[(n1, c1 | 1, 0x1111), (n2, 0, 0x2222), (n2, c2, 0x3333)],
        );
        let beta = text(e, b"Beta");
args![this, beta, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn find_by_name_compares_the_element_names() {
        Diff::new(entry!(0x00d4_8150, sdk::hkrootlevelcontainer::find_by_name_compares_the_element_names(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });

        let (n1, n2) = (text(e, b"physics"), text(e, b"graphics"));
        let this = container(
            e,
            &[(n1, 0, 0xa), (0, 0, 0xb), (n2 | 1, 0, 0xc), (n2, 0, 0xd)],
        );
        let graphics = text(e, b"graphics");
args![this, graphics, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_93_constructs_a_temporary_and_returns_the_constant {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn constructor_double(e: &mut Engine, address: u32, vtable: u32) -> ConstructorLog {
        let log: ConstructorLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |e, a| {
            seen.borrow_mut().push(a.to_vec());
            e.mem.set_u32(a[0], vtable);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ConstructorLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn constructs_a_temporary_and_returns_the_constant() {
        Diff::new(entry!(0x00d4_9550, sdk::support_93_constructs_a_temporary_and_returns_the_constant::constructs_a_temporary_and_returns_the_constant() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = constructor_double(e, 0x00c9_ce00, 0x0a0b_0c0d);
args![].to_vec()
}).run().assert_same();
    }
}

mod hkpstorageextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_triangle_storage_constructor_empties_all_eight_arrays() {
        Diff::new(entry!(0x00d4_aef0, sdk::hkpstorageextendedmeshshape::the_triangle_storage_constructor_empties_all_eight_arrays(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x68);
        for i in 0..0x1a {
            e.mem.set_u32(this + 4 * i, 0xdead_beef);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_93_copies_the_object_and_its_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn copies_the_object_and_its_records() {
        Diff::new(entry!(0x00d4_bab0, sdk::support_93_copies_the_object_and_its_records::copies_the_object_and_its_records(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00dc_d310,0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0104_d000, 0x1000);

        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, 0x0900_00f2);
        e.mem.set_u32(vtable + 0x10, 0x0900_00f3);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_00f2, |e, a| {
            let bytes = e.mem.u32(a[1]) + 6;
            e.mem.set_u32(a[1], bytes);
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        e.register(0x0900_00f3, |_, _| Ret::default());
        let seen = Rc::new(RefCell::new(Vec::<(u32, Vec<u32>)>::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00dc_d310, move |_, a| {
            log.borrow_mut().push((0x00dc_d310, a.to_vec()));
            Ret::default()
        });
        let log = Rc::clone(&seen);
        e.register_double(0x00d4_b480, move |_, a| {
            log.borrow_mut().push((0x00d4_b480, a.to_vec()));
            Ret::default()
        });
        let source = e.mem.alloc(0x100);
        e.mem.set_u32(source + 0x30, 0x4141);
        e.mem.set_f32(source + 0x50, 2.5);
        e.mem.set_u32(source + 8, 0x8888);
        e.mem.set_u8(source + 0x14, 9);
        e.mem.set_u8(source + 0x4c, 7);
        for lane in 0..4 {
            e.mem.set_f32(source + 0x20 + lane * 4, 1.0 + lane as f32);
        }
        let records = e.mem.alloc(0x38 * 2);
        e.mem.set_u32(source + 0x34, records);
        e.mem.set_u32(source + 0x38, 2);
        let values = e.mem.alloc(0x10);
        for index in 0..3u32 {
            e.mem.set_u16(values + index * 2, 0x40 + index as u16);
        }
        e.mem.set_u32(source + 0x40, values);
        e.mem.set_u32(source + 0x44, 3);
        let this = e.mem.alloc(0x100);
args![this, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn makes_six_empty_arrays() {
        Diff::new(entry!(0x00d4_bbb0, sdk::support_93_copies_the_object_and_its_records::makes_six_empty_arrays(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_u32(this + word * 4, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpmotoraction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine) {
        let allocator = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0002);
        e.register(0x0900_0002, |e, _| Ret {
            eax: e.mem.alloc(0x40),
            ..Ret::default()
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }
    fn single_array(e: &mut Engine, count: u32, entity: u32) -> u32 {
        let array = e.mem.alloc(8);
        let elements = e.mem.alloc(4);
        e.mem.set_u32(elements, entity);
        e.mem.set_u32(array, elements);
        e.mem.set_u32(array + 4, count);
        array
    }
    #[test]
    fn hkp_motor_action_clone() {
        Diff::new(
            entry!(0x00d4_d7f0, sdk::hkpmotoraction::hkp_motor_action_clone(Ptr, Ptr, Ptr) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_allocator(e);
            let this = e.mem.alloc(0x40);
            let two = single_array(e, 2, 1);
            let _one = single_array(e, 1, 1);
            let none = single_array(e, 0, 0);
            args![this, two, none].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpangulardashpotaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE_THRESHOLD: u32 = 0x0101_7d00;
    const CONJUGATE_MASK: u32 = 0x010c_4c00;
    const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
    const NEGATE_MASK: u32 = 0x010c_44d0;
    const QUATERNION_GET_ANGLE: u32 = 0x00c7_4c20;
    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
    const TIME_SCALE: u32 = 0x0101_79e0;
    fn apply_setup(e: &mut Engine, angle: f64) -> (u32, u32, u32, u32, Operands) {
        let operands = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&operands);
        let mut count = 0;
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            recorded.borrow_mut().push(floats(e, a[2]));
            let values: [f32; 4] = if count == 0 {
                [0.5, 1.0, 1.5, 2.0]
            } else {
                [0.25, 0.5, 0.75, 1.0]
            };
            count += 1;
            set_floats(e, a[0], &values);
            Ret::default()
        });
        e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
            st0: angle,
            ..Ret::default()
        });
        e.register_double(ENTITY_ACTIVATE, |_, _| Ret::default());
        e.register_double(IMPULSE_DOUBLE, |_, _| Ret::default());
        e.mem.set_f64(TIME_SCALE, 200.0);
        e.mem.set_f32(ANGLE_THRESHOLD, 0.001);
        for lane in 0..4 {
            e.mem.set_u32(
                CONJUGATE_MASK + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem.set_u32(NEGATE_MASK + 4 * lane, 0x8000_0000);
        }
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0x54, IMPULSE_DOUBLE);
        let mut bodies = [0u32; 2];
        for body in &mut bodies {
            *body = e.mem.alloc(0x200);
            e.mem.set_u32(*body + 0xe0, table);
        }
        set_floats(e, bodies[0] + 0x1c0, &[1.0, 2.0, 3.0, 4.0]);
        set_floats(e, bodies[1] + 0x1c0, &[0.5, 0.5, 0.5, 0.5]);
        let action = e.mem.alloc(0x40);
        e.mem.set_u32(action + 0x18, bodies[0]);
        e.mem.set_u32(action + 0x1c, bodies[1]);
        set_floats(e, action + 0x20, &[9.0, 8.0, 7.0, 6.0]);
        e.mem.set_f32(action + 0x30, 0.5);
        e.mem.set_f32(action + 0x34, 0.25);
        let step = e.mem.alloc(0x10);
        e.mem.set_f32(step + 8, 0.5);
        (action, bodies[0], bodies[1], step, operands)
    }
    const IMPULSE_DOUBLE: u32 = 0x0900_0020;
    type Operands = Rc<RefCell<Vec<[f32; 4]>>>;
    fn floats(e: &Engine, addr: u32) -> [f32; 4] {
        std::array::from_fn(|i| e.mem.f32(addr + 4 * i as u32))
    }
    fn set_floats(e: &mut Engine, addr: u32, values: &[f32]) {
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *value);
        }
    }
    #[test]
    fn hkp_angular_dashpot_action_apply_action() {
        Diff::new(entry!(
            0x00d4_dcb0,
            sdk::hkpangulardashpotaction::hkp_angular_dashpot_action_apply_action(Ptr, u32)
        ))
        .goes_by_address(&[0x00c6_6320, 0x00c7_4c20, 0x00c9_c1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (action, _first, _second, step, _operands) = apply_setup(e, 0.5);
            args![action, step].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_93_rotates_the_first_vector_about_the_second {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
    const SQUARE_ROOT: u32 = 0x00ec_6040;
    fn store_00d4e480(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem.set_u32(at + lane as u32 * 4, word.to_bits());
        }
    }
    type Lanes = [f32; 4];
    #[test]
    fn rotates_the_first_vector_about_the_second() {
        Diff::new(entry!(0x00d4_e480, sdk::support_93_rotates_the_first_vector_about_the_second::rotates_the_first_vector_about_the_second(Ptr, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(CRT_SECOND_TRIG, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sin(),
            ..Ret::default()
        });
        e.register(SQUARE_ROOT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x180);
        store_00d4e480(e, this + 0x140, [1.0, 0.0, 0.0, 0.0]);
        store_00d4e480(e, this + 0x150, [0.0, 1.0, 0.0, 0.0]);
args![this, 0.5f32].to_vec()
}).run().assert_same();
    }
}

mod hkpstiffspringconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hkp_stiff_spring_constraint_data_construct() {
        Diff::new(entry!(0x00d4_f0f0, sdk::hkpstiffspringconstraintdata::hkp_stiff_spring_constraint_data_construct(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x50);
        for offset in (0..0x50).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_93_and_copy_the_vectors_out {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn and_copy_the_vectors_out() {
        Diff::new(entry!(
            0x00d4_f7f0,
            sdk::support_93_and_copy_the_vectors_out::and_copy_the_vectors_out(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            for word in 0..0x20u32 {
                e.mem.set_u32(this + 0x20 + word * 4, 0x100 + word);
            }
            let out = e.mem.alloc(0x40);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpprismaticconstraintdata {
    const HALF_F32: u32 = 0x0101_6248;
    const THREE_F32: u32 = 0x0101_7718;
    const ZERO_F32: u32 = 0x0101_1d78;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    #[test]
    fn prismatic_set_motor() {
        Diff::new(entry!(
            0x00d4_f850,
            sdk::hkpprismaticconstraintdata::prismatic_set_motor(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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

            let data = e.mem.alloc(0x100);
            args![data, 0x1111u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn prismatic_get_constraint_info() {
        Diff::new(entry!(
            0x00d4_f880,
            sdk::hkpprismaticconstraintdata::prismatic_get_constraint_info(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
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

            let data = e.mem.alloc(0x100);
            args![data, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintconstructionkit {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;

    #[test]
    fn hkp_constraint_construction_kit_begin() {
        Diff::new(entry!(
            0x00d5_1720,
            sdk::hkpconstraintconstructionkit::hkp_constraint_construction_kit_begin(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d5_04f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00d5_04f0, |_, a| Ret {
                eax: a[0] + 0x1000,
                ..Ret::default()
            });
            let data = e.mem.alloc(8);
            let kit = e.mem.alloc(0x20);
            for offset in (0..0x20).step_by(4) {
                e.mem.set_u32(kit + offset, 0xffff_ffff);
            }
            args![kit, data].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkphingelimitsdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const IS_ORTHONORMAL: u32 = 0x00cb_2e70;
    const MAX_ANGLE_LIMIT: u32 = 0x0102_b3c8;
    const MIN_ANGLE_LIMIT: u32 = 0x0106_b648;
    #[test]
    fn hkp_hinge_limits_data_get_constraint_info() {
        Diff::new(entry!(
            0x00d5_2f10,
            sdk::hkphingelimitsdata::hkp_hinge_limits_data_get_constraint_info(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(GET_CONSTRAINT_INFO_UTIL, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![0x4000u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_hinge_limits_data_is_valid() {
        Diff::new(entry!(0x00d5_2f50, sdk::hkphingelimitsdata::hkp_hinge_limits_data_is_valid(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.register_double(IS_ORTHONORMAL, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let out = e.mem.alloc(4);
args![0x4000u32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_hinge_limits_data_construct() {
        Diff::new(entry!(0x00d5_2fc0, sdk::hkphingelimitsdata::hkp_hinge_limits_data_construct(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(MIN_ANGLE_LIMIT, 0xc049_0fdb);
        e.mem.set_u32(MAX_ANGLE_LIMIT, 0x7f80_0001);
        let this = e.mem.alloc(0xa0);
        for word in 0..40 {
            e.mem.set_u32(this + 4 * word, 0x5a5a_5a5a);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpballandsocketconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const DEFAULT_MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;
    const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
    #[test]
    fn hkp_ball_and_socket_constraint_data_set_in_body_space() {
        Diff::new(entry!(0x00d5_41b0, sdk::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_set_in_body_space(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let data = e.mem.alloc(0x50);
        let pivots = e.mem.alloc(0x20);
        for (i, word) in [1u32, 0x7fa0_0000, 3, 4, 5, 6, 0xffff_ffff, 8]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(pivots + 4 * i as u32, word);
        }
args![data, pivots, pivots + 0x10].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_ball_and_socket_constraint_data_set_max_linear_impulse() {
        Diff::new(entry!(0x00d5_41d0, sdk::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_set_max_linear_impulse(Ptr, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let data = e.mem.alloc(0x50);
args![data, 12.5f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_ball_and_socket_constraint_data_get_constraint_info() {
        Diff::new(entry!(0x00d5_4210, sdk::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_get_constraint_info(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register_double(GET_CONSTRAINT_INFO_UTIL, |_, _| Ret::default());
        let data = e.mem.alloc(0x50);
        let info = e.mem.alloc(0x10);
args![data, info].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_ball_and_socket_constraint_data_construct() {
        Diff::new(entry!(0x00d5_4290, sdk::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_construct(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let seen = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&seen);
        e.register_double(UFLOAT8_ASSIGN, move |e, a| {
            recorded.borrow_mut().push(e.mem.f32(a[1]));
            Ret::default()
        });
        e.mem.set_u32(DEFAULT_MAX_LINEAR_IMPULSE, 0x7fa0_0001);
        let data = e.mem.alloc(0x50);
        for offset in (0..0x50).step_by(4) {
            e.mem.set_u32(data + offset, 0xffff_ffff);
        }


        let _block = e.next_stack_local(0x20);
args![data].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppbvtreeshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REFERENCED_CALC_STATISTICS: u32 = 0x00c9_0360;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const COLLECTOR_SLOT: u32 = 0x0900_0301;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            sink.borrow_mut().push(row);
            Ret::default()
        });
    }
    fn object_with_slot(e: &mut Engine, slot: u32, target: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + slot, target);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }
    const CHILD_SLOT: u32 = 0x0900_0302;
    const FREE_SLOT: u32 = 0x0900_0303;
    fn install_router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    #[test]
    fn hkp_mopp_bv_tree_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00d5_4300,
            sdk::hkpmoppbvtreeshape::hkp_mopp_bv_tree_shape_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_0360])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            log_double(e, COLLECTOR_SLOT, &log, 1);
            log_double(e, REFERENCED_CALC_STATISTICS, &log, 2);
            let collector = object_with_slot(e, 0xc, COLLECTOR_SLOT);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x14, 0xc0de);
            e.mem.set_u32(this + 0x34, 0xc41d);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_bv_tree_shape_calc_size_for_spu() {
        Diff::new(entry!(0x00d5_4440, sdk::hkpmoppbvtreeshape::hkp_mopp_bv_tree_shape_calc_size_for_spu(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let size = Rc::new(RefCell::new(0x80i32));
        let answer = Rc::clone(&size);
        let sink = Rc::clone(&log);
        e.register_double(CHILD_SLOT, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret {
                eax: *answer.borrow() as u32,
                ..Ret::default()
            }
        });
        let child = object_with_slot(e, 0x18, CHILD_SLOT);
        let code = e.mem.alloc(0x40);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, code);
        e.mem.set_u32(this + 0x34, child);
args![this, 0x77u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_base_constructor_copies_the_code_header() {
        Diff::new(entry!(0x00d5_4490, sdk::hkpmoppbvtreeshape::the_base_constructor_copies_the_code_header(Ptr, u32, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        log_double(e, ADD_REFERENCE, &log, 1);
        let code = e.mem.alloc(0x40);
        for word in 0..16u32 {
            e.mem.set_u32(code + 4 * word, 0x100 + word);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 0x10, 9);
args![this, 7u32, code].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_shape_constructor_wraps_the_base_and_references_the_child() {
        Diff::new(entry!(0x00d5_44f0, sdk::hkpmoppbvtreeshape::the_shape_constructor_wraps_the_base_and_references_the_child(Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00d5_4490]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let sink = Rc::clone(&log);
        e.register_double(0x00d5_4490, move |e, a| {
            sink.borrow_mut().push(vec![1, a[0], a[1], a[2]]);

            e.mem.set_u32(a[0], VTABLE_BV_TREE_BASE);
            Ret::default()
        });
        log_double(e, ADD_REFERENCE, &log, 2);
        let this = e.mem.alloc(0x40);
args![this, 0xc41du32, 0xc0deu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_mopp_bv_tree_shape_base_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d5_48f0, sdk::hkpmoppbvtreeshape::hk_mopp_bv_tree_shape_base_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        let _allocator = install_router(e);
        log_double(e, REMOVE_REFERENCE, &log, 1);
        log_double(e, FREE_SLOT, &log, 2);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, 0xc0de);
        e.mem.set_u16(this + 4, 0x40);
args![this, 0xfeu32].to_vec()
}).run().assert_same();
    }
}

mod hkpplaneshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const ONES: u32 = 0x010e_c7f0;
    const REFERENCED_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
    const CALC_AABB: u32 = 0x00d2_6230;
    #[test]
    fn plane_shape_calc_content_statistics() {
        Diff::new(entry!(0x00d5_4f80, sdk::hkpplaneshape::plane_shape_calc_content_statistics(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
        }


        e.register(REFERENCED_CALC_CONTENT_STATISTICS, |_, _| Ret {
            eax: 0x55,
            ..Ret::default()
        });
args![0x1000u32, 0x2000u32, 0x3000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn plane_shape_get_aabb_impl() {
        Diff::new(entry!(
            0x00d5_52c0,
            sdk::hkpplaneshape::plane_shape_get_aabb_impl(Ptr, u32, f32, u32)
        ))
        .goes_by_address(&[0x00d2_6230])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x010e_c000, 0x0101_7000, 0x010c_7000, 0x0126_8000] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(HALF_VECTOR + 4 * lane, 0.5);
            }

            e.register(CALC_AABB, |_, _| Ret::default());
            let shape = e.mem.alloc(0x40);
            args![shape, 0x4000u32, f32::from_bits(0x7f80_0001), 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_the_count_is_computed_once_and_cached {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const COUNT_CHILD_SHAPES: u32 = 0x00d1_f1e0;
    #[test]
    fn the_count_is_computed_once_and_cached() {
        Diff::new(entry!(0x00d5_54a0, sdk::support_94_the_count_is_computed_once_and_cached::the_count_is_computed_once_and_cached(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let calls = Rc::new(RefCell::new(0));
        let counter = Rc::clone(&calls);
        e.register_double(COUNT_CHILD_SHAPES, move |_, _| {
            *counter.borrow_mut() += 1;
            Ret {
                eax: 7,
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x100);
        e.mem.set_i32(this + 0xd0, -1);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn copies_the_vector() {
        Diff::new(entry!(
            0x00d5_54c0,
            sdk::support_94_the_count_is_computed_once_and_cached::copies_the_vector(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            let source = e.mem.alloc(0x10);
            for lane in 0..4 {
                e.mem.set_u32(source + lane * 4, 0x7fc0_0000 + lane);
            }
            args![this, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpextendedmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
    const LANE_MASK: u32 = 0x010c_4c10;
    const TRIANGLE_RADIUS: u32 = 0x011b_153c;
    const CALC_AABB: u32 = 0x00d2_6230;
    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
    const ANSWER_DOUBLE: u32 = 0x0900_0530;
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
    fn shape_list(e: &mut Engine, children: &[u32]) -> u32 {
        let list = e.mem.alloc(4 * children.len() as u32 + 4);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(list + 4 * index as u32, *child);
        }
        list
    }
    fn put(e: &mut Engine, address: u32, words: &[u32]) {
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * i as u32, *word);
        }
    }
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }
    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn reserve_double(e: &mut Engine, log: &CallLog) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    fn router(e: &mut Engine, log: &CallLog) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SIZED_ALLOC_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(log);
        e.register_double(SIZED_ALLOC_DOUBLE, move |e, a| {
            let wanted = e.mem.u32(a[1]);
            sink.borrow_mut().push((SIZED_ALLOC_DOUBLE, vec![wanted]));
            e.mem.set_u32(a[1], wanted + 4);
            Ret {
                eax: e.mem.alloc(wanted + 4),
                ..Ret::default()
            }
        });
        record(e, log, FREE_DOUBLE, 0);
        allocator
    }
    const FREE_DOUBLE: u32 = 0x0900_0510;
    const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;
    #[test]
    fn checks_each_child_answer_against_the_kind_limit() {
        Diff::new(entry!(0x00d5_5a90, sdk::hkpextendedmeshshape::checks_each_child_answer_against_the_kind_limit(Ptr, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
        e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
        for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
            e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
        }

        let shape = new_shape(e, 0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x18, ANSWER_DOUBLE);
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child, vtable);
        let subparts = e.mem.alloc(0x40);
        let list = shape_list(e, &[child]);
        e.mem.set_u32(subparts + 0x14, list);
        e.mem.set_u32(subparts + 0x18, 1);
        e.mem.set_u32(shape + 0xc0, subparts);
args![shape, 5u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn passes_the_extents_and_the_quieted_tolerance_to_calc_aabb() {
        Diff::new(entry!(
            0x00d5_6040,
            sdk::hkpextendedmeshshape::passes_the_extents_and_the_quieted_tolerance_to_calc_aabb(
                Ptr, u32, f32, u32
            )
        ))
        .goes_by_address(&[0x00d2_6230])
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

            let log = new_log();
            record(e, &log, CALC_AABB, 0);
            let shape = e.mem.alloc(0x100);
            args![shape, 0x4000u32, 0x7f80_0001u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn builds_the_welding_offsets_then_stores_the_info() {
        Diff::new(entry!(
            0x00d5_6070,
            sdk::hkpextendedmeshshape::builds_the_welding_offsets_then_stores_the_info(
                Ptr, u32, u16
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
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

            let log = new_log();
            let _allocator = router(e, &log);
            reserve_double(e, &log);
            let shape = new_shape(e, 2);
            let subparts = e.mem.alloc(0xc0);
            e.mem.set_u32(shape + 0xb4, subparts);
            e.mem.set_u32(subparts + 0x14, 2);
            e.mem.set_u32(subparts + 0x60 + 0x14, 3);
            args![shape, 0x0100_0002u32, 0x1234u16].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise() {
        Diff::new(entry!(0x00d5_6200, sdk::hkpextendedmeshshape::clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(Ptr, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
        e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
        for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
            e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
        }

        let log = new_log();
        let _allocator = router(e, &log);
        reserve_double(e, &log);
        let shape = new_shape(e, 1);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(shape + 0xcc, data);
        e.mem.set_u32(shape + 0xd0, 3);
        e.mem.set_u32(shape + 0xd4, 4);
args![shape, 6u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_shapes_and_frees_an_owned_list() {
        Diff::new(entry!(
            0x00d5_6800,
            sdk::hkpextendedmeshshape::releases_the_shapes_and_frees_an_owned_list(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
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

            let log = new_log();
            let _allocator = router(e, &log);
            record(e, &log, REFERENCED_OBJECT_RELEASE, 0);
            let (first, third) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
            let subpart = e.mem.alloc(0x40);
            let list = shape_list(e, &[first, 0, third]);
            e.mem.set_u32(subpart + 0x14, list);
            e.mem.set_u32(subpart + 0x18, 3);
            e.mem.set_u32(subpart + 0x1c, 3);
            args![subpart].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_functions_copy_the_subpart_words() {
        Diff::new(entry!(
            0x00d5_7090,
            sdk::hkpextendedmeshshape::copy_functions_copy_the_subpart_words(u32, u32)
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

            let source = e.mem.alloc(0x60);
            for i in 0..24 {
                e.mem.set_u32(source + 4 * i, 0x1000 + i);
            }
            let dest = e.mem.alloc(0x70);
            args![dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpcylindershape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CYLINDER_RADIUS: u32 = 0x14;
    const EPSILON: u32 = 0x0104_da4c;
    const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;
    const FOUR_DOUBLE: u32 = 0x0101_db80;
    const HALF: u32 = 0x0101_6248;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const ID_ANGLE_SCALE: u32 = 0x011b_5be4;
    const INDEX_BIAS: u32 = 0x0103_c7c8;
    const INDEX_OFFSET: u32 = 0x011b_5be8;
    const INDEX_SLOPE: u32 = 0x011b_5be0;
    const LANE_MASK: u32 = 0x010c_bfc0;
    const LARGE_DISTANCE: u32 = 0x0104_da48;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ONES: u32 = 0x010e_c7f0;
    const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;
    const THREE: u32 = 0x0101_7718;
    const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;
    const ZERO: u32 = 0x0101_1d78;
    const CONVEX_RADIUS: u32 = 0x10;
    const DIRECTION_U: u32 = 0x40;
    const DIRECTION_V: u32 = 0x50;
    const RADIUS_FACTOR: u32 = 0x18;
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    fn cylinder(e: &mut Engine, convex_radius: f32, factor: f32) -> Ptr {
        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CONVEX_RADIUS, convex_radius);
        e.mem.set_f32(this + CYLINDER_RADIUS, 1.0);
        e.mem.set_f32(this + RADIUS_FACTOR, factor);
        store_vec(e, this + VERTEX_A, [0.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + VERTEX_B, [0.0, 0.0, 2.0, 0.0]);
        store_vec(e, this + DIRECTION_U, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, this + DIRECTION_V, [0.0, 1.0, 0.0, 0.0]);
        Ptr::new(this)
    }
    #[test]
    fn hkp_cylinder_shape_get_cylinder_radius() {
        Diff::new(entry!(0x00d5_71a0, sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(EPSILON, f32::from_bits(0x3400_0000));
        e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
        e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
        e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
        e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
        e.set_global(INDEX_OFFSET, -1.0f32);
        e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
        e.set_global(HALF_DOUBLE, 0.5f64);
        e.set_global(FOUR_DOUBLE, 4.0f64);
        e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
        e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
            e.mem
                .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
        }

        let this = e.mem.alloc(0x60);
        e.mem.set_f32(this + CYLINDER_RADIUS, 0.75);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl() {
        Diff::new(entry!(
            0x00d5_76d0,
            sdk::hkpcylindershape::hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl(
                Ptr, Ptr, i32, Ptr
            )
        ))
        .goes_by_address(&[0x00ed_2808, 0x00ed_2795, 0x00ed_5ae4, 0x00ed_5abb])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.1, 1.0);
            let ids = e.mem.alloc(8);
            e.mem.set_u16(ids, 0xf1);
            e.mem.set_u16(ids + 2, 0);
            let out = e.mem.alloc(0x20);
            args![this, ids, 2i32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_cylinder_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00d5_7870,
            sdk::hkpcylindershape::hkp_cylinder_shape_get_first_vertex(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(EPSILON, f32::from_bits(0x3400_0000));
            e.set_global(LARGE_DISTANCE, f32::from_bits(0x7f7f_ffee));
            e.set_global(TINY_LENGTH_SQUARED, f32::from_bits(0x2880_0000));
            e.set_global(INDEX_SLOPE, f32::from_bits(0x402b_fe8d));
            e.set_global(ID_ANGLE_SCALE, f32::from_bits(0x3ebe_8495));
            e.set_global(INDEX_OFFSET, -1.0f32);
            e.set_global(INDEX_BIAS, f64::from_bits(0x3fa9_9999_a000_0000));
            e.set_global(HALF_DOUBLE, 0.5f64);
            e.set_global(FOUR_DOUBLE, 4.0f64);
            e.set_global(ROOT_HALF_DOUBLE, f64::from_bits(0x3fe6_a09e_6000_0000));
            e.set_global(EXTENT_LIMIT_DOUBLE, f64::from_bits(0x3ff0_28f5_c000_0000));
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
                e.mem
                    .set_u32(LANE_MASK + 4 * lane, if lane < 3 { 0xffff_ffff } else { 0 });
            }

            let this = cylinder(e, 0.0, 1.0);
            let out = e.mem.alloc(16);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconvexverticesshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const AABB_CENTRE: u32 = 0x30;
    const BEST_INITIAL_SOURCE: u32 = 0x0104_e148;
    const HALF: u32 = 0x0101_6248;
    const LANE_NUMBERS: u32 = 0x010d_9fe0;
    const LANE_STEP: u32 = 0x010d_0fa0;
    const MINUS_ONE: u32 = 0x0101_2054;
    const NUM_VERTICES: u32 = 0x4c;
    const RADIUS: u32 = 0x10;
    const ROTATED_VERTICES: u32 = 0x40;
    const ROTATED_VERTICES_SIZE: u32 = 0x44;
    const THREE: u32 = 0x0101_7718;
    const ZERO: u32 = 0x0101_1d78;
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type Vec4 = [f32; 4];
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CALC_AABB: u32 = 0x00cb_eaf0;
    const HALF_VECTOR: u32 = 0x010c_71d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const SIGN_MASK: u32 = 0x010c_44d0;
    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    fn hull(e: &mut Engine) -> Ptr {
        let this = e.mem.alloc(0x70);
        let data = e.mem.alloc(0x60);
        store_vec(e, data, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, data + 0x10, [0.0, 0.0, 1.0, 0.0]);
        store_vec(e, data + 0x20, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, data + 0x30, [2.0, -1.0, 0.0, 0.0]);
        store_vec(e, data + 0x40, [3.0, -2.0, 0.0, 0.0]);
        store_vec(e, data + 0x50, [4.0, -3.0, 0.0, 0.0]);
        e.mem.set_u32(this + ROTATED_VERTICES, data);
        e.mem.set_u32(this + ROTATED_VERTICES_SIZE, 2);
        e.mem.set_u32(this + NUM_VERTICES, 6);
        e.mem.set_f32(this + RADIUS, 0.25);
        store_vec(e, this + AABB_CENTRE, [1.0, 2.0, 3.0, 4.0]);
        Ptr::new(this)
    }
    fn services(e: &mut Engine) -> (u32, Events) {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        let sink = Rc::clone(&events);
        e.register_double(0x0900_000c, move |e, a| {
            let size = e.mem.u32(a[1]);
            sink.borrow_mut().push(("alloc", vec![size]));
            e.mem.set_u32(a[1], size + 16);
            ret(e.mem.alloc(size + 16))
        });
        let sink = Rc::clone(&events);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(REMOVE_REFERENCE, move |_, a| {
            sink.borrow_mut().push(("release", a.to_vec()));
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(("reserve", a[1..].to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(CALC_AABB, move |e, a| {
            sink.borrow_mut().push(("aabb", a.to_vec()));
            store_vec(e, a[3], [-1.0, -2.0, -3.0, -4.0]);
            store_vec(e, a[3] + 0x10, [3.0, 2.0, 1.0, 0.0]);
            Ret::default()
        });
        let sink = Rc::clone(&events);
        e.register_double(SET_ROTATED_DIR, move |e, a| {
            sink.borrow_mut().push(("rotate", a.to_vec()));
            let rows: Vec<f32> = (0..12).map(|word| e.mem.f32(a[1] + 4 * word)).collect();
            let source = load_vec(e, a[2]);
            let rotated = std::array::from_fn(|lane| {
                source[1] * rows[4 + lane] + source[0] * rows[lane] + source[2] * rows[8 + lane]
            });
            store_vec(e, a[0], rotated);
            Ret::default()
        });
        store_vec(e, HALF_VECTOR, [0.5; 4]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        (router, events)
    }
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }
    #[test]
    fn hkp_convex_vertices_shape_get_centre_impl() {
        Diff::new(entry!(
            0x00d5_8d20,
            sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_centre_impl(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let this = hull(e);
            let out = e.mem.alloc(16);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_get_plane_equations() {
        Diff::new(entry!(0x00d5_8d50, sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_plane_equations(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = e.mem.alloc(0x70);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_get_first_vertex() {
        Diff::new(entry!(
            0x00d5_8d60,
            sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_first_vertex(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let this = hull(e);
            let data = e.mem.u32(this.addr() + ROTATED_VERTICES);
            e.mem.set_u32(data, 0x7f80_0001);
            e.mem.set_f32(data + 0x10, 5.0);
            e.mem.set_f32(data + 0x20, 6.0);
            let out = e.mem.alloc(16);
            e.mem.set_f32(out + 0xc, 9.0);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_vertices_shape_get_collision_spheres_impl() {
        Diff::new(entry!(0x00d5_8d80, sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = hull(e);
        let out = e.mem.alloc(0x60);

args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn empties_the_shape() {
        Diff::new(
            entry!(0x00d5_9710, sdk::hkpconvexverticesshape::empties_the_shape(Ptr, f32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let this = e.mem.alloc(0x70);
            for offset in (0x40..0x64).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            args![this, f32::from_bits(0x7f80_0001)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn borrows_the_blocks_and_derives_the_box() {
        Diff::new(entry!(0x00d5_9760, sdk::hkpconvexverticesshape::borrows_the_blocks_and_derives_the_box(Ptr, Ptr, i32, Ptr, u32, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(HALF, 0.5f32);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
        store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
        store_vec(e, LANE_STEP, [4.0; 4]);

        let this = e.mem.alloc(0x70);
        let bounds = e.mem.alloc(0x20);
        store_vec(e, bounds, [-2.0, -1.0, 0.0, 0.0]);
        store_vec(e, bounds + 0x10, [2.0, 3.0, 4.0, 0.0]);
args![this,
                0x1111_0000u32,
                6i32,
                0x2222_0000u32,
                3u32,
                bounds,
                0.25f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releases_the_reference_and_the_owned_storage() {
        Diff::new(entry!(
            0x00d5_9870,
            sdk::hkpconvexverticesshape::releases_the_reference_and_the_owned_storage(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.set_global(HALF, 0.5f32);
            e.set_global(ZERO, 0.0f32);
            e.set_global(THREE, 3.0f32);
            e.set_global(MINUS_ONE, -1.0f32);
            e.set_global(BEST_INITIAL_SOURCE, f32::from_bits(0xff7f_ffee));
            store_vec(e, LANE_NUMBERS, [0.5, 1.5, 2.5, 3.5]);
            store_vec(e, LANE_STEP, [4.0; 4]);

            let (_, _events) = services(e);
            let this = e.mem.alloc(0x70);
            let planes = e.mem.alloc(0x40);
            let vertices = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x60, 0xa0);
            e.mem.set_u32(this + 0x54, planes);
            e.mem.set_u32(this + 0x58, 2);
            e.mem.set_u32(this + 0x5c, 4);
            e.mem.set_u32(this + 0x40, vertices);
            e.mem.set_u32(this + 0x44, 2);
            e.mem.set_u32(this + 0x48, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod bhkgeometryutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a630;
    const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn bhk_geometry_util_compute_planes_from_vertices() {
        Diff::new(entry!(
            0x00d5_a510,
            sdk::bhkgeometryutil::bhk_geometry_util_compute_planes_from_vertices(Ptr, u32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let vertices = e.mem.alloc(8);
            e.mem.set_u32(vertices, 0xaaa0);
            e.mem.set_u32(vertices + 4, 7);
            let planes = e.mem.alloc(12);
            for (lane, value) in [0x11u32, 0x22, 0x33].into_iter().enumerate() {
                e.mem.set_u32(planes + 4 * lane as u32, value);
            }
            let seen: Seen = Rc::new(RefCell::new(vec![]));
            let seen_make = seen.clone();
            e.register_double(CREATE_CONVEX_GEOMETRY, move |e, a| {
                let mut row = vec![a[2]];
                for offset in 0..3u32 {
                    row.push(e.mem.u32(a[0] + 4 * offset));
                }

                for offset in 0..6u32 {
                    row.push(e.mem.u32(a[1] + 4 * offset));
                }
                seen_make.borrow_mut().push(row);
                for (lane, value) in [0x101u32, 0x202, 0x303].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * lane as u32, value);
                }
                Ret::default()
            });
            let seen_free = seen.clone();
            e.register_double(GEOMETRY_DESTRUCTOR, move |e, a| {
                let row = (0..3u32).map(|lane| e.mem.u32(a[0] + 4 * lane)).collect();
                seen_free.borrow_mut().push(row);
                Ret::default()
            });
            args![vertices, 0x55u32, planes].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkgeometryutility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
    const CONVEX_VERTICES_FROM_PLANES: u32 = 0x00dd_6270;
    const HALF_AS_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const ONE_AS_DOUBLE: u32 = 0x0101_2070;
    const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const START_MAXIMUM: u32 = 0x010d_1010;
    const START_MINIMUM: u32 = 0x010d_1014;
    #[test]
    fn hk_geometry_utility_create_vertices_from_plane_equations() {
        Diff::new(entry!(0x00d5_a6a0, sdk::hkgeometryutility::hk_geometry_utility_create_vertices_from_plane_equations(u32, u32) -> u32)).goes_by_address(&[0x00dd_6270]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [
            0x0101_1000,
            0x0101_2000,
            0x0101_6000,
            0x0106_e000,
            0x010c_4000,
            0x010d_1000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(HALF_FLOAT, 0.5);
        e.mem.set_f32(ONE_FLOAT_UTILITY, 1.0);
        e.mem.set_f64(HALF_AS_DOUBLE, 0.5);
        e.mem.set_f64(ONE_AS_DOUBLE, 1.0);
        e.mem.set_f32(BUILD_INDICES_FLOAT, 0.75);
        e.mem.set_f32(START_MINIMUM, 1e30);
        e.mem.set_f32(START_MAXIMUM, -1e30);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        e.register(CONVEX_VERTICES_FROM_PLANES, |_, a| Ret {
            eax: a[0] + a[1],
            ..Ret::default()
        });
args![3u32, 4u32].to_vec()
}).run().assert_same();
    }
}

mod support_94_steps_the_generator_four_times {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const TWO_POW_32: u32 = 0x0109_9378;
    const TWO_POW_MINUS_32: u32 = 0x0102_29c0;
    #[test]
    fn steps_the_generator_four_times() {
        Diff::new(entry!(
            0x00d5_d660,
            sdk::support_94_steps_the_generator_four_times::steps_the_generator_four_times(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(TWO_POW_32, 0x4f80_0000);
            e.mem.set_f64(TWO_POW_MINUS_32, 2.0f64.powi(-32));
            let this = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 12345);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_inserts_overwrites_and_probes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const EMPTY_KEY: u32 = 0xffff_ffff;
    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
    fn home(key: u32) -> u32 {
        (key >> 4).wrapping_mul(HASH_MULTIPLIER) & 7
    }
    fn map(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x10);
        let table = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(table + slot * 16, EMPTY_KEY);
        }
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 8, 7);
        (this, table)
    }
    #[test]
    fn inserts_overwrites_and_probes() {
        Diff::new(entry!(
            0x00d5_f480,
            sdk::support_94_inserts_overwrites_and_probes::inserts_overwrites_and_probes(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(0x00d5_f670, |_, _| Ret::default());
            let (this, _table) = map(e);

            let first_key = 0x40u32;
            let _second_key = (0x41u32..0x1000)
                .map(|k| k << 4)
                .find(|k| home(*k) == home(first_key))
                .unwrap();
            args![this, 0x7777u32, first_key, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_frees_the_table_when_it_owns_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn allocator(e: &mut Engine) -> (u32, Log) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, 0x0900_0141);
        e.mem.set_u32(vtable + 8, 0x0900_0142);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0141, move |e, a| {
            allocations.borrow_mut().push((0x0900_0141, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0142, move |_, a| {
            frees.borrow_mut().push((0x0900_0142, a.to_vec()));
            Ret::default()
        });
        (allocator, log)
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn frees_the_table_when_it_owns_it() {
        Diff::new(entry!(
            0x00d5_f640,
            sdk::support_94_frees_the_table_when_it_owns_it::frees_the_table_when_it_owns_it(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (allocator, _log) = allocator(e);
            e.register(0x00dc_3980, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x7000);
            e.mem.set_u32(this + 4, 5);
            e.mem.set_u32(this + 8, 7);
            args![this, allocator].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkstopwatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SYSTEM_CLOCK: u32 = 0x0126_9cc0;
    fn clock(e: &mut Engine, counter: u64, rate: u64) {
        e.map(0x0126_9000, 0x1000);
        e.register_double(0x0b00_000c, move |_, _| Ret {
            eax: counter as u32,
            edx: (counter >> 32) as u32,
            ..Ret::default()
        });
        e.register_double(0x0b00_0010, move |_, _| Ret {
            eax: rate as u32,
            edx: (rate >> 32) as u32,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0b00_000c);
        e.mem.set_u32(vtable + 0x10, 0x0b00_0010);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(SYSTEM_CLOCK, object);
    }
    #[test]
    fn hk_stopwatch_divide64() {
        Diff::new(entry!(0x00d6_0550, sdk::hkstopwatch::hk_stopwatch_divide64(u64, u64) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 3, u32::MAX]),
                engine_core::typed::diff::Input::Of(&[0, 1, 3, u32::MAX]),
            ])
            .setup(|_, c| args![c.word(0) as u64, c.word(1) as u64].to_vec())
            .run()
            .assert_same();
    }

    #[test]
    fn hk_stopwatch_get_tick_counter() {
        Diff::new(entry!(0x00d6_0570, sdk::hkstopwatch::hk_stopwatch_get_tick_counter() -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                clock(e, 0x1_2345_6789, 0x2_0000_0001);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkserverprocesshandler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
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
    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;
    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;
    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;
    const ROUTER_REGISTER: u32 = 0x00dd_9600;
    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;
    const STRING_LEN: u32 = 0x00cb_10d0;
    const PROCESS_REGISTRY: u32 = 0x0126_9cd0;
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
    const VCALL_THIS: u32 = 0x7777_0000;
    fn consume_setup(e: &mut Engine, ok: bool) -> (u32, u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x14u32, 0x18] {
            let l = Rc::clone(&log);
            e.register_double(0x0b10_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
        }
        let handler = object_with_slots(e, &[(0x14, 0x0b10_0014), (0x18, 0x0b10_0018)]);

        let this = handler + 4;
        let archive = e.mem.alloc(8);
        e.mem.set_u32(this + 8, archive);
        e.register_double(IARCHIVE_READ_ARRAY_GENERIC, |e, a| {
            e.mem.set_u32(a[1], 0x1234_5678);
            Ret::default()
        });
        e.register_double(IARCHIVE_IS_OK, move |e, a| {
            e.mem.set_u8(a[1], u8::from(ok));
            answer(a[1])
        });
        (this, archive, log)
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn gives_the_command_table_and_count() {
        Diff::new(entry!(
            0x00d6_0bf0,
            sdk::hkserverprocesshandler::gives_the_command_table_and_count(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let (table, count) = (e.mem.alloc(4), e.mem.alloc(4));
            args![VCALL_THIS, table, count].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_server_process_handler_consume_command() {
        Diff::new(entry!(
            0x00d6_0c10,
            sdk::hkserverprocesshandler::hk_server_process_handler_consume_command(u32, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let (this, _, _log) = consume_setup(e, false);
            args![this, 0xc2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registers_every_known_process_name_with_its_index() {
        Diff::new(entry!(0x00d6_0d80, sdk::hkserverprocesshandler::registers_every_known_process_name_with_its_index(u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        let seen: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&seen);
        e.register_double(0x0b30_0004, move |_, a| {
            l.borrow_mut().push((0, a[1..].to_vec()));
            Ret::default()
        });
        let this = object_with_slots(e, &[(0, 0)]);
        let handler_part = object_with_slots(e, &[(4, 0x0b30_0004)]);

        let vtable = e.mem.u32(handler_part);
        e.mem.set_u32(this + 8, vtable);

        let registry = e.mem.alloc(0x20);
        let entries = e.mem.alloc(36);
        for (i, name) in [0xa001u32, 0xb000, 0xc001].iter().enumerate() {
            e.mem.set_u32(entries + 12 * i as u32, *name);
        }
        e.mem.set_u32(registry + 0xc, entries);
        e.mem.set_u32(registry + 0x10, 3);
        e.mem.set_u32(PROCESS_REGISTRY, registry);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_94_answers_the_registered_process_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_1210, sdk::support_94_answers_the_registered_process_id::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(0x0126_9cd0, 0x1111u32);

        e.set_global(0x0126_8fb8, 0xabcdu32);
args![0x99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn passes_the_name_to_the_factory() {
        Diff::new(entry!(0x00d6_1240, sdk::support_94_answers_the_registered_process_id::passes_the_name_to_the_factory(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(0x0126_9cd0, 0x1111u32);

        e.register(0x00dd_9270, |_, a| Ret {
            eax: a[0] ^ a[1],
            ..Ret::default()
        });
args![0x99u32, 0x2222u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn passes_the_index_to_the_factory() {
        Diff::new(entry!(0x00d6_1250, sdk::support_94_answers_the_registered_process_id::passes_the_index_to_the_factory(Ptr, u32) -> u32)).goes_by_address(&[0x00dd_9240]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(0x0126_9cd0, 0x1111u32);

        e.register(0x00dd_9240, |_, a| Ret {
            eax: a[0] + a[1],
            ..Ret::default()
        });
args![0x99u32, 0x2222u32].to_vec()
}).run().assert_same();
    }
}

mod support_94_answers_minus_one_when_the_search_finds_nothing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn string_object_00d61470(e: &mut Engine, text: &[u8]) -> (u32, u32) {
        let buffer = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(buffer, text);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, buffer);
        e.mem.set_u32(object + 4, text.len() as u32);
        (object, buffer)
    }

    #[test]
    fn answers_minus_one_when_the_search_finds_nothing() {
        Diff::new(entry!(0x00d6_1480, sdk::support_94_answers_minus_one_when_the_search_finds_nothing::answers_minus_one_when_the_search_finds_nothing(Ptr, u32, u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _) = string_object_00d61470(e, b"hello");
        e.register(0x00cb_1130, |_, _| Ret::default());
args![object, 0x7au32, 0u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn tells_whether_the_other_string_starts_the_text() {
        Diff::new(entry!(0x00d6_1560, sdk::support_94_answers_minus_one_when_the_search_finds_nothing::tells_whether_the_other_string_starts_the_text(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _) = string_object_00d61470(e, b"hello");
        let (_, prefix) = string_object_00d61470(e, b"hel");
        let (_, _whole) = string_object_00d61470(e, b"hello");
        let (_, _longer) = string_object_00d61470(e, b"hello!");
        let (_, _different) = string_object_00d61470(e, b"help");
        let (_, _empty) = string_object_00d61470(e, b"");
args![object, prefix].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removes_bytes_from_the_front() {
        Diff::new(entry!(0x00d6_17d0, sdk::support_94_answers_minus_one_when_the_search_finds_nothing::removes_bytes_from_the_front(Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _buffer) = string_object_00d61470(e, b"abcdef");
args![object, 2i32].to_vec()
}).run().assert_same();
    }
}

mod support_94_clears_then_appends_the_join {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_APPEND_JOIN: u32 = 0x00d6_1e30;
    const STRING_CLEAR: u32 = 0x00d6_1cc0;
    const STRING_ASSIGN: u32 = 0x00d6_1c10;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, log: &Log, address: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn clears_then_appends_the_join() {
        Diff::new(entry!(
            0x00d6_1f30,
            sdk::support_94_clears_then_appends_the_join::clears_then_appends_the_join(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, STRING_CLEAR);
            record(e, &log, STRING_APPEND_JOIN);
            args![0x100u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sets_up_inline_storage_and_assigns_the_text() {
        Diff::new(entry!(0x00d6_23a0, sdk::support_94_clears_then_appends_the_join::sets_up_inline_storage_and_assigns_the_text(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        record(e, &log, STRING_ASSIGN);
        let this = e.mem.alloc(0x100);
        let source = e.mem.alloc(4);
        e.mem.set_u32(source, 0x1235);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod support_94_adds_the_adjusted_listener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00c9_3920;
    const REMOVE_LISTENER: u32 = 0x00c9_18e0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, log: &Log, address: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    #[test]
    fn adds_the_adjusted_listener() {
        Diff::new(entry!(
            0x00d6_2650,
            sdk::support_94_adds_the_adjusted_listener::adds_the_adjusted_listener(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_3920])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, ADD_LISTENER);
            args![0x2020u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removes_the_adjusted_listener() {
        Diff::new(entry!(
            0x00d6_2680,
            sdk::support_94_adds_the_adjusted_listener::removes_the_adjusted_listener(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_18e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, REMOVE_LISTENER);
            args![0x2020u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpweldingviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    const PROCESS_ID: u32 = 0x0126_8fbc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hkp_welding_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_2e60,
            sdk::hkpweldingviewer::hkp_welding_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(PROCESS_FACTORY, 0x1234u32);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                Ret {
                    eax: 0x55,
                    ..Ret::default()
                }
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn returns_the_process_id() {
        Diff::new(entry!(0x00d6_2e80, sdk::hkpweldingviewer::returns_the_process_id() -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(PROCESS_ID, 0x66u32);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_94_calls_the_slot_for_each_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn calls_the_slot_for_each_world() {
        Diff::new(entry!(
            0x00d6_2fa0,
            sdk::support_94_calls_the_slot_for_each_world::calls_the_slot_for_each_world(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, 0x0900_0011, 0);
            e.map(0x0900_0000, 0x100);
            e.mem.set_u32(0x0900_000c, 0x0900_0011);
            let this = e.mem.alloc(0x40);

            e.mem.set_u32(this + 0x18, 0x0900_0008);
            let container = e.mem.alloc(0x80);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1111);
            e.mem.set_u32(list + 4, 0x2222);
            e.mem.set_u32(container + 0x70, 2);
            e.mem.set_u32(container + 0x6c, list);
            e.mem.set_u32(this + 0x1c, container);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_94_answers_the_id_chosen_by_the_flag_byte {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SNAPSHOT_PROCESS_ID_CLEAR: u32 = 0x0126_8fc4;
    const SNAPSHOT_PROCESS_ID_SET: u32 = 0x0126_8fc0;
    #[test]
    fn answers_the_id_chosen_by_the_flag_byte() {
        Diff::new(entry!(0x00d6_3210, sdk::support_94_answers_the_id_chosen_by_the_flag_byte::answers_the_id_chosen_by_the_flag_byte(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(SNAPSHOT_PROCESS_ID_SET, 0x11u32);
        e.set_global(SNAPSHOT_PROCESS_ID_CLEAR, 0x22u32);
        let this = e.mem.alloc(0x40);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpworldmemoryviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CONSTRUCT: u32 = 0x00dd_ccb0;
    const COLLECTOR_CONSTRUCT: u32 = 0x00dd_f170;
    const STREAM_BEGIN: u32 = 0x00dd_f050;
    const STREAM_END: u32 = 0x00dd_f040;
    const STREAM_SET_FLAG: u32 = 0x00dd_f030;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_double(e: &mut Engine, log: &Log, address: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    fn viewer(e: &mut Engine, log: &Log, entries: &[u32]) -> u32 {
        let (write_hook, sink_hook) = (0x0900_0002, 0x0900_0003);
        log_double(e, log, write_hook);
        log_double(e, log, sink_hook);
        for hook in [STREAM_BEGIN, STREAM_SET_FLAG, STREAM_END] {
            log_double(e, log, hook);
        }
        let this = e.mem.alloc(0x80);
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0xc, write_hook);
        e.mem.set_u32(this + 0x20, table);
        let sink = object_with(e, &[(0x40, sink_hook)]);
        e.mem.set_u32(this + 0x10, sink);
        let world = world_with(e, entries);
        e.mem.set_u32(this + 0x1c, world);
        this
    }
    fn object_with(e: &mut Engine, hooks: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        for &(slot, target) in hooks {
            e.mem.set_u32(table + slot, target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }
    fn world_with(e: &mut Engine, entries: &[u32]) -> u32 {
        let world = e.mem.alloc(0x80);
        let array = e.mem.alloc(0x40);
        for (i, &entry) in entries.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, entry);
        }
        e.mem.set_u32(world + 0x6c, array);
        e.mem.set_u32(world + 0x70, entries.len() as u32);
        world
    }
    #[test]
    fn hkp_world_memory_viewer_construct() {
        Diff::new(entry!(0x00d6_3280, sdk::hkpworldmemoryviewer::hkp_world_memory_viewer_construct(Ptr, u32, Ptr) -> Ptr)).goes_by_address(&[0x00dd_ccb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let log: Log = Rc::default();
        log_double(e, &log, BASE_CONSTRUCT);
        log_double(e, &log, COLLECTOR_CONSTRUCT);
        let this = e.mem.alloc(0x80);
args![this, 0x1111u32, 0x2222u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn each_world_entry_goes_to_the_embedded_object() {
        Diff::new(entry!(
            0x00d6_3300,
            sdk::hkpworldmemoryviewer::each_world_entry_goes_to_the_embedded_object(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let hook = 0x0900_0001;
            let sink = Rc::clone(&log);
            e.register_double(hook, move |e, a| {
                sink.borrow_mut().push((hook, a.to_vec()));
                let world = e.mem.u32(a[0] - 0x18 + 0x1c);
                if a[1] == 0x11 {
                    e.mem.set_u32(world + 0x70, 2);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dump_writes_each_world_entry_and_hands_the_stream_data_on() {
        Diff::new(entry!(
            0x00d6_3370,
            sdk::hkpworldmemoryviewer::dump_writes_each_world_entry_and_hands_the_stream_data_on(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let this = viewer(e, &log, &[0x11, 0x22]);
            e.mem.set_u32(this + 0x34, 0x7000);
            e.mem.set_u32(this + 0x38, 12);
            args![this, 0xdeadu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_world_memory_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_3400,
            sdk::hkpworldmemoryviewer::hkp_world_memory_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                Ret {
                    eax: 0x4321,
                    ..Ret::default()
                }
            });
            e.mem.set_u32(PROCESS_FACTORY, 0x5555);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_answers_the_registered_process_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MEMORY_VIEWER_PROCESS_ID: u32 = 0x0126_8fc8;
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_3420, sdk::support_95_answers_the_registered_process_id::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(MEMORY_VIEWER_PROCESS_ID, 0x4242u32);
args![0x99u32].to_vec()
}).run().assert_same();
    }
}

mod support_95_calls_the_slot_for_each_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const WORLD_ADD_LISTENER: u32 = 0x00c9_37a0;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const WORLD_ENTITIES: u32 = 0x00c9_29e0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    fn object_array(e: &mut Engine, values: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * values.len() as u32 + 4);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, values.len() as u32);
        e.mem.set_u32(this + 0x10, values.len() as u32 + 1);
        this
    }
    #[test]
    fn calls_the_slot_for_each_world() {
        Diff::new(entry!(
            0x00d6_34e0,
            sdk::support_95_calls_the_slot_for_each_world::calls_the_slot_for_each_world(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, 0x0900_0011, 0);
            e.map(0x0900_0000, 0x100);
            e.mem.set_u32(0x0900_000c, 0x0900_0011);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x18, 0x0900_0008);
            let container = e.mem.alloc(0x80);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1111);
            e.mem.set_u32(list + 4, 0x2222);
            e.mem.set_u32(container + 0x70, 2);
            e.mem.set_u32(container + 0x6c, list);
            e.mem.set_u32(this + 0x1c, container);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registers_the_listeners_and_replays_the_entities() {
        Diff::new(entry!(0x00d6_3520, sdk::support_95_calls_the_slot_for_each_world::registers_the_listeners_and_replays_the_entities(Ptr, Ptr))).goes_by_address(&[0x00c9_37a0,0x00c9_3920,0x00c9_29e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        e.map(0x0900_0000, 0x100);

        e.mem.set_u32(0x0900_0014, 0x0900_0021);
        record(e, &log, 0x0900_0021, 0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, 0x0900_0010);
        let list = e.mem.alloc(0x40);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0xaaaa);
        e.mem.set_u32(data + 4, 0xbbbb);
        e.mem.set_u32(list + 0x20, data);
        e.mem.set_u32(list + 0x24, 2);
        record(e, &log, WORLD_ADD_LISTENER, 0);
        record(e, &log, WORLD_ADD_POST_SIMULATION_LISTENER, 0);
        record(e, &log, WORLD_ENTITIES, list);
        record(e, &log, REMOVE_REFERENCE, 0);
args![this, 0x7000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn swaps_the_last_element_into_the_hole() {
        Diff::new(entry!(
            0x00d6_3590,
            sdk::support_95_calls_the_slot_for_each_world::swaps_the_last_element_into_the_hole(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            record(e, &log, REMOVE_REFERENCE, 0);
            let this = object_array(e, &[10, 20, 30]);
            args![this, 10u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_answers_the_registered_process_id_group_156 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const VEHICLE_VIEWER_PROCESS_ID: u32 = 0x0126_8fcc;
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_3dc0, sdk::support_95_answers_the_registered_process_id_group_156::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(VEHICLE_VIEWER_PROCESS_ID, 0x4242u32);
args![0x99u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimulationislandviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn hkp_simulation_island_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_51c0,
            sdk::hkpsimulationislandviewer::hkp_simulation_island_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(PROCESS_FACTORY, 0x1234u32);
            e.register_double(REGISTER_PROCESS, |_, _| Ret {
                eax: 0x77,
                ..Ret::default()
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_95_forwards_the_handler_and_the_world_through_slot_0x10 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn forwards_the_handler_and_the_world_through_slot_0x10() {
        Diff::new(entry!(0x00d6_52a0, sdk::support_95_forwards_the_handler_and_the_world_through_slot_0x10::forwards_the_handler_and_the_world_through_slot_0x10(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0900_0000, 0x100);
        e.mem.set_u32(0x0900_0010, 0x0900_0021);
        let seen: Seen = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0021, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, 0x0900_0000);
        e.mem.set_u32(this + 0x18, 0x7777);
args![this, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod support_95_registers_the_phantoms_process_and_keeps_its_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn registers_the_phantoms_process_and_keeps_its_id() {
        Diff::new(entry!(0x00d6_6af0, sdk::support_95_registers_the_phantoms_process_and_keeps_its_id::registers_the_phantoms_process_and_keeps_its_id())).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(PROCESS_FACTORY, 0x1111u32);
        let seen: Seen = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(REGISTER_PROCESS, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: 7,
                ..Ret::default()
            }
        });
args![].to_vec()
}).run().assert_same();
    }
}

mod support_95_adds_the_adjusted_listeners {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const HALF: u32 = 0x0101_6248;
    const WORLD_ADD_ISLAND_ACTIVATION_LISTENER: u32 = 0x00c9_3a20;
    const WORLD_ADD_POST_SIMULATION_LISTENER: u32 = 0x00c9_3920;
    const ENTITY_ADD_LISTENER: u32 = 0x00c9_c5b0;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn adds_the_adjusted_listeners() {
        Diff::new(entry!(
            0x00d6_7970,
            sdk::support_95_adds_the_adjusted_listeners::adds_the_adjusted_listeners(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c9_3920, 0x00c9_3a20])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_u32(HALF, 0.5f32.to_bits());

            let log: Log = Rc::default();
            record(e, &log, WORLD_ADD_POST_SIMULATION_LISTENER, 0);
            record(e, &log, WORLD_ADD_ISLAND_ACTIVATION_LISTENER, 0);
            args![0x2020u32, 0x5000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calls_slot_4_per_world_and_stops_when_the_container_goes() {
        Diff::new(entry!(0x00d6_7bf0, sdk::support_95_adds_the_adjusted_listeners::calls_slot_4_per_world_and_stops_when_the_container_goes(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        e.map(0x0900_0000, 0x1000);
        let log: Log = Rc::default();

        e.mem.set_u32(0x0900_000c, 0x0900_0011);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, 0x0900_0008);
        let container = e.mem.alloc(0x80);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1111);
        e.mem.set_u32(list + 4, 0x2222);
        e.mem.set_u32(container + 0x70, 2);
        e.mem.set_u32(container + 0x6c, list);
        e.mem.set_u32(this + 0x1c, container);
        record(e, &log, 0x0900_0011, 0);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn counts_known_entities_and_registers_new_ones() {
        Diff::new(entry!(0x00d6_7c30, sdk::support_95_adds_the_adjusted_listeners::counts_known_entities_and_registers_new_ones(Ptr, Ptr))).goes_by_address(&[0x00c8_5750,0x00c9_c5b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x2000);
        for lane in 0..4 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.mem.set_u32(HALF, 0.5f32.to_bits());

        let log: Log = Rc::default();
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0x5555);
        record(e, &log, MEMORY_ROUTER, router);
        record(e, &log, MAP_INSERT, 0);
        record(e, &log, ENTITY_ADD_LISTENER, 0);
        let this = e.mem.alloc(0x40);

        let data = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x14, 3);
        e.mem.set_u32(data + 8 + 4, 0x0100_0001);
        e.mem.set_u32(data + 16 + 4, 0xfeff_ffff);
        let seen = Rc::clone(&log);
        e.register_double(MAP_FIND_KEY, move |_, a| {
            seen.borrow_mut().push((MAP_FIND_KEY, a.to_vec()));
            let index = match a[1] {
                0xa1 => 4,
                0xa2 => 1,
                _ => 2,
            };
            Ret {
                eax: index,
                ..Ret::default()
            }
        });
        let event = e.mem.alloc(0x20);
        e.mem.set_u32(event + 4, 0xa1);
        e.mem.set_u32(event + 8, 0xa2);
args![this, event].to_vec()
}).run().assert_same();
    }
}

mod hkpinactivecontactpointviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    #[test]
    fn hkp_inactive_contact_point_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_8800,
            sdk::hkpinactivecontactpointviewer::hkp_inactive_contact_point_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&seen);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret {
                    eax: 0x4321,
                    ..Ret::default()
                }
            });
            e.set_global(PROCESS_FACTORY, 0x5555u32);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_answers_the_registered_process_id {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const INACTIVE_PROCESS_ID: u32 = 0x0126_9008;
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_8820, sdk::support_96_answers_the_registered_process_id::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(INACTIVE_PROCESS_ID, 0x4242u32);
args![0x99u32].to_vec()
}).run().assert_same();
    }
}

mod support_96_answers_the_registered_process_id_group_163 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ACTIVE_PROCESS_ID: u32 = 0x0126_900c;
    const CONTACT_POINT_TAG: u32 = 0x0126_9010;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_88f0, sdk::support_96_answers_the_registered_process_id_group_163::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(ACTIVE_PROCESS_ID, 0x4242u32);
args![0x99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hands_the_transform_the_id_and_the_tag_to_the_handler() {
        Diff::new(entry!(0x00d6_8940, sdk::support_96_answers_the_registered_process_id_group_163::hands_the_transform_the_id_and_the_tag_to_the_handler(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.map(0x0900_0000, 0x100);
        e.set_global(CONTACT_POINT_TAG, 0x55u32);

        e.mem.set_u32(0x0900_0040, 0x0900_0000);
        e.mem.set_u32(0x0900_0010, 0x0900_0021);
        let seen: Seen = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0021, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x40) + 0x20;
        e.mem.set_u32(this - 0x14, 0x0900_0040);
args![this, 0x2000u32].to_vec()
}).run().assert_same();
    }
}

mod support_96_answers_the_registered_process_id_group_164 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const CENTRE_OF_MASS_PROCESS_ID: u32 = 0x0126_9020;
    #[test]
    fn answers_the_registered_process_id() {
        Diff::new(entry!(0x00d6_a1a0, sdk::support_96_answers_the_registered_process_id_group_164::answers_the_registered_process_id() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x2000);
        e.set_global(CENTRE_OF_MASS_PROCESS_ID, 0x4242u32);
args![0x99u32].to_vec()
}).run().assert_same();
    }
}

mod hkpmidphaseviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    #[test]
    fn hkp_midphase_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_a850,
            sdk::hkpmidphaseviewer::hkp_midphase_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            e.set_global(PROCESS_FACTORY, 0x1234u32);
            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                push(&sink, a.to_vec());
                Ret {
                    eax: 77,
                    ..Ret::default()
                }
            });
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpbroadphaseviewer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const REGISTER_PROCESS: u32 = 0x00dd_9380;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn hkp_broadphase_viewer_register_viewer() {
        Diff::new(entry!(
            0x00d6_ad40,
            sdk::hkpbroadphaseviewer::hkp_broadphase_viewer_register_viewer()
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let sink = Rc::clone(&log);
            e.register_double(REGISTER_PROCESS, move |_, a| {
                sink.borrow_mut().push((REGISTER_PROCESS, a.to_vec()));
                Ret {
                    eax: 0x4321,
                    ..Ret::default()
                }
            });
            e.set_global(PROCESS_FACTORY, 0x5555u32);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_initialises_the_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_POINTER_CONSTRUCT: u32 = 0x00cb_0a70;
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    fn frame_probe(e: &mut Engine, address: u32, behind: &[u32], with_tail: bool) -> ProbeLog {
        let log: ProbeLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let behind = behind.to_vec();
        e.register_double(address, move |e, a| {
            let call = seen.borrow().len();
            let slot = a[0] - behind[call];
            let mut tail = [0; 3];
            if with_tail {
                tail = [
                    e.mem.u32(slot + 0x20),
                    u32::from(e.mem.u16(slot + 0x24)),
                    u32::from(e.mem.u16(slot + 0x26)),
                ];
            }
            seen.borrow_mut().push((a[0], a[1], e.mem.u32(slot), tail));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ProbeLog = Rc<RefCell<Vec<ProbeCall>>>;
    type ProbeCall = (u32, u32, u32, [u32; 3]);
    #[test]
    fn initialises_the_object() {
        Diff::new(entry!(
            0x00d6_ae10,
            sdk::support_96_initialises_the_object::initialises_the_object(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen: Seen = Rc::default();
            let log = Rc::clone(&seen);
            e.register_double(STRING_POINTER_CONSTRUCT, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(object + 0x20, 0xffff_ffff);
            e.mem.set_u16(object + 0x24, 0x1234);
            args![object, 0x7777u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_its_member() {
        Diff::new(entry!(0x00d6_ae50, sdk::support_96_initialises_the_object::stores_the_vtable_and_constructs_its_member() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let frame = e.mem.alloc(0x40);
        for offset in (0..0x40).step_by(4) {
            e.mem.set_u32(frame + offset, 0xffff_ffff);
        }
        e.mem.free(frame);
        let _log = frame_probe(e, 0x00cb_0a70, &[0x28], true);
args![].to_vec()
}).run().assert_same();
    }
}

mod support_96_copies_the_record_but_not_the_word_at_0xc {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn copies_the_record_but_not_the_word_at_0xc() {
        Diff::new(entry!(0x00d7_2030, sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x80);
        let target = e.mem.alloc(0x80);
        for i in 0..0x20u32 {
            e.mem.set_u32(source + 4 * i, 0x1000 + i);
            e.mem.set_u32(target + 4 * i, 0xdead_0000 + i);
        }
        e.mem.set_u8(source, 0x7f);
        e.mem.set_u32(source + 8, 1.5f32.to_bits());
args![target, source].to_vec()
}).run().assert_same();
    }
}

mod support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn entry(e: &mut Engine, first: u32, second: u32) -> u32 {
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0x14, first);
        e.mem.set_u32(entry + 0x18, second);
        entry
    }
    fn list(e: &mut Engine, entries: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * entries.len() as u32);
        for (i, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *entry);
        }
        data
    }
    fn object(e: &mut Engine, word: u32) -> u32 {
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object + 0x10, 1);
        e.mem.set_u32(object + 0x2c, word);
        object
    }
    #[test]
    fn zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call() {
        Diff::new(entry!(0x00d7_4b70, sdk::support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call::zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call(u32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let a0 = object(e, 0x03);
        let b0 = object(e, 0x04);


        let a1 = object(e, (9 << 10) | 0x1f);
        let b1 = object(e, (7 << 5) | (6 << 10) | 0x01);
        let entries = [entry(e, a0, b0), entry(e, a1, b1)];
        let data = list(e, &entries);
args![data, 2i32, 5u32].to_vec()
}).run().assert_same();
    }
}

mod hkppointtoplaneconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
    #[test]
    fn point_to_plane_get_constraint_info() {
        Diff::new(entry!(
            0x00d8_4760,
            sdk::hkppointtoplaneconstraintdata::point_to_plane_get_constraint_info(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(ORTHONORMAL_EPSILON, 0.001);

            e.register_double(GET_CONSTRAINT_INFO_UTIL, |_, _| Ret::default());
            let data = e.mem.alloc(0xb0);
            let info = e.mem.alloc(0x10);
            args![data, info].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintdatacloningutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_constructor_sets_the_identity_blocks() {
        Diff::new(entry!(0x00d8_4bd0, sdk::hkpconstraintdatacloningutil::the_constructor_sets_the_identity_blocks(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let object = e.mem.alloc(0xb0);
        for offset in (0..0xb0).step_by(4) {
            e.mem.set_u32(object + offset, 0xcccc_cccc);
        }
args![object].to_vec()
}).run().assert_same();
    }
}

mod support_96_locators_follow_both_kinds_of_wrapper {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_WRAPPED_DATA_TWIN: u32 = 0x00cd_f6d0;
    const COLLECTOR_CONSTRUCT: u32 = 0x00cb_fba0;
    const COLLECTOR_DESTRUCT: u32 = 0x00cf_a860;
    const QUERY_DISTANCE: u32 = 0x0104_da48;
    const QUERY_TOLERANCE: u32 = 0x010c_c3b0;
    const SPHERE_RADIUS: u32 = 0x0101_3ea4;
    const SPHERE_SHAPE_CONSTRUCT: u32 = 0x00cd_8160;
    const TYPE_SLOT: u32 = 0x0900_0020;
    fn data(e: &mut Engine, ty: u32) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data, 0x0900_0000);
        e.mem.set_u32(data + 0x1c, ty);
        data
    }
    fn put_vector(e: &mut Engine, address: u32, base: u32) {
        for lane in 0..4u32 {
            e.mem.set_u32(address + 4 * lane, base + lane);
        }
    }
    fn identity_block(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(0x40);
        for word in 0..16u32 {
            e.mem.set_u32(out + 4 * word, 0xdead_0000 + word);
        }
        out
    }
    fn agent(e: &mut Engine, found: bool) -> Frame {
        let seen: Frame = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(AGENT_FUNCTION, move |e, a| {
            let frame = a[0] - 0x20;
            let words = (0..0x68u32).map(|i| e.mem.u32(frame + 4 * i)).collect();
            log.borrow_mut().push((a.to_vec(), words));
            if found {
                e.mem.set_u32(frame + 0xf0, 1);
                e.mem.set_u32(frame + 0x11c, 0xabcd);
            }
            Ret::default()
        });
        seen
    }
    fn query_setup(e: &mut Engine) -> (u32, u32, u32) {
        e.set_global(SPHERE_RADIUS, 0x3c23_d70au32);
        e.set_global(QUERY_DISTANCE, 0x7f7f_ffeeu32);
        e.set_global(QUERY_TOLERANCE, 0x7eff_ffeeu32);
        let world = e.mem.alloc(0x100);
        let source = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(source + 4 * word, 0x5000 + word);
        }
        let dispatcher = e.mem.alloc(0xb00);
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0xc, 2);
        e.mem.set_u8(dispatcher + (0xe << 5) + 2, 3);
        e.mem.set_u32(dispatcher + 0x9a8 + 3 * 0x14, AGENT_FUNCTION);
        e.mem.set_u32(world + 0x78, source);
        e.mem.set_u32(world + 0x80, dispatcher);
        let position = e.mem.alloc(16);
        put_vector(e, position, 0x600);
        e.register(SPHERE_SHAPE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 1);
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        e.register(COLLECTOR_CONSTRUCT, |_, _| Ret::default());
        e.register(COLLECTOR_DESTRUCT, |_, _| Ret::default());
        (world, body, position)
    }
    const AGENT_FUNCTION: u32 = 0x0900_0100;
    type Frame = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;
    #[test]
    fn locators_follow_both_kinds_of_wrapper() {
        Diff::new(entry!(0x00d8_4ca0, sdk::support_96_locators_follow_both_kinds_of_wrapper::locators_follow_both_kinds_of_wrapper(u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        e.register(GET_WRAPPED_DATA_TWIN, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0xc),
            ..Ret::default()
        });
        let inner = data(e, 1);
        let wrapper = data(e, 12);
        e.mem.set_u32(wrapper + 0x18, inner);
args![wrapper].to_vec()
}).run().assert_same();
    }

    #[test]
    fn store_vector_writes_to_the_slot_the_type_selects() {
        Diff::new(entry!(0x00d8_4dc0, sdk::support_96_locators_follow_both_kinds_of_wrapper::store_vector_writes_to_the_slot_the_type_selects(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let vector = e.mem.alloc(16);
        put_vector(e, vector, 0x100);
        let translation = data(e, 0);
args![translation, vector, 3u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_reader_starts_from_the_identity_and_copies_a_translation() {
        Diff::new(entry!(0x00d8_4ee0, sdk::support_96_locators_follow_both_kinds_of_wrapper::frame_reader_starts_from_the_identity_and_copies_a_translation(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let out = identity_block(e);
        let object = data(e, 8);
        put_vector(e, object + 0x50, 0x300);
args![object, 3u32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn frame_writer_stores_the_translation_or_calls_the_rotation_copy() {
        Diff::new(entry!(0x00d8_5040, sdk::support_96_locators_follow_both_kinds_of_wrapper::frame_writer_stores_the_translation_or_calls_the_rotation_copy(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let transform = e.mem.alloc(0x40);
        put_vector(e, transform + 0x30, 0x400);
        let translation = data(e, 15);
args![translation, transform, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn contact_query_answers_zero_when_nothing_was_found() {
        Diff::new(entry!(0x00d8_5160, sdk::support_96_locators_follow_both_kinds_of_wrapper::contact_query_answers_zero_when_nothing_was_found(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let (world, body, position) = query_setup(e);
        let _seen = agent(e, false);
args![world, body, position].to_vec()
}).run().assert_same();
    }

    #[test]
    fn record_copy_moves_the_word_and_eight_vectors() {
        Diff::new(entry!(0x00d8_5300, sdk::support_96_locators_follow_both_kinds_of_wrapper::record_copy_moves_the_word_and_eight_vectors(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.put_vtable(0x0900_0000, &[0; 9]);
        e.mem.set_u32(0x0900_0000 + 0x20, TYPE_SLOT);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });

        let source = e.mem.alloc(0x90);
        for word in 0..0x24u32 {
            e.mem.set_u32(source + 4 * word, 0x1000_0000 + word);
        }
        let this = e.mem.alloc(0xa0);
        e.mem.set_u32(this + 2, 0xffff_ffff);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLEANUP_NULL_POINTERS: u32 = 0x00d8_5d40;
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FIRST_SLOT: u32 = 0x0900_0001;
    const SECOND_SLOT: u32 = 0x0900_0002;
    fn cleanup_double(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(CLEANUP_NULL_POINTERS, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });
        seen
    }
    fn install_stream(e: &mut Engine, records: u32) -> u32 {
        let stream = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(12 * records.max(1));
        e.mem.set_u32(stream + 4, buffer);
        e.mem.set_u32(stream + 0xc, buffer + 12 * records);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }
    fn instance(e: &mut Engine, listeners: &[u32]) -> (u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, FIRST_SLOT);
        e.mem.set_u32(vtable + 0x18, SECOND_SLOT);
        let data = e.mem.alloc(4 * listeners.len() as u32 + 4);
        for (i, id) in listeners.iter().enumerate() {
            if *id != 0 {
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, vtable);
                e.mem.set_u32(object + 4, *id);
                e.mem.set_u32(data + 4 * i as u32, object);
            }
        }
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(holder + 0x20, data);
        e.mem.set_u16(holder + 0x24, listeners.len() as u16);
        let instance = e.mem.alloc(0x10);
        e.mem.set_u32(instance + 4, holder);
        (instance, holder + 0x20)
    }
    fn record_listeners(e: &mut Engine, slots: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for slot in slots {
            let log = Rc::clone(&calls);
            let slot = *slot;
            e.register_double(slot, move |e, a| {
                log.borrow_mut()
                    .push((slot, vec![e.mem.u32(a[0] + 4), a[1]]));
                Ret::default()
            });
        }
        calls
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const STREAM_WRITE: u32 = 0x0900_0010;
    fn stream_context(
        e: &mut Engine,
        offset: u32,
        callback_offset: u32,
        callback: u32,
    ) -> (u32, u32) {
        let stream = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, 100);
        e.mem.set_u32(stream + callback_offset, callback);
        let context = e.mem.alloc(0x260);
        e.mem.set_u32(context + offset, stream);
        (context, stream)
    }
    fn transfer_double(e: &mut Engine, address: u32) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(address, move |e, a| {
            log.borrow_mut()
                .push((address, vec![a[0], a[1], a[2], e.mem.u32(a[3]), a[4]]));

            e.mem.set_u32(a[3], 0x99);
            Ret {
                eax: 4,
                ..Ret::default()
            }
        });
        calls
    }
    const STREAM_READ: u32 = 0x0900_0011;
    #[test]
    fn broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records() {
        Diff::new(entry!(0x00d8_5fa0, sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records(u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32);

        let stream = install_stream(e, 0);
        let _cursor = e.mem.u32(stream + 4);
        let (instance, _array) = instance(e, &[1, 0, 3]);
        let _calls = record_listeners(e, &[FIRST_SLOT, SECOND_SLOT]);
        let _cleaned = cleanup_double(e);
args![instance].to_vec()
}).run().assert_same();
    }

    #[test]
    fn repaired_calls_slot_0x18_and_a_full_stream_takes_no_records() {
        Diff::new(entry!(0x00d8_6050, sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::repaired_calls_slot_0x18_and_a_full_stream_takes_no_records(u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32);

        let _stream = install_stream(e, 0);
        let (instance, _array) = instance(e, &[7]);
        let _calls = record_listeners(e, &[FIRST_SLOT, SECOND_SLOT]);
        let _cleaned = cleanup_double(e);
args![instance].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stream_transfers_hand_both_fields_to_the_streams_function() {
        Diff::new(entry!(0x00d8_6100, sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::stream_transfers_hand_both_fields_to_the_streams_function(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32);

        let (context, _stream) = stream_context(e, 0x24c, 8, STREAM_WRITE);
        let _calls = transfer_double(e, STREAM_WRITE);
        let data = e.mem.alloc(0x20);
args![context, data].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_second_transfer_uses_the_other_stream_slot() {
        Diff::new(entry!(0x00d8_6160, sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::the_second_transfer_uses_the_other_stream_slot(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_8000, 0x1000);
        e.set_global(PROFILE_SLOT, 5u32);

        let (context, _stream) = stream_context(e, 0x250, 0xc, STREAM_READ);
        let _calls = transfer_double(e, STREAM_READ);
        let data = e.mem.alloc(0x20);
args![context, data].to_vec()
}).run().assert_same();
    }
}

mod support_96_constructor_fills_the_record_and_quiets_the_float_constants {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const FIRST_FLOAT: u32 = 0x010c_b790;
    const SECOND_FLOAT: u32 = 0x0108_cb00;
    #[test]
    fn constructor_fills_the_record_and_quiets_the_float_constants() {
        Diff::new(entry!(0x00d8_6220, sdk::support_96_constructor_fills_the_record_and_quiets_the_float_constants::constructor_fills_the_record_and_quiets_the_float_constants(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(FIRST_FLOAT, 0x7f80_0001u32);
        e.set_global(SECOND_FLOAT, 0x3f00_0000u32);
        let this = e.mem.alloc(0x20);
        for offset in 0..8 {
            e.mem.set_u32(this + 4 * offset, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_AGENT: u32 = 0x00cf_dd70;
    const PAIR_FILTER_CHECK_FIRST: u32 = 0x00de_f2b0;
    const REMOVE_AGENT: u32 = 0x00cc_1160;
    const WORLD_CALL_FIRST: u32 = 0x00c9_1120;
    const WORLD_CALL_SECOND: u32 = 0x00c9_1140;
    const PAIR_FILTER_CHECK_SECOND: u32 = 0x00de_f1e0;
    const REENABLE_COLLISION: u32 = 0x00c9_13b0;
    const NOTIFY_OBJECT: u32 = 0x00d8_7c20;
    const WORLD_QUEUE_OPERATION: u32 = 0x00c9_1160;
    const THIS: u32 = 0x0001_0040;
    fn make_request(e: &mut Engine, ty: u32, flags: (u32, u32), world: u32) -> (u32, u32, u32) {
        e.put_vtable(0x0900_0000, &[0, 0, 0, 0, 0, 0, 0, 0, TYPE_SLOT]);
        e.register(TYPE_SLOT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, 0x0900_0000);
        e.mem.set_u32(object + 8, ty);
        let first = e.mem.alloc(0x40);
        e.mem.set_u32(first + 8, world);
        e.mem.set_u32(first + 0x10, flags.0);
        let second = e.mem.alloc(0x40);
        e.mem.set_u32(second + 0x10, flags.1);
        let request = e.mem.alloc(0x20);
        e.mem.set_u32(request + 0xc, object);
        e.mem.set_u32(request + 0x14, first);
        e.mem.set_u32(request + 0x18, second);
        (request, first, second)
    }
    fn make_world(e: &mut Engine) -> u32 {
        let world = e.mem.alloc(0xb0);
        e.mem.set_u32(world + 0x94, 0);
        world
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let calls = Rc::clone(&log);
            let address = *address;
            e.register_double(address, move |_, a| {
                calls.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    const TYPE_SLOT: u32 = 0x0900_0020;

    fn enable_setup(e: &mut Engine) -> (u32, u32, u32, u32, Log) {
        let world = make_world(e);
        let (request, first, second) = make_request(e, 3, (1, 1), world);
        let log = record(
            e,
            &[WORLD_CALL_FIRST, WORLD_CALL_SECOND, REENABLE_COLLISION],
        );
        e.register(PAIR_FILTER_CHECK_SECOND, |_, _| Ret::default());
        (world, request, first, second, log)
    }
    fn pair(e: &mut Engine, world: u32, word: u32) -> u32 {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, world);
        e.mem.set_u32(pair + 4, word);
        pair
    }
    #[test]
    fn picks_slot_8_for_a_set_flag_and_slot_4_otherwise() {
        Diff::new(entry!(0x00d8_7c20, sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::picks_slot_8_for_a_set_flag_and_slot_4_otherwise(Ptr, u32, u8) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.put_vtable(0x0090_2000, &[0, 0x0090_5000, 0x0090_5100]);
        e.register(0x0090_5000, |_, a| Ret {
            eax: 1000 + a[1],
            ..Ret::default()
        });
        e.register(0x0090_5100, |_, a| Ret {
            eax: 2000 + a[1],
            ..Ret::default()
        });
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0x40, 0x0090_2000);
args![Ptr::<()>::new(this), 7u32, 1u8].to_vec()
}).run().assert_same();
    }

    #[test]
    fn disable_path_removes_the_agent_and_runs_the_world_tail() {
        Diff::new(entry!(0x00d8_7d70, sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::disable_path_removes_the_agent_and_runs_the_world_tail(Ptr, u32))).goes_by_address(&[0x00de_f2b0,0x00c9_1120,0x00c9_1140]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let world = make_world(e);
        e.mem.set_u32(world + 0x8c, 1);
        e.mem.set_u32(world + 0xa4, 1);
        e.mem.set_u32(world + 0x90, 1);
        let (request, _, _) = make_request(e, 3, (1, 1), world);
        let _log = record(e, &[WORLD_CALL_FIRST, WORLD_CALL_SECOND, REMOVE_AGENT]);
        e.register(PAIR_FILTER_CHECK_FIRST, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register(FIND_AGENT, |_, _| Ret {
            eax: 0xa11,
            ..Ret::default()
        });
args![THIS, request].to_vec()
}).run().assert_same();
    }

    #[test]
    fn enable_path_without_a_filter_holder_reenables_the_pair() {
        Diff::new(entry!(0x00d8_7e30, sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::enable_path_without_a_filter_holder_reenables_the_pair(Ptr, u32))).goes_by_address(&[0x00de_f1e0,0x00c9_13b0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0000_0000, 0x0002_0000);
        let (_world, request, _first, _second, _log) = enable_setup(e);
args![THIS, request].to_vec()
}).run().assert_same();
    }

    #[test]
    fn queued_operation_or_direct_notification_depends_on_the_worlds_word() {
        Diff::new(entry!(0x00d8_7f00, sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::queued_operation_or_direct_notification_depends_on_the_worlds_word(Ptr, u32))).goes_by_address(&[0x00c9_1160]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(WORLD_QUEUE_OPERATION, move |e, a| {
            let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            log.borrow_mut().push((a[0], record));
            Ret::default()
        });
        let _notified = record(e, &[NOTIFY_OBJECT]);
        let busy = make_world(e);
        e.mem.set_u32(busy + 0x94, 2);
        let idle = make_world(e);
        let busy_pair = pair(e, busy, 0x77);
        let _idle_pair = pair(e, idle, 0x88);
args![THIS, busy_pair].to_vec()
}).run().assert_same();
    }
}

mod hkmemoryexceptiontestingutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hk_set_out_of_memory_state() {
        Diff::new(entry!(
            0x00d8_8040,
            sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_9000, 0x1000);
            args![3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_nothing_beyond_the_record_is_written {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MINUS_FOUR_TENTHS: u32 = 0x010d_3d48;
    const MINUS_SIXTH_TENTHS: u32 = 0x010d_3d58;
    const ONE_SIXTY_FOURTH: u32 = 0x010d_3d50;
    #[test]
    fn nothing_beyond_the_record_is_written() {
        Diff::new(entry!(0x00d8_81d0, sdk::support_96_nothing_beyond_the_record_is_written::nothing_beyond_the_record_is_written(u32, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_f64(MINUS_SIXTH_TENTHS, f64::from(-0.6f32));
        e.mem.set_f64(ONE_SIXTY_FOURTH, 0.015625);
        e.mem.set_f64(MINUS_FOUR_TENTHS, f64::from(-0.4f32));

        let out = e.mem.alloc(0x60);
        e.mem.set_u32(out + 0x50, 0x1234_5678);
args![1u32, 2u32, 3u32, 0x100u32, 0x100u32, out].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintsolversetup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const SOLVE_RANGE: u32 = 0x00d8_aac0;
    const APPLY_ACCUMULATORS: u32 = 0x00d2_9bf0;
    const BATCH_RECALC_AABB: u32 = 0x00d1_a330;
    const APPLY_FORCES_AND_BUILD: u32 = 0x00d2_9830;
    const BUILD_ATOM_JACOBIAN: u32 = 0x00d6_f460;
    const FIRE_CALLBACKS: u32 = 0x00d9_2900;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn fill_words(e: &mut Engine, at: u32, count: u32, base: u32) {
        for word in 0..count {
            e.mem.set_u32(at + 4 * word, base + word);
        }
    }
    fn sub_solve_state(e: &mut Engine) -> u32 {
        let state = e.mem.alloc(0x60);
        for (offset, value) in [
            (0x04, 0x111),
            (0x0c, 0x333),
            (0x20, 0xa0),
            (0x28, 0xb0),
            (0x30, 0xc0),
            (0x38, 0xd0),
            (0x40, 0x444),
        ] {
            e.mem.set_u32(state + offset, value);
        }
        state
    }
    type IntegrateSeen = (Vec<u32>, u8, u32, u32, Vec<u32>, u8, u32);
    fn integrate_entity(e: &mut Engine, offset: u32, old: u8, manager: u32) -> u32 {
        let entity = e.mem.alloc(0x100);
        let owner = e.mem.alloc(0x100);
        e.mem.set_u32(owner + 0x78, manager);
        e.mem.set_u32(entity + 8, owner);
        e.mem.set_u32(entity + 0xa4, offset);
        e.mem.set_u8(entity + 0xe9, old);
        entity
    }
    fn accumulator_rig(e: &mut Engine, cursor: u32) -> (u32, u32, u32, u32, [u32; 2], u32) {
        let region = e.mem.alloc(0x400);
        fill_words(e, region, 0x100, 0xaaaa_0000);
        let lanes = e.mem.alloc(0x100);
        fill_words(e, lanes, 0x40, 0xbbbb_0000);
        let state = e.mem.alloc(0x40);
        e.mem.set_u32(state, 0x500);
        e.mem.set_u32(state + 0xc, region);
        e.mem.set_u32(state + 0x14, region + cursor);
        e.mem.set_u32(state + 0x18, lanes);
        let entities = [e.mem.alloc(0xc0), e.mem.alloc(0xc0)];
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, entities[0]);
        e.mem.set_u32(array + 4, entities[1]);
        (state, region, lanes, array, entities, region + 0x300)
    }
    fn register_builder(e: &mut Engine, address: u32, rig: &SchemaRig, seen: &BuilderSeen) {
        let accumulators = rig.accumulators;
        let sink = Rc::clone(seen);

        e.register_double(address, move |e, a| {
            let slot = *a.last().unwrap();
            let stream = e.mem.u32(slot);
            sink.borrow_mut().push((
                words(e, accumulators[0] + 0x40, 8),
                words(e, accumulators[1] + 0x40, 8),
                stream,
            ));
            e.mem.set_u32(slot, stream + 0x10);
            Ret::default()
        });
    }
    fn schema_rig(
        e: &mut Engine,
        kind: u8,
        flags: u8,
        data_type: u32,
        atoms_type: u16,
        masses: [u32; 2],
    ) -> SchemaRig {
        let base = e.mem.alloc(0x400);
        let lanes = e.mem.alloc(0x100);
        fill_words(e, lanes + 0x20, 8, 0xa000);
        fill_words(e, lanes + 0x40, 8, 0xb000);
        let state = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x80);
        let streams = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
        for stream in streams {
            fill_words(e, stream, 16, 0xffff_0000);
        }
        e.mem.set_u32(state + 8, context);
        e.mem.set_u32(state + 0xc, base);
        e.mem.set_u32(state + 0x18, lanes);
        e.mem.set_u32(state + 0x28, streams[0]);
        e.mem.set_u32(state + 0x38, streams[1]);
        e.mem.set_u32(state + 0x48, 100);
        let entities = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
        e.mem.set_u32(entities[0] + 0xa4, 0x80);
        e.mem.set_u32(entities[1] + 0xa4, 0x100);
        e.mem.set_u32(entities[0] + 0x5c, masses[0]);
        e.mem.set_u32(entities[1] + 0x5c, masses[1]);
        let vtable = e.mem.alloc(0x60);
        e.mem.set_u32(vtable + 0x20, 0x0900_0020);
        e.mem.set_u32(vtable + 0x38, 0x0900_0038);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x28, 0x9999);
        e.register_double(0x0900_0020, move |_, _| Ret {
            eax: data_type,
            ..Ret::default()
        });
        e.register(0x0900_0038, |_, _| Ret::default());
        let atoms = e.mem.alloc(0x20);
        e.mem.set_u16(atoms, atoms_type);
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 4, entities[0]);
        e.mem.set_u32(info + 8, entities[1]);
        e.mem.set_u32(info + 0xc, atoms);
        e.mem.set_u16(info + 0x10, 0x77);
        e.mem.set_u8(info + 0x12, flags);
        e.mem.set_u32(info + 0x1c, 0x1357);
        e.mem.set_u16(info + 0x18, 3);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u8(constraint + 0x1c, kind);
        e.mem.set_u32(constraint + 0xc, data);
        e.mem.set_u32(constraint + 0x30, info);
        let array = e.mem.alloc(0x40);
        let list = e.mem.alloc(0x10);
        e.mem.set_u32(list, array);
        e.mem.set_u32(list + 8, 4);
        let router_object = e.mem.alloc(0x20);
        e.mem.set_u32(router_object + 0x10, 0xa11c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router_object,
            ..Ret::default()
        });
        SchemaRig {
            state,
            _context: context,
            constraint,
            _entities: entities,
            list,
            _streams: streams,
            accumulators: [base + 0x80, base + 0x100],
            _data: data,
            _atoms: atoms,
        }
    }
    type BuilderSeen = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, u32)>>>;
    struct SchemaRig {
        state: u32,
        _context: u32,
        constraint: u32,
        _entities: [u32; 2],
        list: u32,
        _streams: [u32; 2],
        accumulators: [u32; 2],
        _data: u32,
        _atoms: u32,
    }
    fn words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
        (0..count).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    #[test]
    fn sub_solve() {
        Diff::new(entry!(
            0x00d8_8340,
            sdk::hkpconstraintsolversetup::sub_solve(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let state = sub_solve_state(e);
            e.register(SOLVE_RANGE, |_, _| Ret::default());
            let buffer = e.mem.alloc(0x20);
            fill_words(e, buffer, 8, 0x7777_0000);
            e.mem.set_u32(state + 0x48, buffer + 0x10);
            e.mem.set_u32(state + 0x4c, buffer + 4);
            e.mem.set_u32(state + 0x2c, 1);
            e.mem.set_u32(state + 0x3c, 2);
            args![state, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn one_step_integrate() {
        Diff::new(entry!(
            0x00d8_8580,
            sdk::hkpconstraintsolversetup::one_step_integrate(u32, u32, u32, Ptr, i32)
        ))
        .goes_by_address(&[0x00d2_9bf0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let buffer = e.mem.alloc(0x200);
            fill_words(e, buffer, 0x80, 0x1000);
            e.mem.set_u32(buffer + 0x80 + 8, 0x7f80_0001);
            let entities = [
                integrate_entity(e, 0, 0x11, 0x7001),
                integrate_entity(e, 0x80, 0x22, 0x7002),
            ];
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, entities[0]);
            e.mem.set_u32(array + 4, entities[1]);
            let seen = Rc::new(RefCell::new(Vec::<IntegrateSeen>::new()));
            let sink = Rc::clone(&seen);
            e.register_double(APPLY_ACCUMULATORS, move |e, a| {
                let motion = e.mem.u32(a[3]);
                sink.borrow_mut().push((
                    a.to_vec(),
                    e.mem.u8(a[2]),
                    e.mem.u32(a[2] + 4),
                    e.mem.u32(a[2] + 8),
                    (4..32).map(|word| e.mem.u32(a[2] + 4 * word)).collect(),
                    e.mem.u8(motion + 9),
                    motion,
                ));
                Ret::default()
            });
            let aabb_entities = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&aabb_entities);
            e.register_double(BATCH_RECALC_AABB, move |e, a| {
                sink.borrow_mut().push((a[0], e.mem.u32(a[1]), a[2]));
                Ret::default()
            });
            args![0x51u32, 0x52u32, buffer, array, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn internal_add_accumulators() {
        Diff::new(entry!(
            0x00d8_8670,
            sdk::hkpconstraintsolversetup::internal_add_accumulators(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00d2_9830])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (state, _region, _lanes, array, _entities, end) = accumulator_rig(e, 0);

            e.register_double(APPLY_FORCES_AND_BUILD, move |e, a| {
                let saved = a[4];
                for index in 0..2u32 {
                    for word in 0..8 {
                        e.mem.set_u32(
                            saved + 0x40 + 0x80 * index + 4 * word,
                            0xcc00 + 8 * index + word,
                        );
                    }
                }
                Ret {
                    eax: end,
                    ..Ret::default()
                }
            });
            args![state, array, 2u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn internal_add_jacobian_schemas() {
        Diff::new(entry!(
            0x00d8_8760,
            sdk::hkpconstraintsolversetup::internal_add_jacobian_schemas(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let rig = schema_rig(e, 5, 4, 0xb, 0x30, [2.0f32.to_bits(), 1.0f32.to_bits()]);
            let seen = Rc::new(RefCell::new(Vec::new()));
            register_builder(e, BUILD_ATOM_JACOBIAN, &rig, &seen);
            e.register(FIRE_CALLBACKS, |_, _| Ret::default());
            let array = e.mem.alloc(4);
            e.mem.set_u32(array, rig.constraint);
            args![rig.state, array, 1u32, rig.list].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_96_calls_slot_1c_of_the_held_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT3: u32 = 0x00cf_bd60;
    fn held_object(e: &mut Engine, slots: &[u32]) -> (u32, u32) {
        let object = object_with_slots(e, slots);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, object);
        (holder, object)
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
    fn object_with_slots(e: &mut Engine, slots: &[u32]) -> u32 {
        let table = e.mem.alloc(0x100);
        for slot in slots {
            e.mem.set_u32(table + slot, 0x7000_0000 + slot);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        object
    }
    const CREATE_FUNCTION: u32 = 0x0900_0100;
    fn setup(e: &mut Engine, use_second_table: bool) -> (u32, u32, u32) {
        let dispatcher = e.mem.alloc(0xb00);
        e.mem
            .set_u32(dispatcher + 0x9a0 + 3 * 0x14, CREATE_FUNCTION);
        let shape_a = e.mem.alloc(0x20);
        e.mem.set_u32(shape_a + 0xc, 2);
        let shape_b = e.mem.alloc(0x20);
        e.mem.set_u32(shape_b + 0xc, 5);
        let body_a = e.mem.alloc(0x10);
        e.mem.set_u32(body_a, shape_a);
        let body_b = e.mem.alloc(0x10);
        e.mem.set_u32(body_b, shape_b);
        let table = if use_second_table { 0x5a0 } else { 0x1a0 };
        e.mem.set_u8(dispatcher + table + (2 << 5) + 5, 3);
        let context = e.mem.alloc(0x20);
        e.mem.set_u32(context, dispatcher);
        e.mem.set_u32(context + 0x14, u32::from(use_second_table));
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, body_a);
        e.mem.set_u32(input + 4, body_b);
        e.mem.set_u32(input + 0xc, context);
        e.mem.set_u32(input + 0x10, 0x4444);
        (input, body_b, context)
    }
    #[test]
    fn calls_slot_1c_of_the_held_object() {
        Diff::new(entry!(0x00d9_21e0, sdk::support_96_calls_slot_1c_of_the_held_object::calls_slot_1c_of_the_held_object(u32, Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (holder, _object) = held_object(e, &[0x1c]);
        let _log = recording_double(e, 0x7000_001c, 0x1111);
args![0u32, holder, 0u32, 7u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calls_slot_24_of_the_held_object() {
        Diff::new(entry!(0x00d9_2250, sdk::support_96_calls_slot_1c_of_the_held_object::calls_slot_24_of_the_held_object(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (holder, _object) = held_object(e, &[0x24]);
        let _log = recording_double(e, 0x7000_0024, 0x4444);
args![0u32, holder, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calls_slot_2c_of_the_held_object() {
        Diff::new(entry!(0x00d9_22a0, sdk::support_96_calls_slot_1c_of_the_held_object::calls_slot_2c_of_the_held_object(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (holder, _object) = held_object(e, &[0x2c]);
        let _log = recording_double(e, 0x7000_002c, 0x6666);
args![0u32, holder, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calls_slot_30_of_the_held_object() {
        Diff::new(entry!(0x00d9_22c0, sdk::support_96_calls_slot_1c_of_the_held_object::calls_slot_30_of_the_held_object(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (holder, _object) = held_object(e, &[0x30]);
        let _log = recording_double(e, 0x7000_0030, 0x7777);
args![0u32, holder, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn calls_slot_34_of_the_held_object() {
        Diff::new(entry!(0x00d9_22e0, sdk::support_96_calls_slot_1c_of_the_held_object::calls_slot_34_of_the_held_object(u32, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (holder, _object) = held_object(e, &[0x34]);
        let _log = recording_double(e, 0x7000_0034, 0x8888);
args![0u32, holder, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_header_keeps_only_bit_three() {
        Diff::new(entry!(0x00d9_2300, sdk::support_96_calls_slot_1c_of_the_held_object::the_header_keeps_only_bit_three(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (input, _, _) = setup(e, false);
        e.register(CREATE_FUNCTION, |_, _| Ret::default());
        let header = e.mem.alloc(8);
        let out = e.mem.alloc(0x20);
        e.mem.set_u8(header, 0x10);
args![input, header, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn default_registration_builds_the_function_table_and_registers_it_for_all_types() {
        Diff::new(entry!(0x00d9_23b0, sdk::support_96_calls_slot_1c_of_the_held_object::default_registration_builds_the_function_table_and_registers_it_for_all_types(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = std::rc::Rc::clone(&seen);
        e.register_double(REGISTER_AGENT3, move |e, a| {
            let words: Vec<u32> = (0..13).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            log.borrow_mut().push((
                a.to_vec(),
                words,
                e.mem.u8(a[1] + 0x31),
                e.mem.u8(a[1] + 0x32),
            ));
            Ret {
                eax: 0x1357,
                ..Ret::default()
            }
        });
args![0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimplecontactconstraintdata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
    const BEGIN_CALLBACK_TYPE_17: u32 = 0x00d2_1f10;
    const BEGIN_CALLBACK_TYPE_18: u32 = 0x00d2_1e00;
    const BEGIN_CALLBACK_TYPE_1A: u32 = 0x00d2_1f50;
    const BEGIN_CALLBACK_TYPE_1C: u32 = 0x00d2_2160;
    const ALLOCATE_ATOM: u32 = 0x00d9_2510;
    const END_CALLBACK_TYPE_17: u32 = 0x00d2_1d10;
    const END_CALLBACK_TYPE_18: u32 = 0x00d2_1d00;
    const END_CALLBACK_TYPE_1A: u32 = 0x00d2_1fc0;
    const END_CALLBACK_TYPE_1C: u32 = 0x00d2_2260;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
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
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn chain(e: &mut Engine, types: &[u16]) -> (u32, Vec<u32>) {
        let this = e.mem.alloc(0x40);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x24, owner);
        let atoms: Vec<u32> = types
            .iter()
            .map(|atom_type| {
                let atom = e.mem.alloc(0x20);
                e.mem.set_u16(atom, *atom_type);
                atom
            })
            .collect();
        for pair in atoms.windows(2) {
            e.mem.set_u32(pair[0] + 0x14, pair[1]);
        }
        e.mem.set_u32(owner + 0x10, atoms[0]);
        (this, atoms)
    }
    fn install_allocator(e: &mut Engine, log: &EventLog) -> u32 {
        let mut slots = vec![0u32; 8];
        slots[4] = FREE_DOUBLE;
        e.put_vtable(0x0900_0400, &slots);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, 0x0900_0400);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(log);
        e.register_double(FREE_DOUBLE, move |_, a| {
            free_log.borrow_mut().push(vec![0x10, a[1], a[2]]);
            Ret::default()
        });
        allocator
    }
    const FREE_DOUBLE: u32 = 0x0900_0051;
    #[test]
    fn hkp_simple_contact_constraint_data_get_constraint_info() {
        Diff::new(entry!(0x00d9_27b0, sdk::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_get_constraint_info(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        log_calls(e, GET_CONSTRAINT_INFO_UTIL, &log);
        let this = e.mem.alloc(0x40);
        let atom = e.mem.alloc(0x20);
        e.mem.set_u16(atom + 2, 0x321);
        e.mem.set_u32(this + 0x28, atom);
args![this, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_data_collision_response_begin_callback() {
        Diff::new(entry!(0x00d9_2830, sdk::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_collision_response_begin_callback(Ptr, u32, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        for address in [
            BEGIN_CALLBACK_TYPE_17,
            BEGIN_CALLBACK_TYPE_18,
            BEGIN_CALLBACK_TYPE_1A,
            BEGIN_CALLBACK_TYPE_1C,
        ] {
            log_calls(e, address, &log);
        }
        let (this, _atoms) = chain(e, &[0x1c, 0x19, 0x18, 0x1b, 0x17, 0x1a, 0x16]);
args![this, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies() {
        Diff::new(entry!(0x00d9_2f20, sdk::hkpsimplecontactconstraintdata::the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(Ptr, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        let atom = e.mem.alloc(0x40);
        e.mem.set_u16(atom + 2, 0x222);
        e.mem.set_u32(atom + 0x2c, 0xffff_ffff);
        let allocate_log = Rc::clone(&log);
        e.register_double(ALLOCATE_ATOM, move |_, a| {
            allocate_log.borrow_mut().push(a.to_vec());
            Ret {
                eax: atom,
                ..Ret::default()
            }
        });
        let this = e.mem.alloc(0x40);
        let body_a = e.mem.alloc(0x100);
        let body_b = e.mem.alloc(0x100);
        e.mem.set_u8(body_a + 0xd1, 3);
        e.mem.set_u8(body_b + 0xd1, 5);
args![this, 0x7000u32, body_a, body_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_simple_contact_constraint_data_collision_response_end_callback() {
        Diff::new(entry!(0x00d9_2fd0, sdk::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_collision_response_end_callback(Ptr, u32, f32, u32, u32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = new_log();
        install_allocator(e, &log);
        for address in [
            END_CALLBACK_TYPE_17,
            END_CALLBACK_TYPE_18,
            END_CALLBACK_TYPE_1A,
            END_CALLBACK_TYPE_1C,
        ] {
            log_calls(e, address, &log);
        }
        let (this, _atoms) = chain(e, &[0x1c, 0x19, 0x18, 0x17, 0x1a, 0x10]);
        let signalling = f32::from_bits(0x7f80_0001);
args![this, 1u32, signalling, 3u32, 4u32, 5u32, 6u32].to_vec()
}).run().assert_same();
    }
}

mod support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_JACOBIAN_CONTACT: u32 = 0x00d7_2190;
    const BUILD_JACOBIAN_NOT_CONTACT: u32 = 0x00d6_f460;
    fn builders(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        for address in [BUILD_JACOBIAN_CONTACT, BUILD_JACOBIAN_NOT_CONTACT] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |e, a| {
                log.borrow_mut().push((address, a.to_vec()));
                let cursor = a[3];
                let value = e.mem.u32(cursor);
                e.mem.set_u32(cursor, value + 0x10);
                Ret::default()
            });
        }
        seen
    }
    fn make_job(e: &mut Engine, entries: &[(u16, u16)], limit: u32, flag: u8) -> (u32, u32) {
        e.map(0x2000, 0x1000);
        let job = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x1c * entries.len() as u32 + 8);
        for (i, (atoms_type, kind)) in entries.iter().enumerate() {
            let entry = data + 0x1c * i as u32;
            let atoms = e.mem.alloc(8);
            e.mem.set_u16(atoms, *atoms_type);
            e.mem.set_u32(entry, atoms);
            e.mem.set_u32(entry + 4, 0x100 + i as u32);
            e.mem.set_u32(entry + 8, 0x200 + i as u32);
            e.mem.set_u32(entry + 0xc, 0x300 + i as u32);
            e.mem.set_u32(entry + 0x10, 0x400 + i as u32);
            e.mem.set_u16(entry + 0x14, *kind);
            e.mem.set_u16(entry + 0x18, 2 + i as u16);
            e.mem.set_u16(entry + 0x1a, 7);
        }
        e.mem.set_u32(job, data);
        e.mem.set_u32(job + 4, entries.len() as u32);
        e.mem.set_u32(job + 8, 0x10000);
        e.mem.set_u32(job + 0xc, 0x2000);
        e.mem.set_u32(job + 0x10, limit);
        e.mem.set_u8(job + 0x18, flag);
        let info = e.mem.alloc(0x80);
        (job, info)
    }
    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type() {
        Diff::new(entry!(0x00d9_49a0, sdk::support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type::each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _seen = builders(e);
        let (job, info) = make_job(e, &[(0x16, 5), (0x20, 6)], 0x2100, 0);
        let _atoms_first = e.mem.u32(e.mem.u32(job));
        let _atoms_second = e.mem.u32(e.mem.u32(job) + 0x1c);
args![job, info].to_vec()
}).run().assert_same();
    }
}

mod support_97_the_counted_block_frees_each_pointer_and_then_itself {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;
    const BASE_INIT: u32 = 0x00cf_6d20;
    const FREE_SLOT: u32 = 0x0900_0008;
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let log = Rc::clone(&calls);
            let address = *address;
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    fn router(e: &mut Engine) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn pair(e: &mut Engine) -> (u32, u32) {
        let owner = e.mem.alloc(0x40);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x28, table);
        for slot in 0..8u32 {
            e.mem.set_u32(table + 4 * slot, 0xe000 + slot);
        }
        let outer = e.mem.alloc(0x10);
        e.mem.set_u32(outer, owner);
        let source = e.mem.alloc(0x90);
        for word in 0..0x24u32 {
            e.mem.set_u32(source + 4 * word, 0x1000_0000 + word);
        }
        e.mem.set_u32(source + 0x1c, outer);
        let destination = e.mem.alloc(0x90);
        e.mem.set_u16(source + 0x10, 3);
        (source, destination)
    }
    fn set_kind(e: &mut Engine, source: u32, kind: u8) {
        e.mem.set_u8(source, kind);
    }
    fn source_00d967a0(e: &mut Engine, kind: u8, total: u16, part: u16) -> u32 {
        let source = e.mem.alloc(0x100);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, 0xbeef);
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner + 0x28, table);
        let outer = e.mem.alloc(8);
        e.mem.set_u32(outer, owner);
        e.mem.set_u8(source, kind);
        e.mem.set_u16(source + 0x10, 2);
        e.mem.set_u32(source + 0x14, 0x1414);
        e.mem.set_u32(source + 0x1c, outer);
        e.mem.set_u16(source + 0x24, 7);
        e.mem.set_u16(source + 0x28, total);
        e.mem.set_u16(source + 0x2a, part);
        e.mem.set_u32(source + 0x40, 0x1000);
        source
    }
    fn shared_source_00d968e0(e: &mut Engine, kind: u8, count: u32) -> (u32, u32) {
        let source = e.mem.alloc(0x40);
        let shared = e.mem.alloc(8);
        e.mem.set_u32(shared + 4, count);
        e.mem.set_u8(source, kind);
        e.mem.set_u16(source + 0x10, 0x1234);
        e.mem.set_u32(source + 0x14, 1);
        e.mem.set_u32(source + 0x18, 2);
        e.mem.set_u32(source + 0x1c, 3);
        e.mem.set_u32(source + 0x20, shared);
        (source, shared)
    }
    #[test]
    fn the_counted_block_frees_each_pointer_and_then_itself() {
        Diff::new(entry!(0x00d9_65b0, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::the_counted_block_frees_each_pointer_and_then_itself(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        router(e);
        let _frees = record(e, &[FREE_SLOT]);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, 2);
        e.mem.set_u32(this + 8, 0x77);
        e.mem.set_u32(this + 0xc, 0xa000);
        e.mem.set_u32(this + 0x10, 0xb000);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_callback_copies_the_record_and_looks_up_the_table_entry() {
        Diff::new(entry!(0x00d9_6600, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::the_callback_copies_the_record_and_looks_up_the_table_entry(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (source, destination) = pair(e);
        set_kind(e, source, 2);
args![0u32, 0u32, source, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn splits_kind_0xd_by_the_part_size() {
        Diff::new(entry!(0x00d9_67a0, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::splits_kind_0xd_by_the_part_size(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = source_00d967a0(e, 0xd, 10, 3);
        let destination = e.mem.alloc(0x100);
args![0u32, 0u32, source, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn answers_one_for_other_kinds_and_for_a_shared_count_above_one() {
        Diff::new(entry!(0x00d9_68e0, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::answers_one_for_other_kinds_and_for_a_shared_count_above_one(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let destination = e.mem.alloc(0x80);
        let (other, _) = shared_source_00d968e0(e, 4, 1);
args![0u32, 0u32, other, destination].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_queue_helper_builds_the_kind_5_record() {
        Diff::new(entry!(0x00d9_6970, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::the_queue_helper_builds_the_kind_5_record(u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0, 0x1000);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(ADD_JOB_QUEUE_LOCKED, move |e, a| {
            let words: Vec<u32> = (0..8).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
            log.borrow_mut().push((
                a.to_vec(),
                words,
                e.mem.u8(a[2]),
                e.mem.u8(a[2] + 1),
                e.mem.u8(a[2] + 2),
            ));
            Ret::default()
        });
        let source = e.mem.alloc(0x40);
        e.mem.set_u16(source + 0x10, 0x1111);
        e.mem.set_u32(source + 0x14, 0x14);
        e.mem.set_u32(source + 0x18, 0x18);
        e.mem.set_u32(source + 0x1c, 0x1c);
        let ecx = e.mem.alloc(0x40);
        e.mem.set_u8(ecx + 0x21, 1);
args![ecx, source, 0x31u32, 0x32u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_fills_the_header_and_runs_the_base_init() {
        Diff::new(entry!(0x00d9_7010, sdk::support_97_the_counted_block_frees_each_pointer_and_then_itself::the_constructor_fills_the_header_and_runs_the_base_init(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _calls = record(e, &[BASE_INIT]);
        let this = e.mem.alloc(0x20);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpagentmachineutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
    const AGENT_FUNCTION_TABLE: u32 = 0x16cc;
    const AGENT_STRIDE: u32 = 0x50;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const SECTOR_SIZE: u32 = 0x200;
    fn fixture(e: &mut Engine) -> (u32, u32) {
        for address in [AGENT_DOUBLE, MANAGER_DOUBLE, ARRAY_DOUBLE, ADD_NORMAL_CHUNK] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1000,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0xc, MANAGER_DOUBLE);
        e.mem.set_u32(table + 0x14, ARRAY_DOUBLE);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, table);
        let dispatcher = e.mem.alloc(0x2000);
        e.mem.set_u32(
            dispatcher + AGENT_FUNCTION_TABLE + u32::from(AGENT_WITH_FUNCTION) * AGENT_STRIDE,
            AGENT_DOUBLE,
        );
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, dispatcher);
        (collector, holder)
    }
    fn nn_machine(e: &mut Engine) -> (u32, u32, u32) {
        let first = e.mem.alloc(SECTOR_SIZE);
        let second = e.mem.alloc(SECTOR_SIZE);
        let layout = [
            (first, [(2u8, 5u8), (3, 5), (4, 6), (12, 5)]),
            (second, [(14, 5), (5, 5), (2, 5), (2, 5)]),
        ];
        for (sector, entries) in layout {
            for (i, (kind, agent)) in entries.into_iter().enumerate() {
                let at = sector + 0x80 * i as u32;
                entry(e, at, kind, agent, 0x80, 0xa000 + at);
            }
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, first);
        e.mem.set_u32(array + 4, second);
        let machine = e.mem.alloc(0x20);
        e.mem.set_u32(machine, 0x100);
        e.mem.set_u32(machine + 4, array);
        e.mem.set_u32(machine + 8, 2);
        e.mem.set_u32(machine + 0xc, 8);
        (machine, first, second)
    }
    const AGENT_DOUBLE: u32 = 0x0900_0010;
    const AGENT_WITH_FUNCTION: u8 = 5;
    const ARRAY_DOUBLE: u32 = 0x0900_0030;
    const MANAGER_DOUBLE: u32 = 0x0900_0020;
    fn entry(e: &mut Engine, entry: u32, kind: u8, agent: u8, size: u8, manager: u32) {
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, agent);
        e.mem.set_u8(entry + 3, size);
        e.mem.set_u32(entry + 8, manager);
    }
    fn one_n_machine(e: &mut Engine, capacity_word: u32) -> (u32, u32) {
        let sector = e.mem.alloc(SECTOR_SIZE);
        e.mem.set_u32(sector, 0xa0);
        let kinds = [2u8, 0, 4, 3, 1];
        for (i, kind) in kinds.into_iter().enumerate() {
            entry(e, sector + 0x10 + 0x20 * i as u32, kind, 5, 0x20, 0);
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, sector);
        let machine = e.mem.alloc(0x10);
        e.mem.set_u32(machine, array);
        e.mem.set_u32(machine + 4, 3);
        e.mem.set_u32(machine + 8, capacity_word);
        (machine, sector)
    }
    #[test]
    fn hkp_agent_machine_util_calc_nn_statistics() {
        Diff::new(entry!(
            0x00d9_7130,
            sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_nn_statistics(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, holder) = fixture(e);
            let (machine, _first, _second) = nn_machine(e);
            args![machine, holder, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_agent_machine_util_calc_1n_statistics() {
        Diff::new(entry!(
            0x00d9_7250,
            sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_1n_statistics(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, holder) = fixture(e);
            let (machine, _sector) = one_n_machine(e, 5);
            let _array = e.mem.u32(machine);
            args![machine, holder, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only() {
        Diff::new(entry!(
            0x00d9_7360,
            sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only(
                u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (collector, _) = fixture(e);
            let (machine, _first, _second) = nn_machine(e);
            let _array = e.mem.u32(machine + 4);
            args![machine, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkkdtree {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const LOWEST_FLOAT: u32 = 0x0104_e148;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn memory(e: &mut Engine) -> (Calls, Calls) {
        let frees: Calls = Rc::default();
        let reserves: Calls = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        (frees, reserves)
    }
    const ALLOCATOR_VTABLE: u32 = 0x4400_5100;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    const FREE_TARGET: u32 = 0x4400_5001;
    #[test]
    fn hk_kd_tree_cinfo_hk_kd_tree_cinfo() {
        Diff::new(
            entry!(0x00d9_76d0, sdk::hkkdtree::hk_kd_tree_cinfo_hk_kd_tree_cinfo(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let cinfo = e.mem.alloc(0x30);
            args![cinfo].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_node_with_the_key_is_cleared() {
        Diff::new(entry!(
            0x00d9_7710,
            sdk::hkkdtree::the_node_with_the_key_is_cleared(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let tree = e.mem.alloc(0x50);
            let nodes = e.mem.alloc(0x30);
            e.mem.set_u32(tree + 0x1c, nodes);
            e.mem.set_u32(tree + 0x20, 3);
            for index in 0..3u32 {
                let node = nodes + index * 0x10;
                for offset in [0, 2, 4, 8, 0xa, 0xc] {
                    e.mem.set_u16(node + offset, 0x1111);
                }
                e.mem.set_u16(node + 6, index as u16 + 1);
                e.mem.set_u16(node + 0xe, 0x20);
            }
            args![tree, 0x0020_0002u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_kd_tree_destructor() {
        Diff::new(entry!(
            0x00d9_7850,
            sdk::hkkdtree::hk_kd_tree_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let (_frees, _) = memory(e);
            let tree = e.mem.alloc(0x50);
            for (offset, value) in [
                (0x1c, 0x6000),
                (0x20, 3),
                (0x24, 4),
                (0, 0x7000),
                (4, 2),
                (8, 6),
            ] {
                e.mem.set_u32(tree + offset, value);
            }
            args![tree].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_every_block_gets_one_point_zero_and_the_markers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn every_block_gets_one_point_zero_and_the_markers() {
        Diff::new(entry!(0x00d9_8390, sdk::support_97_every_block_gets_one_point_zero_and_the_markers::every_block_gets_one_point_zero_and_the_markers(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let array = e.mem.alloc(0x150);
        for word in 0..0x54 {
            e.mem.set_u32(array + 4 * word, 0x1234_5678);
        }
args![array].to_vec()
}).run().assert_same();
    }
}

mod support_97_the_constructor_sets_both_vtables_and_clears_the_fields {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn the_constructor_sets_both_vtables_and_clears_the_fields() {
        Diff::new(entry!(0x00d9_a040, sdk::support_97_the_constructor_sets_both_vtables_and_clears_the_fields::the_constructor_sets_both_vtables_and_clears_the_fields(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x30);
        for word in 0..12 {
            e.mem.set_u32(this + 4 * word, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_deleting_destructor_thunk_works_on_this_minus_4() {
        Diff::new(entry!(0x00d9_a260, sdk::support_97_the_constructor_sets_both_vtables_and_clears_the_fields::the_deleting_destructor_thunk_works_on_this_minus_4(Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(0x0900_0008, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let block = e.mem.alloc(0x20);
args![block + 4, 0u32].to_vec()
}).run().assert_same();
    }
}

mod hkkdtreebuildingutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const BOUNDS_CONSTANT: u32 = 0x0126_84d0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const WRITER_CONSTRUCT: u32 = 0x00df_3110;
    const WRITER_FLUSH: u32 = 0x00df_3160;
    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;
    const ROUTER_CELL: u32 = 0x0127_0800;
    #[test]
    fn hk_kd_tree_building_utils_allocate_buffers() {
        Diff::new(entry!(
            0x00d9_d800,
            sdk::hkkdtreebuildingutils::hk_kd_tree_building_utils_allocate_buffers(Ptr, i32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0127_0000, 0x1000);
            for (i, word) in [0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(BOUNDS_CONSTANT + 4 * i as u32, word);
            }
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(WRITER_CONSTRUCT, |_, _| Ret::default());
            e.register(WRITER_FLUSH, |_, _| Ret::default());

            let buffers = e.mem.alloc(8);
            args![buffers, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_an_element_is_appended_with_the_running_counter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn setup(e: &mut Engine, capacity_word: u32, size: u32) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x40);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, data);
        e.mem.set_u32(this + 0x24, size);
        e.mem.set_u32(this + 0x28, capacity_word);
        e.mem.set_u32(this + 0xc, 7);
        (this, allocator)
    }
    #[test]
    fn an_element_is_appended_with_the_running_counter() {
        Diff::new(entry!(0x00d9_e3f0, sdk::support_97_an_element_is_appended_with_the_running_counter::an_element_is_appended_with_the_running_counter(Ptr, u32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _) = setup(e, 4, 1);
        e.register(ARRAY_GROW, |_, _| panic!("no growth wanted"));
args![this, 0x11u32, 0x22u32, 0x33u32].to_vec()
}).run().assert_same();
    }
}

mod support_97_the_constructor_makes_three_empty_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_constructor_makes_three_empty_arrays() {
        Diff::new(entry!(0x00d9_e860, sdk::support_97_the_constructor_makes_three_empty_arrays::the_constructor_makes_three_empty_arrays(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        for word in 0..16 {
            e.mem.set_u32(this + 4 * word, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_97_swaps_three_words {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn swaps_three_words() {
        Diff::new(entry!(
            0x00d9_ec10,
            sdk::support_97_swaps_three_words::swaps_three_words(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            for i in 0..4 {
                e.mem.set_u32(a + 4 * i, 10 + i);
                e.mem.set_u32(b + 4 * i, 20 + i);
            }
            args![Ptr::<()>::new(a), Ptr::<()>::new(b)].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_calls_slot_zero_with_zero {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn calls_slot_zero_with_zero() {
        Diff::new(entry!(0x00d9_f6b0, sdk::support_97_calls_slot_zero_with_zero::calls_slot_zero_with_zero(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(vtable, 0x0900_0002);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0002, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
args![object].to_vec()
}).run().assert_same();
    }
}

mod hkradixsort {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn array(e: &mut Engine, values: &[u32]) -> u32 {
        let address = e.mem.alloc(4 * values.len() as u32);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u32(address + 4 * i as u32, *value);
        }
        address
    }
    #[test]
    fn hk_radix_sort_sort16() {
        Diff::new(entry!(
            0x00d9_fcf0,
            sdk::hkradixsort::hk_radix_sort_sort16(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let input = [
                0xa000_0102,
                0xb000_0001,
                0xc000_0102,
                0xd000_00ff,
                0xe000_0100,
                0xf000_0001,
                0x1000_ffff,
                0x2000_0000,
            ];
            let data = array(e, &input);
            let scratch = array(e, &[0xdead_beef; 8]);
            args![data, 8i32, scratch].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_97_the_pairs_are_sorted_by_key_and_stay_stable {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn pairs(e: &mut Engine, items: &[(u32, u32)], padding: usize) -> u32 {
        let data = e.mem.alloc(8 * (items.len() + padding) as u32);
        for (i, (key, value)) in items.iter().enumerate() {
            e.mem.set_u32(data + 8 * i as u32, *key);
            e.mem.set_u32(data + 8 * i as u32 + 4, *value);
        }
        data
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
    fn frame_probe(e: &mut Engine, address: u32, behind: &[u32], with_tail: bool) -> ProbeLog {
        let log: ProbeLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let behind = behind.to_vec();
        e.register_double(address, move |e, a| {
            let call = seen.borrow().len();
            let slot = a[0] - behind[call];
            let mut tail = [0; 3];
            if with_tail {
                tail = [
                    e.mem.u32(slot + 0x20),
                    u32::from(e.mem.u16(slot + 0x24)),
                    u32::from(e.mem.u16(slot + 0x26)),
                ];
            }
            seen.borrow_mut().push((a[0], a[1], e.mem.u32(slot), tail));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ProbeLog = Rc<RefCell<Vec<ProbeCall>>>;
    type ProbeCall = (u32, u32, u32, [u32; 3]);
    #[test]
    fn the_pairs_are_sorted_by_key_and_stay_stable() {
        Diff::new(entry!(0x00da_0010, sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::the_pairs_are_sorted_by_key_and_stay_stable(u32, i32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let items: Vec<(u32, u32)> = [
            0x0001_0000u32,
            5,
            0xffff_ffff,
            5,
            0x0100_0001,
            0,
            0x8000_0000,
            5,
            0x00ff_ff00,
            1,
            0xdead_beef,
            0x0100_0001,
            2,
            7,
            0x0000_0200,
        ]
        .iter()
        .enumerate()
        .map(|(i, key)| (*key, 100 + i as u32))
        .collect();

        let mut items = items;
        items.push((0x1234_5678, 999));
        let data = pairs(e, &items, 0);
        let buffer = e.mem.alloc(8 * items.len() as u32);
args![data, items.len() as u32, buffer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_the_member_at_8() {
        Diff::new(entry!(0x00da_0760, sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::stores_the_vtable_and_constructs_the_member_at_8(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00cb_0a70, 0);
        let object = e.mem.alloc(0x20);
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_its_member() {
        Diff::new(entry!(0x00da_0780, sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::stores_the_vtable_and_constructs_its_member() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = frame_probe(e, 0x00cb_0a70, &[0x8], false);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_the_member_at_64() {
        Diff::new(entry!(0x00da_07b0, sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::stores_the_vtable_and_constructs_the_member_at_64(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00cb_0a70, 0);
        let object = e.mem.alloc(0x80);
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_its_member_ov2() {
        Diff::new(entry!(0x00da_07d0, sdk::support_97_the_pairs_are_sorted_by_key_and_stay_stable::stores_the_vtable_and_constructs_its_member_ov2() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = frame_probe(e, 0x00cb_0a70, &[0x64], false);
args![].to_vec()
}).run().assert_same();
    }
}

mod support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const FIND_CLOSE: u32 = 0x00fd_f064;
    const FIND_FIRST_FILE: u32 = 0x00fd_f070;
    const FIND_NEXT_FILE: u32 = 0x00fd_f068;
    const GET_FILE_ATTRIBUTES: u32 = 0x00fd_f160;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NATIVE_PATH_POINTER: u32 = 0x011b_3dc0;
    const STRING_BUFFER_APPEND: u32 = 0x00d6_1df0;
    const STRING_BUFFER_ENDS_WITH: u32 = 0x00d6_1700;
    const STRING_BUFFER_FROM_TEXT: u32 = 0x00d6_1a50;
    const STRING_BUFFER_NEW: u32 = 0x00cb_bd80;
    const STRING_BUFFER_REPLACE: u32 = 0x00d6_1840;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    const STRING_COPY: u32 = 0x00cb_1160;
    const TEXT_DOT: u32 = 0x0104_4c28;
    const TEXT_DOT_DOT: u32 = 0x010a_2560;
    const TEXT_SLASH: u32 = 0x0106_3cbc;
    const TEXT_STAR: u32 = 0x0101_ffbc;
    const UNIX_EPOCH_FILETIME: u64 = 0x019d_b1de_d53e_8000;
    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
    const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
    const LOAD_LIBRARY: u32 = 0x00fd_f0b0;
    const OUTPUT_DEBUG_STRING: u32 = 0x00fd_f16c;
    type Item = (&'static str, u32, u64);
    fn entry_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 0xc, 0xa_110c);
        array
    }
    fn install(e: &mut Engine, attributes: u32, items: &[Item]) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ALLOCATOR_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        answer(e, MEMORY_ROUTER, router);
        answer(e, ALLOCATOR_FREE, 0);
        e.register(STRING_BUFFER_NEW, |e, a| {
            let text = e.mem.alloc(0x40);
            e.mem.set_u32(a[0], text);
            e.mem.set_u32(a[0] + 4, 1);
            e.mem.set_u32(a[0] + 8, 0x40);
            Ret::default()
        });
        e.register(STRING_BUFFER_FROM_TEXT, |e, a| {
            let text = e.mem.alloc(0x40);
            let copy = read_text(e, a[1]);
            put_text(e, text, &copy);
            e.mem.set_u32(a[0], text);
            e.mem.set_u32(a[0] + 4, copy.len() as u32 + 1);
            e.mem.set_u32(a[0] + 8, 0x8000_0040);
            Ret::default()
        });
        e.register(STRING_BUFFER_REPLACE, |e, a| {
            let mut at = e.mem.u32(a[0]);
            while e.mem.u8(at) != 0 {
                if u32::from(e.mem.u8(at)) == a[1] {
                    e.mem.set_u8(at, a[2] as u8);
                }
                at += 1;
            }
            Ret::default()
        });
        e.register(STRING_BUFFER_ENDS_WITH, |e, a| {
            let text = read_text(e, e.mem.u32(a[0]));
            let tail = read_text(e, a[1]);
            u32::from(text.ends_with(&tail)).into_ret()
        });
        e.register(STRING_BUFFER_APPEND, |e, a| {
            let text = e.mem.u32(a[0]);
            let mut joined = read_text(e, text);
            joined.push_str(&read_text(e, a[1]));
            put_text(e, text, &joined);
            e.mem.set_u32(a[0] + 4, joined.len() as u32 + 1);
            Ret::default()
        });
        e.mem.set_u32(NATIVE_PATH_POINTER, 0x0900_0300);
        e.register(0x0900_0300, |e, a| {
            let text = e.mem.alloc(0x40);
            put_text(e, text, &format!("C:\\{}", read_text(e, a[0])));
            e.mem.set_u32(a[1], text);
            e.mem.set_u32(a[1] + 4, read_text(e, text).len() as u32 + 1);
            e.mem.set_u32(a[1] + 8, 0x40);
            Ret::default()
        });
        answer(e, GET_FILE_ATTRIBUTES, attributes);
        e.register(STRING_COMPARE, |e, a| {
            let left = read_text(e, a[0]);
            let right = read_text(e, a[1]);
            (left.cmp(&right) as i32 as u32).into_ret()
        });
        e.register(STRING_COPY, |e, a| {
            let copy = e.mem.alloc(0x40);
            let text = read_text(e, a[0]);
            put_text(e, copy, &text);
            copy.into_ret()
        });
        e.register(ARRAY_GROW, |e, a| {
            let array = a[1];
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) * 2 + 2;
            let block = e.mem.alloc(capacity * 12);
            for byte in 0..e.mem.u32(array + 4) * 12 {
                let value = e.mem.u8(e.mem.u32(array) + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let pending = Rc::new(RefCell::new(items.to_vec()));
        let first = pending.clone();
        e.register_double(FIND_FIRST_FILE, move |e, a| {
            if first.borrow().is_empty() {
                return Ret {
                    eax: 0xffff_ffff,
                    ..Ret::default()
                };
            }
            let item = first.borrow_mut().remove(0);
            deliver(e, a[1], &item);
            Ret {
                eax: 0x77,
                ..Ret::default()
            }
        });
        e.register_double(FIND_NEXT_FILE, move |e, a| {
            if pending.borrow().is_empty() {
                return Ret::default();
            }
            let item = pending.borrow_mut().remove(0);
            deliver(e, a[1], &item);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        answer(e, FIND_CLOSE, 1);
    }
    fn put_text(e: &mut Engine, address: u32, text: &str) {
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(address + i as u32, byte);
        }
        e.mem.set_u8(address + text.len() as u32, 0);
    }
    const ALLOCATOR_FREE: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn deliver(e: &mut Engine, find: u32, item: &Item) {
        e.mem.set_u32(find, item.1);
        e.mem.set_u32(find + 0x14, item.2 as u32);
        e.mem.set_u32(find + 0x18, (item.2 >> 32) as u32);
        put_text(e, find + 0x2c, item.0);
    }
    fn read_text(e: &Engine, address: u32) -> String {
        let mut text = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            text.push(e.mem.u8(at) as char);
            at += 1;
        }
        text
    }
    fn debug_help(e: &mut Engine, module: u32, missing: &'static [u32]) {
        e.mem.set_u32(0x011b_76d0, 0x010d_4c54);
        answer(e, LOAD_LIBRARY, module);
        e.register_double(GET_PROC_ADDRESS, move |_, a| {
            if missing.contains(&a[1]) {
                0u32.into_ret()
            } else {
                (0x0a00_0000 + (a[1] & 0xffff)).into_ret()
            }
        });
        answer(e, OUTPUT_DEBUG_STRING, 0);
        answer(e, GET_CURRENT_PROCESS, 0x4242);
        answer(e, 0x0a00_0000 + (0x010d_4ce4 & 0xffff), 0x5);
        answer(e, 0x0a00_0000 + (0x010d_4cd4 & 0xffff), 0);
        answer(e, 0x0a00_0000 + (0x010d_4d90 & 0xffff), 1);
    }
    #[test]
    fn a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped() {
        Diff::new(entry!(0x00da_25a0, sdk::support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped::a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped(u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        for (address, text) in [
            (TEXT_SLASH, "/"),
            (TEXT_STAR, "*"),
            (TEXT_DOT, "."),
            (TEXT_DOT_DOT, ".."),
        ] {
            put_text(e, address, text);
        }

        let items: [Item; 5] = [
            (".", 0x10, 0),
            ("..", 0x10, 0),
            ("a.txt", 0x20, UNIX_EPOCH_FILETIME + 5 * 10_000_000 + 9),
            ("sub", 0x10, 0x1234),

            ("old", 0x20, UNIX_EPOCH_FILETIME - 3 * 10_000_000),
        ];
        install(e, 0x10, &items);
        let path = e.mem.alloc(0x40);
        put_text(e, path, "data\\meshes");
        let entries = entry_array(e);
args![path, entries].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_library_is_loaded_and_its_entry_points_stored_in_order() {
        Diff::new(entry!(0x00da_2840, sdk::support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped::the_library_is_loaded_and_its_entry_points_stored_in_order(u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        for (address, text) in [
            (TEXT_SLASH, "/"),
            (TEXT_STAR, "*"),
            (TEXT_DOT, "."),
            (TEXT_DOT_DOT, ".."),
        ] {
            put_text(e, address, text);
        }

        debug_help(e, 0x6000, &[]);
        let state = e.mem.alloc(0x30);
args![state].to_vec()
}).run().assert_same();
    }
}

mod hkbsdsocket {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const HANDLE: u32 = 0x20;
    const ASYNC_SELECT: u32 = 0x00ee_6d7a;
    const NO_SOCKET: u32 = 0xffff_ffff;
    const NETWORK_STARTUP: u32 = 0x00ee_6d86;
    const REPORT_SINK: u32 = 0x0126_8360;
    const STRING_BUF_ASSIGN: u32 = 0x00d6_1c10;
    const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;
    const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;
    const STRING_BUF_FORMAT: u32 = 0x00d6_1d00;
    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
    const TEXT_BUILDER_APPEND_STRING_BUF: u32 = 0x00cc_05f0;
    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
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
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn text_doubles(e: &mut Engine, verdict: u32) {
        answer(e, SINK_SLOT_DOUBLE, verdict);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT_DOUBLE);
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        for address in [
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_STRING_BUF,
            TEXT_BUILDER_APPEND_INT,
        ] {
            e.register_double(address, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
        }
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_DESTRUCT,
            STRING_BUF_CONSTRUCT,
            STRING_BUF_DESTRUCT,
            STRING_BUF_ASSIGN,
            STRING_BUF_FORMAT,
        ] {
            answer(e, address, 0);
        }
    }
    const SINK_SLOT_DOUBLE: u32 = 0x0900_0020;
    #[test]
    fn hk_bsd_socket_is_ok() {
        Diff::new(entry!(0x00da_2db0, sdk::hkbsdsocket::hk_bsd_socket_is_ok(Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let socket = socket_object(e, 5);
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 9);
                args![socket, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_bsd_socket_async_select() {
        Diff::new(entry!(0x00da_2f90, sdk::hkbsdsocket::hk_bsd_socket_async_select(Ptr, u32, u32, u32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, ASYNC_SELECT, NO_SOCKET);
        let socket = socket_object(e, 6);
args![socket, 0x77u32, 0x400u32, 0xfu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_bsd_network_init() {
        Diff::new(entry!(0x00da_2ff0, sdk::hkbsdsocket::hk_bsd_network_init()))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                text_doubles(e, 0);
                answer(e, NETWORK_STARTUP, 0);
                args![].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkplistagent3 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_STATISTICS: u32 = 0x00d9_7250;
    const BEGIN_DOUBLE: u32 = 0x0900_0011;
    const END_DOUBLE: u32 = 0x0900_0012;
    #[test]
    fn hk_list_agent3_calc_statistics() {
        Diff::new(entry!(
            0x00da_6de0,
            sdk::hkplistagent3::hk_list_agent3_calc_statistics(u32, u32, u32, Ptr)
        ))
        .goes_by_address(&[0x00d9_7250])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let order = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            for (addr, tag) in [(BEGIN_DOUBLE, 1u32), (END_DOUBLE, 3), (CALC_STATISTICS, 2)] {
                let sink = Rc::clone(&order);
                e.register_double(addr, move |_, a| {
                    let mut row = vec![tag];
                    row.extend_from_slice(a);
                    sink.borrow_mut().push(row);
                    Ret::default()
                });
            }
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x18, BEGIN_DOUBLE);
            e.mem.set_u32(vtable + 0x1c, END_DOUBLE);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            args![1u32, 2u32, 3u32, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_hands_the_floats_through_the_x87_stack {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00da_48e0;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn recording_double(e: &mut Engine, calls: &Calls, address: u32, eax: u32) {
        let seen = Rc::clone(calls);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    const VALUE_SLOT: u32 = 0x0900_0010;
    #[test]
    fn hands_the_floats_through_the_x87_stack() {
        Diff::new(entry!(0x00da_6e30, sdk::support_98_hands_the_floats_through_the_x87_stack::hands_the_floats_through_the_x87_stack(u32, u32, f32, f32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls: Calls = Rc::default();
        recording_double(e, &calls, 0x00da_35f0, 0x66);
        let signalling = f32::from_bits(0x7fa0_0001);
args![1u32, 2u32, 1.5f32, signalling, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_block_is_packed_and_handed_to_the_filter_update() {
        Diff::new(entry!(0x00da_6e60, sdk::support_98_hands_the_floats_through_the_x87_stack::the_block_is_packed_and_handed_to_the_filter_update(u32, u32, u32, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, VALUE_SLOT);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        let cell = e.mem.alloc(4);
        e.mem.set_u32(cell, object);
        e.register(VALUE_SLOT, |_, a| a[0].into_ret());
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        e.register_double(UPDATE_SHAPE_COLLECTION_FILTER, move |e, a| {
            let block: Vec<u32> = [0u32, 4, 0xc, 0x10, 0x14, 0x18]
                .iter()
                .map(|offset| e.mem.u32(a[1] + offset))
                .collect();
            log.borrow_mut().push((a[0], block));
            Ret::default()
        });
args![1u32, 0x7000u32, 0x22u32, cell, 0x44u32, 0x55u32, 0x66u32].to_vec()
}).run().assert_same();
    }
}

mod hkpgskbaseagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MINUS_ONE: u32 = 0x0101_2054;
    fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }
    const GSK_INIT_OTHER: u32 = 0x00da_fcd0;
    const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let sink = Rc::clone(log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    fn body(e: &mut Engine, shape_type: u32, motion: u32, parent: u32, value: f32) -> u32 {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, shape_type);
        let b = e.mem.alloc(0x60);
        e.mem.set_u32(b, shape);
        e.mem.set_u32(b + 8, motion);
        e.mem.set_u32(b + 0xc, parent);
        e.mem.set_f32(b + 0x4c, value);
        b
    }
    #[test]
    fn hkp_gsk_base_agent_cleanup() {
        Diff::new(entry!(
            0x00da_be90,
            sdk::hkpgskbaseagent::hkp_gsk_base_agent_cleanup(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::new(RefCell::new(Vec::new()));
            log_double(e, &log, 0x0900_0000, 0);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, 0x0900_0000);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, vtable);
            args![0u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stores_the_constant_and_clears_sixteen_bytes() {
        Diff::new(entry!(
            0x00da_beb0,
            sdk::hkpgskbaseagent::stores_the_constant_and_clears_sixteen_bytes(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.set_global(0x0101_2054, 0.25f32);
            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0x55; 0x40]);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_base_agent_warp_time() {
        Diff::new(entry!(
            0x00da_bed0,
            sdk::hkpgskbaseagent::hkp_gsk_base_agent_warp_time(Ptr, f32, f32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(MINUS_ONE, -1.0);
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 2.5);
            set_lanes(e, this + 0x20, [1.0, 2.0, 3.0, 4.0]);
            args![this, 2.5f32, 7.0f32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_gsk_base_agent_hkp_gsk_base_agent() {
        Diff::new(entry!(0x00da_bf10, sdk::hkpgskbaseagent::hkp_gsk_base_agent_hkp_gsk_base_agent(Ptr, Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00cb_22f0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.mem.set_f32(MINUS_ONE, -1.0);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        log_double(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
        log_double(e, &log, GSK_INIT_TYPE_3, 0);
        log_double(e, &log, GSK_INIT_OTHER, 0);
        let root_a = body(e, 1, 0x100, 0, 5.0);
        let a = body(e, 1, 0x1000, root_a, 99.0);
        let root_b = body(e, 1, 0x200, 0, 2.0);
        let b = body(e, 3, 0x2000, root_b, 99.0);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, 0xdead);
args![this, a, b, 0x77u32].to_vec()
}).run().assert_same();
    }
}

mod hkpgskfagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn object_with_ids_00dacb20(e: &mut Engine, ids: &[u16]) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u8(object + 0x32, ids.len() as u8);
        for (index, id) in ids.iter().enumerate() {
            let at = object + 0x34 + 8 * index as u32;
            e.mem.set_u8(at, 0x55);
            e.mem.set_u8(at + 1, 0x55);
            e.mem.set_u16(at + 2, *id);
        }
        object
    }
    #[test]
    fn answers_the_count_when_the_id_is_missing() {
        Diff::new(entry!(0x00da_cb20, sdk::hkpgskfagent::answers_the_count_when_the_id_is_missing(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = object_with_ids_00dacb20(e, &[10, 20, 30]);
args![object, 99u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_id_in_the_first_free_entry() {
        Diff::new(entry!(0x00da_cb60, sdk::hkpgskfagent::stores_the_id_in_the_first_free_entry(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = object_with_ids_00dacb20(e, &[10, 0xffff, 0xffff]);
args![object, 0x7_0042u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clears_the_two_bytes_of_the_entry_with_the_id() {
        Diff::new(entry!(0x00da_cba0, sdk::hkpgskfagent::clears_the_two_bytes_of_the_entry_with_the_id(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = object_with_ids_00dacb20(e, &[10, 20, 30]);
args![object, 30u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsimpleclosestcontactcollector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn point(e: &mut Engine, distance_bits: u32) -> u32 {
        let point = e.mem.alloc(0x20);
        for lane in 0..8 {
            e.mem.set_u32(point + 4 * lane, 0x100 + lane);
        }
        e.mem.set_u32(point + 0x1c, distance_bits);
        point
    }
    #[test]
    fn hkp_simple_closest_contact_collector_add_cd_point() {
        Diff::new(entry!(0x00da_fc90, sdk::hkpsimpleclosestcontactcollector::hkp_simple_closest_contact_collector_add_cd_point(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let collector = e.mem.alloc(0x40);
        e.mem.set_f32(collector + 0x2c, -1.0);
        let point = point(e, 0x7f80_0001);
args![collector, point].to_vec()
}).run().assert_same();
    }
}

mod support_98_box_corners_become_sortable_integers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const SORT_PAIRS: u32 = 0x00da_0010;
    fn sorting_environment(e: &mut Engine) -> Calls {
        let calls: Calls = Rc::default();
        let allocator = e.mem.alloc(8);
        let alloc_double = 0x0071_0010;
        let free_double = 0x0071_0020;
        e.put_vtable(0x0070_0000, &[0, 0, 0, alloc_double, free_double]);
        e.mem.set_u32(allocator, 0x0070_0000);
        let router = e.mem.alloc(0x14);
        e.mem.set_u32(router + 0xc, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(alloc_double, move |e, a| {
            let size = e.mem.u32(a[1]);
            log.borrow_mut().push(("allocate", vec![size]));
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(free_double, move |_, a| {
            log.borrow_mut().push(("free", vec![a[2]]));
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(SORT_PAIRS, move |e, a| {
            log.borrow_mut().push(("sort", vec![a[1]]));
            let mut pairs: Vec<(u32, u32)> = (0..a[1])
                .map(|i| (e.mem.u32(a[0] + 8 * i), e.mem.u32(a[0] + 8 * i + 4)))
                .collect();
            pairs.sort_by_key(|p| p.0);
            for (i, p) in pairs.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 8 * i as u32, p.0);
                e.mem.set_u32(a[0] + 8 * i as u32 + 4, p.1);
            }
            Ret::default()
        });
        calls
    }
    type Calls = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn box_corners_become_sortable_integers() {
        Diff::new(entry!(0x00db_0060, sdk::support_98_box_corners_become_sortable_integers::box_corners_become_sortable_integers(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x20);
        let this = e.mem.alloc(0x20);
        let words = [
            1.0f32.to_bits(),
            (-1.0f32).to_bits(),
            0.0f32.to_bits(),
            0,
            2.0f32.to_bits(),
            (-2.0f32).to_bits(),
            3.0f32.to_bits(),
        ];
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(source + 4 * i as u32, w);
        }
args![this, source, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn records_are_sorted_by_their_first_word_through_temporary_blocks() {
        Diff::new(entry!(0x00db_06c0, sdk::support_98_box_corners_become_sortable_integers::records_are_sorted_by_their_first_word_through_temporary_blocks(u32, u32))).goes_by_address(&[0x00c8_5750,0x00da_0010]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _calls = sorting_environment(e);
        let blocks = e.mem.alloc(0x80);

        for (i, key) in [30u32, 10, 20, 0xffff_ffff].into_iter().enumerate() {
            let at = blocks + 0x20 * i as u32;
            e.mem.set_u32(at, key);
            e.mem.set_u32(at + 0x1c, 0xa0 + i as u32);
        }
args![blocks, 3u32].to_vec()
}).run().assert_same();
    }
}

mod hkpboxboxmanifold {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const COUNT: u32 = 0x21;
    const FLAG: u32 = 0x22;
    fn manifold(e: &mut Engine, ids: &[(u8, u8)]) -> u32 {
        let manifold = e.mem.alloc(0x30);
        for (i, (a, b)) in ids.iter().enumerate() {
            e.mem.set_u8(manifold + 4 * i as u32, *a);
            e.mem.set_u8(manifold + 4 * i as u32 + 1, *b);
            e.mem.set_u16(manifold + 4 * i as u32 + 2, 0x100 + i as u16);
        }
        e.mem.set_u8(manifold + COUNT, ids.len() as u8);
        manifold
    }
    #[test]
    fn hkp_box_box_manifold_remove_point() {
        Diff::new(entry!(
            0x00db_0900,
            sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let m = manifold(e, &[(1, 2), (3, 4), (5, 6)]);
            e.mem.set_u8(m + FLAG, 1);
            args![m, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clear_zeroes_the_listed_fields_and_returns_this() {
        Diff::new(entry!(0x00db_0920, sdk::hkpboxboxmanifold::clear_zeroes_the_listed_fields_and_returns_this(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let m = e.mem.alloc(0x30);
        for offset in 0..0x30 {
            e.mem.set_u8(m + offset, 0xff);
        }
args![m].to_vec()
}).run().assert_same();
    }
}

mod hkstaticclassnameregistry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn array_of(e: &mut Engine, words: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn install_reserve(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa11c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            calls.borrow_mut().push(a.to_vec());
            let (array, count) = (a[1], a[2]);
            let data = e.mem.alloc(count * 4);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
        log
    }
    fn registry(e: &mut Engine, names: &[&str]) -> (u32, Vec<u32>) {
        e.register(RECOMPUTE_CLASS_MEMBER_OFFSETS, |_, _| Ret::default());
        e.register(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let mut classes = Vec::new();
        for name in names {
            let text = e.mem.alloc(name.len() as u32 + 1);
            e.mem.set_cstr(text, name.as_bytes());
            let class = e.mem.alloc(8);
            e.mem.set_u32(class, text);
            classes.push(class);
        }
        let table = e.mem.alloc(4 * classes.len() as u32 + 4);
        for (i, class) in classes.iter().enumerate() {
            e.mem.set_u32(table + 4 * i as u32, *class);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, 0x4e41);
        e.mem.set_u32(this + 0xc, table);
        (this, classes)
    }
    #[test]
    fn hk_static_class_name_registry_get_classes() {
        Diff::new(entry!(
            0x00db_7b70,
            sdk::hkstaticclassnameregistry::hk_static_class_name_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _reserves = install_reserve(e);
            let (this, _) = registry(e, &[]);
            let out = array_of(e, &[7], 1);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_stores_the_vtable_and_constructs_its_member {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn frame_probe(e: &mut Engine, address: u32, behind: &[u32], with_tail: bool) -> ProbeLog {
        let log: ProbeLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let behind = behind.to_vec();
        e.register_double(address, move |e, a| {
            let call = seen.borrow().len();
            let slot = a[0] - behind[call];
            let mut tail = [0; 3];
            if with_tail {
                tail = [
                    e.mem.u32(slot + 0x20),
                    u32::from(e.mem.u16(slot + 0x24)),
                    u32::from(e.mem.u16(slot + 0x26)),
                ];
            }
            seen.borrow_mut().push((a[0], a[1], e.mem.u32(slot), tail));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ProbeLog = Rc<RefCell<Vec<ProbeCall>>>;
    type ProbeCall = (u32, u32, u32, [u32; 3]);
    #[test]
    fn stores_the_vtable_and_constructs_its_member() {
        Diff::new(entry!(0x00db_7c40, sdk::support_98_stores_the_vtable_and_constructs_its_member::stores_the_vtable_and_constructs_its_member() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = frame_probe(e, 0x00cb_0a70, &[0x38], false);
args![].to_vec()
}).run().assert_same();
    }
}

mod support_98_initialises_the_static_once {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn initialises_the_static_once() {
        Diff::new(entry!(0x00db_a610, sdk::support_98_initialises_the_static_once::initialises_the_static_once() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0126_9000, 0x1000);
        let registered = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&registered);
        e.register_double(0x00ec_658f, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
args![].to_vec()
}).run().assert_same();
    }
}

mod hkbinarypackfilewriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ADD_SECTION: u32 = 0x00db_def0;
    const CLASS_NAMES_TAG_POINTER: u32 = 0x011b_7a7c;
    const PACKFILE_WRITER_CONSTRUCT: u32 = 0x00db_e4d0;
    const SET_SECTION_FOR_CLASS: u32 = 0x00db_df30;
    const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }
    const SLOT_IS_OK: u32 = 0x0900_000c;
    fn store_byte(e: &mut Engine, address: u32, value: u8) {
        e.register_double(address, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret {
                eax: 0x55,
                ..Ret::default()
            }
        });
    }
    fn stream(e: &mut Engine, position: u32) -> u32 {
        nothing(
            e,
            &[
                SLOT_IS_OK,
                SLOT_WRITE,
                SLOT_FLUSH,
                SLOT_SUPPORTED,
                SLOT_SEEK,
            ],
        );
        answer(e, SLOT_TELL, position);
        object_with_slots(
            e,
            &[
                (0xc, SLOT_IS_OK),
                (0x10, SLOT_WRITE),
                (0x14, SLOT_FLUSH),
                (0x18, SLOT_SUPPORTED),
                (0x1c, SLOT_SEEK),
                (0x20, SLOT_TELL),
            ],
        )
    }
    fn sub_stream(e: &mut Engine, inner: u32, base: u32) -> u32 {
        let sub = e.mem.alloc(0x20);
        e.mem.set_u32(sub + 8, inner);
        e.mem.set_u32(sub + 0xc, base);
        sub
    }
    const SLOT_FLUSH: u32 = 0x0900_0014;
    const SLOT_SEEK: u32 = 0x0900_001c;
    const SLOT_SUPPORTED: u32 = 0x0900_0018;
    const SLOT_TELL: u32 = 0x0900_0020;
    const SLOT_WRITE: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hk_binary_packfile_writer_hk_binary_packfile_writer() {
        Diff::new(entry!(0x00db_c670, sdk::hkbinarypackfilewriter::hk_binary_packfile_writer_hk_binary_packfile_writer(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        nothing(
            e,
            &[
                PACKFILE_WRITER_CONSTRUCT,
                ADD_SECTION,
                SET_SECTION_FOR_CLASS,
            ],
        );
        e.mem.set_u32(CLASS_NAMES_TAG_POINTER, 0xa1a1);
        e.mem.set_u32(TYPES_TAG_POINTER, 0xb2b2);
        let this = e.mem.alloc(0x100);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sub_stream_is_ok() {
        Diff::new(
            entry!(0x00db_d730, sdk::hkbinarypackfilewriter::sub_stream_is_ok(Ptr, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let inner = stream(e, 0);
            store_byte(e, SLOT_IS_OK, 1);
            let sub = sub_stream(e, inner, 0);
            let out = e.mem.alloc(4);
            args![sub, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sub_stream_write() {
        Diff::new(entry!(0x00db_d750, sdk::hkbinarypackfilewriter::sub_stream_write(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let inner = stream(e, 0);
        answer(e, SLOT_WRITE, 9);
        let sub = sub_stream(e, inner, 0);
args![sub, 0x1000u32, 12u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sub_stream_flush() {
        Diff::new(entry!(0x00db_d760, sdk::hkbinarypackfilewriter::sub_stream_flush(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let inner = stream(e, 0);
                answer(e, SLOT_FLUSH, 5);
                let sub = sub_stream(e, inner, 0);
                args![sub].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn sub_stream_seek_tell_supported() {
        Diff::new(entry!(0x00db_d770, sdk::hkbinarypackfilewriter::sub_stream_seek_tell_supported(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let inner = stream(e, 0);
        store_byte(e, SLOT_SUPPORTED, 1);
        let sub = sub_stream(e, inner, 0);
        let out = e.mem.alloc(4);
args![sub, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sub_stream_seek() {
        Diff::new(
            entry!(0x00db_d790, sdk::hkbinarypackfilewriter::sub_stream_seek(Ptr, u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let inner = stream(e, 0);
            answer(e, SLOT_SEEK, 3);
            let sub = sub_stream(e, inner, 0x100);
            args![sub, 0x20u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sub_stream_tell() {
        Diff::new(entry!(0x00db_d7d0, sdk::hkbinarypackfilewriter::sub_stream_tell(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let inner = stream(e, 0x300);
                let sub = sub_stream(e, inner, 0x100);
                args![sub].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn relocation_info_construct() {
        Diff::new(
            entry!(0x00db_d870, sdk::hkbinarypackfilewriter::relocation_info_construct(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x40);
            for i in 0..13 {
                e.mem.set_u32(this + i * 4, 0xffff_ffff);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkversionutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::rc::Rc;
    const CLASS_GET_DEFAULT: u32 = 0x00d4_71c0;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_GET_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;
    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
    const WRITER_CONSTRUCT: u32 = 0x00d2_74c0;
    const WRITER_DESTRUCT: u32 = 0x00d2_7520;
    const WRITER_SEEK: u32 = 0x00d2_7380;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn hk_version_util_copy_defaults() {
        Diff::new(entry!(
            0x00dc_1070,
            sdk::hkversionutil::hk_version_util_copy_defaults(u32, Ptr, Ptr)
        ))
        .goes_by_address(&[
            0x00d4_70d0,
            0x00d2_74c0,
            0x00d4_6f00,
            0x00d4_6f20,
            0x00d4_6fe0,
            0x00d4_71c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let old_class = e.mem.alloc(8);
            let new_class = e.mem.alloc(8);

            let members = e.mem.alloc(0x60);
            for (index, name) in [0xau32, 0xb, 0xc].iter().enumerate() {
                let member = members + 0x20 * index as u32;
                e.mem.set_u32(member, *name);
                e.mem.set_u16(member + 0x12, 4 * (index as u16 + 1));
            }
            e.register(CLASS_GET_OBJECT_SIZE, |_, _| Ret {
                eax: 0x40,
                ..Ret::default()
            });
            let counts = Rc::new(Cell::new(0u32));
            let kept = counts.clone();
            e.register_double(CLASS_GET_NUM_MEMBERS, move |_, _| {
                kept.set(kept.get() + 1);
                Ret {
                    eax: 3,
                    ..Ret::default()
                }
            });
            e.register_double(CLASS_GET_MEMBER, move |_, a| Ret {
                eax: members + 0x20 * a[1],
                ..Ret::default()
            });
            let old_has: HashSet<u32> = [0xau32, 0xc].into_iter().collect();
            e.register_double(CLASS_GET_MEMBER_BY_NAME, move |_, a| Ret {
                eax: u32::from(old_has.contains(&a[1])),
                ..Ret::default()
            });
            tag_calls(e, &events, WRITER_CONSTRUCT, "writer", 0);
            tag_calls(e, &events, WRITER_SEEK, "seek", 0);
            tag_calls(e, &events, CLASS_GET_DEFAULT, "default", 0);
            tag_calls(e, &events, WRITER_DESTRUCT, "writer_destruct", 0);
            args![0x5000u32, old_class, new_class].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkdataobjectutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
    const MEMBER_TYPE_TABLE: u32 = 0x010d_6b98;
    const MEMBER_TYPES: [u32; 35] = [
        0, 1, 1, 2, 1, 2, 2, 2, 2, 2, 2, 3, 4, 4, 6, 6, 6, 7, 7, 0, 8, 0, 0x10, 0x10, 0, 9, 0x10,
        0x19, 8, 0xa, 2, 0, 3, 0xa, 0,
    ];
    type Shared<T> = Rc<RefCell<T>>;
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    #[test]
    fn hk_data_object_util_get_type_from_member_type() {
        Diff::new(entry!(0x00dc_1c50, sdk::hkdataobjectutil::hk_data_object_util_get_type_from_member_type(u32, u32, Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,3,7,9,20]),engine_core::typed::diff::Input::Of(&[0,1,3]),engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,c|{


        e.map(0x010d_6000, 0x1000);
        e.map(0x0126_8000, 0x1000);


        for (n, value) in MEMBER_TYPES.iter().enumerate() {
            e.set_global(MEMBER_TYPE_TABLE + 4 * n as u32, *value);
        }

        let members: Shared<Vec<u8>> = Rc::new(RefCell::new(Vec::new()));
        let types = Rc::clone(&members);
        e.register_double(CLASS_GET_NUM_MEMBERS, move |_, _| {
            ret(types.borrow().len() as u32)
        });
        let records = Rc::clone(&members);
        e.register_double(CLASS_GET_MEMBER, move |e, a| {
            let record = e.mem.alloc(0x18);
            e.mem.set_u8(record + 0xc, records.borrow()[a[1] as usize]);
            ret(record)
        });
args![c.word(0), c.word(1), 0x5000u32, c.word(2)].to_vec()
}).run().assert_same();
    }
}

mod hkbinarytagfilereader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn tagfile_reader_construct() {
        Diff::new(
            entry!(0x00dc_5d30, sdk::hkbinarytagfilereader::tagfile_reader_construct(u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0xdead_beef);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_object_is_cleared_and_its_map_reserves_nothing {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    #[test]
    fn the_object_is_cleared_and_its_map_reserves_nothing() {
        Diff::new(entry!(0x00dc_9e70, sdk::support_98_the_object_is_cleared_and_its_map_reserves_nothing::the_object_is_cleared_and_its_map_reserves_nothing(u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x20);
        for word in 0..8 {
            e.mem.set_u32(this + 4 * word, 0xdead_0000 + word);
        }
        let router = e.mem.alloc(0x14);
        e.mem.set_u32(router + 0x10, 0xa110);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(MAP_RESERVE, move |e, a| {

            let mut words = a.to_vec();
            words.extend((0..3).map(|i| e.mem.u32(a[0] + 4 * i)));
            seen.borrow_mut().push(words);
            Ret::default()
        });
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkdataobjectdict {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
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
    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }
    const SLOT_A: u32 = 0x0900_b000;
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
    fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
        basics(e);
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let (a, b) = (text(e, "a"), text(e, "b"));
        put_entry(&maps, tracker + 0x4c, "a", a, a);
        put_entry(&maps, tracker + 0x4c, "b", b, b);
        let class = class_dict(e, world, &[]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        let (first, second) = (stub_object(e, STUB_A, 0x20), stub_object(e, STUB_B, 0x20));
        let records = e.mem.alloc(0x10);
        for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
            e.mem.set_u32(records + 8 * i as u32, name);
            e.mem.set_u32(records + 8 * i as u32 + 4, array);
        }
        e.mem.set_u32(this + 0xc, records);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, 2);
        let view = e.mem.alloc(0x14);
        e.mem.set_u32(view + 0xc, this);
        e.mem.set_u32(view + 0x10, 7);
        (this, view, [first, second], [a, b])
    }
    const ANY_SLOT: u32 = 0x0900_f000;
    const STUB_A: u32 = 0x0910_0000;
    const STUB_B: u32 = 0x0910_1000;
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
    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| ret(0x99));
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }
    type StringMaps = Rc<RefCell<HashMap<u32, Vec<(String, u32, u32)>>>>;
    #[test]
    fn cstring_array_implementation_set_string() {
        Diff::new(entry!(
            0x00dc_a670,
            sdk::hkdataobjectdict::cstring_array_implementation_set_string(u32, i32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            basics(e);
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, 0x1111);
            e.mem.set_u32(data + 4, 0x2222);
            e.mem.set_u32(this + 0xc, data);
            let raw = text(e, "new");
            args![this, 1i32, raw].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn struct_array_object_has_member() {
        Diff::new(entry!(0x00dc_b120, sdk::hkdataobjectdict::struct_array_object_has_member(u32, u32) -> bool)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (this, _, _, names) = struct_fixture(e);
        let interned = names[1];
        e.register_double(SLOT_A, move |e, a| {
            e.mem.set_u32(a[1], interned);
            ret(a[1])
        });
        let view = object_with(e, 0x14, &[(0x60, SLOT_A)]);
        e.mem.set_u32(view + 0xc, this);
        let raw = text(e, "b");
args![view, raw].to_vec()
}).run().assert_same();
    }

    #[test]
    fn struct_array_implementation_set_size() {
        Diff::new(entry!(
            0x00dc_b280,
            sdk::hkdataobjectdict::struct_array_implementation_set_size(u32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _, _arrays, _) = struct_fixture(e);
            args![this, 9i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_constructors_and_the_destructor_keep_the_reader_referenced {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const READER_FACTORY: u32 = 0x0126_8364;
    #[test]
    fn the_constructors_and_the_destructor_keep_the_reader_referenced() {
        Diff::new(entry!(0x00dc_c130, sdk::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::the_constructors_and_the_destructor_keep_the_reader_referenced(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let calls: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
        for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
            let seen = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push((address, a[0]));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0x10);
args![this, 0x4242u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_second_constructor_asks_the_global_for_a_reader() {
        Diff::new(entry!(0x00dc_c670, sdk::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::the_second_constructor_asks_the_global_for_a_reader(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(READER_FACTORY, 4);
        let factory = e.mem.alloc(8);
        e.put_vtable(0x0072_2000, &[0, 0, 0, 0x0072_2100]);
        e.mem.set_u32(factory, 0x0072_2000);
        e.set_global(READER_FACTORY, factory);
        e.register_double(0x0072_2100, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x10);
args![this, 0x5000u32].to_vec()
}).run().assert_same();
    }
}

mod hktagfilereader {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn stream(e: &mut Engine, data: &[u8]) -> (u32, RecordedCalls) {
        let log = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x1cu32, 0x20] {
            let l = Rc::clone(&log);
            e.register_double(0x0b10_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
        }
        let bytes = data.to_vec();
        e.register_double(0x0b10_0010, move |e, a| {
            let count = bytes.len().min(a[2] as usize);
            e.mem.write(a[1], &bytes[..count]);
            Ret {
                eax: count as u32,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x40);
        for slot in [0x10u32, 0x1c, 0x20] {
            e.mem.set_u32(vtable + slot, 0x0b10_0000 + slot);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        (object, log)
    }
    #[test]
    fn hk_tagfile_reader_detect_format() {
        Diff::new(entry!(0x00dc_ca60, sdk::hktagfilereader::hk_tagfile_reader_detect_format(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let mut magic = vec![];
        magic.extend(0xcab0_0d1eu32.to_le_bytes());
        magic.extend(0xd011_faceu32.to_le_bytes());
        magic.extend([0u8; 8]);
        let (binary, _log) = stream(e, &magic);
        let out = e.mem.alloc(4);



        let _frame = e.next_stack_local(0x20);
args![out, binary].to_vec()
}).run().assert_same();
    }
}

mod hkpmeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CALC_STATISTICS: u32 = 0x00d2_13e0;
    const BLOCK_QUERY: u32 = 0x00d0_6f80;
    const SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn hkp_mesh_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00dc_d140,
            sdk::hkpmeshshape::hkp_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            for (addr, tag, result) in [
                (BLOCK_QUERY, 1u32, 0xabc),
                (SLOT_DOUBLE, 2, 0),
                (BASE_CALC_STATISTICS, 3, 0),
            ] {
                let sink = Rc::clone(&log);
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
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x14, SLOT_DOUBLE);
            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, vtable);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x34, 0x7000);
            e.mem.set_u32(this + 0x38, 3);
            e.mem.set_u32(this + 0x3c, 5);
            args![this, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_mode_six_frees_the_welding_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const SHAPE_COLLECTION_CONSTRUCTOR: u32 = 0x00d2_1410;
    fn environment(e: &mut Engine, grow: bool) -> Log {
        let log: Log = Rc::default();
        let allocator = e.mem.alloc(8);
        e.put_vtable(0x0074_1000, &[0, 0, 0, 0, FREE_DOUBLE]);
        e.mem.set_u32(allocator, 0x0074_1000);
        let router = e.mem.alloc(0x14);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_DOUBLE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut()
                .push(("reserve", vec![ALLOCATOR, a[1], a[2], a[3]]));
            if grow {
                e.mem.set_u32(a[1] + 8, a[2]);
            }
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut()
                .push(("more", vec![ALLOCATOR, a[1], a[2]]));
            let size = e.mem.u32(a[1] + 4);
            e.mem.set_u32(a[1] + 8, size + 4);
            Ret::default()
        });
        log
    }
    fn mesh_with_counts(e: &mut Engine, counts: &[u32]) -> (u32, u32) {
        let this = e.mem.alloc(0x60);
        let subparts = e.mem.alloc(0x38 * counts.len().max(1) as u32);
        for (i, &count) in counts.iter().enumerate() {
            e.mem.set_u32(subparts + 0x38 * i as u32 + 0x1c, count);
        }
        e.mem.set_u32(this + 0x34, subparts);
        e.mem.set_u32(this + 0x38, counts.len() as u32);
        (this, subparts)
    }
    const ALLOCATOR: u32 = 0xa110;
    const FREE_DOUBLE: u32 = 0x0074_0010;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn mode_six_frees_the_welding_array() {
        Diff::new(entry!(
            0x00dc_d1b0,
            sdk::support_98_mode_six_frees_the_welding_array::mode_six_frees_the_welding_array(
                u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _log = environment(e, false);
            let (this, _) = mesh_with_counts(e, &[]);
            e.mem.set_u32(this + 0x40, 0x1234);
            e.mem.set_u32(this + 0x44, 9);
            e.mem.set_u32(this + 0x48, 0x4000_0005);
            args![this, 6u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_subpart_is_appended_with_room_made_when_full() {
        Diff::new(entry!(0x00dc_d270, sdk::support_98_mode_six_frees_the_welding_array::a_subpart_is_appended_with_room_made_when_full(u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = environment(e, false);
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(0x38 * 8);
        e.mem.set_u32(this + 0x34, data);
        e.mem.set_u32(this + 0x3c, 2);
        let source = e.mem.alloc(0x40);
        for word in 0..0xe {
            e.mem.set_u32(source + 4 * word, 0x100 + word);
        }
        e.mem.set_u32(source + 0x20, 0);
args![this, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_runs_the_collection_constructor_and_sets_the_members() {
        Diff::new(entry!(0x00dc_d310, sdk::support_98_mode_six_frees_the_welding_array::the_constructor_runs_the_collection_constructor_and_sets_the_members(u32, f32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(FLOAT_ONE, 8);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        let calls: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&calls);
        e.register_double(SHAPE_COLLECTION_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x60);
        for word in 0..0x18 {
            e.mem.set_u32(this + 4 * word, 0xdead_0000);
        }
args![this, f32::from_bits(0x7f80_0001), 0xaau32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_material_is_read_as_a_byte_or_a_halfword() {
        Diff::new(entry!(0x00dc_d410, sdk::support_98_mode_six_frees_the_welding_array::a_material_is_read_as_a_byte_or_a_halfword(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, subparts) = mesh_with_counts(e, &[2, 4]);
        let materials = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x30, 1);
        let second = subparts + 0x38;
        e.mem.set_u32(second + 0x20, materials);
        e.mem.set_u32(second + 0x24, 2);
        e.mem.set_u16(materials + 4, 0x1234);
        let key = 0x8000_0002u32;
        e.mem.set_u8(second + 0x11, 0);
args![this, key].to_vec()
}).run().assert_same();
    }
}

mod support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const RECORD_TINY: u32 = 0x010c_9300;
    #[test]
    fn a_record_of_two_vectors_is_appended_and_its_first_word_tagged() {
        Diff::new(entry!(0x00dc_ed90, sdk::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(RECORD_TINY, 16);
        e.mem.set_f64(RECORD_TINY, f64::from(f32::EPSILON));
        let first = e.mem.alloc(16);
        let second = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_f32(first + 4 * i, 1.0 + i as f32);
            e.mem.set_u32(second + 4 * i, 0x200 + i);
        }
        let area = e.mem.alloc(0x40);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, area);
args![first, second, cursor].to_vec()
}).run().assert_same();
    }
}

mod hkpmotorbuildjacobian {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const EPSILON: u32 = 0x010c_9300;
    fn input_of(e: &mut Engine, values: [f32; 6], block: [f32; 3]) -> u32 {
        let input = e.mem.alloc(0x20);
        set_floats(e, input, &values);
        let info = e.mem.alloc(0x20);
        e.mem.set_f32(info, block[0]);
        e.mem.set_f32(info + 0xc, block[1]);
        e.mem.set_f32(info + 0x10, block[2]);
        e.mem.set_u32(input + 4, info);
        input
    }
    fn motor_of(e: &mut Engine, kind: u8, floats: [f32; 5], flag: u8) -> u32 {
        let motor = e.mem.alloc(0x40);
        e.mem.set_u8(motor + 8, kind);
        set_floats(e, motor + 0xc, &floats[..4]);
        e.mem.set_f32(motor + 0x20, floats[4]);
        if flag != 0 {
            e.mem.set_u8(motor + 0x1c, flag);
        }
        motor
    }

    fn set_floats(e: &mut Engine, address: u32, values: &[f32]) {
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }
    #[test]
    fn hk_calc_motor_data() {
        Diff::new(entry!(
            0x00dc_fff0,
            sdk::hkpmotorbuildjacobian::hk_calc_motor_data(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let motor = motor_of(e, 1, [0.0, 0.5, 2.0, 0.25, 2.0], 0);
            e.mem.set_f32(motor + 0x1c, 0.25);

            let input = input_of(e, [0.0, 0.0, 0.0, 1.0, 3.0, 8.0], [0.0, 2.0, 10.0]);
            let output = e.mem.alloc(0x20);
            args![motor, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk1d_linear_velocity_motor_commit_jacobian() {
        Diff::new(entry!(
            0x00dd_03c0,
            sdk::hkpmotorbuildjacobian::hk1d_linear_velocity_motor_commit_jacobian(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x010c_9000, 0x1000);
            e.set_global(EPSILON, f64::from(f32::EPSILON));

            let block = e.mem.alloc(0x20);
            set_floats(e, block, &[2.0, 3.0, 5.0, 7.0, 11.0, 13.0]);
            let state = e.mem.alloc(0x10);
            set_floats(e, state, &[0.0, 0.5, 4.0]);
            let begin = e.mem.alloc(0x20);
            let record = e.mem.alloc(0x60);
            e.mem.set_f32(record, 1.0);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, record);
            args![block, state, begin, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmopplongrayvirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY_RAY_ON_TREE: u32 = 0x00dd_1f30;
    fn rig(e: &mut Engine, opcode: u8) -> (u32, u32, u32, Seen) {
        let this = e.mem.alloc(0x80);
        let tree = e.mem.alloc(0x40);
        let code = e.mem.alloc(8);
        e.mem.set_u8(code, opcode);
        e.mem.set_u32(tree + 0x20, code);
        e.mem.set_f32(tree + 0x1c, 4.0);
        for i in 0..4u32 {
            e.mem.set_f32(tree + 0x10 + 4 * i, 1.0 + i as f32);
        }
        let ray = e.mem.alloc(0x30);
        for i in 0..8u32 {
            e.mem.set_f32(ray + 4 * i, 3.0 + i as f32);
        }
        e.mem.set_u32(ray + 0x20, 0xaaaa);
        e.mem.set_u32(ray + 0x24, 0xbbbb);
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUERY_RAY_ON_TREE, move |e, a| {
            let mut words = vec![a[0], a[2], a[4]];
            words.extend((0..8).map(|i| e.mem.u32(a[1] + 4 * i)));
            let segment: Vec<f32> = (0..8).map(|i| e.mem.f32(a[3] + 4 * i)).collect();
            let scale = e.mem.f32(a[1] + 0x14);
            e.mem.set_u8(a[0] + 0x50, 7);
            log.borrow_mut().push((words, segment, scale));
            Ret::default()
        });
        (this, tree, ray, seen)
    }
    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec<f32>, f32)>>>;
    #[test]
    fn long_ray_query_fills_the_machine_and_reports_the_hit() {
        Diff::new(entry!(0x00dd_2df0, sdk::hkpmopplongrayvirtualmachine::long_ray_query_fills_the_machine_and_reports_the_hit(Ptr, Ptr, u32, Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, tree, ray, _seen) = rig(e, 0x0d);
        let out = e.mem.alloc(4);
        let extra = 0x5555u32;
args![this, out, 0x77u32, tree, ray, extra].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppraybundlevirtualmachine {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ALL_BITS: u32 = 0x010c_e1c0;
    const FLOAT_16: u32 = 0x0101_e57c;
    const FLOAT_2: u32 = 0x0101_62c0;
    const FLOAT_255: u32 = 0x0102_3cd8;
    const FLOAT_4: u32 = 0x0101_e570;
    const FLOAT_510: u32 = 0x010d_7ba0;
    const FLOAT_8: u32 = 0x0102_918c;
    const INIT_FLAG: u32 = 0x0126_9cbe;
    const ONES: u32 = 0x010c_7170;
    const ONE_FLOAT: u32 = 0x0101_2068;
    const RAY_LANE_MASKS: u32 = 0x010c_92e0;
    const SCALE_DOUBLE: u32 = 0x010d_5198;
    const SIGN_BITS: u32 = 0x010c_44d0;
    fn splat(word: u32) -> Lanes {
        [word; 4]
    }
    fn st(e: &mut Engine, address: u32, v: Lanes) {
        for (lane, word) in v.iter().enumerate() {
            e.mem.set_u32(address.wrapping_add(4 * lane as u32), *word);
        }
    }
    type Lanes = [u32; 4];
    #[test]
    fn copies_of_the_state_and_the_block() {
        Diff::new(entry!(
            0x00dd_4a50,
            sdk::hkpmoppraybundlevirtualmachine::copies_of_the_state_and_the_block(u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for (address, value) in [
                (ONE_FLOAT, 1.0),
                (FLOAT_255, 255.0),
                (FLOAT_510, 510.0),
                (FLOAT_2, 2.0),
                (FLOAT_4, 4.0),
                (FLOAT_8, 8.0),
                (FLOAT_16, 16.0),
            ] {
                e.mem.set_f32(address, value);
            }
            e.mem.set_f64(SCALE_DOUBLE, 1.0 / 65536.0);
            st(e, ALL_BITS, splat(u32::MAX));
            st(e, ONES, splat(1.0f32.to_bits()));
            st(e, SIGN_BITS, splat(0x8000_0000));
            for (lane, bit) in [1u32, 2, 4, 8].into_iter().enumerate() {
                e.mem.set_u32(RAY_LANE_MASKS + 4 * lane as u32, bit);
            }
            e.mem.set_u8(INIT_FLAG, 1);

            let (source, dest) = (0x0100_2000, 0x0100_2100);
            for i in 0..0x70 {
                e.mem.set_u8(source + i, i as u8 + 1);
            }
            args![dest, source].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_size_uses_the_object_count_and_the_fixed_capacity_flag() {
        Diff::new(entry!(0x00dd_4b80, sdk::support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag::the_size_uses_the_object_count_and_the_fixed_capacity_flag(u32, u32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.put_vtable(0x0075_0000, &[0, 0, 0, 0, 0x0075_0100]);
        e.register(0x0075_0100, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, 0x0075_0000);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0xc, 3);
args![this, object].to_vec()
}).run().assert_same();
    }
}

mod support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF: u32 = 0x0101_6248;
    const INIT_FIRST: u32 = 0x00dd_50f0;
    const INIT_SECOND: u32 = 0x00dd_5150;
    const SETTING_A: u32 = 0x0101_df44;
    const SETTING_B: u32 = 0x0101_81bc;
    const ZERO: u32 = 0x0101_1d78;
    #[test]
    fn the_constructor_initializes_both_sub_records_and_sets_the_defaults() {
        Diff::new(entry!(0x00dd_4bf0, sdk::support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults::the_constructor_initializes_both_sub_records_and_sets_the_defaults(u32, u32) -> u32)).goes_by_address(&[0x00dd_5150]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_6000, 0x0101_d000, 0x0101_8000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(HALF, 0.5);
        e.mem.set_f32(SETTING_A, 0.2);
        e.mem.set_f32(SETTING_B, 0.05);
        e.mem.set_f32(ZERO, 0.0);
        let log: RecordedCalls = Rc::default();
        for address in [INIT_FIRST, INIT_SECOND] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 4, 99);
args![this, 7u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_settings_block_is_copied_with_the_floats_quieted() {
        Diff::new(entry!(0x00dd_4c70, sdk::support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults::the_settings_block_is_copied_with_the_floats_quieted(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x30);
        e.mem.set_u32(source, 0x7f80_0001);
        e.mem.set_f32(source + 4, 2.0);
        e.mem.set_f32(source + 8, 3.0);
        for i in 0..4 {
            e.mem.set_u32(source + 0x10 + 4 * i, 0x7f80_0100 + i);
        }
        e.mem.set_u32(source + 0x20, 0xabcd);
        e.mem.set_u8(source + 0x24, 9);
        let this = e.mem.alloc(0x70);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod support_98_the_unit_defaults_and_the_word_copy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const DEFAULT_VALUE: u32 = 0x0101_e2bc;
    const HALF: u32 = 0x0101_6248;
    const MODE_0_VALUE: u32 = 0x0101_df44;
    const MODE_1_VALUE: u32 = 0x0101_81bc;
    #[test]
    fn the_unit_defaults_and_the_word_copy() {
        Diff::new(entry!(0x00dd_5150, sdk::support_98_the_unit_defaults_and_the_word_copy::the_unit_defaults_and_the_word_copy(u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        for page in [0x0101_e000, 0x0101_d000, 0x0101_8000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(DEFAULT_VALUE, 0.1);
        e.mem.set_f32(MODE_0_VALUE, 0.2);
        e.mem.set_f32(MODE_1_VALUE, 0.05);
        e.mem.set_f32(HALF, 0.5);

        let this = e.mem.alloc(0x30);
args![this, 0xdeadu32].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppshapemediator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SIGN_MASK: u32 = 0x010c_44d0;
    const COUNT_DOUBLE: u32 = 0x0900_0010;
    const FIRST_KEY_DOUBLE: u32 = 0x0900_0020;
    const LOOKUP_DOUBLE: u32 = 0x0900_0040;
    const NEXT_KEY_DOUBLE: u32 = 0x0900_0030;
    const SUPPORT_DOUBLE: u32 = 0x0900_0050;
    fn container(e: &mut Engine) -> u32 {
        object_with(
            e,
            &[
                (4, COUNT_DOUBLE),
                (8, FIRST_KEY_DOUBLE),
                (0xc, NEXT_KEY_DOUBLE),
                (0x14, LOOKUP_DOUBLE),
            ],
        )
    }
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x20);
        for &(offset, address) in slots {
            e.mem.set_u32(vtable + offset, address);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }
    #[test]
    fn hkp_mopp_shape_mediator_split_primitive() {
        Diff::new(entry!(
            0x00dd_5260,
            sdk::hkpmoppshapemediator::hkp_mopp_shape_mediator_split_primitive(
                Ptr, Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            e.register(COUNT_DOUBLE, |_, _| Ret {
                eax: 5,
                ..Ret::default()
            });
            e.register(FIRST_KEY_DOUBLE, |_, _| Ret {
                eax: 100,
                ..Ret::default()
            });
            e.register(NEXT_KEY_DOUBLE, |_, a| Ret {
                eax: a[1] + 1,
                ..Ret::default()
            });
            e.register(LOOKUP_DOUBLE, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
            e.register(SUPPORT_DOUBLE, |e, a| {
                let x = e.mem.f32(a[1]);
                let low = e.mem.f32(a[0] + 4);
                let high = e.mem.f32(a[0] + 8);
                Ret {
                    st0: f64::from((x * low).max(x * high)),
                    ..Ret::default()
                }
            });

            let primitive = e.mem.alloc(0x14);
            let copy = e.mem.alloc(0x18);
            for word in 0..5 {
                e.mem.set_u32(primitive + 4 * word, 0x10 + word);
            }
            e.mem.set_u32(copy + 0x14, 0x77);
            args![0u32, primitive, 1u32, 2u32, 3u32, copy].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_constructor_takes_the_count_from_the_container() {
        Diff::new(entry!(0x00dd_52a0, sdk::hkpmoppshapemediator::the_constructor_takes_the_count_from_the_container(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.register(COUNT_DOUBLE, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        e.register(FIRST_KEY_DOUBLE, |_, _| Ret {
            eax: 100,
            ..Ret::default()
        });
        e.register(NEXT_KEY_DOUBLE, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        e.register(LOOKUP_DOUBLE, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(SUPPORT_DOUBLE, |e, a| {
            let x = e.mem.f32(a[1]);
            let low = e.mem.f32(a[0] + 4);
            let high = e.mem.f32(a[0] + 8);
            Ret {
                st0: f64::from((x * low).max(x * high)),
                ..Ret::default()
            }
        });

        let container = container(e);
        let mediator = e.mem.alloc(0x20);
        e.mem.set_u32(mediator + 4, 0xaaaa_bbbb);
args![mediator, container].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppcachedshapemediator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    const SOURCE_FIRST: u32 = 0x0900_0402;
    const SOURCE_NEXT: u32 = 0x0900_0403;
    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    fn push(log: &Log, row: Vec<u32>) {
        log.borrow_mut().push(row);
    }
    const SHAPE_FLAG: u32 = 0x0900_0407;
    const SOURCE_COUNT: u32 = 0x0900_0401;
    const SOURCE_SHAPE: u32 = 0x0900_0404;
    fn log_double(e: &mut Engine, addr: u32, log: &Log, tag: u32) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            let mut row = vec![tag];
            row.extend_from_slice(a);
            push(&sink, row);
            Ret::default()
        });
    }
    #[test]
    fn hkp_mopp_cached_shape_mediator_get_primitives() {
        Diff::new(entry!(
            0x00dd_55f0,
            sdk::hkpmoppcachedshapemediator::hkp_mopp_cached_shape_mediator_get_primitives(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Log = Rc::default();
            e.register_double(SOURCE_FIRST, |_, _| Ret {
                eax: 100,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SOURCE_NEXT, move |_, a| {
                push(&sink, a.to_vec());
                Ret {
                    eax: a[1] + 1,
                    ..Ret::default()
                }
            });
            let source = object_with_slots(e, &[(8, SOURCE_FIRST), (0xc, SOURCE_NEXT)]);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x14, source);
            e.mem.set_u32(this + 0x18, 3);
            let output = e.mem.alloc(0x80);
            e.mem.set_u32(output + 8, 0x7777);
            args![this, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_cached_shape_mediator_split_primitive() {
        Diff::new(entry!(
            0x00dd_5630,
            sdk::hkpmoppcachedshapemediator::hkp_mopp_cached_shape_mediator_split_primitive(
                Ptr, Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            let primitive = e.mem.alloc(0x20);
            for word in 0..5 {
                e.mem.set_u32(primitive + 4 * word, 0x10 + word);
            }
            let output = e.mem.alloc(0x20);
            e.mem.set_u32(output + 0x14, 0x99);
            args![this, primitive, 1u32, 2u32, 3u32, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_mopp_cached_shape_mediator_set_splitting_plane_directions() {
        Diff::new(entry!(0x00dd_5cd0, sdk::hkpmoppcachedshapemediator::hkp_mopp_cached_shape_mediator_set_splitting_plane_directions(Ptr, Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Log = Rc::default();
        e.register_double(SOURCE_COUNT, |_, _| Ret {
            eax: 3,
            ..Ret::default()
        });
        e.register_double(SOURCE_FIRST, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        e.register_double(SOURCE_NEXT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });

        let convex = object_with_slots(e, &[(0x14, SHAPE_FLAG)]);
        let flat = object_with_slots(e, &[(0x14, SHAPE_FLAG + 1)]);
        e.register_double(SHAPE_FLAG, |_, _| Ret {
            eax: 0xffff_ff01,
            ..Ret::default()
        });
        e.register_double(SHAPE_FLAG + 1, |_, _| Ret::default());
        let sink = Rc::clone(&log);
        e.register_double(SOURCE_SHAPE, move |_, a| {
            push(&sink, vec![1, a[1]]);
            Ret {
                eax: if a[1] == 8 { flat } else { convex },
                ..Ret::default()
            }
        });
        log_double(e, 0x00dd5b00, &log, 2);
        let source = object_with_slots(
            e,
            &[
                (4, SOURCE_COUNT),
                (8, SOURCE_FIRST),
                (0xc, SOURCE_NEXT),
                (0x14, SOURCE_SHAPE),
            ],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, source);
args![this, 0x3000u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_empties_the_array_and_reads_the_count_from_the_source() {
        Diff::new(entry!(0x00dd_5d50, sdk::hkpmoppcachedshapemediator::the_constructor_empties_the_array_and_reads_the_count_from_the_source(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register_double(SOURCE_COUNT, |_, _| Ret {
            eax: 12,
            ..Ret::default()
        });
        let source = object_with_slots(e, &[(4, SOURCE_COUNT)]);
        let this = e.mem.alloc(0x40);
args![this, source].to_vec()
}).run().assert_same();
    }
}

mod hkplaneequationutil {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_CONFIG_CONSTRUCT: u32 = 0x00d7_4d40;
    const BUILD_FROM_PLANES: u32 = 0x00d7_74a0;
    const CONVEX_HULL_CONSTRUCT: u32 = 0x00d7_6ca0;
    const CONVEX_HULL_DESTRUCT: u32 = 0x00d7_6940;
    const FETCH_POSITIONS: u32 = 0x00d7_6120;
    fn hull_doubles(e: &mut Engine, build_result: i32) -> Calls {
        let calls: Calls = Rc::default();
        for address in [
            CONVEX_HULL_CONSTRUCT,
            BUILD_FROM_PLANES,
            FETCH_POSITIONS,
            CONVEX_HULL_DESTRUCT,
        ] {
            let sink = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret {
                    eax: if address == BUILD_FROM_PLANES {
                        build_result as u32
                    } else {
                        0
                    },
                    ..Ret::default()
                }
            });
        }
        let sink = Rc::clone(&calls);
        e.register_double(BUILD_CONFIG_CONSTRUCT, move |_, a| {
            sink.borrow_mut().push((BUILD_CONFIG_CONSTRUCT, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        calls
    }
    fn planes(e: &mut Engine, count: u32) -> u32 {
        let planes = e.mem.alloc(0x10);
        e.mem.set_u32(planes, 0x7000);
        e.mem.set_u32(planes + 4, count);
        planes
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn get_convex_vertices_from_plane_equations() {
        Diff::new(entry!(0x00dd_6270, sdk::hkplaneequationutil::get_convex_vertices_from_plane_equations(Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _calls = hull_doubles(e, 0);
        let planes = planes(e, 3);
args![planes, 0x8000u32].to_vec()
}).run().assert_same();
    }
}

mod hkfreelist {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn block_of(e: &mut Engine, next: u32, first: u32, count: u32) -> u32 {
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, next);
        e.mem.set_u32(block + 8, first);
        e.mem.set_u32(block + 0xc, count);
        block
    }

    fn full_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(
            0x4600_0000,
            &[
                0,
                ALLOC_SLOT_4,
                FREE_SLOT_8,
                0,
                SIZE_SLOT_10,
                0,
                ARRAY_ALLOC_18,
                ARRAY_FREE_1C,
            ],
        );
        e.register(ALLOC_SLOT_4, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_SLOT_8, |_, _| Ret::default());
        e.register(SIZE_SLOT_10, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        e.register(ARRAY_ALLOC_18, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(ARRAY_FREE_1C, |_, _| Ret::default());
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4600_0000);
        allocator
    }
    fn install_sort(e: &mut Engine) {
        e.register(0x00dd_7d00, |e, a| {
            let mut words: Vec<u32> = (a[1]..=a[2]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
            words.sort_unstable();
            for (i, word) in words.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * (a[1] + i as u32), word);
            }
            Ret::default()
        });
    }
    fn list_of(e: &mut Engine, allocator: u32) -> u32 {
        let list = e.mem.alloc(0x34);
        e.mem.set_u32(list + 4, 0x10);
        e.mem.set_u32(list + 0x30, allocator);
        list
    }

    const ALLOC_SLOT_4: u32 = 0x4600_0004;
    const ARRAY_ALLOC_18: u32 = 0x4600_0018;
    const ARRAY_FREE_1C: u32 = 0x4600_001c;
    const FREE_SLOT_8: u32 = 0x4600_0008;
    const SIZE_SLOT_10: u32 = 0x4600_0010;
    #[test]
    fn the_default_constructor_clears_all_but_the_word_at_8() {
        Diff::new(entry!(0x00dd_7110, sdk::hkfreelist::the_default_constructor_clears_all_but_the_word_at_8(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let record = e.mem.alloc(0x34);
        e.mem.write(record, &[0xcd; 0x34]);
args![record].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_free_list_get_blocks() {
        Diff::new(entry!(
            0x00dd_7480,
            sdk::hkfreelist::hk_free_list_get_blocks(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let list = e.mem.alloc(0x34);
            let used_second = block_of(e, 0, 0, 0);
            let used_first = block_of(e, used_second, 0, 0);
            let spare = block_of(e, 0, 0, 0);
            e.mem.set_u32(list + 0xc, used_first);
            e.mem.set_u32(list + 0x10, spare);
            let out = e.mem.alloc(0x10);
            args![list, out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_free_list_find_garbage() {
        Diff::new(entry!(0x00dd_7680, sdk::hkfreelist::hk_free_list_find_garbage(Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let allocator = full_allocator(e);
                install_sort(e);
                let region = e.mem.alloc(0x100);
                let list = list_of(e, allocator);
                let block_a = block_of(e, 0, region, 2);
                let block_c = block_of(e, 0, region + 0x80, 2);
                e.mem.set_u32(block_a, block_c);
                e.mem.set_u32(list + 0xc, block_a);

                e.mem.set_u32(list + 0x20, region + 0x80);
                e.mem.set_u32(list + 0x24, region + 0xa0);
                args![list].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hklargeblockallocator {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const VTABLE: u32 = 0x010d_7c34;
    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;
    const FALLBACK_ROOM: u32 = 0x0900_3008;
    const FALLBACK_VTABLE: u32 = 0x0128_2100;
    const SERVER_ALLOC: u32 = 0x0900_3003;
    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;
    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;
    const SERVER_FLAG: u32 = 0x0900_3001;
    const SERVER_FREE: u32 = 0x0900_3004;
    const SERVER_RESIZE: u32 = 0x0900_3005;
    const SERVER_ROUND: u32 = 0x0900_3002;
    const SERVER_VTABLE: u32 = 0x0128_2000;
    const SWITCHES: u32 = 0x0127_0900;
    fn alloc(e: &mut Engine, allocator: u32, size: u32) -> u32 {
        e.call(0x00dd_84c0, &args![allocator, size]).u32()
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }
    fn set_switches(e: &mut Engine, flag: u32, resize_ok: u32, alloc_fails: u32) {
        e.mem.set_u32(SWITCHES, flag);
        e.mem.set_u32(SWITCHES + 4, resize_ok);
        e.mem.set_u32(SWITCHES + 8, alloc_fails);
    }
    #[test]
    fn hk_free_list_allocator_server_scalar_deleting_destructor() {
        Diff::new(entry!(0x00dd_7de0, sdk::hklargeblockallocator::hk_free_list_allocator_server_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let object = e.mem.alloc(8);
args![object, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_large_block_allocator_critical_alloc() {
        Diff::new(entry!(0x00dd_8700, sdk::hklargeblockallocator::hk_large_block_allocator_critical_alloc(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let (allocator, _) = heap(e);
        set_switches(e, 0, 0, 0);
args![allocator, 100u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_large_block_allocator_get_allocated_size() {
        Diff::new(entry!(0x00dd_8a80, sdk::hklargeblockallocator::hk_large_block_allocator_get_allocated_size(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let block = e.mem.alloc(0x40) + 0x10;
        e.mem.set_u32(block - 0xc, 0x103);
args![0u32, block, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_heap_walk_visits_every_chunk_and_the_statistics_add_up() {
        Diff::new(entry!(
            0x00dd_8b20,
            sdk::hklargeblockallocator::the_heap_walk_visits_every_chunk_and_the_statistics_add_up(
                Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            set_switches(e, 0, 0, 0);
            alloc(e, allocator, 100);
            let segment = e.mem.u32(allocator + 0xa8);
            let _first = e.mem.u32(segment + 0x10);
            let _top = e.mem.u32(allocator + 0x10);
            let _fence = e.mem.u32(segment + 0x14) - 0x10;
            let walk = e.mem.alloc(16);
            args![allocator, walk].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hksystemclock {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hk_windows_system_clock_get_tick_counter() {
        Diff::new(entry!(
            0x00dd_8e00,
            sdk::hksystemclock::hk_windows_system_clock_get_tick_counter(Ptr) -> u64
        ))
        .family(&HAVOK)
        .setup(|e, _| {
            e.start_repeatable_clock();
            vec![0]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn host_tick_counter_reads_between_two_host_samples() {
        let mut engine = Engine::new();
        let start = engine_core::thread_cpu::read_time_stamp_counter();
        let sample =
            sdk::hksystemclock::hk_windows_system_clock_get_tick_counter(&mut engine, Ptr::new(0));
        let end = engine_core::thread_cpu::read_time_stamp_counter();
        assert!(start > 0 && (start..=end).contains(&sample));
    }
}

mod support_99_the_archive_over_a_reader_references_it {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const READER_FACTORY: u32 = 0x0126_8364;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEMORY_STREAM_READER: u32 = 0x00e0_5b40;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn logging(e: &mut Engine, name: &'static str, address: u32, answer: u32) -> Log {
        let log: Log = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((name, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn table(e: &mut Engine) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30);
        let alpha = e.mem.alloc(8);
        e.mem.set_cstr(alpha, b"alpha");
        let beta = e.mem.alloc(8);
        e.mem.set_cstr(beta, b"beta");
        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 0xc, beta);
        e.mem.set_u32(entries + 0x18, 0);
        for (i, f) in [0x0079_0100u32, 0x0079_0200, 0x0079_0300]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(entries + 0xc * i as u32 + 4, f);
            let add = 100 * (i as u32 + 1);
            e.register_double(f, move |_, a| Ret {
                eax: a[0] + add,
                ..Ret::default()
            });
        }
        let section = e.mem.alloc(8);
        e.mem.set_u32(this + 0xc, entries);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u32(this + 0x18, section);
        let log: Log = Rc::default();
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, vec![a[0]]));
                Ret::default()
            });
        }
        e.register(STRING_COMPARE, |e, a| {
            let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: u32::from(x != y),
                ..Ret::default()
            }
        });
        (this, log)
    }
    #[test]
    fn the_archive_over_a_reader_references_it() {
        Diff::new(entry!(0x00dd_9130, sdk::support_99_the_archive_over_a_reader_references_it::the_archive_over_a_reader_references_it(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = logging(e, "add", ADD_REFERENCE, 0);
        let this = e.mem.alloc(0x10);
args![this, 0x4242u32, 0x1ffu32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_archive_by_name_asks_the_global_for_a_reader() {
        Diff::new(entry!(0x00dd_9160, sdk::support_99_the_archive_over_a_reader_references_it::the_archive_by_name_asks_the_global_for_a_reader(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(READER_FACTORY, 4);
        let factory = e.mem.alloc(8);
        e.put_vtable(0x0078_0000, &[0, 0, 0, 0x0078_0100]);
        e.mem.set_u32(factory, 0x0078_0000);
        e.set_global(READER_FACTORY, factory);
        e.register_double(0x0078_0100, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x10);
args![this, 0x5000u32, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_archive_over_memory_builds_a_memory_stream_reader() {
        Diff::new(entry!(0x00dd_91a0, sdk::support_99_the_archive_over_a_reader_references_it::the_archive_over_memory_builds_a_memory_stream_reader(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let allocator = e.mem.alloc(8);
        e.put_vtable(0x0078_1000, &[0, 0x0078_1100]);
        e.mem.set_u32(allocator, 0x0078_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let block = e.mem.alloc(0x20);

        let sizes: Log = Rc::default();
        let seen = Rc::clone(&sizes);
        e.register_double(0x0078_1100, move |_, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let _constructed = logging(e, "reader", MEMORY_STREAM_READER, 0x7777);
        let this = e.mem.alloc(0x10);
args![this, 0x9000u32, 0x40u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_text_of_an_entry_is_read_inside_the_critical_section_without_its_flag() {
        Diff::new(entry!(0x00dd_9240, sdk::support_99_the_archive_over_a_reader_references_it::the_text_of_an_entry_is_read_inside_the_critical_section_without_its_flag(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _log) = table(e);
        let _section = e.mem.u32(this + 0x18);
        let entries = e.mem.u32(this + 0xc);
        let _alpha = e.mem.u32(entries) & !1;
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_99_every_byte_is_added_in_order {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_BYTE: u32 = 0x00cb_1fb0;
    const ADD_BYTE_WITH_ALLOCATOR: u32 = 0x00cb_1870;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn setup(e: &mut Engine, bytes: Option<&[u8]>) -> (u32, Rc<RefCell<Vec<Vec<u32>>>>) {
        e.put_vtable(0x007a_0000, &[0, 0, SOURCE_DOUBLE]);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, 0x007a_0000);
        let data = e.mem.alloc(16);
        if let Some(b) = bytes {
            for (i, v) in b.iter().enumerate() {
                e.mem.set_u8(data + i as u32, *v);
            }
        }
        let count = bytes.map_or(0, |b| b.len() as u32);
        e.register_double(SOURCE_DOUBLE, move |e, a| {
            assert_eq!((e.mem.u32(a[1]), e.mem.u32(a[2])), (0, 0));
            if count > 0 {
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[2], count);
            }
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        for address in [ADD_BYTE, ADD_BYTE_WITH_ALLOCATOR] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
        }
        (source, log)
    }
    const SOURCE_DOUBLE: u32 = 0x007a_0100;
    #[test]
    fn every_byte_is_added_in_order() {
        Diff::new(entry!(
            0x00dd_95b0,
            sdk::support_99_every_byte_is_added_in_order::every_byte_is_added_in_order(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (source, _log) = setup(e, Some(b"abc"));
            args![0x1000u32, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_allocator_form_passes_the_allocator_and_the_source() {
        Diff::new(entry!(0x00dd_9600, sdk::support_99_every_byte_is_added_in_order::the_allocator_form_passes_the_allocator_and_the_source(u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (source, _log) = setup(e, Some(&[0x80, 7]));
args![0x1000u32, source].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_text_address_and_length_are_stored {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const VCALL_THIS: u32 = 0x7777_0000;
    #[test]
    fn the_text_address_and_length_are_stored() {
        Diff::new(entry!(0x00dd_b2f0, sdk::support_99_the_text_address_and_length_are_stored::the_text_address_and_length_are_stored(u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let out = e.mem.alloc(8);
args![VCALL_THIS, out, out + 4].to_vec()
}).run().assert_same();
    }
}

mod hkinspectprocess {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    fn router_for_00ddb710(e: &mut Engine, block: u32) {
        e.map(block, 0x100);
        e.put_vtable(0x0900_0000, &[0, 0x0900_0100]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x0900_0000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(0x0900_0100, move |_, a| {
            assert_eq!(a[1], 0x30);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
    }
    #[test]
    fn answers_zero_when_the_constructor_answers_null() {
        Diff::new(entry!(0x00dd_b710, sdk::hkinspectprocess::answers_zero_when_the_constructor_answers_null(u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        router_for_00ddb710(e, 0x0800_0000);
        e.register(0x00dd_b600, |_, _| Ret::default());
args![0x77u32].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_global_word_is_answered {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const GLOBAL_WORD: u32 = 0x0126_9cd4;
    #[test]
    fn the_global_word_is_answered() {
        Diff::new(entry!(0x00dd_beb0, sdk::support_99_the_global_word_is_answered::the_global_word_is_answered() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(GLOBAL_WORD, 4);
        e.set_global(GLOBAL_WORD, 0xfeed_u32);
args![].to_vec()
}).run().assert_same();
    }
}

mod support_99_the_global_word_is_answered_group_234 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const GLOBAL_WORD: u32 = 0x0126_9cdc;
    #[test]
    fn the_global_word_is_answered() {
        Diff::new(entry!(0x00dd_cbe0, sdk::support_99_the_global_word_is_answered_group_234::the_global_word_is_answered() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(GLOBAL_WORD, 4);
        e.set_global(GLOBAL_WORD, 0xbeef_u32);
args![].to_vec()
}).run().assert_same();
    }
}

mod hkpworldviewerbase {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const CONTEXT_ADD_LISTENER: u32 = 0x00cd_2470;
    const CONTEXT_REMOVE_LISTENER: u32 = 0x00cd_2210;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const PHYSICS_TEXT: u32 = 0x010c_b2c0;
    const STRING_COMPARE: u32 = 0x00cb_0fa0;
    fn log_callees(e: &mut Engine) -> Log {
        let log: Log = Rc::default();
        for address in [
            OPERATOR_DELETE,
            CONTEXT_REMOVE_LISTENER,
            CONTEXT_ADD_LISTENER,
            REMOVE_REFERENCE,
            ADD_REFERENCE,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn contexts_named(e: &mut Engine, names: &[u32]) -> (Ptr, Vec<u32>) {
        let list = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(list, data);
        e.mem.set_u32(list + 4, names.len() as u32);
        let mut objects = Vec::new();
        for (i, &name) in names.iter().enumerate() {
            let hook = 0x0900_0100 + i as u32;
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(table + 4, hook);
            e.register_double(hook, move |_, _| Ret {
                eax: name,
                ..Ret::default()
            });
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object, table);
            e.mem.set_u32(data + 4 * i as u32, object);
            objects.push(object);
        }
        (Ptr::new(list), objects)
    }
    fn register_compare(e: &mut Engine) {
        e.register_double(STRING_COMPARE, |_, a| {
            assert_eq!(a[0], PHYSICS_TEXT);
            Ret {
                eax: u32::from(a[1] != 0x1111),
                ..Ret::default()
            }
        });
    }
    #[test]
    fn hkp_physics_context_world_listener_scalar_deleting_destructor() {
        Diff::new(entry!(0x00dd_cc40, sdk::hkpworldviewerbase::hkp_physics_context_world_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = log_callees(e);
        let this = e.mem.alloc(0x40);
args![this, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_world_viewer_base_construct() {
        Diff::new(entry!(0x00dd_ccb0, sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _log = log_callees(e);
        register_compare(e);
        let (list, _objects) = contexts_named(e, &[0x2222, 0x1111, 0x1111]);
        let this = e.mem.alloc(0x40);
args![this, list].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_scalar_deleting_destructor_frees_only_with_bit_zero {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const FREE_OBJECT: u32 = 0x7000_0003;
    #[test]
    fn the_scalar_deleting_destructor_frees_only_with_bit_zero() {
        Diff::new(entry!(0x00de_10b0, sdk::support_101_the_scalar_deleting_destructor_frees_only_with_bit_zero::the_scalar_deleting_destructor_frees_only_with_bit_zero(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_OBJECT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_OBJECT, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 4, 0xffff_1234);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod hkdisplayaabb {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    #[test]
    fn hk_display_aabb_set_extents() {
        Diff::new(entry!(
            0x00de_1170,
            sdk::hkdisplayaabb::hk_display_aabb_set_extents(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = dirty_box(e);
            let minimum = aligned_block(e, 16);
            let maximum = aligned_block(e, 16);
            for i in 0..4 {
                e.mem.set_u32(minimum + 4 * i, 0x10 + i);
                e.mem.set_u32(maximum + 4 * i, 0x20 + i);
            }
            args![this, minimum, maximum].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn construct_with_extents_copies_them_word_by_word() {
        Diff::new(entry!(0x00de_1190, sdk::hkdisplayaabb::construct_with_extents_copies_them_word_by_word(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = dirty_box(e);

        let source = e.mem.alloc(0x20) + 4;
        for i in 0..8 {
            e.mem.set_u32(source + 4 * i, 0x100 + i);
        }
args![this, source, source + 16].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_display_aabb_construct() {
        Diff::new(entry!(0x00de_1210, sdk::hkdisplayaabb::hk_display_aabb_construct(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = dirty_box(e);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod hkdisplaybox {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        (e.mem.alloc(size + 16) + 15) & !15
    }
    fn dirty_box(e: &mut Engine) -> u32 {
        let this = aligned_block(e, 0x80);
        for offset in (0..0x80).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        this
    }
    #[test]
    fn hk_display_box_construct() {
        Diff::new(
            entry!(0x00de_1f50, sdk::hkdisplaybox::hk_display_box_construct(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = dirty_box(e);
            let source = aligned_block(e, 16);
            for i in 0..4 {
                e.mem.set_u32(source + 4 * i, 0x100 + i);
            }
            args![this, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_display_box_construct_ov2() {
        Diff::new(entry!(0x00de_1fc0, sdk::hkdisplaybox::hk_display_box_construct_ov2(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = dirty_box(e);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn set_half_extents_and_transform_copies_the_five_vectors() {
        Diff::new(entry!(
            0x00de_2010,
            sdk::hkdisplaybox::set_half_extents_and_transform_copies_the_five_vectors(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = dirty_box(e);
            let extents = aligned_block(e, 16);
            let transform = aligned_block(e, 0x40);
            for i in 0..4 {
                e.mem.set_u32(extents + 4 * i, 0x10 + i);
            }
            for i in 0..16 {
                e.mem.set_u32(transform + 4 * i, 0x100 + i);
            }
            args![this, extents, transform].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_world_added_adds_the_post_simulation_listener {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const WORLD_ADD_LISTENER: u32 = 0x00c9_3920;
    const BASE_CONSTRUCT: u32 = 0x00dd_ccb0;
    fn log_calls(e: &mut Engine, addresses: &[u32]) -> Log {
        let log: Log = Rc::default();
        for &address in addresses {
            let log = log.clone();
            e.register_double(address, move |_, words| {
                log.borrow_mut().push((address, words.to_vec()));
                Ret::default()
            });
        }
        log
    }
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn context(e: &mut Engine, worlds: &[u32]) -> u32 {
        let context = e.mem.alloc(0x80);
        let array = e.mem.alloc(16);
        for (i, w) in worlds.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *w);
        }
        e.mem.set_u32(context + 0x6c, array);
        e.mem.set_u32(context + 0x70, worlds.len() as u32);
        context
    }
    #[test]
    fn world_added_adds_the_post_simulation_listener() {
        Diff::new(entry!(0x00de_2950, sdk::support_101_world_added_adds_the_post_simulation_listener::world_added_adds_the_post_simulation_listener(Ptr, u32))).goes_by_address(&[0x00c9_3920]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = log_calls(e, &[WORLD_ADD_LISTENER]);
args![0x1020u32, 0x5555u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_constructor_runs_the_base_and_stores_the_vtables() {
        Diff::new(entry!(0x00de_29b0, sdk::support_101_world_added_adds_the_post_simulation_listener::the_constructor_runs_the_base_and_stores_the_vtables(Ptr, u32, u32) -> Ptr)).goes_by_address(&[0x00dd_ccb0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = log_calls(e, &[BASE_CONSTRUCT]);
        let viewer = e.mem.alloc(0x40);
        e.mem.set_f32(viewer + 0x2c, 9.0);
args![viewer, 0x7000u32, 0x3f80_0000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn init_calls_the_listener_slot_for_every_world() {
        Diff::new(entry!(0x00de_2a00, sdk::support_101_world_added_adds_the_post_simulation_listener::init_calls_the_listener_slot_for_every_world(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let process = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(process + 0x18, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        let ctx = context(e, &[0x111, 0x222, 0x333]);
        e.mem.set_u32(process + 0x1c, ctx);
        let _log = log_calls(e, &[0x0900_0004]);
args![process].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_setup_record_gets_the_default_float {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const SETUP_DEFAULT: u32 = 0x0101_7d00;
    #[test]
    fn the_setup_record_gets_the_default_float() {
        Diff::new(entry!(0x00de_3050, sdk::support_101_the_setup_record_gets_the_default_float::the_setup_record_gets_the_default_float(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_7000, 0x1000);
        e.mem.set_u32(SETUP_DEFAULT, 0x3a83_126f);
        let setup = e.mem.alloc(8);
args![setup].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_builder_constructor_stores_the_vtable_and_the_setup_word() {
        Diff::new(entry!(0x00de_3060, sdk::support_101_the_setup_record_gets_the_default_float::the_builder_constructor_stores_the_vtable_and_the_setup_word(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let setup = e.mem.alloc(8);
        e.mem.set_u32(setup, 0x3a83_126f);
        let this = e.mem.alloc(0x20);
        for word in 0..8 {
            e.mem.set_u32(this + 4 * word, 0xdead_0000 + word);
        }
args![this, setup].to_vec()
}).run().assert_same();
    }
}

mod support_101_a_signalling_constant_is_stored_quiet {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const FIRST_CONSTANT: u32 = 0x0101_622c;
    const PRIMITIVE_DRAWER_CONSTRUCT: u32 = 0x00e1_0a00;
    #[test]
    fn a_signalling_constant_is_stored_quiet() {
        Diff::new(entry!(0x00de_4470, sdk::support_101_a_signalling_constant_is_stored_quiet::a_signalling_constant_is_stored_quiet(Ptr) -> Ptr)).goes_by_address(&[0x00e1_0a00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_6000, 0x1000);
        e.mem.set_u32(FIRST_CONSTANT, 0x7f80_0001);
        e.register(PRIMITIVE_DRAWER_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x100);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintdrawer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARROW_FACTOR: u32 = 0x0101_8a90;
    const DRAW_POINT_PAIR: u32 = 0x00e1_0bf0;
    const ORANGE_GREEN: u32 = 0x0101_6248;
    fn drawer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        for word in 8..0x30 {
            e.mem.set_u32(this + 4 * word, 0x100 + word);
        }
        e.mem.set_f32(this + 0x1c, 4.0);
        e.mem.set_f32(this + 8, 0.5);
        e.mem.set_f32(this + 0xc, 0.25);
        this
    }
    #[test]
    fn draw_pivots() {
        Diff::new(entry!(
            0x00de_44c0,
            sdk::hkpconstraintdrawer::draw_pivots(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(ORANGE_GREEN, 0.5f32.to_bits());
            e.mem.set_f64(ARROW_FACTOR, 0.2);

            let this = drawer(e);
            let log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(DRAW_POINT_PAIR, move |_, a| {
                sink.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![this, 0xaaaau32, 0xbbbbu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_scale() {
        Diff::new(entry!(
            0x00de_47d0,
            sdk::hkpconstraintdrawer::set_scale(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(ORANGE_GREEN, 0.5f32.to_bits());
            e.mem.set_f64(ARROW_FACTOR, 0.2);

            let this = e.mem.alloc(0x40);
            args![this, 1.5f32.to_bits()].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_common_parameters() {
        Diff::new(entry!(
            0x00de_47e0,
            sdk::hkpconstraintdrawer::update_common_parameters(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(ORANGE_GREEN, 0.5f32.to_bits());
            e.mem.set_f64(ARROW_FACTOR, 0.2);

            let this = e.mem.alloc(0x100);
            let first_body = e.mem.alloc(0x140);
            let second_body = e.mem.alloc(0x140);
            for word in 0..16 {
                e.mem.set_u32(first_body + 0xf0 + 4 * word, 0xa00 + word);
                e.mem.set_u32(second_body + 0xf0 + 4 * word, 0xb00 + word);
            }
            let constraint = e.mem.alloc(0x40);
            e.mem.set_u32(constraint + 0x14, first_body);
            e.mem.set_u32(constraint + 0x18, second_body);
            let first_out = e.mem.alloc(0x40);
            let second_out = e.mem.alloc(0x40);
            args![this, constraint, first_out, second_out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_default_constructor_zeroes_the_parameters {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_default_constructor_zeroes_the_parameters() {
        Diff::new(entry!(0x00de_4a80, sdk::support_101_the_default_constructor_zeroes_the_parameters::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = e.mem.alloc(0xa0);
        for word in 0..0xa0 / 4 {
            e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
        }
args![me].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_default_constructor_zeroes_the_parameters_group_244 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn the_default_constructor_zeroes_the_parameters() {
        Diff::new(entry!(0x00de_5450, sdk::support_101_the_default_constructor_zeroes_the_parameters_group_244::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let me = e.mem.alloc(0x90);
        for word in 0..0x90 / 4 {
            e.mem.set_u32(me + 4 * word, 0xdead_0000 + word);
        }
args![me].to_vec()
}).run().assert_same();
    }
}

mod hkppointtopathconstraintdata {
    const SIGN_MASK: u32 = 0x010c_44d0;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const VECTOR_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    fn data_object(e: &mut Engine) -> u32 {
        e.mem.alloc(0xb0)
    }
    #[test]
    fn point_to_path_calc_pivot() {
        Diff::new(entry!(
            0x00de_e820,
            sdk::hkppointtopathconstraintdata::point_to_path_calc_pivot(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [0x0101_1000, 0x0101_7000, 0x0101_6000, 0x010c_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }

            e.register(VECTOR_SET_TRANSFORMED_POS, |_, _| Ret::default());
            let data = data_object(e);
            args![data, 0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_pulley_constructor_stores_the_defaults {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn filter(e: &mut Engine, offset: u32, slot: u32, byte: u8) -> (u32, Seen) {
        let child = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(child + offset, vtable);
        e.mem.set_u32(vtable + slot, 0x0900_0000);
        let seen: Seen = Rc::default();
        let log = seen.clone();
        e.register_double(0x0900_0000, move |e, words| {
            log.borrow_mut().push(words.to_vec());
            e.mem.set_u8(words[1], byte);
            Ret {
                eax: words[1],
                ..Ret::default()
            }
        });
        (child, seen)
    }
    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn the_pulley_constructor_stores_the_defaults() {
        Diff::new(entry!(0x00de_efd0, sdk::support_101_the_pulley_constructor_stores_the_defaults::the_pulley_constructor_stores_the_defaults(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x80);
        for word in 0..0x20 {
            e.mem.set_u32(this + 4 * word, 0xdead_0000 + word);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_five_word_query_allows_without_a_child() {
        Diff::new(entry!(0x00de_f020, sdk::support_101_the_pulley_constructor_stores_the_defaults::the_five_word_query_allows_without_a_child(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
args![this, out, 1u32, 2u32, 3u32, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_seven_word_query_forwards_to_slot_zero_of_the_child() {
        Diff::new(entry!(0x00de_f070, sdk::support_101_the_pulley_constructor_stores_the_defaults::the_seven_word_query_forwards_to_slot_zero_of_the_child(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
        let (child, _seen) = filter(e, 0xc, 0, 0);
        e.mem.set_u32(this + 0x30, child);
args![this, out, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_four_word_query_forwards_to_the_sub_object_at_0x10() {
        Diff::new(entry!(0x00de_f0d0, sdk::support_101_the_pulley_constructor_stores_the_defaults::the_four_word_query_forwards_to_the_sub_object_at_0x10(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);
        let (child, _seen) = filter(e, 0x10, 0, 0);
        e.mem.set_u32(this + 0x2c, child);
args![this, out, 1u32, 2u32, 3u32, 4u32].to_vec()
}).run().assert_same();
    }
}

mod hkppaircollisionfilter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MAP_ERASE: u32 = 0x00cb_2000;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;
    const MAP_INSERT: u32 = 0x00cb_1bc0;
    const ALLOCATOR: u32 = 0x0030_2000;
    const ROUTER: u32 = 0x0030_1000;
    fn counter_map(e: &mut Engine) -> Counters {
        let counters: Counters = Rc::default();
        let get = Rc::clone(&counters);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
            let key = (u64::from(a[2]) << 32) | u64::from(a[1]);
            let value = get.borrow().get(&key).copied().unwrap_or(0);
            Ret {
                eax: value as u32,
                edx: (value >> 32) as u32,
                ..Ret::default()
            }
        });
        let insert = Rc::clone(&counters);
        e.register_double(MAP_INSERT, move |_, a| {
            let key = (u64::from(a[3]) << 32) | u64::from(a[2]);
            let value = (u64::from(a[5]) << 32) | u64::from(a[4]);
            insert.borrow_mut().insert(key, value);
            Ret::default()
        });
        let erase = Rc::clone(&counters);
        e.register_double(MAP_ERASE, move |_, a| {
            let key = (u64::from(a[2]) << 32) | u64::from(a[1]);
            erase.borrow_mut().remove(&key);
            Ret::default()
        });
        counters
    }
    type Counters = Rc<RefCell<HashMap<u64, u64>>>;
    #[test]
    fn hkp_pair_collision_filter_is_collision_enabled() {
        Diff::new(entry!(0x00de_f120, sdk::hkppaircollisionfilter::hkp_pair_collision_filter_is_collision_enabled(Ptr, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(ROUTER, 0x20);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });

        let filter = e.mem.alloc(0x60);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 9);
args![filter, out, 1u32, 2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn counters_keep_their_high_half() {
        Diff::new(entry!(0x00de_f1e0, sdk::hkppaircollisionfilter::counters_keep_their_high_half(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(ROUTER, 0x20);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });

        let counters = counter_map(e);
        let filter = e.mem.alloc(0x60);
        counters
            .borrow_mut()
            .insert(0x0000_0004_0000_0005, 0x1_0000_0000);
args![filter, 4u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn counting_a_pair_up_and_down_uses_the_symmetric_key() {
        Diff::new(entry!(0x00de_f2b0, sdk::hkppaircollisionfilter::counting_a_pair_up_and_down_uses_the_symmetric_key(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(ROUTER, 0x20);
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });

        let _counters = counter_map(e);
        let filter = e.mem.alloc(0x60);
args![filter, 7u32, 3u32].to_vec()
}).run().assert_same();
    }
}

mod hkpsolverexport {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const EXPORT_IMPULSES_AND_RHS: u32 = 0x00de_f570;
    #[test]
    fn hk_export_impulses_and_rhs() {
        Diff::new(entry!(
            0x00df_0680,
            sdk::hkpsolverexport::hk_export_impulses_and_rhs(u32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log = Rc::new(RefCell::new(Vec::new()));
            let double_log = Rc::clone(&log);
            e.register_double(EXPORT_IMPULSES_AND_RHS, move |_, a| {
                double_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![1u32, 2u32, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_first_block_marks_each_axis_with_a_unit_entry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn filled(e: &mut Engine, size: u32) -> u32 {
        let at = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_f32(at + 4 * word, SENTINEL);
        }
        at
    }
    const SENTINEL: f32 = 7.0;
    #[test]
    fn the_first_block_marks_each_axis_with_a_unit_entry() {
        Diff::new(entry!(0x00df_06a0, sdk::support_101_the_first_block_marks_each_axis_with_a_unit_entry::the_first_block_marks_each_axis_with_a_unit_entry(Ptr, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let flags = e.mem.alloc(0x40);
        let a = filled(e, 0xc0);
        let b = filled(e, 0xc0);
        e.mem.set_u8(flags, 0x05);
args![flags, 1u32, a, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_flag_entry_copy_picks_its_float_by_the_mode() {
        Diff::new(entry!(0x00df_0810, sdk::support_101_the_first_block_marks_each_axis_with_a_unit_entry::the_flag_entry_copy_picks_its_float_by_the_mode(u32, u32, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let flags = e.mem.alloc(0x80);
        let rows = e.mem.alloc(0x80);
        e.mem.set_u8(flags + 0x40, 0x10);
        e.mem.set_u32(flags + 0x40 + 0x28 + 4, 0x7f80_0001);
        e.mem.set_f32(flags + 0x40 + 0x28 + 8, 5.0);
args![1u32, 2u32, flags, rows].to_vec()
}).run().assert_same();
    }
}

mod support_101_the_flags_are_merged_into_the_object_behind_the_body {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PREPARE_BODY: u32 = 0x00cb_3c80;
    const APPLY_RECORD: u32 = 0x00cb_3da0;
    fn logging(e: &mut Engine, address: u32, eax: u32) -> CallLog {
        let log: CallLog = Rc::default();
        let seen = log.clone();
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                eax,
                ..Ret::default()
            }
        });
        log
    }
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn record(e: &mut Engine, at: u32, kind: u8, word: u32, flags: u32) {
        e.mem.set_u8(at, kind);
        e.mem.set_u32(at + 4, word);
        e.mem.set_u32(at + 8, flags);
    }
    #[test]
    fn the_flags_are_merged_into_the_object_behind_the_body() {
        Diff::new(entry!(0x00df_25d0, sdk::support_101_the_flags_are_merged_into_the_object_behind_the_body::the_flags_are_merged_into_the_object_behind_the_body(u32, Ptr, u32))).goes_by_address(&[0x00cb_3c80]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _prepare = logging(e, PREPARE_BODY, 0);
        let body = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(body + 0x30, object);
        e.mem.set_u8(object + 0x12, 0x01);
args![0x5000u32, body, 0xffff_ff06u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_records_run_until_one_of_another_type() {
        Diff::new(entry!(0x00df_25f0, sdk::support_101_the_flags_are_merged_into_the_object_behind_the_body::the_records_run_until_one_of_another_type(u32, Ptr, u32))).goes_by_address(&[0x00df_25d0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _prepare = logging(e, PREPARE_BODY, 0);
        let _apply = logging(e, APPLY_RECORD, 0);
        let body = e.mem.alloc(0x40);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(body + 0x30, object);
        let data = e.mem.alloc(0x50);
        record(e, data, 0, body, 0x04);
        record(e, data + 0x10, 1, 0x7777, 0);
        record(e, data + 0x20, 2, 0x8888, 0);
        record(e, data + 0x30, 1, 0x9999, 0);
args![0x5000u32, data, 0x40u32].to_vec()
}).run().assert_same();
    }
}

mod hkkdtreebuilder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn a_vector_is_stored_in_a_slot() {
        Diff::new(entry!(
            0x00df_3120,
            sdk::hkkdtreebuilder::a_vector_is_stored_in_a_slot(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let array = e.mem.alloc(0x40);
            let vector = e.mem.alloc(0x10);
            for lane in 0..4 {
                e.mem.set_u32(vector + 4 * lane, 0x11 + lane);
            }
            args![array, 2u32, vector].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_constructs_a_temporary_and_returns_its_vtable_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn constructor_double(e: &mut Engine, address: u32, vtable: u32) -> ConstructorLog {
        let log: ConstructorLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(address, move |e, a| {
            seen.borrow_mut().push(a.to_vec());
            e.mem.set_u32(a[0], vtable);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ConstructorLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn constructs_a_temporary_and_returns_its_vtable_word() {
        Diff::new(entry!(0x00df_6470, sdk::support_101_constructs_a_temporary_and_returns_its_vtable_word::constructs_a_temporary_and_returns_its_vtable_word() -> u32)).goes_by_address(&[0x00c9_3d10]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = constructor_double(e, 0x00c9_3d10, 0x0a0b_0c0d);
args![].to_vec()
}).run().assert_same();
    }
}

mod hklocalframe {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;
    const COLLECT: u32 = 0x0900_5006;
    const COLLECTOR_VTABLE: u32 = 0x0128_4200;
    const FRAME_VTABLE: u32 = 0x0128_4100;
    const FREE_BUFFER: u32 = 0x0900_5001;
    const GET_LOCAL_POSITION: u32 = 0x0900_5003;
    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;
    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;
    const GET_PARENT: u32 = 0x0900_5005;
    const ROUTER_CELL: u32 = 0x0127_0800;
    fn frame(e: &mut Engine, id: u32, parent: u32) -> u32 {
        let frame = e.mem.alloc(0x100);
        e.mem.set_u32(frame, FRAME_VTABLE);
        e.mem.set_u32(frame + 0x80, parent);
        e.mem.set_u32(frame + 0x84, id);
        frame
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    #[test]
    fn hk_simple_localframe_set_group() {
        Diff::new(entry!(
            0x00df_6550,
            sdk::hklocalframe::hk_simple_localframe_set_group(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let frame = e.mem.alloc(0x100);
            args![frame, 0x1111u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_simple_localframe_set_local_transform() {
        Diff::new(entry!(
            0x00df_6580,
            sdk::hklocalframe::hk_simple_localframe_set_local_transform(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let frame = e.mem.alloc(0x100);
            let source = e.mem.alloc(0x40);
            for word in 0..16 {
                e.mem.set_u32(source + 4 * word, 100 + word);
            }
            args![frame, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_world_position_applies_each_ancestors_transform() {
        Diff::new(entry!(
            0x00df_6710,
            sdk::hklocalframe::the_world_position_applies_each_ancestors_transform(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            e.register(SET_TRANSFORMED_POS, |e, a| {
                let value = e.mem.u32(a[2]) + 10 * e.mem.u32(a[1]);
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            let grandparent = frame(e, 3, 0);
            let parent = frame(e, 2, grandparent);
            let child = frame(e, 1, parent);
            let position = e.mem.alloc(0x10);
            args![child, position].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copies_the_translation_column_of_the_local_transform() {
        Diff::new(entry!(
            0x00df_6770,
            sdk::hklocalframe::copies_the_translation_column_of_the_local_transform(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let child = frame(e, 7, 0);
            let out = e.mem.alloc(0x10);
            args![child, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_101_the_getter_reads_the_float_behind_the_inner_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY: u32 = 0x00df_6a60;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn the_getter_reads_the_float_behind_the_inner_object() {
        Diff::new(entry!(0x00df_6a30, sdk::support_101_the_getter_reads_the_float_behind_the_inner_object::the_getter_reads_the_float_behind_the_inner_object(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x10);
        let inner = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, inner);
        e.mem.set_f32(inner + 4, -1.25);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_thunks_forward_to_the_query() {
        Diff::new(entry!(0x00df_6af0, sdk::support_101_the_getter_reads_the_float_behind_the_inner_object::the_thunks_forward_to_the_query(Ptr, Ptr, u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: CallLog = Rc::default();
        {
            let log = log.clone();
            e.register_double(QUERY, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret {
                    eax: 0x77,
                    st0: 4.5,
                    ..Ret::default()
                }
            });
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u8(object + 5, 0xfc);
        e.mem.set_u32(object + 0xc, 0x4321);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0x1122_3344);
args![0x1000u32, object, 0u32].to_vec()
}).run().assert_same();
    }
}

mod support_102_returns_the_float {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn returns_the_float() {
        Diff::new(
            entry!(0x00df_71c0, sdk::support_102_returns_the_float::returns_the_float(Ptr) -> f32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let inner = e.mem.alloc(0x10);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, inner);
            e.mem.set_f32(inner + 4, 2.5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_102_the_completion_adds_one_and_releases_the_semaphore {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_43c0;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn the_completion_adds_one_and_releases_the_semaphore() {
        Diff::new(entry!(0x00df_7a60, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore::the_completion_adds_one_and_releases_the_semaphore(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log: CallLog = Rc::default();
        for (address, eax) in [(INTERLOCKED_EXCHANGE_ADD, 5u32), (SEMAPHORE_RELEASE, 8)] {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                let mut words = vec![address];
                words.extend_from_slice(a);
                log.borrow_mut().push(words);
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        let this = e.mem.alloc(0x30);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_copy_moves_exactly_the_listed_words() {
        Diff::new(entry!(0x00df_7d00, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore::the_copy_moves_exactly_the_listed_words(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = e.mem.alloc(0x50);
        let dest = e.mem.alloc(0x50);
        for offset in (0..0x50).step_by(4) {
            e.mem.set_u32(source + offset, 0x100 + offset);
            e.mem.set_u32(dest + offset, 0x9000 + offset);
        }
args![source, dest].to_vec()
}).run().assert_same();
    }
}

mod support_102_the_completion_adds_one_and_releases_the_semaphore_group_257 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
    const SEMAPHORE_RELEASE: u32 = 0x00d0_43c0;
    const HALF: u32 = 0x0101_6248;
    const ONES: u32 = 0x010e_c7f0;
    const RANDOM_SCALE: u32 = 0x0102_29b8;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const THREE: u32 = 0x0101_7718;
    const TINY: u32 = 0x010c_9300;
    const ZERO: u32 = 0x0101_1d78;
    const TRIANGLE_WEIGHTS: u32 = 0x00cd_7530;
    type Vec4 = [f32; 4];
    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    type CallLog = std::rc::Rc<std::cell::RefCell<Vec<Vec<u32>>>>;
    fn source_block(e: &mut Engine, kind: u8, step: u32, data: u32, count: u32) -> u32 {
        let source = e.mem.alloc(0x80);
        for word in 0..32u32 {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.mem.set_u8(source, kind);
        e.mem.set_u32(source + 0x20, step);
        e.mem.set_u32(source + 0x24, data);
        e.mem.set_u32(source + 0x28, count);
        e.mem.set_u32(source + 0x30, 0xabcd);
        source
    }
    fn face_with_vertices(e: &mut Engine, vertices: [Vec4; 3]) -> u32 {
        let face = e.mem.alloc(0x50);
        for (k, v) in vertices.into_iter().enumerate() {
            let record = e.mem.alloc(0x40);
            store_vec(e, record, v);
            store_vec(e, record + 0x10, [k as f32 + 1.0, 0.0, 0.0, 0.0]);
            store_vec(e, record + 0x20, [0.0, k as f32 + 1.0, 0.0, 0.0]);
            e.mem.set_u32(face + 0x10 * (k as u32 + 1), record);
        }
        store_vec(e, face, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(face + 0x40, 2.0);
        face
    }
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
    #[test]
    fn the_completion_adds_one_and_releases_the_semaphore() {
        Diff::new(entry!(0x00df_9840, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_completion_adds_one_and_releases_the_semaphore(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let log = CallLog::default();
        for (address, eax) in [(INTERLOCKED_EXCHANGE_ADD, 5u32), (SEMAPHORE_RELEASE, 8)] {
            let log = log.clone();
            e.register_double(address, move |_, a| {
                let mut words = vec![address];
                words.extend_from_slice(a);
                log.borrow_mut().push(words);
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        let this = e.mem.alloc(0x30);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn splits_a_kind_zero_job_by_eighty_byte_entries() {
        Diff::new(entry!(0x00df_9880, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::splits_a_kind_zero_job_by_eighty_byte_entries(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let source = source_block(e, 0, 3, 0x10000, 10);
        let target = e.mem.alloc(0x80);
args![0u32, 0u32, source, target].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_random_float_follows_the_seed() {
        Diff::new(entry!(0x00df_9ae0, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_random_float_follows_the_seed(u32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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

args![1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_closest_face_is_found_without_walking() {
        Diff::new(entry!(0x00df_9d90, sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_closest_face_is_found_without_walking(Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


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
        let face = face_with_vertices(
            e,
            [
                [1.0, 0.0, 2.0, 0.0],
                [0.0, 1.0, 2.0, 0.0],
                [-1.0, -1.0, 2.0, 0.0],
            ],
        );
        e.register_double(TRIANGLE_WEIGHTS, |e, a| {
            e.mem.set_f32(a[4], 0.5);
            e.mem.set_f32(a[4] + 4, 0.25);
            e.mem.set_f32(a[4] + 8, 0.25);
            Ret::default()
        });
        let out = e.mem.alloc(0x30);
args![this, 0u32, face, out].to_vec()
}).run().assert_same();
    }
}

mod support_102_probe_other_than_one_returns_two_without_solving {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const FIRST_LIMIT: u32 = 0x010d_bb3c;
    const PROBE: u32 = 0x00e6_3af0;
    const SECOND_LIMIT: u32 = 0x0104_da48;
    const SOLVE: u32 = 0x00e2_d0d0;
    fn probe_rig(e: &mut Engine, answer: u32) -> (u32, u32, u32, u32) {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FIRST_LIMIT, 0x33d6_bf95);
        e.mem.set_u32(SECOND_LIMIT, 0x7f80_0001);
        let this = e.mem.alloc(0x10);
        let object = e.mem.alloc(0x60);
        let out_a = e.mem.alloc(4);
        let out_b = e.mem.alloc(4);
        e.mem.set_u32(out_a, 5);
        e.mem.set_u32(out_b, 6);
        e.register_double(PROBE, move |_, _| Ret {
            eax: answer,
            ..Ret::default()
        });
        e.register(SOLVE, |_, a| Ret {
            eax: 0x40 + a.len() as u32,
            ..Ret::default()
        });
        (this, object, out_a, out_b)
    }
    fn entries(e: &mut Engine, count: i32, values: &[f32]) -> u32 {
        let this = e.mem.alloc(0x1400);
        e.mem.set_i32(this + 0x10, count);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(this + 0xf70 + 0x50 * i as u32 + 0x40, *v);
        }
        this
    }
    #[test]
    fn probe_other_than_one_returns_two_without_solving() {
        Diff::new(entry!(0x00df_b040, sdk::support_102_probe_other_than_one_returns_two_without_solving::probe_other_than_one_returns_two_without_solving(Ptr, Ptr, u32, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, object, out_a, out_b) = probe_rig(e, 3);
        e.register(SOLVE, |_, _| panic!("solver called"));
args![this, object, 0u32, out_a, out_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn minimum_entry_is_the_first_strictly_smaller() {
        Diff::new(entry!(0x00df_b0b0, sdk::support_102_probe_other_than_one_returns_two_without_solving::minimum_entry_is_the_first_strictly_smaller(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = entries(e, 6, &[3.0, 2.0, 2.0, 5.0, 1.0, 1.0]);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_102_stores_the_vtable_and_constructs_the_member_at_8 {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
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
    fn frame_probe(e: &mut Engine, address: u32, behind: &[u32], with_tail: bool) -> ProbeLog {
        let log: ProbeLog = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        let behind = behind.to_vec();
        e.register_double(address, move |e, a| {
            let call = seen.borrow().len();
            let slot = a[0] - behind[call];
            let mut tail = [0; 3];
            if with_tail {
                tail = [
                    e.mem.u32(slot + 0x20),
                    u32::from(e.mem.u16(slot + 0x24)),
                    u32::from(e.mem.u16(slot + 0x26)),
                ];
            }
            seen.borrow_mut().push((a[0], a[1], e.mem.u32(slot), tail));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        log
    }
    type ProbeLog = Rc<RefCell<Vec<ProbeCall>>>;
    type ProbeCall = (u32, u32, u32, [u32; 3]);
    #[test]
    fn stores_the_vtable_and_constructs_the_member_at_8() {
        Diff::new(entry!(0x00df_b9f0, sdk::support_102_stores_the_vtable_and_constructs_the_member_at_8::stores_the_vtable_and_constructs_the_member_at_8(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = recording_double(e, 0x00cb_0a70, 0);
        let object = e.mem.alloc(0x20);
args![object, 1u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn stores_the_vtable_and_constructs_its_member() {
        Diff::new(entry!(0x00df_ba10, sdk::support_102_stores_the_vtable_and_constructs_the_member_at_8::stores_the_vtable_and_constructs_its_member() -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _log = frame_probe(e, 0x00cb_0a70, &[0x8], false);
args![].to_vec()
}).run().assert_same();
    }
}

mod hkpdisplaybindingdataclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    fn watch(e: &mut Engine) -> Events {
        let events = Events::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, tag) in [
            (0x0900_0008, "free object"),
            (0x0900_0010, "free storage"),
            (REMOVE_REFERENCE, "release"),
        ] {
            let sink = Rc::clone(&events);
            e.register_double(address, move |_, a| {
                let words = if address == REMOVE_REFERENCE {
                    a.to_vec()
                } else {
                    a[1..].to_vec()
                };
                sink.borrow_mut().push((tag, words));
                Ret::default()
            });
        }
        events
    }
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    #[test]
    fn hkp_display_binding_data_rigid_body_scalar_deleting_destructor() {
        Diff::new(entry!(0x00df_f640, sdk::hkpdisplaybindingdataclass::hkp_display_binding_data_rigid_body_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _events = watch(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 4, 0x20);
        e.mem.set_u32(this + 8, 0xb0);
        e.mem.set_u32(this + 0xc, 0xa0);
args![this, 1u32].to_vec()
}).run().assert_same();
    }
}

mod hkxtexturefileclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn install(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let string_log = Rc::clone(&log);
        e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
            string_log.borrow_mut().extend([1, a[0]]);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
            free_log.borrow_mut().extend([2, a[1], a[2]]);
            Ret::default()
        });
        log
    }
    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
    #[test]
    fn hkx_texture_file_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e0_1870, sdk::hkxtexturefileclass::hkx_texture_file_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let _log = install(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 4, 0x2c);
args![this, 0xffff_fffeu32].to_vec()
}).run().assert_same();
    }
}

mod hkxmeshclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HOLDER_DESTRUCT: u32 = 0x00e3_eaa0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }
    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;
    const ALLOCATOR_TABLE: u32 = 0x0060_1000;
    const DELETE_DOUBLE: u32 = 0x0060_2008;
    const FREE_DOUBLE: u32 = 0x0060_2010;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_mesh_user_channel_info_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e0_1ef0, sdk::hkxmeshclass::hkx_mesh_user_channel_info_scalar_deleting_destructor(Ptr, u8) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (_, _deletes) = install_memory(e);
        let events = Rc::new(RefCell::new(Vec::new()));
        for (address, tag) in [(STRING_PTR_DESTRUCT, 1u32), (HOLDER_DESTRUCT, 2)] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a[0]));
                Ret::default()
            });
        }
        let this = e.mem.alloc(0x30);
        e.mem.set_u16(this + 4, 0x2c);
args![this, 0u8].to_vec()
}).run().assert_same();
    }
}

mod hkxmaterialeffectclass {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;
    const ALLOCATOR_TABLE: u32 = 0x0060_1000;
    const DELETE_DOUBLE: u32 = 0x0060_2008;
    const FREE_DOUBLE: u32 = 0x0060_2010;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_material_effect_scalar_deleting_destructor() {
        Diff::new(entry!(0x00e0_22d0, sdk::hkxmaterialeffectclass::hkx_material_effect_scalar_deleting_destructor(Ptr, u8) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (_frees, _deletes) = install_memory(e);
        let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
        let this = e.mem.alloc(0x30);
        e.mem.set_u16(this + 4, 0x30);
        e.mem.set_u32(this + 0x10, 0x3000);
        e.mem.set_u32(this + 0x14, 9);
        e.mem.set_u32(this + 0x18, 0x4000_0011);
args![this, 0u8].to_vec()
}).run().assert_same();
    }
}

mod hkoffsetonlystreamwriter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn writer(e: &mut Engine, position: i32, end: i32) -> u32 {
        let this = e.mem.alloc(0x10);
        e.mem.set_i32(this + 8, position);
        e.mem.set_i32(this + 0xc, end);
        this
    }
    #[test]
    fn hk_offset_only_stream_writer_write() {
        Diff::new(entry!(0x00e0_2e70, sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_write(Ptr, Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = writer(e, 10, 12);
args![this, 0x5555u32, 5u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_offset_only_stream_writer_seek() {
        Diff::new(entry!(0x00e0_2e90, sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_seek(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let this = writer(e, 3, 5);
args![this, 9u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_offset_only_stream_writer_constructor() {
        Diff::new(entry!(0x00e0_2ef0, sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_constructor(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = writer(e, 42, 50);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkpackfiledata {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const EASY_FREE: u32 = 0x00c8_56c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_DUPLICATE: u32 = 0x00cb_1410;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;
    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(table + 0x10, FREE_DATA_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }
    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0010;
    const FREE_DATA_DOUBLE: u32 = 0x0900_0020;
    fn statistics_fixture(e: &mut Engine) -> (u32, u32) {
        e.register_double(ARRAY_DOUBLE, |_, _| Ret::default());
        e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1000,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x14, ARRAY_DOUBLE);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, table);
        let data = e.mem.alloc(0x70);
        for (i, (array, size, capacity)) in [
            (0x100u32, 2u32, 8u32),
            (0x200, 3, 5),
            (0x300, 4, 6),
            (0x400, 5, 7),
        ]
        .into_iter()
        .enumerate()
        {
            let at = data + 0x34 + 0xc * i as u32;
            e.mem.set_u32(at, array);
            e.mem.set_u32(at + 4, size);
            e.mem.set_u32(at + 8, capacity);
        }
        (data, collector)
    }
    const ARRAY_DOUBLE: u32 = 0x0900_0030;
    fn imports_exports_fixture(e: &mut Engine) -> (u32, u32, u32) {
        let imports = e.mem.alloc(0x10);
        let exports = e.mem.alloc(0x18);
        for (i, word) in [10u32, 11, 12, 13].into_iter().enumerate() {
            e.mem.set_u32(imports + 4 * i as u32, word);
        }
        for (i, word) in [20u32, 21, 22, 23, 24, 25].into_iter().enumerate() {
            e.mem.set_u32(exports + 4 * i as u32, word);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 0x58, imports);
        e.mem.set_u32(data + 0x5c, 2);
        e.mem.set_u32(data + 0x4c, exports);
        e.mem.set_u32(data + 0x50, 3);
        let import_array = e.mem.alloc(0x10);
        let export_array = e.mem.alloc(0x10);
        (data, import_array, export_array)
    }
    fn install_reserve(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE, |e, a| {
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let block = e.mem.alloc(capacity * element + 8);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * element;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    const SOURCE_DOUBLE: u32 = 0x0900_0060;
    fn object_with_slot_10(e: &mut Engine, target: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x10, target);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        object
    }
    #[test]
    fn hkp_packfile_data_set_name() {
        Diff::new(entry!(
            0x00e0_5110,
            sdk::hkpackfiledata::hkp_packfile_data_set_name(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            e.register_double(EASY_FREE, |_, _| Ret::default());
            e.register_double(STRING_DUPLICATE, |_, _| Ret {
                eax: 0x7777,
                ..Ret::default()
            });
            let data = e.mem.alloc(0x70);
            e.mem.set_u32(data + 0xc, 0x5555);
            args![data, 0x1234u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_data_get_contents_type_name() {
        Diff::new(entry!(0x00e0_5140, sdk::hkpackfiledata::hkp_packfile_data_get_contents_type_name(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x0126_8000, 0x1000);


        e.register_double(MAP_GET_WITH_DEFAULT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        let data = e.mem.alloc(0x70);
args![data].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_packfile_data_calc_content_statistics() {
        Diff::new(entry!(
            0x00e0_5250,
            sdk::hkpackfiledata::hkp_packfile_data_calc_content_statistics(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let (data, collector) = statistics_fixture(e);
            args![data, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_data_get_imports_exports() {
        Diff::new(entry!(
            0x00e0_5410,
            sdk::hkpackfiledata::hkp_packfile_data_get_imports_exports(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            install_reserve(e);
            let (data, import_array, export_array) = imports_exports_fixture(e);
            args![data, import_array, export_array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_data_construct() {
        Diff::new(
            entry!(0x00e0_5700, sdk::hkpackfiledata::hkp_packfile_data_construct(Ptr) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            for address in [
                MAP_RESERVE,
                STRING_MAP_CONSTRUCT,
                ADD_REFERENCE,
                REMOVE_REFERENCE,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            let created = e.mem.alloc(0x10);
            e.register_double(SOURCE_DOUBLE, move |_, _| Ret {
                eax: created,
                ..Ret::default()
            });
            let source = object_with_slot_10(e, SOURCE_DOUBLE);
            e.mem.set_u32(SOURCE_OBJECT_GLOBAL, source);
            let data = e.mem.alloc(0x70);
            for offset in (0..0x70).step_by(4) {
                e.mem.set_u32(data + offset, 0xdead_beef);
            }
            args![data].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmemorystreamreader {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const MEM_COPY: u32 = 0x00cb_1260;
    fn reader(e: &mut Engine, bytes: &[u8]) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0x00e0_59a0]);
        let buffer = e.mem.alloc(bytes.len() as u32);
        e.mem.write(buffer, bytes);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x4400_0000);
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0x10, bytes.len() as u32);
        e.mem.set_u32(this + 0x14, 0xffff_ffff);
        this
    }
    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }
    #[test]
    fn hk_memory_stream_reader_is_ok() {
        Diff::new(entry!(0x00e0_59a0, sdk::hkmemorystreamreader::hk_memory_stream_reader_is_ok(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = reader(e, &[0; 10]);
        let out = e.mem.alloc(4);
        e.mem.set_u32(this + 0xc, 5);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_mark_supported() {
        Diff::new(entry!(0x00e0_59c0, sdk::hkmemorystreamreader::hk_memory_stream_reader_mark_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = reader(e, &[0; 10]);
        let out = e.mem.alloc(4);
args![this, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_rewind_to_mark() {
        Diff::new(entry!(0x00e0_59e0, sdk::hkmemorystreamreader::hk_memory_stream_reader_rewind_to_mark(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = reader(e, &[0; 10]);

        e.mem.set_u32(this + 0xc, 4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_seek() {
        Diff::new(entry!(0x00e0_5a10, sdk::hkmemorystreamreader::hk_memory_stream_reader_seek(Ptr, i32, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,5,20,u32::MAX]),engine_core::typed::diff::Input::Of(&[0,1,2])]).setup(|e,c|{


        let this = reader(e, &[0; 10]);
args![this, c.word(0), c.word(1)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_memory_stream_reader_read() {
        Diff::new(entry!(0x00e0_5a80, sdk::hkmemorystreamreader::hk_memory_stream_reader_read(Ptr, Ptr, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(MEM_COPY, copy_double);
        let this = reader(e, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let out = e.mem.alloc(16);
args![this, out, 4i32].to_vec()
}).run().assert_same();
    }
}

mod hkpconstraintchaininstanceaction {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn install_allocator(e: &mut Engine) -> FreeLog {
        let freed: FreeLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, BUFFER_ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE_SLOT);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(BUFFER_ALLOCATE_SLOT, |e, a| {
            let wanted = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], wanted + 8);
            Ret {
                eax: e.mem.alloc(wanted + 8),
                ..Ret::default()
            }
        });
        let log = Rc::clone(&freed);
        e.register_double(BUFFER_FREE_SLOT, move |_, a| {
            log.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        freed
    }
    fn make_action(e: &mut Engine, entities: &[u32]) -> u32 {
        let chain = e.mem.alloc(0x50);
        let data = e.mem.alloc(4 * entities.len() as u32 + 4);
        for (index, entity) in entities.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *entity);
        }
        e.mem.set_u32(chain + 0x38, data);
        e.mem.set_u32(chain + 0x3c, entities.len() as u32);
        let action = e.mem.alloc(0x20);
        e.mem.set_u32(action + 0x18, chain);
        action
    }
    fn make_output(e: &mut Engine, capacity_word: u32) -> u32 {
        let out = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(out, data);
        e.mem.set_u32(out + 8, capacity_word);
        out
    }
    const BUFFER_ALLOCATE_SLOT: u32 = 0x0900_000c;
    const BUFFER_FREE_SLOT: u32 = 0x0900_0010;
    type FreeLog = Rc<RefCell<Vec<(u32, u32)>>>;
    #[test]
    fn hkp_constraint_chain_instance_action_entity_removed_callback() {
        Diff::new(entry!(0x00e0_63e0, sdk::hkpconstraintchaininstanceaction::hkp_constraint_chain_instance_action_entity_removed_callback(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(0x0900_0010, move |_, a| {
            sink.borrow_mut().extend_from_slice(a);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let instance = e.mem.alloc(8);
        e.mem.set_u32(instance, vtable);
        let action = e.mem.alloc(0x20);
        e.mem.set_u32(action + 0x18, instance);
args![action, 0xe771u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_constraint_chain_instance_action_get_entities() {
        Diff::new(entry!(0x00e0_63f0, sdk::hkpconstraintchaininstanceaction::hkp_constraint_chain_instance_action_get_entities(Ptr, Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _freed = install_allocator(e);
        let action = make_action(e, &[11, 22, 33]);
        let out = make_output(e, 5);
        let _data = e.mem.u32(out);
args![action, out].to_vec()
}).run().assert_same();
    }
}

mod hkpmoppdefaultassembler {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const GENERATOR_RESIZE: u32 = 0x00e0_6490;
    const VALIDATE_JUMP_COMMANDS: u32 = 0x00e0_6480;
    fn make_generator(e: &mut Engine, capacity: u32) -> u32 {
        let generator = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(capacity);
        e.mem.set_u32(generator + 8, capacity);
        e.mem.set_u32(generator + 0x10, buffer);
        generator
    }
    #[test]
    fn pushing_a_byte_resizes_when_the_buffer_is_full() {
        Diff::new(entry!(
            0x00e0_6780,
            sdk::hkpmoppdefaultassembler::pushing_a_byte_resizes_when_the_buffer_is_full(Ptr, u8)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.register(GENERATOR_RESIZE, |_, _| Ret::default());
            e.register(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());

            let generator = make_generator(e, 4);
            args![generator, 0xabu8].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpmoppdefaultsplitter {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn hkp_mopp_default_splitter_constructor() {
        Diff::new(entry!(0x00e0_9ba0, sdk::hkpmoppdefaultsplitter::hkp_mopp_default_splitter_constructor(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(0x40);
        for offset in [8, 0xc, 0x10, 0x14, 0x18, 0x1c] {
            e.mem.set_u32(this + offset, 0x55);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkp_mopp_default_splitter_release_node() {
        Diff::new(entry!(
            0x00e0_a070,
            sdk::hkpmoppdefaultsplitter::hkp_mopp_default_splitter_release_node(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x40);
            let _plain = e.mem.alloc(0x80);
            let leaf = e.mem.alloc(0x80);
            e.mem.set_u8(leaf + 4, 1);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkmonitorstreamanalyzer {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BAR_SCALE: u32 = 0x0102_fc70;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
    const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
    const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
    const CRT_MEMSET: u32 = 0x00ec_61c0;
    const DEFAULT_TOTAL: u32 = 0x0101_3974;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const FTOL: u32 = 0x00ec_62c0;
    const HUNDRED: u32 = 0x0101_7a40;
    const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
    const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
    const LIMIT_UNSET: u32 = 0x0101_2054;
    const MAP_GET: u32 = 0x00cb_1980;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_SET: u32 = 0x00cb_1280;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const PRINTF: u32 = 0x00cc_0410;
    const QUARTER: u32 = 0x0102_90b0;
    const SMOOTHING: u32 = 0x0103_c7c8;
    const SMOOTH_LIMIT: u32 = 0x011b_dd84;
    const SNPRINTF: u32 = 0x00cb_0f60;
    const START_UNSET: u32 = 0x010e_a720;
    const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;
    const STREAM_PUT_STRING: u32 = 0x00cc_01c0;
    const STREAM_WRITE: u32 = 0x00cc_0470;
    const STR_CASE_CMP: u32 = 0x00cb_0fe0;
    const STR_CMP: u32 = 0x00cb_0fa0;
    const STR_LEN: u32 = 0x00cb_10d0;
    const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;
    const TEXT_STREAM_NEW: u32 = 0x00cc_0630;
    const THOUSAND: u32 = 0x0101_7b70;
    const THOUSANDTH: u32 = 0x0101_6978;
    const TICK_THRESHOLD: u32 = 0x0101_712c;
    const TWO_POW_32: u32 = 0x0109_9378;
    const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
    const ALLOCATE: u32 = 0x4500_0100;
    const FREE_BLOCK: u32 = 0x4500_0101;
    const FREE_DATA: u32 = 0x4500_0102;
    fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(capacity.max(1) * element);
        if old != 0 && size != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }
    fn install_map(e: &mut Engine, pairs: Vec<(u32, u32)>) {
        e.register_double(MAP_GET, move |e, a| {
            match pairs.iter().find(|pair| pair.0 == a[1]) {
                Some(pair) => {
                    e.mem.set_u32(a[2], pair.1);
                    Ret::default()
                }
                None => Ret {
                    eax: 1,
                    ..Ret::default()
                },
            }
        });
    }
    fn text(e: &mut Engine, string: &str) -> u32 {
        let at = e.mem.alloc(string.len() as u32 + 1);
        e.mem.set_cstr(at, string.as_bytes());
        at
    }
    #[test]
    fn the_stream_walker_turns_keys_into_strings_and_skips_each_commands_words() {
        Diff::new(entry!(0x00e0_c350, sdk::hkmonitorstreamanalyzer::the_stream_walker_turns_keys_into_strings_and_skips_each_commands_words(u32, u32, u32, u8))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let timer = text(e, "Tphysics");
        let end = text(e, "E");
        let value = text(e, "Mvalue");
        let nested = text(e, "Lsplit");
        let skip = text(e, "N");
        let split = text(e, "Ssplit name");
        install_map(
            e,
            vec![
                (0x101, timer),
                (0x102, end),
                (0x103, value),
                (0x104, nested),
                (0x105, skip),
                (0x106, split),
            ],
        );
        let stream = e.mem.alloc(0x80);
        let words = [
            0x101u32, 11, 12, // T: 3 words
            0x102, 21, 22, // E: 3 words
            0x103, 31, // M: 2 words
            0x104, 41, 42, 0x106, // L: 4 words, the last one a key too
            0x105, // N: 1 word
            7,     // below 10: one word, left alone
        ];
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(stream + 4 * i as u32, word);
        }
args![stream, stream + 4 * 14, 0x77u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_color_table_finds_a_color_by_name_ignoring_case() {
        Diff::new(entry!(0x00e0_cc90, sdk::hkmonitorstreamanalyzer::the_color_table_finds_a_color_by_name_ignoring_case(Ptr, u32) -> u32)).goes_by_address(&[0x00cb_0fe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.put_vtable(0x4400_0000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_DATA]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        for offset in [0xc, 0x10, 0x14] {
            e.mem.set_u32(router + offset, allocator);
        }
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(PRINTF, |_, _| Ret::default());
        e.register(SNPRINTF, |_, _| Ret::default());
        e.register(MEM_SET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            grow(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(STR_CASE_CMP, |e, a| {
            let first = e.mem.cstr(a[0]).to_ascii_lowercase();
            let second = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: match first.cmp(&second) {
                    std::cmp::Ordering::Less => u32::MAX,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(0x00dd_eff0, |_, _| Ret::default());
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(CRT_MEMSET, |e, a| {
            for at in 0..a[2] {
                e.mem.set_u8(a[0] + at, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(FTOL, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            Ret {
                eax: value.trunc() as i64 as u32,
                ..Ret::default()
            }
        });
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1].max(8)),
            ..Ret::default()
        });
        for address in [
            EASY_FREE,
            STREAM_WRITE,
            STREAM_PUT_CHAR,
            STREAM_PUT_STRING,
            TEXT_STREAM_NEW,
            TEXT_STREAM_DELETE,
            COLOR_MAP_RESERVE,
            COLOR_MAP_CLEAR,
            COLOR_MAP_DELETE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.mem.set_f64(HUNDRED, 100.0);
        e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
        e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
        e.mem.set_f64(ONE_DOUBLE, 1.0);
        e.mem.set_f32(LIMIT_UNSET, -1.0);
        e.mem.set_f32(TICK_THRESHOLD, 5.0);
        e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
        e.mem.set_f64(THOUSAND, 1000.0);
        e.mem.set_f64(QUARTER, 0.25);
        e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
        e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
        e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
        e.mem.set_f32(START_UNSET, 1.0e30);
        e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
        e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
        e.mem.set_f64(BAR_SCALE, 20.0);

        let table = e.mem.alloc(0x18);
        let entries = e.mem.alloc(16);
        let alpha = text(e, "Alpha");
        let beta = text(e, "Beta");

        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 4, 0x11);
        e.mem.set_u32(entries + 8, beta);
        e.mem.set_u32(entries + 12, 0x22);
        e.mem.set_u32(table + 8, entries);
        e.mem.set_u32(table + 0xc, 2);
        e.mem.set_u32(table + 0x14, 0x99);
        let wanted = text(e, "beta");
args![table, wanted].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_array_constructor_makes_an_empty_array() {
        Diff::new(entry!(0x00e0_f6e0, sdk::hkmonitorstreamanalyzer::the_array_constructor_makes_an_empty_array(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let this = e.mem.alloc(12);
        for offset in [0, 4, 8] {
            e.mem.set_u32(this + offset, 0x1234_5678);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkgpmesh {
    type RecordedRanges = Rc<RefCell<Vec<(u32, Vec<u32>, u32, u32)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn add_vertex(e: &mut Engine, mesh: u32, position: [f32; 4]) -> u32 {
        let vertex = e.mem.alloc(0x50);
        put_vec(e, vertex + 0x10, position);
        link_front_for_test(e, mesh + 0x08, vertex);
        vertex
    }
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }
    fn link_front_for_test(e: &mut Engine, pool: u32, element: u32) {
        let head = e.mem.u32(pool + 0x0c);
        e.mem.set_u32(element, head);
        if head != 0 {
            e.mem.set_u32(head + 4, element);
        }
        let count = e.mem.u32(pool + 0x10);
        e.mem.set_u32(pool + 0x10, count + 1);
        e.mem.set_u32(pool + 0x0c, element);
    }
    fn add_triangle(e: &mut Engine, mesh: u32, a: u32, b: u32, c: u32) -> u32 {
        let triangle = e.mem.alloc(0x50);
        e.mem.set_u32(triangle + 8, a);
        e.mem.set_u32(triangle + 0xc, b);
        e.mem.set_u32(triangle + 0x10, c);
        link_front_for_test(e, mesh + 0x20, triangle);
        triangle
    }
    fn add_right_triangle(e: &mut Engine, mesh: u32, leg: f32) -> u32 {
        let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
        let b = add_vertex(e, mesh, [leg, 0.0, 0.0, 1.0]);
        let c = add_vertex(e, mesh, [0.0, leg, 0.0, 1.0]);
        add_triangle(e, mesh, a, b, c)
    }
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
    fn finds_the_vertex_furthest_along_the_direction() {
        Diff::new(entry!(0x00e1_1570, sdk::hkgpmesh::finds_the_vertex_furthest_along_the_direction(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let mesh = new_mesh(e);
        add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
        add_vertex(e, mesh, [3.0, 0.0, 0.0, 1.0]);
        add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
        let direction = e.mem.alloc(0x10);
        put_vec(e, direction, [1.0, 0.0, 0.0, 0.0]);
        let out = e.mem.alloc(0x10);
args![mesh, out, direction].to_vec()
}).run().assert_same();
    }

    #[test]
    fn is_the_centroid_of_the_triangle() {
        Diff::new(entry!(
            0x00e1_1630,
            sdk::hkgpmesh::is_the_centroid_of_the_triangle(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.mem.set_f32(0x0106_c2e0, 0.5);
            let mesh = new_mesh(e);
            let a = add_vertex(e, mesh, [1.0, 2.0, 3.0, 0.0]);
            let b = add_vertex(e, mesh, [3.0, 4.0, 5.0, 0.0]);
            let c = add_vertex(e, mesh, [5.0, 6.0, 7.0, 0.0]);
            let triangle = add_triangle(e, mesh, a, b, c);
            let out = e.mem.alloc(0x10);
            args![out, triangle].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn averages_the_vertex_positions() {
        Diff::new(
            entry!(0x00e1_1670, sdk::hkgpmesh::averages_the_vertex_positions(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            add_vertex(e, mesh, [1.0, 2.0, 3.0, 0.0]);
            add_vertex(e, mesh, [3.0, 4.0, 5.0, 0.0]);
            let out = e.mem.alloc(0x10);
            args![mesh, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sorts_the_triangles_by_decreasing_area() {
        Diff::new(entry!(
            0x00e1_2360,
            sdk::hkgpmesh::sorts_the_triangles_by_decreasing_area(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let _small = add_right_triangle(e, mesh, 1.0);
            let _large = add_right_triangle(e, mesh, 3.0);
            let _medium = add_right_triangle(e, mesh, 2.0);
            args![mesh, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flips_the_triangles_of_a_part() {
        Diff::new(entry!(
            0x00e1_50e0,
            sdk::hkgpmesh::flips_the_triangles_of_a_part(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _log = install_heap(e);
            e.mem.set_f32(0x0101_2054, -1.0);
            let seen: RecordedRanges = Rc::new(RefCell::new(Vec::new()));
            let record = Rc::clone(&seen);
            e.register_double(0x00e1_24d0, move |e, a| {
                let array = a[1];
                let data = e.mem.u32(array);
                let words: Vec<u32> = (0..6).map(|word| e.mem.u32(data + 4 * word)).collect();
                record
                    .borrow_mut()
                    .push((e.mem.u32(array + 4), words, e.mem.u32(a[0] + 0x101), 0));
                Ret::default()
            });
            let mesh = new_mesh(e);
            let triangle_b = add_triangle(e, mesh, 0x11, 0x22, 0x33);
            let triangle_a = add_triangle(e, mesh, 0x44, 0x55, 0x66);
            e.mem.set_u32(triangle_a + 0x30, 5);
            e.mem.set_u32(triangle_b + 0x30, 9);
            put_vec(e, triangle_a + 0x20, [1.0, 2.0, 3.0, 4.0]);
            put_vec(e, triangle_b + 0x20, [7.0, 7.0, 7.0, 7.0]);
            e.mem.set_u32(triangle_a + 0x14, triangle_b | 1);
            e.mem.set_u32(triangle_a + 0x1c, triangle_b | 2);
            e.mem.set_u32(triangle_b + 0x18, triangle_a);
            e.mem.set_u32(triangle_b + 0x1c, triangle_a | 2);
            e.mem.set_u8(mesh + 0x101, 1);
            args![mesh, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_fills_the_next_free_entry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn candidate(e: &mut Engine, key: f32) -> u32 {
        let candidate = e.mem.alloc(0x20);
        for word in 0..4u32 {
            e.mem.set_u32(candidate + 4 * word, 0xc0de_0000 + word);
        }
        e.mem.set_f32(candidate + 0x10, key);
        e.mem.set_u32(candidate + 0x14, 0xfeed);
        candidate
    }
    fn chain(e: &mut Engine) -> [u32; 3] {
        let nodes = [e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10)];
        for (index, node) in nodes.iter().enumerate() {
            e.mem.set_u32(node + 4, 0x111 * (index as u32 + 1));
            e.mem
                .set_u32(node + 0xc, nodes.get(index + 1).copied().unwrap_or(0));
        }
        nodes
    }
    fn store(e: &mut Engine, keys: &[f32], capacity: i32, count: i32) -> (u32, u32) {
        let store = e.mem.alloc(0x20);
        let entries = e.mem.alloc(0x60 * 4);
        for (index, key) in keys.iter().enumerate() {
            e.mem.set_f32(entries + 0x60 * index as u32 + 0x10, *key);
        }
        e.mem.set_u32(store + 8, entries);
        e.mem.set_u32(store + 0xc, entries + 0x60 * count as u32);
        e.mem.set_i32(store + 0x10, capacity);
        e.mem.set_i32(store + 0x14, count);
        (store, entries)
    }
    #[test]
    fn fills_the_next_free_entry() {
        Diff::new(entry!(
            0x00e2_b9b0,
            sdk::support_113_fills_the_next_free_entry::fills_the_next_free_entry(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (store, _entries) = store(e, &[], 3, 0);
            let nodes = chain(e);
            let candidate = candidate(e, 2.5);
            args![nodes[0], candidate, store].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkawaveletcompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const ONE: u32 = 0x0101_2068;
    const SAMPLE_SLOT: u32 = 0x0900_0010;
    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    fn fake_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, vtable);
        object
    }
    const FRAME_COUNT_SLOT: u32 = 0x0900_0020;
    fn cache_setup(e: &mut Engine) -> (u32, u32, u32) {
        let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT), (0x40, CACHE_KEY_SLOT)]);
        e.mem.set_u32(animation + 0x2c, 4);
        let slots: Vec<(u32, u32)> = (0x0c..=0x30)
            .step_by(4)
            .map(|slot| (slot, 0x0900_0500 + slot))
            .collect();
        let cache = fake_object(e, &slots);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, cache);
        for (_, target) in slots {
            answer(e, target, 0);
        }
        (animation, cache, holder)
    }
    const CACHE_KEY_SLOT: u32 = 0x0900_0040;
    #[test]
    fn hka_wavelet_compressed_animation_sample_tracks() {
        Diff::new(entry!(0x00e2_f8e0, sdk::hkawaveletcompressedanimation::hka_wavelet_compressed_animation_sample_tracks(Ptr, f32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let animation = fake_object(e, &[(0x10, SAMPLE_SLOT)]);
        e.mem.set_u32(animation + 0x10, 2);
        e.mem.set_u32(animation + 0x14, 1);
        answer(e, SAMPLE_SLOT, 0x4242);
args![animation,
                    f32::from_bits(0x7f80_0001),
                    0x100u32,
                    0x200u32,
                    0x300u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_wavelet_compressed_animation_sample_individual_float_tracks() {
        Diff::new(entry!(0x00e2_f950, sdk::hkawaveletcompressedanimation::hka_wavelet_compressed_animation_sample_individual_float_tracks(Ptr, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let out = e.mem.alloc(32);
        for word in 0..8 {
            e.mem.set_u32(out + 4 * word, 0xdead_beef);
        }
args![0u32, 1u32, 2u32, 3u32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_wavelet_compressed_animation_clear_all_cache_keys() {
        Diff::new(entry!(0x00e2_fa00, sdk::hkawaveletcompressedanimation::hka_wavelet_compressed_animation_clear_all_cache_keys(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        let (animation, cache, _) = cache_setup(e);
        answer(e, FRAME_COUNT_SLOT, 10);
        e.mem.set_u32(animation + 0x34, 3);
        e.mem.set_u32(animation + 0x64, 50);
args![animation, cache].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hka_wavelet_compressed_animation_sample_individual_transform_tracks() {
        Diff::new(entry!(0x00e2_fbc0, sdk::hkawaveletcompressedanimation::hka_wavelet_compressed_animation_sample_individual_transform_tracks(Ptr, u32, u32, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);


        for (lane, bits) in [0x3f80_0000u32, 0, 0x4000_0000, 0x3f00_0000]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(IDENTITY_ROTATION + 4 * lane as u32, bits);
        }
        e.mem.set_u32(ONE, 0x3f80_0000);
        let out = e.mem.alloc(0x80);
        for word in 0..32 {
            e.mem.set_u32(out + 4 * word, 0xdead_beef);
        }
args![0u32, 1u32, 2u32, 2u32, out].to_vec()
}).run().assert_same();
    }
}

mod support_113_calls_the_table_entry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn logging_double(e: &mut Engine, address: u32, result: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            calls.borrow_mut().push(a.to_vec());
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    fn set_scales(e: &mut Engine) {
        e.mem.set_f64(0x0101_e568, 255.0);
        e.mem.set_f64(0x0102_17d0, 65535.0);
    }
    #[test]
    fn calls_the_table_entry() {
        Diff::new(entry!(0x00e3_0f50, sdk::support_113_calls_the_table_entry::calls_the_table_entry(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(0x011b_e488 + 4 * 3, 0x0900_0001);
        let _log = logging_double(e, 0x0900_0001, 0x1234);
args![3u32, 7u32, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn packs_a_byte() {
        Diff::new(entry!(0x00e3_0f70, sdk::support_113_calls_the_table_entry::packs_a_byte(f32, f32, f32) -> u8)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,0x3f000000,0x3f800000])]).setup(|e,c|{


        e.map(0x0100_0000, 0x0030_0000);

        set_scales(e);
args![0u32, 0x3f800000u32, c.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn packs_a_word() {
        Diff::new(entry!(0x00e3_0fb0, sdk::support_113_calls_the_table_entry::packs_a_word(f32, f32, f32) -> u16)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,0x3f000000,0x3f800000])]).setup(|e,c|{


        e.map(0x0100_0000, 0x0030_0000);

        set_scales(e);
args![0u32, 0x3f800000u32, c.word(0)].to_vec()
}).run().assert_same();
    }
}

mod hkasplinecompressedanimationctor {
    const HALF_F32: u32 = 0x0101_6248;
    const THREE_F32: u32 = 0x0101_7718;
    const ZERO_F32: u32 = 0x0101_1d78;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HALF_F64: u32 = 0x0101_1588;
    const ONE_F32: u32 = 0x0101_2068;
    const TWO_POW_32_F32: u32 = 0x0109_9378;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const PUSH_BYTE: u32 = 0x00e3_17c0;
    const PUSH_WORD: u32 = 0x00e3_1ad0;
    const ANIMATION_CONSTRUCTOR: u32 = 0x00e2_f500;
    const INITIALIZE: u32 = 0x00e3_1d50;
    fn install_allocator(e: &mut Engine) -> (u32, FreeLog) {
        let freed: FreeLog = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&freed);
        e.register_double(FREE_DOUBLE, move |_, a| {
            sink.borrow_mut().push((a[1], a[2]));
            Ret::default()
        });
        e.register_double(CHUNK_DOUBLE, |e, a| {
            let bytes = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, CHUNK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator, freed)
    }
    fn install_array_doubles(e: &mut Engine) {
        e.register_double(ARRAY_GROW, |e, a| {
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            move_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            move_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
    }
    const CHUNK_DOUBLE: u32 = 0x0900_000c;
    const FREE_DOUBLE: u32 = 0x0900_0010;
    type FreeLog = Rc<RefCell<Vec<(u32, u32)>>>;
    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element);
        for byte in 0..capacity * element {
            e.mem.set_u8(data + byte, 0xa5);
        }
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(data + byte, value);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    #[test]
    fn fills_the_ramp_between_start_and_end() {
        Diff::new(entry!(
            0x00e3_1650,
            sdk::hkasplinecompressedanimationctor::fills_the_ramp_between_start_and_end(
                i32, u32, f32, f32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.mem.set_f64(HALF_F64, 0.5);
            e.set_global(TWO_POW_32_F32, 4294967296.0f32);

            let data = e.mem.alloc(4 * 12);
            let array = e.mem.alloc(4);
            e.mem.set_u32(array, data);
            args![9i32, array, 1.0f32, 3.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn writes_the_header_and_the_quantised_knots() {
        Diff::new(entry!(
            0x00e3_1ca0,
            sdk::hkasplinecompressedanimationctor::writes_the_header_and_the_quantised_knots(
                Ptr, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.mem.set_f64(HALF_F64, 0.5);
            e.set_global(TWO_POW_32_F32, 4294967296.0f32);

            let (_allocator, _) = install_allocator(e);
            install_array_doubles(e);
            e.register_double(PUSH_WORD, |_, _| Ret::default());
            e.register_double(PUSH_BYTE, |_, _| Ret::default());
            let this = e.mem.alloc(0x100);
            e.mem.set_f32(this + 0xc, 2.0);
            e.mem.set_u32(this + 0x28, 5);
            let array = this + 0x74;
            let first = e.mem.alloc(1);
            e.mem.set_u32(array, first);
            e.mem.set_u32(array + 8, 1);
            let values = e.mem.alloc(4);
            let data = e.mem.alloc(12);
            for (i, value) in [0.0f32, 0.5, 1e10].into_iter().enumerate() {
                e.mem.set_f32(data + 4 * i as u32, value);
            }
            e.mem.set_u32(values, data);
            args![this, 1u32, 0u32, values].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hka_spline_compressed_animation_constructor() {
        Diff::new(entry!(0x00e3_2af0, sdk::hkasplinecompressedanimationctor::hka_spline_compressed_animation_constructor(Ptr, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00c9_08c0,0x00e3_2cf0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(ONE_F32, 1.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.mem.set_f64(HALF_F64, 0.5);
        e.set_global(TWO_POW_32_F32, 4294967296.0f32);


        let (_, _freed) = install_allocator(e);
        install_array_doubles(e);
        e.register_double(ANIMATION_CONSTRUCTOR, |_, _| Ret::default());
        let snapshot: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&snapshot);
        e.register_double(INITIALIZE, move |e, a| {
            let params = a[2];
            let mut seen = Vec::new();
            for array in [params, params + 0xc, params + 0x18] {
                for word in 0..3 {
                    seen.push(e.mem.u32(array + 4 * word));
                }
            }
            let records = e.mem.u32(params);
            for word in 0..7 {
                seen.push(e.mem.u32(records + 4 * word));
            }
            for (array, count) in [(params + 0xc, 3), (params + 0x18, 2)] {
                let data = e.mem.u32(array);
                for index in 0..count {
                    seen.push(e.mem.u32(data + 4 * index));
                }
            }
            *sink.borrow_mut() = seen;
            Ret::default()
        });
        let source = e.mem.alloc(0x20);
        e.mem.set_u32(source + 0x10, 3);
        e.mem.set_u32(source + 0x14, 2);
        let record = e.mem.alloc(0x1c);
        for word in 0..7u32 {
            e.mem.set_u32(record + 4 * word, 0x100 + word);
        }
        let settings = e.mem.alloc(4);
        let this = e.mem.alloc(0x100);
args![this, source, record, settings].to_vec()
}).run().assert_same();
    }

    #[test]
    fn per_track_compression_params_destructor() {
        Diff::new(entry!(
            0x00e3_2cf0,
            sdk::hkasplinecompressedanimationctor::per_track_compression_params_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(ONE_F32, 1.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(HALF_F32, 0.5f32);
            e.mem.set_f64(HALF_F64, 0.5);
            e.set_global(TWO_POW_32_F32, 4294967296.0f32);

            let (_, _freed) = install_allocator(e);
            let this = e.mem.alloc(0x24);

            for (at, data, size, capacity) in [
                (0x18, 0x1111, 5, 4),
                (0xc, 0x2222, 6, 0x8000_0003),
                (0, 0x3333, 7, 2),
            ] {
                e.mem.set_u32(this + at, data);
                e.mem.set_u32(this + at + 4, size);
                e.mem.set_u32(this + at + 8, capacity);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkadeltacompressedanimation {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const ONE: u32 = 0x0101_2068;
    const ANIM_BASE: u32 = 0x0900_0000;
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn object(e: &mut Engine, calls: &Calls, base: u32, offsets: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x80);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this, table);
        for &(offset, answer) in offsets {
            e.mem.set_u32(table + offset, base + offset);
            recorder(e, calls, base + offset, answer);
        }
        this
    }
    fn recorder(e: &mut Engine, calls: &Calls, address: u32, answer: u32) {
        let log = Rc::clone(calls);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    const CACHE_BASE: u32 = 0x0901_0000;

    #[test]
    fn get_num_original_frames() {
        Diff::new(entry!(0x00e3_4990, sdk::hkadeltacompressedanimation::get_num_original_frames(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x28, 77);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn get_num_data_chunks() {
        Diff::new(entry!(0x00e3_49a0, sdk::hkadeltacompressedanimation::get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,6,7,8,15,16])]).setup(|e,c|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x2c, 8);
args![this, c.word(0), 0xdead_u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sample_tracks() {
        Diff::new(entry!(
            0x00e3_4a60,
            sdk::hkadeltacompressedanimation::sample_tracks(Ptr, f32, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let calls: Calls = Rc::default();
            let this = object(e, &calls, ANIM_BASE, &[(0x10, 0)]);
            e.mem.set_u32(this + 0x10, 3);
            e.mem.set_u32(this + 0x14, 5);
            args![
                this,
                f32::from_bits(0x7f80_0001),
                0x111u32,
                0x222u32,
                0x333u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_individual_float_tracks() {
        Diff::new(entry!(
            0x00e3_4a90,
            sdk::hkadeltacompressedanimation::sample_individual_float_tracks(
                Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let dest = e.mem.alloc(0x20);
            for i in 0..4 {
                e.mem.set_u32(dest + 4 * i, 0xffff_ffff);
            }
            args![0u32, 1u32, 2u32, 3u32, dest].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_full_cache_key() {
        Diff::new(entry!(0x00e3_4b40, sdk::hkadeltacompressedanimation::get_full_cache_key(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this + 0x2c, 8);
        e.mem.set_u32(this + 0x6c, 100);
args![this, 21u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clear_all_cache_keys() {
        Diff::new(entry!(
            0x00e3_4b50,
            sdk::hkadeltacompressedanimation::clear_all_cache_keys(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let calls: Calls = Rc::default();
            let anim = object(e, &calls, ANIM_BASE, &[(0x20, 20)]);
            e.mem.set_u32(anim + 0x2c, 8);
            e.mem.set_u32(anim + 0x34, 2);
            e.mem.set_u32(anim + 0x6c, 1000);
            let cache = object(e, &calls, CACHE_BASE, &[(0x14, 0)]);
            args![anim, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_individual_transform_tracks() {
        Diff::new(entry!(
            0x00e3_4d30,
            sdk::hkadeltacompressedanimation::sample_individual_transform_tracks(
                Ptr, u32, u32, u32, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            for lane in 0..4 {
                e.mem.set_u32(IDENTITY_ROTATION + 4 * lane, 0x1000 + lane);
            }
            e.set_global(ONE, 1.0f32);
            let dest = e.mem.alloc(0x60);
            for i in 0..24 {
                e.mem.set_u32(dest + 4 * i, 0xffff_ffff);
            }
            args![0u32, 1u32, 2u32, 1u32, dest].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_clears_32_bytes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};

    #[test]
    fn clears_32_bytes() {
        Diff::new(
            entry!(0x00e3_9e50, sdk::support_113_clears_32_bytes::clears_32_bytes(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0x99; 0x40]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkppoweredchaindata {
    const SIGN_MASK: u32 = 0x010c_44d0;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const ATOM_INIT: u32 = 0x00d2_1ce0;
    const DEFAULT_DAMPING: u32 = 0x010d_0c80;
    const DEFAULT_MAX_ERROR: u32 = 0x0101_e2bc;
    const DEFAULT_TAU: u32 = 0x0101_8180;
    const NEGATE_XYZ: u32 = 0x010c_4c00;
    #[test]
    fn powered_chain_construct() {
        Diff::new(
            entry!(0x00e3_b8f0, sdk::hkppoweredchaindata::powered_chain_construct(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            for page in [
                0x0101_8000,
                0x010d_0000,
                0x0101_e000,
                0x0126_8000,
                0x010c_4000,
            ] {
                e.map(page, 0x1000);
            }
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            for lane in 0..3 {
                e.mem.set_u32(NEGATE_XYZ + 4 * lane, 0x8000_0000);
            }

            e.register_double(ATOM_INIT, |_, _| Ret::default());
            e.mem.set_f32(DEFAULT_TAU, 0.75);
            e.mem.set_f32(DEFAULT_DAMPING, 0.125);
            e.mem.set_f32(DEFAULT_MAX_ERROR, 0.25);
            let this = e.mem.alloc(0x50);
            for word in [8, 0x18, 0x1c] {
                e.mem.set_u32(this + word, 0xdead_beef);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpsimplemeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const SHAPE_COLLECTION_CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;
    fn setup(e: &mut Engine) -> (u32, u32, EventLog) {
        let log: EventLog = Rc::new(RefCell::new(Vec::new()));
        let mut slots = vec![0u32; 8];
        slots[5] = REPORT_DOUBLE;
        e.put_vtable(COLLECTOR_VTABLE, &slots);
        let report_log = Rc::clone(&log);
        e.register_double(REPORT_DOUBLE, move |_, a| {
            let mut entry = vec![0x14];
            entry.extend_from_slice(a);
            report_log.borrow_mut().push(entry);
            Ret::default()
        });
        e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: 0x100 + a[1],
            ..Ret::default()
        });
        let base_log = Rc::clone(&log);
        e.register_double(SHAPE_COLLECTION_CALC_CONTENT_STATISTICS, move |_, a| {
            let mut entry = vec![SHAPE_COLLECTION_CALC_CONTENT_STATISTICS];
            entry.extend_from_slice(a);
            base_log.borrow_mut().push(entry);
            Ret::default()
        });
        let collector = e.mem.alloc(0x40);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        let mesh = e.mem.alloc(0x60);
        for (data_at, data, size, capacity) in [
            (0x18u32, 0x5000u32, 3u32, 0x4000_0004u32),
            (0x24, 0x6000, 2, 8),
            (0x30, 0x7000, 5, 0x4000_0009),
        ] {
            e.mem.set_u32(mesh + data_at, data);
            e.mem.set_u32(mesh + data_at + 4, size);
            e.mem.set_u32(mesh + data_at + 8, capacity);
        }
        (mesh, collector, log)
    }
    const COLLECTOR_VTABLE: u32 = 0x0900_3000;
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    const REPORT_DOUBLE: u32 = 0x0900_0014;
    #[test]
    fn hkp_simple_mesh_shape_calc_content_statistics() {
        Diff::new(entry!(
            0x00e3_c4e0,
            sdk::hkpsimplemeshshape::hkp_simple_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (mesh, collector, _log) = setup(e);
            args![mesh, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_113_collection_statistics_tail_call_replaces_the_second_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    #[test]
    fn collection_statistics_tail_call_replaces_the_second_word() {
        Diff::new(entry!(0x00e3_c9c0, sdk::support_113_collection_statistics_tail_call_replaces_the_second_word::collection_statistics_tail_call_replaces_the_second_word(Ptr, u32, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let seen: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(CALC_CONTENT_STATISTICS, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
args![0x1000u32, 7u32, 9u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn mask_function_follows_the_counts() {
        Diff::new(entry!(0x00e3_cad0, sdk::support_113_collection_statistics_tail_call_replaces_the_second_word::mask_function_follows_the_counts(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x80);
        put_u32s(e, this, &[(0x60, 1), (0x6c, 1), (0x78, 1), (0xc, 5)]);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkxattributeholder {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const GROUP_ASSIGN: u32 = 0x00e5_cce0;
    const GROUP_DESTRUCT: u32 = 0x00df_d840;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }
    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }
    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;
    const ALLOCATOR_TABLE: u32 = 0x0060_1000;
    const DELETE_DOUBLE: u32 = 0x0060_2008;
    const FREE_DOUBLE: u32 = 0x0060_2010;
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_attribute_holder_hkx_attribute_holder() {
        Diff::new(entry!(0x00e3_e950, sdk::hkxattributeholder::hkx_attribute_holder_hkx_attribute_holder(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_memory(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        tag_calls(e, &events, STRING_PTR_CONSTRUCT, "construct", 0);
        tag_calls(e, &events, GROUP_ASSIGN, "assign", 0);
        tag_calls(e, &events, GROUP_DESTRUCT, "destroy", 0);
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(0x10 * a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let other = e.mem.alloc(0x20);
        let groups = e.mem.alloc(0x20);
        e.mem.set_u32(other + 8, groups);
        e.mem.set_u32(other + 0xc, 2);
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0xee; 0x20]);
args![this, other].to_vec()
}).run().assert_same();
    }
}

mod hkxenvironment {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn the_clear_destroys_value_then_name_of_each_variable() {
        Diff::new(entry!(
            0x00e3_f370,
            sdk::hkxenvironment::the_clear_destroys_value_then_name_of_each_variable(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(16);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0xc, 2);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkxattribute {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_attribute_hkx_attribute() {
        Diff::new(entry!(0x00e3_f8e0, sdk::hkxattribute::hkx_attribute_hkx_attribute(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _log = log_calls(e, STRING_PTR_CONSTRUCT, 0);
                let this = e.mem.alloc(8);
                e.mem.set_u32(this + 4, 0x1234);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_113_slot_0x24_is_called_on_every_object_with_the_argument {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn container(e: &mut Engine, count: u32) -> (u32, [u32; 2], Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        let mut slots = [0u32; 11];
        for (slot, address) in [(9, 0x0ff0_0024u32), (10, 0x0ff0_0028)] {
            slots[slot] = address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                let mut words = vec![address];
                words.extend_from_slice(a);
                log.borrow_mut().push(words);
                Ret::default()
            });
        }
        e.put_vtable(0x0126_0000, &slots);
        let objects = [e.mem.alloc(8), e.mem.alloc(8)];
        for object in objects {
            e.mem.set_u32(object, 0x0126_0000);
        }
        let this = e.mem.alloc(0x20);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, objects[0]);
        e.mem.set_u32(list + 4, objects[1]);
        e.mem.set_u32(this + 8, list);
        e.mem.set_u32(this + 0xc, count);
        (this, objects, calls)
    }
    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn slot_0x24_is_called_on_every_object_with_the_argument() {
        Diff::new(entry!(0x00e4_2650, sdk::support_113_slot_0x24_is_called_on_every_object_with_the_argument::slot_0x24_is_called_on_every_object_with_the_argument(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (this, _objects, _calls) = container(e, 2);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn slot_0x28_is_called_on_every_object() {
        Diff::new(entry!(0x00e4_2680, sdk::support_113_slot_0x24_is_called_on_every_object_with_the_argument::slot_0x28_is_called_on_every_object(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let (this, _objects, _calls) = container(e, 2);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_113_constructor_sets_the_vtables_and_clears_the_table {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    #[test]
    fn constructor_sets_the_vtables_and_clears_the_table() {
        Diff::new(entry!(0x00e4_5530, sdk::support_113_constructor_sets_the_vtables_and_clears_the_table::constructor_sets_the_vtables_and_clears_the_table(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(BASE_CONSTRUCTOR, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0xc0);
        for word in 0..48u32 {
            e.mem.set_u32(this + 4 * word, 0xffff_ffff);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_113_constructor_stores_the_vtables_and_the_empty_array {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    #[test]
    fn constructor_stores_the_vtables_and_the_empty_array() {
        Diff::new(entry!(0x00e4_68b0, sdk::support_113_constructor_stores_the_vtables_and_the_empty_array::constructor_stores_the_vtables_and_the_empty_array(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(BASE_CONSTRUCTOR, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_113_object_gets_a_reference {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    fn doubles(e: &mut Engine) -> Calls {
        let seen: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in [BASE_CONSTRUCTOR, ADD_REFERENCE] {
            let log = Rc::clone(&seen);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        seen
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn object_gets_a_reference() {
        Diff::new(entry!(0x00e4_6b30, sdk::support_113_object_gets_a_reference::object_gets_a_reference(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let _seen = doubles(e);
        let this = e.mem.alloc(0x40);
args![this, 0x1234u32].to_vec()
}).run().assert_same();
    }
}

mod support_116_the_filter_answers_its_out_pointer {
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_AGENT: u32 = 0x00cf_dd70;
    const REMOVE_AGENT: u32 = 0x00cc_1160;
    fn entity(e: &mut Engine) -> u32 {
        let entity = e.mem.alloc(0x20);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, 0x0126_0100);
        e.mem.set_u32(entity + 0xc, object);
        e.mem.set_u32(entity + 0x14, 0x1000);
        e.mem.set_u32(entity + 0x18, 0x2000);
        entity
    }
    fn removal_doubles(e: &mut Engine, kind: u32, agent: u32) -> RecordedCalls {
        let seen = Rc::new(RefCell::new(Vec::new()));
        e.register_double(0x0ff0_0020, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        e.put_vtable(0x0126_0100, &[0; 8]);
        e.mem.set_u32(0x0126_0100 + 0x20, 0x0ff0_0020);
        let log = Rc::clone(&seen);
        e.register_double(FIND_AGENT, move |_, a| {
            log.borrow_mut().push((FIND_AGENT, a.to_vec()));
            Ret {
                eax: agent,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&seen);
        e.register_double(REMOVE_AGENT, move |_, a| {
            log.borrow_mut().push((REMOVE_AGENT, a.to_vec()));
            Ret::default()
        });
        seen
    }
    #[test]
    fn the_filter_answers_its_out_pointer() {
        Diff::new(entry!(0x00e4_6df0, sdk::support_116_the_filter_answers_its_out_pointer::the_filter_answers_its_out_pointer(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0010_0000);

        let this = e.mem.alloc(0x40);
        let out = e.mem.alloc(8);

args![this, out, 0x11u32, 0x22u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn found_agent_is_removed() {
        Diff::new(entry!(
            0x00e4_6e30,
            sdk::support_116_the_filter_answers_its_out_pointer::found_agent_is_removed(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0010_0000);

            let _seen = removal_doubles(e, 3, 0x7777);
            let entity = entity(e);
            args![0u32, entity].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_bytes_move_into_the_low_byte_of_each_word {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RESERVE_MORE: u32 = 0x00c9_0940;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    #[test]
    fn bytes_move_into_the_low_byte_of_each_word() {
        Diff::new(entry!(0x00e4_84a0, sdk::support_116_bytes_move_into_the_low_byte_of_each_word::bytes_move_into_the_low_byte_of_each_word(Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x20);
        let other = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x20);
        e.mem.set_u8(block + 2, 0x11);
        e.mem.set_u8(block + 5, 0x22);
        let words = e.mem.alloc(8);
        put_u32s(e, words, &[(0, (2 << 8) | 0xaa), (4, (5 << 8) | 0xbb)]);
        put_u32s(e, this, &[(0xc, words), (0x10, 2)]);
        e.mem.set_u32(other + 0x20, block);
args![this, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn membership_and_bit_tests_write_bytes() {
        Diff::new(entry!(0x00e4_8510, sdk::support_116_bytes_move_into_the_low_byte_of_each_word::membership_and_bit_tests_write_bytes(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[6,9,7])]).setup(|e,c|{


        e.map(0x0100_0000, 0x0030_0000);

        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(8);
        let data = e.mem.alloc(16);
        for (index, value) in [5u32, 6, 7].iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *value);
        }
        put_u32s(e, array, &[(0, data), (4, 3)]);
        e.mem.set_u32(this + 0x10, array);
        let out = e.mem.alloc(8);
args![this, out, c.word(0), 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appending_shifts_the_value_and_grows_a_full_array() {
        Diff::new(entry!(0x00e4_8580, sdk::support_116_bytes_move_into_the_low_byte_of_each_word::appending_shifts_the_value_and_grows_a_full_array(Ptr, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x4444);
        let grown: Calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&grown);
        e.register_double(RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((RESERVE_MORE, a.to_vec()));
            let data = e.mem.alloc(64);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 16);
            Ret::default()
        });
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(16);
        put_u32s(e, this + 4, &[(0, data), (4, 1), (8, 4)]);
        e.mem.set_u32(data, 0x1234);
args![this, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn constructors_store_their_tables() {
        Diff::new(entry!(0x00e4_89b0, sdk::support_116_bytes_move_into_the_low_byte_of_each_word::constructors_store_their_tables(Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let _calls = record(e, &[BASE_CONSTRUCTOR]);
        let this = e.mem.alloc(0xc0);
        for word in 0..48u32 {
            e.mem.set_u32(this + 4 * word, 0x1111_1111);
        }
args![this].to_vec()
}).run().assert_same();
    }
}

mod support_116_record_is_appended_to_both_arrays {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    fn array(e: &mut Engine, at: u32, capacity: u32, element_size: u32) {
        let data = e.mem.alloc(capacity * element_size + 8);
        put_u32s(e, at, &[(0, data), (4, 0), (8, capacity)]);
    }
    fn put_u32s(e: &mut Engine, address: u32, values: &[(u32, u32)]) {
        for (offset, value) in values {
            e.mem.set_u32(address + offset, *value);
        }
    }
    #[test]
    fn record_is_appended_to_both_arrays() {
        Diff::new(entry!(
            0x00e4_8df0,
            sdk::support_116_record_is_appended_to_both_arrays::record_is_appended_to_both_arrays(
                Ptr, u32, i32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(0x0126_0010, 0x4444);
            e.register(MEMORY_ROUTER, |_, _| Ret {
                eax: 0x0126_0000,
                ..Ret::default()
            });

            let this = e.mem.alloc(0x40);
            array(e, this + 0x14, 4, 1);
            array(e, this + 8, 8, 2);
            let items = e.mem.alloc(16);
            for (index, value) in [0x1_0007u32, 0x2_0008, 0x3_0009].iter().enumerate() {
                e.mem.set_u32(items + 4 * index as u32, *value);
            }
            args![this, items, 3i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_116_two_word_acceptor_asks_last_first_and_stops_at_a_refusal {
    type RecordedAnswers = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RANGE_DIVISOR: u32 = 0x0102_17d0;
    const RANGE_MAXIMUM_START: u32 = 0x0104_e148;
    const RANGE_MINIMUM_START: u32 = 0x0104_da48;
    const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
    fn acceptors(
        e: &mut Engine,
        offsets: [u32; 4],
        answers: &[u8],
    ) -> (u32, Vec<u32>, RecordedAnswers) {
        let [array_offset, count_offset, interface_offset, slot_offset] = offsets;
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0ff0_0200, move |e, a| {
            let answer = e.mem.u8(a[0] - interface_offset + 0x60);
            log.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
            e.mem.set_u8(a[1], answer);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        let mut slots = vec![0u32; slot_offset as usize / 4 + 1];
        slots[slot_offset as usize / 4] = 0x0ff0_0200;
        e.put_vtable(0x0126_0900, &slots);
        let this = e.mem.alloc(0x80);
        let list = e.mem.alloc(4 * answers.len() as u32 + 4);
        let mut objects = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object + interface_offset, 0x0126_0900);
            e.mem.set_u8(object + 0x60, *answer);
            e.mem.set_u32(list + 4 * index as u32, object);
            objects.push(object);
        }
        e.mem.set_u32(this + array_offset, list);
        e.mem.set_u32(this + count_offset, answers.len() as u32);
        (this, objects, calls)
    }
    fn out_byte(e: &mut Engine) -> u32 {
        let out = e.mem.alloc(8);
        e.mem.set_u8(out, 0xee);
        out
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    #[test]
    fn two_word_acceptor_asks_last_first_and_stops_at_a_refusal() {
        Diff::new(entry!(0x00e4_9bc0, sdk::support_116_two_word_acceptor_asks_last_first_and_stops_at_a_refusal::two_word_acceptor_asks_last_first_and_stops_at_a_refusal(Ptr, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
        e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
        e.mem.set_f64(RANGE_DIVISOR, 65535.0);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });

        let (this, _objects, _calls) = acceptors(e, [0x28, 0x2c, 8, 4], &[1, 0, 1]);
        let out = out_byte(e);
args![this, out, 0x11u32, 0x22u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn wider_acceptors_pass_all_their_words() {
        Diff::new(entry!(0x00e4_9c20, sdk::support_116_two_word_acceptor_asks_last_first_and_stops_at_a_refusal::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
        e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
        e.mem.set_f64(RANGE_DIVISOR, 65535.0);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });

        let out = out_byte(e);
        let (this, _objects, _calls) = acceptors(e, [0x24, 0x28, 0xc, 4], &[1, 1]);
args![this, out, 2u32, 3u32, 4u32, 5u32, 6u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn plain_constructor_stores_the_vtables_and_an_empty_array() {
        Diff::new(entry!(0x00e4_9fe0, sdk::support_116_two_word_acceptor_asks_last_first_and_stops_at_a_refusal::plain_constructor_stores_the_vtables_and_an_empty_array(Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0126_0010, 0x4444);
        e.mem.set_f32(RANGE_MINIMUM_START, f32::MAX);
        e.mem.set_f32(RANGE_MAXIMUM_START, -f32::MAX);
        e.mem.set_f64(RANGE_DIVISOR, 65535.0);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });

        let _refs = record(e, &[BASE_CONSTRUCTOR]);
        let this = e.mem.alloc(0x40);
args![this].to_vec()
}).run().assert_same();
    }
}

mod hkmemorymeshshape {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const CALCULATE_NUM_INDICES: u32 = 0x00e6_0cb0;
    fn shape(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let sections = e.mem.alloc(0x40);
        for (i, (first, second)) in [(0x1000u32, 0x1001u32), (0, 0x1003)]
            .into_iter()
            .enumerate()
        {
            let section = sections + 0x20 * i as u32;
            e.mem.set_u32(section, first);
            e.mem.set_u32(section + 4, second);
            e.mem.set_u8(section + 8, 3);
            e.mem.set_u32(section + 0xc, 5 + i as u32);
            e.mem.set_u8(section + 0x10, 1);
            e.mem.set_u32(section + 0x14, 0x2000 + i as u32);
            e.mem.set_u32(section + 0x18, 0x3000 + i as u32);
            e.mem.set_u32(section + 0x1c, 0x4000 + i as u32);
        }
        e.mem.set_u32(this + 8, sections);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 4);
        let indices16 = e.mem.alloc(16);
        e.mem.set_u32(this + 0x14, indices16);
        e.mem.set_u32(this + 0x18, 6);
        e.mem.set_u32(this + 0x1c, 8);
        let indices32 = e.mem.alloc(32);
        e.mem.set_u32(this + 0x20, indices32);
        e.mem.set_u32(this + 0x24, 3);
        e.mem.set_u32(this + 0x28, 0x10);
        this
    }
    #[test]
    fn hk_memory_mesh_shape_lock_section() {
        Diff::new(entry!(
            0x00e4_a040,
            sdk::hkmemorymeshshape::hk_memory_mesh_shape_lock_section(Ptr, u32, u32, Ptr)
        ))
        .goes_by_address(&[0x00e6_0cb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = shape(e);
            e.register(CALCULATE_NUM_INDICES, |_, a| Ret {
                eax: a[0] * 100 + a[1],
                ..Ret::default()
            });
            let out = e.mem.alloc(0x28);
            e.mem.write(out, &[0xcd; 0x28]);
            let _sections = e.mem.u32(this + 8);
            args![this, 0u32, 3u32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkxscene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MATRIX3_IDENTITY: u32 = 0x00cd_4b50;
    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }
    type Log = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkx_scene_hkx_scene() {
        Diff::new(entry!(0x00e4_a6a0, sdk::hkxscene::hkx_scene_hkx_scene(Ptr) -> Ptr))
            .goes_by_address(&[0x00cd_4b50])
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let _strings = log_calls(e, STRING_PTR_CONSTRUCT, 0);
                let identity = e.mem.alloc(0x30);
                for word in 0..12u32 {
                    e.mem.set_u32(identity + 4 * word, 0x3000 + word);
                }
                e.register_double(MATRIX3_IDENTITY, move |_, _| Ret {
                    eax: identity,
                    ..Ret::default()
                });
                let this = e.mem.alloc(0xb0);
                e.mem.write(this, &[0xee; 0xb0]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod support_116_insert_shifts_the_tail_and_copies_the_new_elements {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_MOVE: u32 = 0x00d2_cc70;
    const RESERVE: u32 = 0x00c9_08c0;
    const COLLECT_VERTEX_POSITIONS: u32 = 0x00e6_1480;
    const APPEND_GEOMETRY: u32 = 0x00e6_1530;
    const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
    const INSERT_TRIANGLES: u32 = 0x00e4_ae00;
    const INSERT_VERTICES: u32 = 0x00d5_a4c0;
    fn array16(e: &mut Engine, size: u32, capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(16 * capacity.max(size) + 16);
        for element in 0..size {
            for word in 0..4 {
                e.mem
                    .set_u32(data + 16 * element + 4 * word, element * 10 + word + 1);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        array
    }
    fn mem_move(e: &mut Engine) {
        e.register(MEM_MOVE, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }
    fn record(e: &mut Engine, addresses: &[u32]) -> Calls {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in addresses {
            let address = *address;
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        calls
    }
    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn geometry_double(e: &mut Engine) -> Calls {
        let calls = record(e, &[GEOMETRY_DESTRUCTOR]);
        let log = Rc::clone(&calls);
        e.register_double(APPEND_GEOMETRY, move |e, a| {
            log.borrow_mut().push((APPEND_GEOMETRY, a.to_vec()));
            let vertices = e.mem.alloc(16);
            let triangles = e.mem.alloc(16);
            for (offset, value) in [(0u32, 0u32), (4, 1), (8, 2), (12, 7)] {
                e.mem.set_u32(triangles + offset, value);
            }
            e.mem.set_u32(a[1], vertices);
            e.mem.set_u32(a[1] + 4, 1);
            e.mem.set_u32(a[1] + 0xc, triangles);
            e.mem.set_u32(a[1] + 0x10, 1);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(INSERT_VERTICES, move |_, a| {
            log.borrow_mut().push((INSERT_VERTICES, a.to_vec()));
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(INSERT_TRIANGLES, move |e, a| {
            let words: Vec<u32> = (0..4).map(|word| e.mem.u32(a[3] + 4 * word)).collect();
            let mut seen = a.to_vec();
            seen.extend(words);
            log.borrow_mut().push((INSERT_TRIANGLES, seen));
            Ret::default()
        });
        calls
    }
    fn scene(e: &mut Engine, keys: &[u32]) -> u32 {
        let this = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * keys.len() as u32 + 4);
        for (index, key) in keys.iter().enumerate() {
            let section = e.mem.alloc(0x30);
            e.mem.set_u32(section + 0x18, *key);
            e.mem.set_u32(list + 4 * index as u32, section);
        }
        e.mem.set_u32(this + 8, list);
        e.mem.set_u32(this + 0xc, keys.len() as u32);
        this
    }
    #[test]
    fn insert_shifts_the_tail_and_copies_the_new_elements() {
        Diff::new(entry!(0x00e4_aaa0, sdk::support_116_insert_shifts_the_tail_and_copies_the_new_elements::insert_shifts_the_tail_and_copies_the_new_elements(Ptr, u32, i32, i32, u32, i32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x4444);

        mem_move(e);
        let _reserved = record(e, &[RESERVE]);
        let array = array16(e, 3, 8);
        let items = array16(e, 2, 2);
        let new_items = e.mem.u32(items);
args![array, 0x99u32, 1i32, 0i32, new_items, 2i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn every_section_gets_the_collect_call_with_the_argument() {
        Diff::new(entry!(0x00e4_ab50, sdk::support_116_insert_shifts_the_tail_and_copies_the_new_elements::every_section_gets_the_collect_call_with_the_argument(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x4444);

        let _calls = record(e, &[COLLECT_VERTEX_POSITIONS]);
        let this = e.mem.alloc(0x20);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, 0x1000);
        e.mem.set_u32(list + 4, 0x2000);
        e.mem.set_u32(this + 8, list);
        e.mem.set_u32(this + 0xc, 2);
args![this, 0x77u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn geometry_is_appended_with_the_vertex_offset_and_section_ids() {
        Diff::new(entry!(0x00e4_ab80, sdk::support_116_insert_shifts_the_tail_and_copies_the_new_elements::geometry_is_appended_with_the_vertex_offset_and_section_ids(Ptr, u32, u32))).goes_by_address(&[0x00c8_5750,0x00e4_ae00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: 0x0126_0000,
            ..Ret::default()
        });
        e.mem.set_u32(0x0126_0010, 0x4444);

        let _calls = geometry_double(e);
        let this = scene(e, &[50, 60]);
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(target + 4, 10);
        e.mem.set_u32(target + 0x10, 3);
        let ids = e.mem.alloc(12);
        let data = e.mem.alloc(16);
        e.mem.set_u32(ids, data);
        e.mem.set_u32(ids + 8, 4);
        e.mem.set_u32(data, 60);
        e.mem.set_u32(ids + 4, 1);
args![this, target, ids].to_vec()
}).run().assert_same();
    }
}

mod support_116_insert_is_a_splice_without_removal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SPLICE_ELEMENTS: u32 = 0x00e4_aaa0;
    #[test]
    fn insert_is_a_splice_without_removal() {
        Diff::new(entry!(
            0x00e4_ae00,
            sdk::support_116_insert_is_a_splice_without_removal::insert_is_a_splice_without_removal(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00e4_aaa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(SPLICE_ELEMENTS, move |_, a| {
                log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            args![0x1000u32, 0x2000u32, 3u32, 0x4000u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkatrackanalysis {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const LOGGER: u32 = 0x0126_8360;
    const STREAM_DROP: u32 = 0x00cc_00e0;
    const STREAM_FLOAT: u32 = 0x00cc_0320;
    const STREAM_INIT: u32 = 0x00cb_1600;
    const STREAM_TEXT: u32 = 0x00cc_01c0;
    const STREAM_UNSIGNED: u32 = 0x00cc_02d0;
    const LOG_CATEGORY_DOUBLE: u32 = 0x0900_0201;
    const LOG_FLUSH_DOUBLE: u32 = 0x0900_0203;
    const LOG_MESSAGE_DOUBLE: u32 = 0x0900_0202;
    fn float_array(e: &mut Engine, values: &[f32]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 4 + 4);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *value);
        }
        at
    }
    #[allow(clippy::too_many_arguments)] // Fields of the packed analysis record.
    fn pack_analysis(
        e: &mut Engine,
        samples: u32,
        tracks: u32,
        float_samples: u32,
        float_tracks: u32,
        frames: u32,
        second_count: u32,
        masks: u32,
    ) -> u32 {
        let analysis = e.mem.alloc(0x20);
        for (at, value) in [
            (0, samples),
            (4, tracks),
            (8, float_samples),
            (0xc, float_tracks),
            (0x10, frames),
            (0x14, second_count),
            (0x18, masks),
        ] {
            e.mem.set_u32(analysis + at, value);
        }
        analysis
    }
    fn word_array(e: &mut Engine, values: &[u16]) -> u32 {
        let at = e.mem.alloc(values.len() as u32 * 2 + 2);
        for (i, value) in values.iter().enumerate() {
            e.mem.set_u16(at + 2 * i as u32, *value);
        }
        at
    }
    #[test]
    fn analysis_stats_display_report() {
        Diff::new(entry!(
            0x00e4_e660,
            sdk::hkatrackanalysis::analysis_stats_display_report(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let logger_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(logger_vtable + 0x1c, LOG_CATEGORY_DOUBLE);
            e.mem.set_u32(logger_vtable + 0xc, LOG_MESSAGE_DOUBLE);
            e.mem.set_u32(logger_vtable + 0x20, LOG_FLUSH_DOUBLE);
            for address in [LOG_CATEGORY_DOUBLE, LOG_MESSAGE_DOUBLE, LOG_FLUSH_DOUBLE] {
                e.register_double(address, |_, _| Ret::default());
            }
            let logger = e.mem.alloc(8);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER, logger);
            for address in [STREAM_INIT, STREAM_DROP] {
                e.register_double(address, |_, _| Ret::default());
            }
            for address in [STREAM_TEXT, STREAM_UNSIGNED, STREAM_FLOAT] {
                e.register_double(address, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
            }
            let stats = e.mem.alloc(0x38);
            for i in 0..13u32 {
                e.mem.set_u32(stats + 4 * i, 100 + i);
            }
            e.mem.set_f32(stats + 0x34, 2.5);
            args![stats].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dynamic_channels_become_padded_rows() {
        Diff::new(entry!(
            0x00e4_ecb0,
            sdk::hkatrackanalysis::dynamic_channels_become_padded_rows(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let samples = e.mem.alloc(48 * 4);
            for i in 0..48u32 {
                e.mem.set_f32(samples + 4 * i, 100.0 + i as f32);
            }
            e.mem.set_u32(samples + 24 * 4, 0x7f80_0001);
            let float_samples = float_array(e, &[7.0, 9.0]);

            let masks = word_array(e, &[0x5340, 0x00a8, 0]);
            let analysis = pack_analysis(e, samples, 2, float_samples, 1, 2, 3, masks);
            let out = e.mem.alloc(7 * 3 * 4 + 4);
            for i in 0..22u32 {
                e.mem.set_u32(out + 4 * i, 0xdddd_dddd);
            }
            args![analysis, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod signedquaternion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn unpack_24_decodes_seven_bit_fields_around_the_largest() {
        Diff::new(entry!(
            0x00e5_2920,
            sdk::signedquaternion::unpack_24_decodes_seven_bit_fields_around_the_largest(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let packed = alloc_ptr(e, 4);
            e.mem.write(
                packed.addr(),
                &[0x80 | (0x3f + 20), 0x80 | (0x3f - 10), 0x80 | (0x3f + 5)],
            );
            let out = alloc_ptr(e, 16);
            args![packed, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod support_114_reverses_four_bytes {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    fn counting_bytes_00e52fe0(e: &mut Engine) -> u32 {
        let bytes = e.mem.alloc(16);
        for index in 0..16u8 {
            e.mem.set_u8(bytes + u32::from(index), 0x10 + index);
        }
        bytes
    }
    #[test]
    fn reverses_four_bytes() {
        Diff::new(entry!(
            0x00e5_2fe0,
            sdk::support_114_reverses_four_bytes::reverses_four_bytes(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let bytes = counting_bytes_00e52fe0(e);
            args![bytes].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn swaps_three_16_bit_words() {
        Diff::new(entry!(
            0x00e5_3000,
            sdk::support_114_reverses_four_bytes::swaps_three_16_bit_words(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let bytes = counting_bytes_00e52fe0(e);
            args![bytes].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reverses_three_32_bit_words() {
        Diff::new(entry!(
            0x00e5_3030,
            sdk::support_114_reverses_four_bytes::reverses_three_32_bit_words(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let bytes = counting_bytes_00e52fe0(e);
            args![bytes].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkpconstraintutils {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    const FLOAT_EPSILON: u32 = 0x0104_da4c;
    const PIVOT_TOLERANCE: u32 = 0x0109_59f4;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    fn data_object(e: &mut Engine, kind: u32, slot: u32, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        for word in 0..size / 4 {
            e.mem.set_u32(block + 4 * word, 0x1000 + word);
        }
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x20, slot);
        e.mem.set_u32(block, vtable);
        e.register_double(slot, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        block
    }
    #[test]
    fn get_constraint_motors() {
        Diff::new(entry!(0x00e5_ae60, sdk::hkpconstraintutils::get_constraint_motors(Ptr, Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_EPSILON, 1.192_092_9e-7);
        e.mem.set_f32(PIVOT_TOLERANCE, 1e-6);
        for lane in 0..4 {
            e.mem.set_f32(VECTOR_ONES + 4 * lane, 1.0);
        }

        let outputs = [e.mem.alloc(4), e.mem.alloc(4), e.mem.alloc(4)];
        let [twist, cone, plane] = outputs;
        let hinge = data_object(e, 2, 0x0900_0100, 0xc0);
        e.mem.set_u32(hinge + 0xb0, 0x7071);
        e.mem.set_u32(cone, 5);
args![hinge, twist, cone, plane].to_vec()
}).run().assert_same();
    }
}

mod support_116_the_holder_is_asked_with_the_fixed_group_name {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_ATTRIBUTE_OBJECT: u32 = 0x00e5_c540;
    #[test]
    fn the_holder_is_asked_with_the_fixed_group_name() {
        Diff::new(entry!(0x00e5_c650, sdk::support_116_the_holder_is_asked_with_the_fixed_group_name::the_holder_is_asked_with_the_fixed_group_name(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(FIND_ATTRIBUTE_OBJECT, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: 0x4242,
                ..Ret::default()
            }
        });
args![0x1000u32, 0x2000u32].to_vec()
}).run().assert_same();
    }
}

mod support_115_first_case_insensitive_match_gives_its_value {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sdk;
    const STRING_CASE_COMPARE: u32 = 0x00cb_0fe0;
    fn string(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 8);
        e.mem.set_cstr(at, text);
        at
    }
    fn table(e: &mut Engine, entries: &[(u32, &[u8])]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * entries.len() as u32 + 8);
        for (index, (value, text)) in entries.iter().enumerate() {
            let at = string(e, text);
            e.mem.set_u32(data + 8 * index as u32, *value);
            e.mem.set_u32(data + 8 * index as u32 + 4, at | 1);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, entries.len() as u32);
        this
    }
    #[test]
    fn first_case_insensitive_match_gives_its_value() {
        Diff::new(entry!(0x00e6_3ec0, sdk::support_115_first_case_insensitive_match_gives_its_value::first_case_insensitive_match_gives_its_value(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00cb_0fe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.register(STRING_CASE_COMPARE, |e, a| {
            let left = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });

        let this = table(e, &[(10, b"Alpha"), (20, b"Beta"), (30, b"BETA")]);
        let name = string(e, b"bEtA");
        let out = e.mem.alloc(8);
args![this, name, out].to_vec()
}).run().assert_same();
    }
}

mod support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{sdk, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOUND_SCALE_DOUBLE: u32 = 0x0109_1c00;
    const QUERY_RECURSE: u32 = 0x00e6_5140;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const ALLOCATOR_FREE: u32 = 0x00aa_0200;
    #[test]
    fn the_setup_makes_the_scale_and_the_bounds_and_runs_the_query() {
        Diff::new(entry!(0x00e6_5d90, sdk::support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query::the_setup_makes_the_scale_and_the_bounds_and_runs_the_query(Ptr, Ptr, Ptr, u32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0101_0000, 0x2_0000);
        e.map(0x0109_1000, 0x1000);
        e.mem.set_f64(TWO_DOUBLE, 2.0);
        e.mem.set_f64(BOUND_SCALE_DOUBLE, 16_777_216.0);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(QUERY_RECURSE, move |e, a| {
            let state: Vec<u32> = (0..6).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            sink.borrow_mut().push((a.to_vec(), state));
            Ret::default()
        });
        let this = e.mem.alloc(0x100);
        let shape = e.mem.alloc(0x40);
        let lanes = [0.5f32, 1.5, 2.5, 4.0];
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(shape + 0x10 + 4 * lane as u32, *value);
        }
        e.mem.set_u32(shape + 0x20, 0x1234_5678);
        let settings = e.mem.alloc(0x10);
        for lane in 0..4 {
            e.mem.set_u32(settings + 4 * lane, 0x1111_1111 * (lane + 1));
        }
        e.mem.set_u8(this + 0xc0, 7);
args![Ptr::<()>::new(this),
                Ptr::<()>::new(shape),
                Ptr::<()>::new(settings),
                0xcafe_0000u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn release_frees_an_owned_array_only() {
        Diff::new(entry!(0x00e6_5ea0, sdk::support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query::release_frees_an_owned_array_only(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator);
        e.put_vtable(0x0126_8500, &[0, 0, 0, 0, ALLOCATOR_FREE]);
        e.mem.set_u32(allocator, 0x0126_8500);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let freed = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&freed);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        let this = e.mem.alloc(0x100);

        e.mem.set_u32(this + 0x34, 0x7000);
        e.mem.set_u32(this + 0x38, 3);
        e.mem.set_u32(this + 0x3c, 0x4000_0005);
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}
