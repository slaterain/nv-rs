//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod bhkworld {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{request_ops, HAVOK};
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
    fn request_kind_3_byte() {
        Diff::new(entry!(0x00c6_a040, request_ops::bhkworld::request_kind_3_byte(Ptr, u8, u8, u8) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let kind: u32 = 3;
                let reply: u32 = 0;
                let extra: &[u32] = &[0x1ff, 1, 0];

                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let object = visitable_object(e);
                registered(e, 2);
                let _sink = record_requests(e, kind, reply);
                let mut words = vec![object];
                words.extend_from_slice(extra);
                words
            })
            .run()
            .assert_same();
    }

    #[test]
    fn request_kind_14_byte() {
        Diff::new(
            entry!(0x00c6_a0b0, request_ops::bhkworld::request_kind_14_byte(Ptr, u8, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 0xe;
            let reply: u32 = 0;
            let extra: &[u32] = &[0x2a, 0, 0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let object = visitable_object(e);
            registered(e, 2);
            let _sink = record_requests(e, kind, reply);
            let mut words = vec![object];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_kind_15_float() {
        Diff::new(
            entry!(0x00c6_a120, request_ops::bhkworld::request_kind_15_float(Ptr, f32, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 0xf;
            let reply: u32 = 0;
            let extra: &[u32] = &[1.5f32.to_bits(), 1, 0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let object = visitable_object(e);
            registered(e, 2);
            let _sink = record_requests(e, kind, reply);
            let mut words = vec![object];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_kind_16_float() {
        Diff::new(
            entry!(0x00c6_a190, request_ops::bhkworld::request_kind_16_float(Ptr, f32, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 0x10;
            let reply: u32 = 0;
            let extra: &[u32] = &[(-2.25f32).to_bits(), 0, 0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let object = visitable_object(e);
            registered(e, 2);
            let _sink = record_requests(e, kind, reply);
            let mut words = vec![object];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_kind_7_word() {
        Diff::new(
            entry!(0x00c6_a3d0, request_ops::bhkworld::request_kind_7_word(Ptr, u32, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 7;
            let reply: u32 = 0;
            let extra: &[u32] = &[0xdead_beef, 1, 0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let object = visitable_object(e);
            registered(e, 2);
            let _sink = record_requests(e, kind, reply);
            let mut words = vec![object];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_kind_8_flag() {
        Diff::new(
            entry!(0x00c6_a440, request_ops::bhkworld::request_kind_8_flag(Ptr, u8, u8) -> bool),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let kind: u32 = 8;
            let reply: u32 = 9;
            let extra: &[u32] = &[1, 0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let object = visitable_object(e);
            registered(e, 2);
            let _sink = record_requests(e, kind, reply);
            let mut words = vec![object];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn request_kind_9_pair() {
        Diff::new(entry!(0x00c6_a4c0, request_ops::bhkworld::request_kind_9_pair(Ptr, u32, u32, u8, u8) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let kind: u32 = 9;
let reply: u32 = 0;
let extra: &[u32] = &[0x11, 0x22, 1, 0];


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let object = visitable_object(e);
        registered(e, 2);
        let _sink = record_requests(e, kind, reply);
        let mut words = vec![object];
        words.extend_from_slice(extra);
words
}).run().assert_same();
    }
}

mod hkpcharacterproxy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
    use engine_typed::havok::request_ops::layouts::HkpCharacterProxy;
    const ABS_MASK: u32 = 0x0101_7d10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DOUBLE_FOUR_TENTHS: u32 = 0x0102_90c0;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const DOUBLE_NEAR_ONE: u32 = 0x0106_d508;
    const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
    const DOUBLE_TEN: u32 = 0x0102_0758;
    const DOUBLE_TENTH: u32 = 0x0101_ffa0;
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const EPSILON: u32 = 0x0104_da4c;
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FLOAT_HALF: u32 = 0x0101_6248;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const FLOAT_PI: u32 = 0x0102_b3c8;
    const FLOAT_THREE: u32 = 0x0101_7718;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NEAREST_LIMIT: u32 = 0x0105_6528;
    const NEGATIVE_EPSILON: u32 = 0x010c_8440;
    const ONES_VECTOR: u32 = 0x010e_c7f0;
    const ONE_HUNDREDTH: u32 = 0x0101_3ea4;
    const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
    const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
    const SUPPORT_LIMIT: u32 = 0x010c_851c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TOLERANCE: u32 = 0x0101_7d00;
    const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
    const FREE: u32 = 0x0900_0000;
    fn array(e: &mut Engine, at: u32, elems: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc((capacity & CAPACITY_MASK).max(1) * 4);
        for (i, word) in elems.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elems.len() as u32);
        e.mem.set_u32(at + 8, capacity);
        data
    }
    fn noop(e: &mut Engine, addrs: &[u32]) {
        for addr in addrs {
            e.register_double(*addr, |_, _| 0u32.into_ret());
        }
    }
    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }
    fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
        let count = slots.iter().map(|(o, _)| o / 4 + 1).max().unwrap_or(1);
        let mut words = vec![0u32; count as usize];
        for (offset, target) in slots {
            words[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(at, &words);
    }
    #[test]
    fn notify_listeners_at_slot_4() {
        Diff::new(entry!(
            0x00ca_d440,
            request_ops::hkpcharacterproxy::notify_listeners_at_slot_4(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot: u32 = 4;
            let extra: &[u32] = &[0x1000, 0x2000];

            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x3f0);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();

            let target = 0x0900_0800;
            let listener_vt = 0x0200_0500;
            vtable(e, listener_vt, &[(slot, target)]);
            noop(e, &[target]);
            let first = object(e, 8, listener_vt);
            let second = object(e, 8, listener_vt);
            array(e, proxy.addr() + 0x80, &[first, second], 2);
            let mut words = vec![proxy.addr()];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn notify_listeners_at_slot_8() {
        Diff::new(entry!(
            0x00ca_d480,
            request_ops::hkpcharacterproxy::notify_listeners_at_slot_8(Ptr<HkpCharacterProxy>, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot: u32 = 8;
            let extra: &[u32] = &[0x1000];

            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x3f0);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();

            let target = 0x0900_0800;
            let listener_vt = 0x0200_0500;
            vtable(e, listener_vt, &[(slot, target)]);
            noop(e, &[target]);
            let first = object(e, 8, listener_vt);
            let second = object(e, 8, listener_vt);
            array(e, proxy.addr() + 0x80, &[first, second], 2);
            let mut words = vec![proxy.addr()];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }

    #[test]
    fn notify_listeners_at_slot_12() {
        Diff::new(entry!(
            0x00ca_d4c0,
            request_ops::hkpcharacterproxy::notify_listeners_at_slot_12(
                Ptr<HkpCharacterProxy>,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let slot: u32 = 0xc;
            let extra: &[u32] = &[0x1000];

            e.map(0x0100_0000, 0x0030_0000);
            for (addr, value) in [
                (FLOAT_ZERO, 0.0f32),
                (FLOAT_ONE, 1.0),
                (FLOAT_THREE, 3.0),
                (FLOAT_HALF, 0.5),
                (FLOAT_PI, std::f32::consts::PI),
                (ONE_HUNDREDTH, 0.01),
                (EPSILON, 1.192_092_9e-7),
                (NEGATIVE_EPSILON, -1.192_092_9e-7),
                (TOLERANCE, 0.001),
                (SUPPORT_LIMIT, -0.08),
                (SAME_POINT_DISTANCE, 0.1),
                (SOLVER_TIME_STEP, 1.0 / 60.0),
                (NEAREST_LIMIT, 1.1),
            ] {
                e.set_global(addr, value);
            }
            e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
            for (addr, value) in [
                (DOUBLE_ZERO, 0.0f64),
                (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
                (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
                (DOUBLE_HALF, 0.5),
                (DOUBLE_TENTH, 0.1f32 as f64),
                (DOUBLE_TEN, 10.0),
                (DOUBLE_NEAR_ONE, 0.99f32 as f64),
            ] {
                e.mem.set_f64(addr, value);
            }
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let stack = e.mem.alloc(0x2_0000);
            let allocator = e.mem.alloc(8);
            vtable(e, ALLOCATOR_VTABLE, &[(0x10, FREE)]);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router, stack);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
            let stream = e.mem.alloc(0x400);
            e.mem.set_u32(stream + 4, stream + 0x40);
            e.mem.set_u32(stream + 0xc, stream + 0x3f0);
            e.mem.set_u32(MONITOR_SLOT, 5);
            e.register_double(TLS_GET_VALUE, move |_, _| stream.into_ret());
            noop(e, &[FREE]);
            let proxy = e.new_object::<HkpCharacterProxy>();

            let target = 0x0900_0800;
            let listener_vt = 0x0200_0500;
            vtable(e, listener_vt, &[(slot, target)]);
            noop(e, &[target]);
            let first = object(e, 8, listener_vt);
            let second = object(e, 8, listener_vt);
            array(e, proxy.addr() + 0x80, &[first, second], 2);
            let mut words = vec![proxy.addr()];
            words.extend_from_slice(extra);
            words
        })
        .run()
        .assert_same();
    }
}

mod hkpbvtreestreamagent {
    const LARGE_FLOAT: u32 = 0x0104_da48;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{request_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Cast {
        args: Vec<u32>,
        path: Vec<u32>,
        first: Vec<u32>,
        second: Vec<u32>,
    }
    const SIGNALLING_NAN: u32 = 0x7fa0_0001;
    fn cast_collector(e: &Engine, at: u32) -> Vec<u32> {
        if at == 0 {
            return Vec::new();
        }
        let mut out = words(e, at, 2);
        out.extend(words(e, at + 0x10, 5));
        out
    }

    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    const SHAPE_COLLECTION_LINEAR_CAST: u32 = 0x00d4_3aa0;
    #[test]
    fn cast() {
        Diff::new(entry!(
            0x00d2_e9f0,
            request_ops::hkpbvtreestreamagent::cast(Ptr, Ptr, Ptr, u32, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let callee: u32 = STATIC_LINEAR_CAST;
            let prefix: &[u32] = &[];
            let start: u32 = 0x4444;

            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
            for lane in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            }
            let seen: Rc<RefCell<Option<Cast>>> = Rc::new(RefCell::new(None));
            let copy = Rc::clone(&seen);
            e.register_double(callee, move |e, a| {
                let n = a.len();
                *copy.borrow_mut() = Some(Cast {
                    args: a.to_vec(),
                    path: words(e, a[n - 3] + 0x50, 4),
                    first: cast_collector(e, a[n - 2]),
                    second: cast_collector(e, a[n - 1]),
                });
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for (n, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(input + 0x50 + 4 * n as u32, value);
            }
            let mut all = prefix.to_vec();
            all.extend([0xa, 0xb, input, 0xc1, start]);
            all
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ov2() {
        Diff::new(entry!(
            0x00d2_ef30,
            request_ops::hkpbvtreestreamagent::cast_ov2(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let callee: u32 = STATIC_LINEAR_CAST;
            let prefix: &[u32] = &[0x7777];
            let start: u32 = 0x4444;

            e.map(0x0100_0000, 0x0030_0000);

            e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
            for lane in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            }
            let seen: Rc<RefCell<Option<Cast>>> = Rc::new(RefCell::new(None));
            let copy = Rc::clone(&seen);
            e.register_double(callee, move |e, a| {
                let n = a.len();
                *copy.borrow_mut() = Some(Cast {
                    args: a.to_vec(),
                    path: words(e, a[n - 3] + 0x50, 4),
                    first: cast_collector(e, a[n - 2]),
                    second: cast_collector(e, a[n - 1]),
                });
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for (n, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(input + 0x50 + 4 * n as u32, value);
            }
            let mut all = prefix.to_vec();
            all.extend([0xa, 0xb, input, 0xc1, start]);
            all
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_shape_collection_agent_linear_cast() {
        Diff::new(entry!(0x00d2_f000, request_ops::hkpbvtreestreamagent::hkp_symmetric_agent_shape_collection_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let callee: u32 = SHAPE_COLLECTION_LINEAR_CAST;
let prefix: &[u32] = &[0x7777];
let start: u32 = 0x4444;


        e.map(0x0100_0000, 0x0030_0000);

        e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
        for lane in 0..4 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
        }
        let seen: Rc<RefCell<Option<Cast>>> = Rc::new(RefCell::new(None));
        let copy = Rc::clone(&seen);
        e.register_double(callee, move |e, a| {
            let n = a.len();
            *copy.borrow_mut() = Some(Cast {
                args: a.to_vec(),
                path: words(e, a[n - 3] + 0x50, 4),
                first: cast_collector(e, a[n - 2]),
                second: cast_collector(e, a[n - 1]),
            });
            Ret::default()
        });
        let input = e.mem.alloc(0x70);
        for (n, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(input + 0x50 + 4 * n as u32, value);
        }
        let mut all = prefix.to_vec();
        all.extend([0xa, 0xb, input, 0xc1, start]);
all
}).run().assert_same();
    }
}

mod hkpmultirayconvexagent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    const MONITOR_SLOT: u32 = 0x0126_835c;
    const NEARLY_FLOAT_MAX: u32 = 0x0104_da48;
    const ONES: u32 = 0x010e_c7f0;
    const SIGN_MASK: u32 = 0x010c_4c00;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
    type Vec4 = [f32; 4];
    fn load_vec(e: &Engine, at: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }
    fn store_vec(e: &mut Engine, at: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, value);
        }
    }
    const BODY_B: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0],
    ];
    const CAST: u32 = 0x0900_0010;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Cast {
        start: Vec4,
        end: Vec4,
        input_words: [u32; 2],
        fraction: f32,
        output_words: [u32; 3],
        hit_to_input: u32,
        input_to_output: u32,
    }
    type Hit = (Vec4, f32);
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const RELATIVE: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    impl Rig<'_> {
        fn object_with(&mut self, slot: u32, address: u32) -> u32 {
            let table = self.e.mem.alloc(0x80);
            self.e.mem.set_u32(table + slot, address);
            let object = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(object, table);
            object
        }
        fn bodies(&mut self, rays: &[[f32; 8]], margin: f32) -> (u32, u32) {
            let data = self.e.mem.alloc(0x20 * rays.len() as u32 + 0x20);
            for (i, ray) in rays.iter().enumerate() {
                for (lane, value) in ray.iter().enumerate() {
                    self.e
                        .mem
                        .set_f32(data + 0x20 * i as u32 + 4 * lane as u32, *value);
                }
            }
            let ray_shape = self.e.mem.alloc(0x40);
            self.e.mem.set_u32(ray_shape + 0x10, data);
            self.e.mem.set_u32(ray_shape + 0x14, rays.len() as u32);
            self.e.mem.set_f32(ray_shape + 0x1c, margin);
            let ray_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(ray_body, ray_shape);
            self.e.mem.set_u32(ray_body + 8, self.transform_a);
            let target_shape = self.object_with(0x20, CAST);
            let target_body = self.e.mem.alloc(0x10);
            self.e.mem.set_u32(target_body, target_shape);
            self.e.mem.set_u32(target_body + 8, self.transform_b);
            (ray_body, target_body)
        }
        fn set_script(&mut self, hits: &[Option<Hit>]) {
            *self.script.borrow_mut() = hits.to_vec();
        }
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig<'a> {
        e: &'a mut Engine,
        log: Log,
        casts: Rc<RefCell<Vec<Cast>>>,
        script: Rc<RefCell<Vec<Option<Hit>>>>,
        timer: u32,
        timer_records: u32,
        transform_a: u32,
        transform_b: u32,
    }
    const TWO_RAYS: [[f32; 8]; 2] = [
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        [0.0, 0.0, 0.0, 2.0, 1.0, 1.0, 1.0, 2.0],
    ];
    fn collector_with_snapshot(r: &mut Rig<'_>) -> (u32, Words) {
        let seen: Words = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        r.e.register_double(COLLECT, move |e, a| {
            let mut words = a.to_vec();
            if a.len() == 2 {
                words.extend((0..10).map(|i| e.mem.u32(a[1] + 4 * i)));
            }
            sink.borrow_mut().push(words);
            Ret::default()
        });
        let collector = r.object_with(4, COLLECT);
        (collector, seen)
    }
    fn store_columns(e: &mut Engine, at: u32, columns: [Vec4; 4]) {
        for (i, column) in columns.into_iter().enumerate() {
            store_vec(e, at + 0x10 * i as u32, column);
        }
    }
    const COLLECT: u32 = 0x0900_0020;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn check_closest_points() {
        Diff::new(entry!(
            0x00d3_7280,
            request_ops::hkpmultirayconvexagent::check_closest_points(Ptr, Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this: &[u32] = &[];

            e.map(0x0100_0000, 0x0030_0000);
            store_vec(e, ONES, [1.0; 4]);
            for (lane, word) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + 4 * lane as u32, word);
            }
            e.mem.set_f64(DOUBLE_ONE, 1.0);
            e.mem.set_u32(NEARLY_FLOAT_MAX, 0x7f7f_ffee);
            let timer = e.mem.alloc(0x20);
            let timer_records = e.mem.alloc(0x60);
            e.mem.set_u32(timer + 4, timer_records);
            e.mem.set_u32(timer + 0xc, timer_records);
            e.set_global(MONITOR_SLOT, 7u32);
            e.register_double(TLS_GET_VALUE, move |_, a| {
                assert_eq!(a, [7]);
                Ret {
                    eax: timer,
                    ..Ret::default()
                }
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, move |e, a| {
                sink.borrow_mut()
                    .push((TRANSFORM_SET_MUL_INVERSE_MUL, a.to_vec()));
                store_columns(e, a[0], RELATIVE);
                Ret::default()
            });
            let casts: Rc<RefCell<Vec<Cast>>> = Rc::new(RefCell::new(Vec::new()));
            let script: Rc<RefCell<Vec<Option<Hit>>>> = Rc::new(RefCell::new(Vec::new()));
            let (seen, plan) = (Rc::clone(&casts), Rc::clone(&script));
            e.register_double(CAST, move |e, a| {
                let mut seen = seen.borrow_mut();
                let index = seen.len();
                seen.push(Cast {
                    start: load_vec(e, a[2]),
                    end: load_vec(e, a[2] + 0x10),
                    input_words: [e.mem.u32(a[2] + 0x20), e.mem.u32(a[2] + 0x24)],
                    fraction: e.mem.f32(a[3] + 0x10),
                    output_words: [
                        e.mem.u32(a[3] + 0x14),
                        e.mem.u32(a[3] + 0x20),
                        e.mem.u32(a[3] + 0x40),
                    ],
                    hit_to_input: a[2].wrapping_sub(a[1]),
                    input_to_output: a[3].wrapping_sub(a[2]),
                });
                match plan.borrow().get(index).copied().flatten() {
                    Some((normal, fraction)) => {
                        e.mem.set_u8(a[1], 1);
                        store_vec(e, a[3], normal);
                        e.mem.set_f32(a[3] + 0x10, fraction);
                    }
                    None => e.mem.set_u8(a[1], 0),
                }
                Ret::default()
            });
            let transform_a = e.mem.alloc(0x40);
            let transform_b = e.mem.alloc(0x40);
            store_columns(e, transform_b, BODY_B);
            let mut r = Rig {
                e,
                log,
                casts,
                script,
                timer,
                timer_records,
                transform_a,
                transform_b,
            };
            let (ray_body, target_body) = r.bodies(&TWO_RAYS, 0.5);
            r.set_script(&[Some(([1.0, 2.0, 3.0, 0.5], 0.25)), None]);
            let (collector, _seen) = collector_with_snapshot(&mut r);
            let mut words = this.to_vec();
            words.extend(args![ray_body, target_body, 0u32, collector]);
            words
        })
        .goes_by_address(&[0x00cb_22f0])
        .run()
        .assert_same();
    }
}

mod hkpsphereboxagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ABS_MASK: u32 = 0x0101_7d10;
    const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
    const PENETRATION_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;
    const AGENT_VTABLE: u32 = 0x0900_6100;
    const COLLECTOR_DOUBLE: u32 = 0x0900_6004;
    const COLLECTOR_VTABLE: u32 = 0x0900_6300;
    const CREATE_DOUBLE: u32 = 0x0900_600c;
    const DESTRUCTOR_DOUBLE: u32 = 0x0900_6000;
    const OWNER_VTABLE: u32 = 0x0900_6200;
    const REMOVE_DOUBLE: u32 = 0x0900_6014;
    const VCALL_THIS: u32 = 0x7777_0000;
    type WordLog = Rc<RefCell<Vec<Vec<u32>>>>;
    fn profile(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x40);
        e.mem.set_u32(stream + 4, stream + 0x20);
        e.mem.set_u32(stream + 0xc, stream + 0x20);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        stream
    }
    fn scene(e: &mut Engine, centre: [f32; 3]) -> (u32, u32) {
        inverse_position_double(e);
        let sphere_shape = e.mem.alloc(0x30);
        e.mem.set_f32(sphere_shape + 0x10, 0.5);
        let box_shape = e.mem.alloc(0x30);
        e.mem.set_f32(box_shape + 0x10, 0.25);
        store_vec(e, box_shape + 0x20, [1.0, 1.0, 1.0, 0.0]);
        let sphere_transform = transform(e, centre);
        let box_transform = transform(e, [0.0; 3]);
        let sphere = collidable(e, sphere_shape, sphere_transform);
        let cuboid = collidable(e, box_shape, box_transform);
        (sphere, cuboid)
    }
    fn collidable(e: &mut Engine, shape: u32, transform: u32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, shape);
        e.mem.set_u32(block + 8, transform);
        block
    }
    fn inverse_position_double(e: &mut Engine) {
        e.register_double(SET_TRANSFORMED_INVERSE_POS, |e, a| {
            let origin = load_vec(e, a[1] + 0x30);
            let point = load_vec(e, a[2]);
            let offset: [f32; 3] = std::array::from_fn(|lane| point[lane] - origin[lane]);
            let local: [f32; 3] = std::array::from_fn(|axis| {
                let direction = load_vec(e, a[1] + 0x10 * axis as u32);
                direction[0] * offset[0] + direction[1] * offset[1] + direction[2] * offset[2]
            });
            store_vec(e, a[0], [local[0], local[1], local[2], 0.0]);
            Ret::default()
        });
    }
    fn transform(e: &mut Engine, translation: [f32; 3]) -> u32 {
        let block = e.mem.alloc(0x40);
        store_vec(e, block, [1.0, 0.0, 0.0, 0.0]);
        store_vec(e, block + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec(e, block + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec(
            e,
            block + 0x30,
            [translation[0], translation[1], translation[2], 0.0],
        );
        block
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
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const CLOSEST_POINTS_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    const SYMMETRIC_COLLECTOR_VALUE: u32 = 0x0104_da48;
    fn input(e: &mut Engine, max_distance: f32) -> u32 {
        let block = e.mem.alloc(0x10);
        e.mem.set_f32(block + 8, max_distance);
        block
    }
    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_cf80, request_ops::hkpsphereboxagent::hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations(u32, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let address: u32 = 0x00d3_cf80;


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

        e.put_vtable(PENETRATION_COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);
        profile(e);
        let wrapped: WordLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&wrapped);
        e.register_double(COLLECTOR_DOUBLE, move |e, a| {
            kept.borrow_mut().push(vec![
                a[1],
                a[2],
                u32::from(e.mem.u8(a[0] + 4)),
                e.mem.u32(a[0] + 8),
            ]);
            Ret::default()
        });
        let (sphere, cuboid) = scene(e, [1.5, 0.0, 0.0]);

        let mut words = Vec::new();
        if address == 0x00d3_cf80 {
            words.push(VCALL_THIS);
        }
        words.extend([cuboid, sphere, 0u32, 0x1234u32]);
words
}).goes_by_address(&[0x00d3_c590]).run().assert_same();
    }

    #[test]
    fn check_symmetric_penetrations() {
        Diff::new(entry!(
            0x00d3_cfc0,
            request_ops::hkpsphereboxagent::check_symmetric_penetrations(u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_cfc0;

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

            e.put_vtable(PENETRATION_COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);
            profile(e);
            let wrapped: WordLog = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&wrapped);
            e.register_double(COLLECTOR_DOUBLE, move |e, a| {
                kept.borrow_mut().push(vec![
                    a[1],
                    a[2],
                    u32::from(e.mem.u8(a[0] + 4)),
                    e.mem.u32(a[0] + 8),
                ]);
                Ret::default()
            });
            let (sphere, cuboid) = scene(e, [1.5, 0.0, 0.0]);

            let mut words = Vec::new();
            if address == 0x00d3_cf80 {
                words.push(VCALL_THIS);
            }
            words.extend([cuboid, sphere, 0u32, 0x1234u32]);
            words
        })
        .goes_by_address(&[0x00d3_c440])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_d000, request_ops::hkpsphereboxagent::hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points(u32, u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{
let address: u32 = 0x00d3_d000;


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

        e.put_vtable(CLOSEST_POINTS_COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);
        profile(e);
        e.mem.set_f32(SYMMETRIC_COLLECTOR_VALUE, 7.5);
        let wrapped: WordLog = Rc::new(RefCell::new(Vec::new()));
        let kept = Rc::clone(&wrapped);
        e.register_double(COLLECTOR_DOUBLE, move |e, a| {
            kept.borrow_mut().push(vec![
                e.mem.u32(a[0] + 4),
                e.mem.u32(a[0] + 8),
                e.mem.u32(a[1] + 0x20),
                e.mem.u32(a[1] + 0x24),
            ]);
            Ret::default()
        });
        let (sphere, cuboid) = scene(e, [3.0, 0.0, 0.0]);
        let close = input(e, 2.0);

        let mut words = Vec::new();
        if address == 0x00d3_d000 {
            words.push(VCALL_THIS);
        }
        words.extend([cuboid, sphere, close, 0x1234u32]);
words
}).goes_by_address(&[0x00d3_c910]).run().assert_same();
    }

    #[test]
    fn check_symmetric_closest_points() {
        Diff::new(entry!(
            0x00d3_d040,
            request_ops::hkpsphereboxagent::check_symmetric_closest_points(u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_d040;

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

            e.put_vtable(CLOSEST_POINTS_COLLECTOR_VTABLE, &[0, COLLECTOR_DOUBLE]);
            profile(e);
            e.mem.set_f32(SYMMETRIC_COLLECTOR_VALUE, 7.5);
            let wrapped: WordLog = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&wrapped);
            e.register_double(COLLECTOR_DOUBLE, move |e, a| {
                kept.borrow_mut().push(vec![
                    e.mem.u32(a[0] + 4),
                    e.mem.u32(a[0] + 8),
                    e.mem.u32(a[1] + 0x20),
                    e.mem.u32(a[1] + 0x24),
                ]);
                Ret::default()
            });
            let (sphere, cuboid) = scene(e, [3.0, 0.0, 0.0]);
            let close = input(e, 2.0);

            let mut words = Vec::new();
            if address == 0x00d3_d000 {
                words.push(VCALL_THIS);
            }
            words.extend([cuboid, sphere, close, 0x1234u32]);
            words
        })
        .goes_by_address(&[0x00d3_cc00])
        .run()
        .assert_same();
    }
}

mod hkpspheretriangleagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_TRIANGLE_CACHE: u32 = 0x00cd_7160;
    const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
    const WELD_SLOT: u32 = 0x40;

    const COLLECTOR: u32 = 0x0910_0000;
    const FACE: Hit = Hit {
        direction: [0.0, 0.6, 0.8, 0.0],
        distance: 1.0,
        answer: 0,
        kind: 0,
        indices: [0, 0],
    };
    struct Hit {
        direction: Vec4,
        distance: f32,
        answer: u32,
        kind: u8,
        indices: [u16; 2],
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
    fn scene(e: &mut Engine, hit: Hit, tolerance: f32) -> Scene<'_> {
        prime(e);
        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        let a = sphere_body(e, 1.0, [4.0, 5.0, 6.0]);
        let b = shaped_body(e, 0.5, &TRIANGLE, TURN);
        let vtable = e.mem.alloc(0x44);
        e.mem.set_u32(vtable + WELD_SLOT, WELD);
        let shape = e.mem.u32(b);
        e.mem.set_u32(shape, vtable);
        let input = e.mem.alloc(0x20);
        e.mem.set_f32(input + 8, tolerance);
        let seen = vector_double(
            e,
            &log,
            CLOSEST_POINT_TRIANGLE,
            &[(0, 1), (1, 3)],
            hit.answer,
            move |e, a| {
                store_vec(e, a[3], hit.direction);
                e.mem.set_f32(a[3] + 0x10, hit.distance);
                if a[4] != 0 {
                    e.mem.set_u8(a[4], hit.kind);
                    e.mem.set_u16(a[4] + 2, hit.indices[0]);
                    e.mem.set_u16(a[4] + 4, hit.indices[1]);
                }
            },
        );
        log_double(e, &log, BUILD_TRIANGLE_CACHE, 0);
        Scene {
            e,
            log,
            a,
            b,
            input,
            stream,
            records,
            seen,
        }
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        a: u32,
        b: u32,
        input: u32,
        stream: u32,
        records: u32,
        seen: Seen,
    }
    const TRIANGLE: [Vec4; 3] = [
        [0.0, 0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 2.0, 0.0, 0.0],
    ];
    pub(crate) const TURN: [Vec4; 4] = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [10.0, 20.0, 30.0, 1.0],
    ];
    const WELD: u32 = 0x0930_0040;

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
    pub(crate) fn prime(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }
    }

    pub(crate) fn shaped_body(
        e: &mut Engine,
        radius: f32,
        points: &[Vec4],
        rows: [Vec4; 4],
    ) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, shape + 0x20 + 0x10 * n as u32, *point);
        }
        let motion = e.mem.alloc(0x40);
        for (row, value) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * row as u32, value);
        }
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn sphere_body(e: &mut Engine, radius: f32, centre: [f32; 3]) -> u32 {
        let rows = [
            IDENTITY[0],
            IDENTITY[1],
            IDENTITY[2],
            [centre[0], centre[1], centre[2], 1.0],
        ];
        shaped_body(e, radius, &[], rows)
    }
    pub(crate) fn vector_double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        pointers: &'static [(usize, u32)],
        eax: u32,
        after: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let vectors = pointers
                .iter()
                .flat_map(|&(index, count)| (0..count).map(move |n| (index, n)))
                .map(|(index, n)| load_vec(e, a[index] + 0x10 * n))
                .collect();
            copy.borrow_mut().push(vectors);
            after(e, a);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    pub(crate) type Seen = Rc<RefCell<Vec<Vec<Vec4>>>>;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const EDGE: Hit = Hit {
        kind: 2,
        indices: [1, 2],
        answer: 1,
        ..FACE
    };
    fn point_collector(s: &mut Scene<'_>) -> (u32, Points) {
        let collector = logging_object(s.e, &s.log, COLLECTOR);
        let got: Points = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&got);
        s.e.register_double(COLLECTOR + 4, move |e, a| {
            let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
            copy.borrow_mut()
                .push((floats(e, a[1]), bodies.0, bodies.1));
            Ret::default()
        });
        (collector, got)
    }
    fn weld_double(s: &mut Scene<'_>, answer: u32, changed: Vec4) -> AskedLog {
        let asked: AskedLog = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&asked);
        s.e.register_double(WELD, move |e, a| {
            copy.borrow_mut().push(Asked {
                words: a.to_vec(),
                kind: e.mem.u8(a[2]),
                indices: [e.mem.u16(a[1]), e.mem.u16(a[1] + 2)],
                position: load_vec(e, a[3]),
                normal: load_vec(e, a[7]),
            });
            store_vec(e, a[7], changed);
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        asked
    }
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Asked {
        words: Vec<u32>,
        kind: u8,
        indices: [u16; 2],
        position: Vec4,
        normal: Vec4,
    }
    type AskedLog = Rc<RefCell<Vec<Asked>>>;
    type Points = crate::Observations<([f32; 8], u32, u32)>;

    pub(crate) fn floats(e: &Engine, at: u32) -> [f32; 8] {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }

    fn flip_slot(s: &mut Scene<'_>, vtable: u32, contact: bool) -> SlotCalls {
        let seen: SlotCalls = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        s.e.mem.set_u32(vtable + 4, FLIP_SLOT_TARGET);
        s.e.register_double(FLIP_SLOT_TARGET, move |e, a| {
            let words = (0..3).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            let found = if contact { floats(e, a[1]) } else { [0.0; 8] };
            copy.borrow_mut().push((a.to_vec(), words, found));
            Ret::default()
        });
        seen
    }
    const FLIP_SLOT_TARGET: u32 = 0x0940_0004;
    type SlotCalls = crate::Observations<(Vec<u32>, Vec<u32>, [f32; 8])>;
    const MANAGER: u32 = 0x0900_0000;
    const SIGNALLING_NAN: u32 = 0x7fa0_0001;
    #[test]
    fn hkp_sphere_triangle_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_d2a0,
            request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_get_penetrations(
                Ptr, Ptr, Ptr, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distance: f32 = 1.0;
            let virtual_method: bool = true;

            let s = scene(e, Hit { distance, ..FACE }, 0.0);
            let collector = logging_object(s.e, &s.log, COLLECTOR);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_penetration() {
        Diff::new(entry!(
            0x00d3_d3e0,
            request_ops::hkpspheretriangleagent::check_penetration(Ptr, Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let distance: f32 = 1.0;
            let virtual_method: bool = false;

            let s = scene(e, Hit { distance, ..FACE }, 0.0);
            let collector = logging_object(s.e, &s.log, COLLECTOR);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .goes_by_address(&[0x00cd_7160])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_triangle_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_d6b0,
            request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_d6b0;
            let hit: Hit = EDGE;
            let input_word: u32 = 1;
            let answer: u32 = 0;

            let mut s = scene(e, hit, 0.0);
            s.e.mem.set_u32(s.input + 4, input_word);
            let _asked = weld_double(&mut s, answer, [0.0, 0.0, 1.0, 9.0]);
            let (collector, _got) = point_collector(&mut s);
            if address == 0x00d3_d6b0 {
                let this = s.e.mem.alloc(0x40);
                vec![this, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn run_closest() {
        Diff::new(entry!(
            0x00d3_d8c0,
            request_ops::hkpspheretriangleagent::run_closest(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_d8c0;
            let hit: Hit = FACE;
            let input_word: u32 = 1;
            let answer: u32 = 0;

            let mut s = scene(e, hit, 0.0);
            s.e.mem.set_u32(s.input + 4, input_word);
            let _asked = weld_double(&mut s, answer, [0.0, 0.0, 1.0, 9.0]);
            let (collector, _got) = point_collector(&mut s);
            if address == 0x00d3_d6b0 {
                let this = s.e.mem.alloc(0x40);
                vec![this, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .goes_by_address(&[0x00cd_7160])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_dd10, request_ops::hkpspheretriangleagent::hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let virtual_method: bool = true;

        let mut s = scene(e, FACE, 0.0);
        let _seen = flip_slot(&mut s, FLIP_BODY_COLLECTOR_VTABLE, false);
        let this = s.e.mem.alloc(0x40);
        if virtual_method {
            vec![this, s.b, s.a, s.input, 0x55]
        } else {
            vec![s.b, s.a, s.input, 0x55]
        }

}).goes_by_address(&[0x00d3_d2a0]).run().assert_same();
    }

    #[test]
    fn check_symmetric_penetration() {
        Diff::new(entry!(
            0x00d3_dd50,
            request_ops::hkpspheretriangleagent::check_symmetric_penetration(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = false;

            let mut s = scene(e, FACE, 0.0);
            let _seen = flip_slot(&mut s, FLIP_BODY_COLLECTOR_VTABLE, false);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.b, s.a, s.input, 0x55]
            } else {
                vec![s.b, s.a, s.input, 0x55]
            }
        })
        .goes_by_address(&[0x00d3_d3e0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_triangle_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_dd90,
            request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_dd90;
            let hit: Hit = FACE;
            let id: u16 = 0xffff;
            let made: u32 = 0x42;
            let weld: u32 = 2;
            let new_time: f32 = 0.5;

            let mut s = scene(e, hit, 0.0);
            let _asked = weld_double(&mut s, weld, [0.0, 0.0, 1.0, 9.0]);
            let manager = logging_object(s.e, &s.log, MANAGER);
            let log = Rc::clone(&s.log);
            s.e.register_double(MANAGER + 0xc, move |e, a| {
                log.borrow_mut().push((MANAGER + 0xc, a.to_vec()));
                e.mem.set_f32(a[4] + 0x3030, new_time);
                Ret {
                    eax: made,
                    ..Ret::default()
                }
            });
            let this = s.e.mem.alloc(0x40);
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u16(this + 0xc, id);
            let output = s.e.mem.alloc(0x3100);
            let free = s.e.mem.alloc(0x100);
            s.e.mem.set_u32(output, free);
            s.e.mem.set_u32(output + 4, 0x7777);
            s.e.mem.set_f32(output + 0x3030, 0.5);
            s.e.mem.set_u8(output + 0x3048, 1);
            s.e.mem.set_u8(output + 0x3049, 2);
            s.e.mem.set_u8(output + 0x304a, 0x12);
            for n in 0..4 {
                s.e.mem.set_u16(output + 0x3040 + 2 * n, 10 + n as u16);
            }
            store_vec(s.e, output + 0x3020, [1.0, 2.0, 3.0, 4.0]);
            let words = if address == 0x00d3_e150 {
                [this, s.b, s.a, s.input, output]
            } else {
                [this, s.a, s.b, s.input, output]
            };
            words.to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_e0d0, request_ops::hkpspheretriangleagent::hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let virtual_method: bool = true;

        let mut s = scene(e, FACE, 0.0);
        s.e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
        let _seen = flip_slot(&mut s, FLIP_COLLECTOR_VTABLE, true);
        let this = s.e.mem.alloc(0x40);
        if virtual_method {
            vec![this, s.b, s.a, s.input, 0x55]
        } else {
            vec![s.b, s.a, s.input, 0x55]
        }

}).goes_by_address(&[0x00d3_d6b0]).run().assert_same();
    }

    #[test]
    fn check_symmetric_closest_points() {
        Diff::new(entry!(
            0x00d3_e110,
            request_ops::hkpspheretriangleagent::check_symmetric_closest_points(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = false;

            let mut s = scene(e, FACE, 0.0);
            s.e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
            let _seen = flip_slot(&mut s, FLIP_COLLECTOR_VTABLE, true);
            let this = s.e.mem.alloc(0x40);
            if virtual_method {
                vec![this, s.b, s.a, s.input, 0x55]
            } else {
                vec![s.b, s.a, s.input, 0x55]
            }
        })
        .goes_by_address(&[0x00d3_d8c0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_process_collision() {
        Diff::new(entry!(0x00d3_e150, request_ops::hkpspheretriangleagent::hkp_symmetric_agent_linear_cast_sphere_triangle_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let address: u32 = 0x00d3_e150;
let hit: Hit = FACE;
let id: u16 = 0xffff;
let made: u32 = 0x42;
let weld: u32 = 2;
let new_time: f32 = 0.5;

        let mut s = scene(e, hit, 0.0);
        let _asked = weld_double(&mut s, weld, [0.0, 0.0, 1.0, 9.0]);
        let manager = logging_object(s.e, &s.log, MANAGER);
        let log = Rc::clone(&s.log);
        s.e.register_double(MANAGER + 0xc, move |e, a| {
            log.borrow_mut().push((MANAGER + 0xc, a.to_vec()));
            e.mem.set_f32(a[4] + 0x3030, new_time);
            Ret {
                eax: made,
                ..Ret::default()
            }
        });
        let this = s.e.mem.alloc(0x40);
        s.e.mem.set_u32(this + 8, manager);
        s.e.mem.set_u16(this + 0xc, id);
        let output = s.e.mem.alloc(0x3100);
        let free = s.e.mem.alloc(0x100);
        s.e.mem.set_u32(output, free);
        s.e.mem.set_u32(output + 4, 0x7777);
        s.e.mem.set_f32(output + 0x3030, 0.5);
        s.e.mem.set_u8(output + 0x3048, 1);
        s.e.mem.set_u8(output + 0x3049, 2);
        s.e.mem.set_u8(output + 0x304a, 0x12);
        for n in 0..4 {
            s.e.mem.set_u16(output + 0x3040 + 2 * n, 10 + n as u16);
        }
        store_vec(s.e, output + 0x3020, [1.0, 2.0, 3.0, 4.0]);
        let words = if address == 0x00d3_e150 {
            [this, s.b, s.a, s.input, output]
        } else {
            [this, s.a, s.b, s.input, output]
        };
words.to_vec()
}).goes_by_address(&[0x00d3_dd90]).run().assert_same();
    }
}

mod hkpspherecapsuleagent {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_30e0;
    const ENDS: [Vec4; 2] = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 10.0, 0.0]];
    const NEAR: Vec4 = [1.0, 2.0, 1.5, 1.0];
    fn collector(s: &mut Scene<'_>) -> u32 {
        logging_object(s.e, &s.log, COLLECTOR)
    }
    fn scene(e: &mut Engine, closest: Vec4, ends: [Vec4; 2], tolerance: f32) -> Scene<'_> {
        prime(e);
        let log = new_log();
        let (stream, records) = monitor(e, 0x100);
        let a = sphere_body(e, 1.0, [1.0, 2.0, 3.0]);
        let b = shaped_body(e, 1.0, &ends, IDENTITY);
        let input = e.mem.alloc(0x20);
        e.mem.set_f32(input + 8, tolerance);
        let seen = vector_double(
            e,
            &log,
            CLOSEST_POINT_ON_SEGMENT,
            &[(0, 1), (1, 1), (2, 1)],
            0,
            move |e, a| store_vec(e, a[3], closest),
        );
        Scene {
            e,
            log,
            a,
            b,
            input,
            stream,
            records,
            seen,
        }
    }
    const COLLECTOR: u32 = 0x0910_0000;
    pub(crate) const IDENTITY: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Scene<'a> {
        e: &'a mut Engine,
        log: Log,
        a: u32,
        b: u32,
        input: u32,
        stream: u32,
        records: u32,
        seen: Seen,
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
    pub(crate) fn prime(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        for lane in 0..4u32 {
            e.mem.set_u32(0x010c_44d0 + 4 * lane, 0x8000_0000);
            let sign = if lane < 3 { 0x8000_0000 } else { 0 };
            e.mem.set_u32(0x010c_4c00 + 4 * lane, sign);
        }
    }
    pub(crate) fn shaped_body(
        e: &mut Engine,
        radius: f32,
        points: &[Vec4],
        rows: [Vec4; 4],
    ) -> u32 {
        let shape = e.mem.alloc(0x60);
        e.mem.set_f32(shape + 0x10, radius);
        for (n, point) in points.iter().enumerate() {
            store_vec(e, shape + 0x20 + 0x10 * n as u32, *point);
        }
        let motion = e.mem.alloc(0x40);
        for (row, value) in rows.into_iter().enumerate() {
            store_vec(e, motion + 0x10 * row as u32, value);
        }
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }
    pub(crate) fn sphere_body(e: &mut Engine, radius: f32, centre: [f32; 3]) -> u32 {
        let rows = [
            IDENTITY[0],
            IDENTITY[1],
            IDENTITY[2],
            [centre[0], centre[1], centre[2], 1.0],
        ];
        shaped_body(e, radius, &[], rows)
    }
    pub(crate) fn vector_double(
        e: &mut Engine,
        log: &Log,
        address: u32,
        pointers: &'static [(usize, u32)],
        eax: u32,
        after: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let vectors = pointers
                .iter()
                .flat_map(|&(index, count)| (0..count).map(move |n| (index, n)))
                .map(|(index, n)| load_vec(e, a[index] + 0x10 * n))
                .collect();
            copy.borrow_mut().push(vectors);
            after(e, a);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        seen
    }
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    pub(crate) type Seen = Rc<RefCell<Vec<Vec<Vec4>>>>;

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

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    const FAR: Vec4 = [1.0, 2.0, 0.0, 1.0];

    pub(crate) fn floats(e: &Engine, at: u32) -> [f32; 8] {
        std::array::from_fn(|lane| e.mem.f32(at + 4 * lane as u32))
    }

    fn flip_slot(s: &mut Scene<'_>, vtable: u32, contact: bool) -> SlotCalls {
        let seen: SlotCalls = Rc::new(RefCell::new(Vec::new()));
        let copy = Rc::clone(&seen);
        s.e.mem.set_u32(vtable + 4, FLIP_SLOT_TARGET);
        s.e.register_double(FLIP_SLOT_TARGET, move |e, a| {
            let words = (0..3).map(|n| e.mem.u32(a[0] + 4 * n)).collect();
            let found = if contact { floats(e, a[1]) } else { [0.0; 8] };
            copy.borrow_mut().push((a.to_vec(), words, found));
            Ret::default()
        });
        seen
    }
    const FLIP_SLOT_TARGET: u32 = 0x0940_0004;
    type SlotCalls = crate::Observations<(Vec<u32>, Vec<u32>, [f32; 8])>;

    pub(crate) const HALF_F32: u32 = 0x0101_6248;
    pub(crate) const THREE_F32: u32 = 0x0101_7718;
    pub(crate) const ZERO_F32: u32 = 0x0101_1d78;

    const MANAGER: u32 = 0x0900_0000;
    const SIGNALLING_NAN: u32 = 0x7fa0_0001;
    #[test]
    fn hkp_sphere_capsule_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_e330,
            request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_static_get_penetrations(
                Ptr, Ptr, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let closest: Vec4 = NEAR;
            let virtual_method: bool = false;

            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .goes_by_address(&[0x00d2_30e0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_capsule_agent_get_penetrations() {
        Diff::new(entry!(
            0x00d3_e510,
            request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_get_penetrations(
                Ptr, Ptr, Ptr, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let closest: Vec4 = NEAR;
            let virtual_method: bool = true;

            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, 0xcace, collector]
            } else {
                vec![s.a, s.b, 0xcace, collector]
            }
        })
        .goes_by_address(&[0x00d3_e330])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_capsule_agent_get_closest_points() {
        Diff::new(entry!(
            0x00d3_e850,
            request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_get_closest_points(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = true;

            let (closest, _told) = [(NEAR, true), (FAR, false)][0];
            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            let got: crate::Observations<([f32; 8], u32, u32)> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&got);
            s.e.register_double(COLLECTOR + 4, move |e, a| {
                let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
                copy.borrow_mut()
                    .push((floats(e, a[1]), bodies.0, bodies.1));
                Ret::default()
            });
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .goes_by_address(&[0x00d2_30e0, 0x00ed_2808, 0x00ed_2795])
        .run()
        .assert_same();
    }

    #[test]
    fn check_closest_points() {
        Diff::new(entry!(
            0x00d3_ebe0,
            request_ops::hkpspherecapsuleagent::check_closest_points(Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = false;

            let (closest, _told) = [(NEAR, true), (FAR, false)][0];
            let mut s = scene(e, closest, ENDS, 0.0);
            let collector = collector(&mut s);
            let got: crate::Observations<([f32; 8], u32, u32)> = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&got);
            s.e.register_double(COLLECTOR + 4, move |e, a| {
                let bodies = (e.mem.u32(a[1] + 0x20), e.mem.u32(a[1] + 0x24));
                copy.borrow_mut()
                    .push((floats(e, a[1]), bodies.0, bodies.1));
                Ret::default()
            });
            if virtual_method {
                vec![0x4000_0000, s.a, s.b, s.input, collector]
            } else {
                vec![s.a, s.b, s.input, collector]
            }
        })
        .goes_by_address(&[0x00d2_30e0, 0x00ed_2808, 0x00ed_2795])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_penetrations() {
        Diff::new(entry!(0x00d3_f000, request_ops::hkpspherecapsuleagent::hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let virtual_method: bool = true;

        let mut s = scene(e, NEAR, ENDS, 0.0);
        let _seen = flip_slot(&mut s, FLIP_BODY_COLLECTOR_VTABLE, false);
        if virtual_method {
            vec![0x4000_0000, s.b, s.a, s.input, 0x55]
        } else {
            vec![s.b, s.a, s.input, 0x55]
        }

}).goes_by_address(&[0x00d3_e510]).run().assert_same();
    }

    #[test]
    fn check_symmetric_penetration() {
        Diff::new(entry!(
            0x00d3_f040,
            request_ops::hkpspherecapsuleagent::check_symmetric_penetration(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = false;

            let mut s = scene(e, NEAR, ENDS, 0.0);
            let _seen = flip_slot(&mut s, FLIP_BODY_COLLECTOR_VTABLE, false);
            if virtual_method {
                vec![0x4000_0000, s.b, s.a, s.input, 0x55]
            } else {
                vec![s.b, s.a, s.input, 0x55]
            }
        })
        .goes_by_address(&[0x00d3_e330])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_sphere_capsule_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_f080,
            request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let address: u32 = 0x00d3_f080;
            let closest: Vec4 = NEAR;
            let id: u16 = 0xffff;
            let made: u32 = 0x42;
            let new_time: f32 = 0.5;

            let s = scene(e, closest, ENDS, 0.0);
            let manager = logging_object(s.e, &s.log, MANAGER);
            let log = Rc::clone(&s.log);
            s.e.register_double(MANAGER + 0xc, move |e, a| {
                log.borrow_mut().push((MANAGER + 0xc, a.to_vec()));
                e.mem.set_f32(a[4] + 0x3030, new_time);
                Ret {
                    eax: made,
                    ..Ret::default()
                }
            });
            let this = s.e.mem.alloc(0x40);
            s.e.mem.set_u32(this + 8, manager);
            s.e.mem.set_u16(this + 0xc, id);
            let output = s.e.mem.alloc(0x3100);
            let free = s.e.mem.alloc(0x100);
            s.e.mem.set_u32(output, free);
            s.e.mem.set_u32(output + 4, 0x7777);
            s.e.mem.set_f32(output + 0x3030, 0.5);
            s.e.mem.set_u8(output + 0x3048, 1);
            s.e.mem.set_u8(output + 0x3049, 2);
            s.e.mem.set_u8(output + 0x304a, 0x12);
            for n in 0..4 {
                s.e.mem.set_u16(output + 0x3040 + 2 * n, 10 + n as u16);
            }
            store_vec(s.e, output + 0x3020, [1.0, 2.0, 3.0, 4.0]);
            let words = if address == 0x00d3_f500 {
                [this, s.b, s.a, s.input, output]
            } else {
                [this, s.a, s.b, s.input, output]
            };
            words.to_vec()
        })
        .goes_by_address(&[0x00d2_30e0, 0x00ed_2808, 0x00ed_2795])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_closest_points() {
        Diff::new(entry!(0x00d3_f480, request_ops::hkpspherecapsuleagent::hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let virtual_method: bool = true;

        let mut s = scene(e, NEAR, ENDS, 0.0);
        s.e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
        let _seen = flip_slot(&mut s, FLIP_COLLECTOR_VTABLE, true);
        if virtual_method {
            vec![0x4000_0000, s.b, s.a, s.input, 0x55]
        } else {
            vec![s.b, s.a, s.input, 0x55]
        }

}).goes_by_address(&[0x00d3_e850,0x00ed_2808,0x00ed_2795]).run().assert_same();
    }

    #[test]
    fn check_symmetric_closest_points() {
        Diff::new(entry!(
            0x00d3_f4c0,
            request_ops::hkpspherecapsuleagent::check_symmetric_closest_points(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let virtual_method: bool = false;

            let mut s = scene(e, NEAR, ENDS, 0.0);
            s.e.mem.set_u32(LARGE_FLOAT, SIGNALLING_NAN);
            let _seen = flip_slot(&mut s, FLIP_COLLECTOR_VTABLE, true);
            if virtual_method {
                vec![0x4000_0000, s.b, s.a, s.input, 0x55]
            } else {
                vec![s.b, s.a, s.input, 0x55]
            }
        })
        .goes_by_address(&[0x00d3_ebe0, 0x00ed_2808, 0x00ed_2795])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_process_collision() {
        Diff::new(entry!(0x00d3_f500, request_ops::hkpspherecapsuleagent::hkp_symmetric_agent_linear_cast_sphere_capsule_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

let address: u32 = 0x00d3_f500;
let closest: Vec4 = NEAR;
let id: u16 = 0xffff;
let made: u32 = 0x42;
let new_time: f32 = 0.5;

        let s = scene(e, closest, ENDS, 0.0);
        let manager = logging_object(s.e, &s.log, MANAGER);
        let log = Rc::clone(&s.log);
        s.e.register_double(MANAGER + 0xc, move |e, a| {
            log.borrow_mut().push((MANAGER + 0xc, a.to_vec()));
            e.mem.set_f32(a[4] + 0x3030, new_time);
            Ret {
                eax: made,
                ..Ret::default()
            }
        });
        let this = s.e.mem.alloc(0x40);
        s.e.mem.set_u32(this + 8, manager);
        s.e.mem.set_u16(this + 0xc, id);
        let output = s.e.mem.alloc(0x3100);
        let free = s.e.mem.alloc(0x100);
        s.e.mem.set_u32(output, free);
        s.e.mem.set_u32(output + 4, 0x7777);
        s.e.mem.set_f32(output + 0x3030, 0.5);
        s.e.mem.set_u8(output + 0x3048, 1);
        s.e.mem.set_u8(output + 0x3049, 2);
        s.e.mem.set_u8(output + 0x304a, 0x12);
        for n in 0..4 {
            s.e.mem.set_u16(output + 0x3040 + 2 * n, 10 + n as u16);
        }
        store_vec(s.e, output + 0x3020, [1.0, 2.0, 3.0, 4.0]);
        let words = if address == 0x00d3_f500 {
            [this, s.b, s.a, s.input, output]
        } else {
            [this, s.a, s.b, s.input, output]
        };
words.to_vec()
}).goes_by_address(&[0x00d3_f080,0x00ed_2808,0x00ed_2795]).run().assert_same();
    }
}

mod hkoarchive {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::request_ops;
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
    type Writes = crate::Observations<(u32, u32, Vec<u8>)>;
    #[test]
    fn hk_oarchive_write16() {
        Diff::new(entry!(
            0x00d6_0900,
            request_ops::hkoarchive::hk_oarchive_write16(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![0x1122];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write16u() {
        Diff::new(entry!(
            0x00d6_0920,
            request_ops::hkoarchive::hk_oarchive_write16u(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![0x3344];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write32() {
        Diff::new(entry!(
            0x00d6_0940,
            request_ops::hkoarchive::hk_oarchive_write32(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![0x1122_3344];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write32u() {
        Diff::new(entry!(
            0x00d6_0960,
            request_ops::hkoarchive::hk_oarchive_write32u(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![0x5566_7788];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write64u() {
        Diff::new(entry!(
            0x00d6_09a0,
            request_ops::hkoarchive::hk_oarchive_write64u(Ptr, u64)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![0x5566_7788, 0x1122_3344];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_oarchive_write_float32() {
        Diff::new(entry!(
            0x00d6_09c0,
            request_ops::hkoarchive::hk_oarchive_write_float32(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let extra: Vec<u32> = vec![1.0f32.to_bits()];

            e.map(0x0126_8000, 0x1000);
            e.register(MEMORY_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });

            let (w, _writes) = writer(e);
            let this = archive(e, w, 1);
            let mut words = vec![this];
            words.extend(extra);
            words
        })
        .goes_by_address(&[0x00d6_0600])
        .run()
        .assert_same();
    }
}

mod hkgpmesh {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{request_ops, HAVOK};
    fn new_mesh(e: &mut Engine) -> u32 {
        e.mem.alloc(0x260)
    }
    #[test]
    fn check_problem_flag() {
        Diff::new(entry!(
            0x00e1_14f0,
            request_ops::hkgpmesh::check_problem_flag(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let words: usize = 3;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let mut arguments = vec![mesh, 7, 7, 7];
            arguments.truncate(1 + words);
            arguments
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_problem_flag_ov2() {
        Diff::new(entry!(
            0x00e1_1500,
            request_ops::hkgpmesh::check_problem_flag_ov2(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let words: usize = 2;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let mut arguments = vec![mesh, 7, 7, 7];
            arguments.truncate(1 + words);
            arguments
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_problem_flag_ov3() {
        Diff::new(entry!(
            0x00e1_1510,
            request_ops::hkgpmesh::check_problem_flag_ov3(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let words: usize = 2;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let mut arguments = vec![mesh, 7, 7, 7];
            arguments.truncate(1 + words);
            arguments
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_problem_flag_ov4() {
        Diff::new(entry!(
            0x00e1_1520,
            request_ops::hkgpmesh::check_problem_flag_ov4(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let words: usize = 2;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let mesh = new_mesh(e);
            let mut arguments = vec![mesh, 7, 7, 7];
            arguments.truncate(1 + words);
            arguments
        })
        .run()
        .assert_same();
    }
}
