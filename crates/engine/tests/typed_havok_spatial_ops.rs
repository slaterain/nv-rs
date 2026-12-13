//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;

mod hkp3axissweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spatial_ops;
    use engine_typed::havok::spatial_ops::layouts::{Hkp3AxisSweep, HkpBpNode};
    pub(crate) const ARRAY_GROW: u32 = 0x00c9_0940;
    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    const BASE_CONSTRUCTOR: u32 = 0x00d9_7010;
    const BASE_DESTRUCTOR: u32 = 0x00d9_70c0;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const EASY_FREE: u32 = 0x00c8_56c0;
    const ELEVEN_DOUBLE: u32 = 0x0103_5718;
    const ELEVEN_FLOAT: u32 = 0x0105_0cb0;
    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const NEG_TWO_FLOAT: u32 = 0x0104_a494;
    const NODE_FIELD_TABLE: u32 = 0x011b_37a4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const ONES: u32 = 0x010c_7170;
    const QUANTISE_ADD: u32 = 0x011b_3770;
    const QUANTISE_MAX: u32 = 0x011b_3790;
    const QUANTISE_MAX_32: u32 = 0x011b_6d70;
    const QUANTISE_MIN_32: u32 = 0x0126_7e30;
    const RADIX_SORT_16: u32 = 0x00d9_fcf0;
    const RUNNING_MAX_START: u32 = 0x0104_e148;
    const RUNNING_MIN_START: u32 = 0x0104_da48;
    const SCALE_FLOAT: u32 = 0x010c_d5b0;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const STATISTICS_ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
    const STATISTICS_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
    const TEN_FLOAT: u32 = 0x0101_7b78;
    const TINY_DOUBLE: u32 = 0x010c_9300;
    const TWO_FLOAT: u32 = 0x0101_62c0;
    const UNIT_FLOAT: u32 = 0x0101_2068;
    const VTABLE: u32 = 0x010c_d5cc;
    type Vec4 = [f32; 4];
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn store_vec4(e: &mut Engine, addr: u32, v: Vec4) {
        for (i, lane) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *lane);
        }
    }
    const ALLOCATOR_VTABLES: u32 = 0x0030_3000;
    const BOXES: [[(u32, u32); 3]; 4] = [
        [(0x1000, 0x2001), (0x1000, 0x2001), (0x1000, 0x2001)],
        [(0x1800, 0x4801), (0x1800, 0x3001), (0x1800, 0x3001)],
        [(0x5000, 0x6001), (0x1000, 0x2001), (0x1000, 0x2001)],
        [(0x1400, 0x1c01), (0x7000, 0x7801), (0x1000, 0x2001)],
    ];
    const BUMP_REGION: u32 = 0x0034_0000;
    const COLLECTOR_VTABLE: u32 = 0x0030_4000;
    const FAKE_COLLECT: u32 = 0x7000_0004;
    const FAKE_HEAP_NOOP: u32 = 0x7000_0003;
    const FAKE_STACK_ALLOC: u32 = 0x7000_0001;
    const FAKE_STACK_FREE: u32 = 0x7000_0002;
    const FAKE_STATISTICS: u32 = 0x7000_0005;
    const HEAP_ALLOCATOR: u32 = 0x0030_2000;
    const ROUTER: u32 = 0x0030_0000;
    const STACK_ALLOCATOR: u32 = 0x0030_1000;
    fn add_box(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, b: [(u32, u32); 3], pairs: u32) -> u32 {
        let handle = e.mem.alloc(8);
        let at = int_box(e, b);
        e.call(0x00d1_42b0, &args![this, handle, at, pairs]);
        handle
    }
    fn empty_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(12);
        e.mem.set_u32(array + 8, NOT_OWNED);
        array
    }
    fn fake_allocated_size(_: &mut Engine, a: &[u32]) -> Ret {
        a[1].into_ret()
    }
    fn fake_collect(e: &mut Engine, a: &[u32]) -> Ret {
        Ret {
            st0: e.mem.f32(a[0] + 8) as f64,
            ..Ret::default()
        }
    }
    fn fake_easy_alloc(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.alloc(a[1]).into_ret()
    }
    fn fake_float_to_int64(_: &mut Engine, a: &[u32]) -> Ret {
        let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        (value as i64 as u64).into_ret()
    }
    fn fake_grow(e: &mut Engine, a: &[u32]) -> Ret {
        let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
        grow_to(e, a[1], (capacity * 2).max(4), a[2]);
        Ret::default()
    }
    fn fake_radix_sort(e: &mut Engine, a: &[u32]) -> Ret {
        let mut entries: Vec<u32> = (0..a[1]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
        entries.sort_by_key(|entry| entry & 0xffff);
        for (i, entry) in entries.iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * i as u32, *entry);
        }
        Ret::default()
    }
    fn fake_reserve(e: &mut Engine, a: &[u32]) -> Ret {
        grow_to(e, a[1], a[2], a[3]);
        Ret::default()
    }
    fn fake_router(_: &mut Engine, _: &[u32]) -> Ret {
        ROUTER.into_ret()
    }
    fn fake_stack_alloc(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.u32(a[1]);
        e.mem.alloc(bytes).into_ret()
    }
    fn node_at(e: &Engine, this: Ptr<Hkp3AxisSweep>, id: u32) -> u32 {
        e.mem.u32(this.addr() + 0xa0) + 16 * id
    }
    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }
    fn put_f32s(e: &mut Engine, addr: u32, values: &[f32]) {
        e.map(addr, 4 * values.len() as u32);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_f32(addr + 4 * i as u32, *v);
        }
    }
    fn put_u32s(e: &mut Engine, addr: u32, values: &[u32]) {
        e.map(addr, 4 * values.len() as u32);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(addr + 4 * i as u32, *v);
        }
    }
    fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        store_vec4(e, at, v);
        at
    }
    fn grow_to(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity.max(1) * element);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn int_box(e: &mut Engine, b: [(u32, u32); 3]) -> u32 {
        let at = e.mem.alloc(32);
        for (axis, (min, max)) in b.iter().enumerate() {
            e.mem.set_u32(at + 4 * axis as u32, min << 15);
            e.mem.set_u32(at + 0x10 + 4 * axis as u32, (max - 1) << 15);
        }
        at
    }
    const OFFSET_HIGH_32: u32 = 0x80;
    const OFFSET_LOW_32: u32 = 0x70;
    const SCALE_32: u32 = 0x90;
    const OFFSET_HIGH: u32 = 0x50;
    const OFFSET_LOW: u32 = 0x40;
    const SCALE: u32 = 0x60;
    fn identity_quantisation(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) {
        let me = this.addr();
        store_vec4(e, me + SCALE, [1.0; 4]);
        store_vec4(e, me + OFFSET_LOW, [0.0; 4]);
        store_vec4(e, me + OFFSET_HIGH, [0.0; 4]);
    }
    fn handle_of(e: &mut Engine, id: u32) -> u32 {
        let handle = e.mem.alloc(4);
        e.mem.set_u32(handle, id);
        handle
    }
    fn records(e: &mut Engine, spans: &[(u16, u16, u32)]) -> u32 {
        let list = e.mem.alloc(16 * spans.len() as u32 + 16);
        for (i, (min_x, max_x, handle)) in spans.iter().enumerate() {
            record(
                e,
                list + 16 * i as u32,
                0x0001_0001,
                0x0005_0005,
                *min_x,
                *max_x,
                *handle,
            );
        }
        record(e, list + 16 * spans.len() as u32, 0, 0, 0xffff, 0xffff, 0);
        list
    }
    fn record(e: &mut Engine, at: u32, low: u32, high: u32, min_x: u16, max_x: u16, handle: u32) {
        e.mem.set_u32(at, low);
        e.mem.set_u32(at + 4, high);
        e.mem.set_u16(at + 8, min_x);
        e.mem.set_u16(at + 10, max_x);
        e.mem.set_u32(at + 12, handle);
    }
    fn cache_block(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) -> u32 {
        let size = e.call(0x00d1_1630, &args![this]).i32();
        e.mem.alloc(size as u32)
    }
    fn float_box(e: &mut Engine, low: [f32; 3], high: [f32; 3]) -> u32 {
        let at = e.mem.alloc(32);
        store_vec4(e, at, [low[0], low[1], low[2], 0.0]);
        store_vec4(e, at + 0x10, [high[0], high[1], high[2], 0.0]);
        at
    }
    fn collector_with(e: &mut Engine, fraction: f32) -> u32 {
        let collector = e.mem.alloc(16);
        e.mem.set_u32(collector, COLLECTOR_VTABLE);
        e.mem.set_f32(collector + 8, fraction);
        collector
    }

    fn endpoint_array(e: &mut Engine, words: &[u32]) -> u32 {
        let arr = e.mem.alloc(12);
        let size = words.len() as u32;
        let data = e.mem.alloc(4 * size);
        for (i, &word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, word);
        }
        e.mem.set_u32(arr, data);
        e.mem.set_u32(arr + 4, size);
        e.mem.set_u32(arr + 8, size);
        arr
    }
    fn merge_args(e: &mut Engine) -> Vec<u32> {
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        let nodes = e.mem.alloc(128);
        let array = endpoint_array(e, &[0, 0x10010, 0x20030, 0, 0]);
        let added = endpoint_array(e, &[0x70020, 0x70041]);
        vec![array, nodes, 5, e.mem.u32(added), 2]
    }
    fn compact_args(e: &mut Engine) -> Vec<u32> {
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        e.register(0x00c8_5750, |_, _| Ret::default());
        let nodes = e.mem.alloc(128);
        let array = endpoint_array(e, &[0, 0x10010, 0x20030, 0x10031, 0x20041]);
        let map = endpoint_array(e, &[0, u32::MAX, 1]);
        vec![array, nodes, map]
    }
    fn sweep_counts(e: &mut Engine) -> Vec<u32> {
        let sweep = e.mem.alloc(0x100);
        e.mem.set_u32(sweep + 0xa4, 13);
        e.mem.set_u32(sweep + 0xd0, 3);
        vec![sweep]
    }
    fn overlap_args(e: &mut Engine) -> Vec<u32> {
        let sweep = e.mem.alloc(0x100);
        let nodes = e.mem.alloc(32);
        let indices = e.mem.alloc(8);
        e.mem.set_u32(sweep + 0xa0, nodes);
        e.mem.set_u32(indices, 0);
        e.mem.set_u32(indices + 4, 1);
        for offset in [0, 16] {
            e.mem.set_u32(nodes + offset, 0x0001_0001);
            e.mem.set_u32(nodes + offset + 4, 0x0005_0005);
            e.mem.set_u16(nodes + offset + 8, 2);
            e.mem.set_u16(nodes + offset + 10, 6);
        }
        vec![sweep, indices, indices + 4]
    }
    #[test]
    fn boxes_overlap() {
        Diff::new(entry!(
            0x00d1_1470,
            spatial_ops::hkp3axissweep::boxes_overlap(Ptr<Hkp3AxisSweep>, u32, u32) -> bool
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| overlap_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn object_count() {
        Diff::new(entry!(
            0x00d1_1620,
            spatial_ops::hkp3axissweep::object_count(Ptr<Hkp3AxisSweep>) -> i32
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| sweep_counts(e))
        .run()
        .assert_same();
    }
    #[test]
    fn cache_bytes() {
        Diff::new(entry!(
            0x00d1_1630,
            spatial_ops::hkp3axissweep::cache_bytes(Ptr<Hkp3AxisSweep>) -> i32
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| sweep_counts(e))
        .run()
        .assert_same();
    }
    #[test]
    fn merge_x() {
        Diff::new(entry!(
            0x00d1_9d90,
            spatial_ops::hkp3axissweep::merge_x(u32, u32, i32, u32, i32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| merge_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn merge_y() {
        Diff::new(entry!(
            0x00d1_9e40,
            spatial_ops::hkp3axissweep::merge_y(u32, u32, i32, u32, i32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| merge_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn merge_z() {
        Diff::new(entry!(
            0x00d1_9ef0,
            spatial_ops::hkp3axissweep::merge_z(u32, u32, i32, u32, i32)
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| merge_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn compact_x() {
        Diff::new(entry!(
            0x00d1_a040,
            spatial_ops::hkp3axissweep::compact_x(u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .setup(|e, _| compact_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn compact_y() {
        Diff::new(entry!(
            0x00d1_a0e0,
            spatial_ops::hkp3axissweep::compact_y(u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .setup(|e, _| compact_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn compact_z() {
        Diff::new(entry!(
            0x00d1_a180,
            spatial_ops::hkp3axissweep::compact_z(u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .setup(|e, _| compact_args(e))
        .run()
        .assert_same();
    }
    #[test]
    fn set_bits_based_on_x_interval() {
        Diff::new(entry!(
            0x00d1_12c0,
            spatial_ops::hkp3axissweep::set_bits_based_on_x_interval(
                Ptr<Hkp3AxisSweep>,
                i32,
                i32,
                Ptr<HkpBpNode>,
                u16,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let count = e.get(this, Hkp3AxisSweep::node_count);

            let bits = e.mem.alloc(64);
            e.mem.set_u32(bits, 0xffff_ffff);

            let a = Ptr::<()>::new(node_at(e, this, 4));
            args![this, count, 0x1000, a, 4, bits].to_vec()
        })
        .run()
        .assert_same();
    }

    fn prepared_sweep(e: &mut Engine) -> Ptr<Hkp3AxisSweep> {
        put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
        put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
        put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
        put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
        put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
        put_f32s(e, ONES, &[1.0; 4]);
        put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
        put_f32s(e, ZERO_FLOAT, &[0.0]);
        put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
        put_f32s(e, TEN_FLOAT, &[10.0]);
        put_f32s(e, ELEVEN_FLOAT, &[11.0]);
        put_f32s(e, UNIT_FLOAT, &[1.0]);
        put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
        put_f32s(e, TWO_FLOAT, &[2.0]);
        put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
        put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
        e.map(HALF_DOUBLE, 8);
        e.mem.set_f64(HALF_DOUBLE, 0.5);
        e.map(ELEVEN_DOUBLE, 8);
        e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
        e.map(TINY_DOUBLE, 8);
        e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
        let slots: [u32; 30] = [
            0x00d1_a2d0,
            0x00c9_0350,
            0x00d1_19e0,
            0x00d1_0ac0,
            0x00d1_14e0,
            0x00d1_42b0,
            0x00d1_8400,
            0x00d1_4600,
            0x00d1_93e0,
            0x00d1_1620,
            0x00d1_2040,
            0x00d1_2b80,
            0x00d1_5fc0,
            0x00d1_0ff0,
            0x00d1_1fa0,
            0x00d1_19c0,
            0x00d1_0e10,
            0x00d1_4ef0,
            0x00d1_4100,
            0x00d1_1470,
            0x00d1_75f0,
            0x00d1_0f00,
            0x00d1_a2a0,
            0x00d1_6300,
            0x00d1_1630,
            0x00d1_5f10,
            0x00d1_59a0,
            0x00d1_6c50,
            0x00d1_1020,
            0x00d1_54a0,
        ];
        e.put_vtable(VTABLE, &slots);

        e.map(ROUTER, 0x20);
        e.map(BUMP_REGION, 0x2_0000);
        e.mem.set_u32(ROUTER, BUMP_REGION);
        e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
        e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
        e.put_vtable(
            ALLOCATOR_VTABLES,
            &[
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_HEAP_NOOP,
                FAKE_STACK_ALLOC,
                FAKE_STACK_FREE,
            ],
        );

        e.map(STACK_ALLOCATOR, 8);
        e.map(HEAP_ALLOCATOR, 8);
        e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
        e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
        e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
        e.register(MEMORY_ROUTER, fake_router);
        e.register(ARRAY_GROW, fake_grow);
        e.register(ARRAY_RESERVE, fake_reserve);
        e.register(EASY_ALLOC, fake_easy_alloc);
        e.register(EASY_FREE, noop);
        e.register(BASE_CONSTRUCTOR, noop);
        e.register(BASE_DESTRUCTOR, noop);
        e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
        e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
        e.register(RADIX_SORT_16, fake_radix_sort);
        e.register(FLOAT_TO_INT64, fake_float_to_int64);
        e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
        e.register(FAKE_STACK_FREE, noop);
        e.register(FAKE_HEAP_NOOP, noop);
        e.register(FAKE_COLLECT, fake_collect);
        e.register(FAKE_STATISTICS, noop);

        let this = e.new_object::<Hkp3AxisSweep>();
        let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
        let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
        e.call(0x00d1_3bd0, &args![this, min, max, 4])
            .ptr::<Hkp3AxisSweep>();
        let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
        let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
        let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
        e.call(0x00d1_1020, &args![this, low, high, scale]);

        this
    }
    #[test]
    fn inserting_integer_bounds() {
        Diff::new(entry!(
            0x00d1_42b0,
            spatial_ops::hkp3axissweep::add_integer_box(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .setup(|e, _| {
            let this = prepared_sweep(e);
            let pairs = empty_array(e);
            let handle = e.mem.alloc(8);
            let bounds = int_box(e, [(12, 29), (18, 41), (26, 51)]);
            args![this, handle, bounds, pairs].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00d1_1da0, 0x00d1_0b30, 0x00d1_12c0])
        .run()
        .assert_same();
    }
    #[test]
    fn add_object() {
        Diff::new(entry!(
            0x00d1_14e0,
            spatial_ops::hkp3axissweep::add_object(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = prepared_sweep(e);
            let me = this.addr();
            store_vec4(e, me + OFFSET_LOW_32, [100.0, 100.0, 100.0, 0.0]);
            store_vec4(e, me + OFFSET_HIGH_32, [100.0, 100.0, 100.0, 0.0]);
            store_vec4(e, me + SCALE_32, [1.5, 1.5, 1.5, 1.5]);
            e.register(0x00d1_42b0, |e, a| {
                e.map(0x0030_5000, 0x40);
                let bytes = e.mem.bytes(a[2], 32);
                e.mem.write(0x0030_5000, &bytes);
                Ret::default()
            });
            let aabb = e.mem.alloc(32);
            store_vec4(e, aabb, [1.0, 0.0, -200.0, 0.0]);
            store_vec4(e, aabb + 0x10, [1.0e30, 1.0, 0.5, 0.0]);

            args![this, 0xaaa0, aabb, 0xbbb0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb_from_node() {
        Diff::new(entry!(
            0x00d1_1650,
            spatial_ops::hkp3axissweep::get_aabb_from_node(Ptr<Hkp3AxisSweep>, Ptr<HkpBpNode>, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let out = e.mem.alloc(32);
            let node = Ptr::<()>::new(node_at(e, this, 4));
            args![this, node, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb() {
        Diff::new(entry!(
            0x00d1_19c0,
            spatial_ops::hkp3axissweep::get_aabb(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00d1_1650])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let index = e.mem.alloc(4);
            e.mem.set_u32(index, 5);
            let out = e.mem.alloc(32);
            args![this, index, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00d1_19e0,
            spatial_ops::hkp3axissweep::calc_content_statistics(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00d0_6f80, 0x00d0_6fb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, COLLECTOR_VTABLE + 0x100);
            e.put_vtable(COLLECTOR_VTABLE + 0x100, &[0, 0, 0, 0, 0, FAKE_STATISTICS]);
            let _nodes = e.get(this, Hkp3AxisSweep::nodes);
            let _capacity = e.get(this, Hkp3AxisSweep::node_capacity);

            args![this, collector, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_all_aabbs() {
        Diff::new(entry!(
            0x00d1_1fa0,
            spatial_ops::hkp3axissweep::get_all_aabbs(Ptr<Hkp3AxisSweep>, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d1_1650])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let out = empty_array(e);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_aabbs() {
        Diff::new(entry!(
            0x00d1_2040,
            spatial_ops::hkp3axissweep::update_aabbs(Ptr<Hkp3AxisSweep>, u32, u32, i32, u32, u32)
        ))
        .goes_by_address(&[0x00d1_1bc0, 0x00d1_1c10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let first_handle = handles[0];
            let handles = e.mem.alloc(4);
            e.mem.set_u32(handles, first_handle);
            let boxes = e.mem.alloc(32);
            store_vec4(e, boxes, [4096.0, 28672.0, 4096.0, 0.0]);
            store_vec4(e, boxes + 0x10, [8192.0, 29696.0, 8192.0, 0.0]);
            let entered = empty_array(e);
            let exited = empty_array(e);
            args![this, handles, boxes, 1, entered, exited].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_aabbs_uint32() {
        Diff::new(entry!(
            0x00d1_2b80,
            spatial_ops::hkp3axissweep::update_aabbs_uint32(
                Ptr<Hkp3AxisSweep>,
                u32,
                u32,
                i32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00d1_1bc0, 0x00d1_1c10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let first_handle = handles[0];
            let handles = e.mem.alloc(4);
            e.mem.set_u32(handles, first_handle);
            let boxes = int_box(e, [(0x1000, 0x2001), (0x7000, 0x7401), (0x1000, 0x2001)]);
            let entered = empty_array(e);
            let exited = empty_array(e);
            args![this, handles, boxes, 1, entered, exited].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collide_1_axis() {
        Diff::new(entry!(
            0x00d1_3620,
            spatial_ops::hkp3axissweep::collide_1_axis(
                Ptr<Hkp3AxisSweep>,
                u32,
                i32,
                u32,
                i32,
                i32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let markers = e.mem.alloc(0x40);
            e.mem.set_u32(this.addr() + 0xd8, markers);
            let (h1, h2, h3) = (handle_of(e, 4), handle_of(e, 5), handle_of(e, 6));
            let a = records(e, &[(10, 30, h1)]);
            let b = records(e, &[(20, 40, h2), (50, 60, h3)]);
            let pairs = empty_array(e);
            args![this, a, 1, b, 2, 0, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache_internal() {
        Diff::new(entry!(
            0x00d1_3950,
            spatial_ops::hkp3axissweep::calc_aabb_cache_internal(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00d1_9fa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let list = e.mem.alloc(8);
            e.mem.set_u32(list, node_at(e, this, 4));
            e.mem.set_u32(list + 4, node_at(e, this, 5));
            let nodes = e.mem.alloc(12);
            e.mem.set_u32(nodes, list);
            e.mem.set_u32(nodes + 4, 2);
            e.mem.set_u32(nodes + 8, 2);
            let cache = cache_block(e, this);
            args![this, nodes, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn re_query_single_object() {
        Diff::new(entry!(
            0x00d1_4100,
            spatial_ops::hkp3axissweep::re_query_single_object(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_12c0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let pairs = empty_array(e);
            args![this, handles[0], pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_object() {
        Diff::new(entry!(
            0x00d1_4600,
            spatial_ops::hkp3axissweep::remove_object(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d1_12c0,
            0x00c9_0940,
            0x00d1_1960,
            0x00d1_0d10,
            0x00d1_1790,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let pairs = empty_array(e);
            args![this, handles[1], pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_single_aabb() {
        Diff::new(entry!(
            0x00d1_4ef0,
            spatial_ops::hkp3axissweep::query_single_aabb(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_0ea0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let pairs = empty_array(e);
            let query = float_box(e, [6400.0; 3], [6656.0; 3]);
            args![this, query, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_single_aabb_with_collector() {
        Diff::new(entry!(
            0x00d1_54a0,
            spatial_ops::hkp3axissweep::query_single_aabb_with_collector(
                Ptr<Hkp3AxisSweep>,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_0ea0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let collector = e.mem.alloc(16);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            let query = float_box(e, [6400.0; 3], [6656.0; 3]);

            args![this, query, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache() {
        Diff::new(entry!(
            0x00d1_59a0,
            spatial_ops::hkp3axissweep::calc_aabb_cache(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d1_0ea0, 0x00d1_3950])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let query = float_box(e, [6400.0; 3], [6656.0; 3]);
            let cache = cache_block(e, this);
            args![this, query, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache_ov2() {
        Diff::new(entry!(
            0x00d1_5f10,
            spatial_ops::hkp3axissweep::calc_aabb_cache_ov2(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_3950])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(first + 0x14, 4);
            e.mem.set_u32(second + 0x14, 5);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, first);
            e.mem.set_u32(data + 4, second);
            let objects = e.mem.alloc(12);
            e.mem.set_u32(objects, data);
            e.mem.set_u32(objects + 4, 2);
            e.mem.set_u32(objects + 8, 2);
            let cache = cache_block(e, this);
            args![this, objects, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn defragment() {
        Diff::new(entry!(
            0x00d1_5fc0,
            spatial_ops::hkp3axissweep::defragment(Ptr<Hkp3AxisSweep>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_a220, 0x00d1_1790])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray() {
        Diff::new(entry!(
            0x00d1_6300,
            spatial_ops::hkp3axissweep::cast_ray(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let collector = collector_with(e, 0.25);
            let end = vec_at(e, [30000.0, 7000.0, 7000.0, 0.0]);
            let input = e.mem.alloc(0x20);
            store_vec4(e, input, [4500.0, 7000.0, 7000.0, 0.0]);
            e.mem.set_u32(input + 0x10, 1);
            e.mem.set_u32(input + 0x14, end);
            e.mem.set_u32(input + 0x18, 16);

            args![this, input, collector, 16].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_aabb() {
        Diff::new(entry!(
            0x00d1_6c50,
            spatial_ops::hkp3axissweep::cast_aabb(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_9d10])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let collector = collector_with(e, 0.25);
            let input = e.mem.alloc(0x40);
            store_vec4(e, input, [4500.0, 7000.0, 7000.0, 0.0]);
            store_vec4(e, input + 0x10, [30000.0, 7000.0, 7000.0, 0.0]);
            store_vec4(e, input + 0x20, [100.0, 100.0, 100.0, 0.0]);

            args![this, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shift_all_objects() {
        Diff::new(entry!(
            0x00d1_75f0,
            spatial_ops::hkp3axissweep::shift_all_objects(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            identity_quantisation(e, this);
            let shift = vec_at(e, [8.0, -6.0, 0.0, 0.0]);
            let applied = e.mem.alloc(16);
            let pairs = empty_array(e);
            args![this, shift, applied, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_3_axis_sweep_destructor() {
        Diff::new(entry!(
            0x00d1_82e0,
            spatial_ops::hkp3axissweep::hkp_3_axis_sweep_destructor(Ptr<Hkp3AxisSweep>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_56c0, 0x00d9_70c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let me = this.addr();
            let _markers = e.get(this, Hkp3AxisSweep::markers);
            e.mem.set_u32(me, 0);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_object_batch() {
        Diff::new(entry!(
            0x00d1_8400,
            spatial_ops::hkp3axissweep::add_object_batch(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00d1_0ea0,
            0x00d1_9fa0,
            0x00d1_1e80,
            0x00d9_fcf0,
            0x00d1_38a0,
            0x00d1_3620,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            identity_quantisation(e, this);
            let handles_data = e.mem.alloc(8);
            let first = e.mem.alloc(4);
            let second = e.mem.alloc(4);
            e.mem.set_u32(handles_data, first);
            e.mem.set_u32(handles_data + 4, second);
            let handles = e.mem.alloc(12);
            e.mem.set_u32(handles, handles_data);
            e.mem.set_u32(handles + 4, 2);
            e.mem.set_u32(handles + 8, 2);
            let boxes_data = e.mem.alloc(64);
            store_vec4(e, boxes_data, [4096.0; 4]);
            store_vec4(e, boxes_data + 0x10, [8192.0; 4]);
            store_vec4(e, boxes_data + 0x20, [6144.0; 4]);
            store_vec4(e, boxes_data + 0x30, [18432.0, 12288.0, 12288.0, 12288.0]);
            let boxes = e.mem.alloc(12);
            e.mem.set_u32(boxes, boxes_data);
            e.mem.set_u32(boxes + 4, 2);
            e.mem.set_u32(boxes + 8, 2);
            let pairs = empty_array(e);
            args![this, handles, boxes, pairs].to_vec()
        })
        .goes_by_address(&[0x00d1_9d90, 0x00d1_9e40, 0x00d1_9ef0])
        .run()
        .assert_same();
    }

    #[test]
    fn remove_object_batch() {
        Diff::new(entry!(
            0x00d1_93e0,
            spatial_ops::hkp3axissweep::remove_object_batch(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d9_fcf0,
            0x00c9_08c0,
            0x00d1_38a0,
            0x00d1_3620,
            0x00d1_1790,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let data = e.mem.alloc(8);
            e.mem.set_u32(data, handles[1]);
            e.mem.set_u32(data + 4, handles[3]);
            let objects = e.mem.alloc(12);
            e.mem.set_u32(objects, data);
            e.mem.set_u32(objects + 4, 2);
            e.mem.set_u32(objects + 8, 2);
            let pairs = empty_array(e);
            args![this, objects, pairs].to_vec()
        })
        .goes_by_address(&[0x00d1_a040, 0x00d1_a0e0, 0x00d1_a180])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_3_axis_sweep_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00d1_a2d0,
            spatial_ops::hkp3axissweep::hkp_3_axis_sweep_scalar_deleting_destructor(
                Ptr<Hkp3AxisSweep>,
                u32,
            )
                -> Ptr<
                Hkp3AxisSweep,
            >
        ))
        .goes_by_address(&[0x00d1_82e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
            put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
            put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
            put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
            put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
            put_f32s(e, ONES, &[1.0; 4]);
            put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
            put_f32s(e, ZERO_FLOAT, &[0.0]);
            put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
            put_f32s(e, TEN_FLOAT, &[10.0]);
            put_f32s(e, ELEVEN_FLOAT, &[11.0]);
            put_f32s(e, UNIT_FLOAT, &[1.0]);
            put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
            put_f32s(e, TWO_FLOAT, &[2.0]);
            put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
            put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
            e.map(HALF_DOUBLE, 8);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.map(ELEVEN_DOUBLE, 8);
            e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
            e.map(TINY_DOUBLE, 8);
            e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
            let slots: [u32; 30] = [
                0x00d1_a2d0,
                0x00c9_0350,
                0x00d1_19e0,
                0x00d1_0ac0,
                0x00d1_14e0,
                0x00d1_42b0,
                0x00d1_8400,
                0x00d1_4600,
                0x00d1_93e0,
                0x00d1_1620,
                0x00d1_2040,
                0x00d1_2b80,
                0x00d1_5fc0,
                0x00d1_0ff0,
                0x00d1_1fa0,
                0x00d1_19c0,
                0x00d1_0e10,
                0x00d1_4ef0,
                0x00d1_4100,
                0x00d1_1470,
                0x00d1_75f0,
                0x00d1_0f00,
                0x00d1_a2a0,
                0x00d1_6300,
                0x00d1_1630,
                0x00d1_5f10,
                0x00d1_59a0,
                0x00d1_6c50,
                0x00d1_1020,
                0x00d1_54a0,
            ];
            e.put_vtable(VTABLE, &slots);

            e.map(ROUTER, 0x20);
            e.map(BUMP_REGION, 0x2_0000);
            e.mem.set_u32(ROUTER, BUMP_REGION);
            e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
            e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
            e.put_vtable(
                ALLOCATOR_VTABLES,
                &[
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_HEAP_NOOP,
                    FAKE_STACK_ALLOC,
                    FAKE_STACK_FREE,
                ],
            );

            e.map(STACK_ALLOCATOR, 8);
            e.map(HEAP_ALLOCATOR, 8);
            e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
            e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
            e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
            e.register(MEMORY_ROUTER, fake_router);
            e.register(ARRAY_GROW, fake_grow);
            e.register(ARRAY_RESERVE, fake_reserve);
            e.register(EASY_ALLOC, fake_easy_alloc);
            e.register(EASY_FREE, noop);
            e.register(BASE_CONSTRUCTOR, noop);
            e.register(BASE_DESTRUCTOR, noop);
            e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
            e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
            e.register(RADIX_SORT_16, fake_radix_sort);
            e.register(FLOAT_TO_INT64, fake_float_to_int64);
            e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
            e.register(FAKE_STACK_FREE, noop);
            e.register(FAKE_HEAP_NOOP, noop);
            e.register(FAKE_COLLECT, fake_collect);
            e.register(FAKE_STATISTICS, noop);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
            let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            e.call(0x00d1_3bd0, &args![this, min, max, 4])
                .ptr::<Hkp3AxisSweep>();
            let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
            let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
            e.call(0x00d1_1020, &args![this, low, high, scale]);

            let pairs = empty_array(e);
            let mut handles = [0; 4];
            for (i, b) in BOXES.iter().enumerate() {
                handles[i] = add_box(e, this, *b, pairs);
            }

            let me = this.addr();
            e.mem.set_u16(me + 4, 0xe0);

            args![this, 0].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod hkthreadmemory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{spatial_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    const VTABLE: u32 = 0x010c_acd0;
    fn fixture(e: &mut Engine) -> (u32, u32, Calls) {
        e.map(BLOCKS, 0x1_0000);
        e.put_vtable(VTABLE, &[0, 0x00d2_c5a0, 0x00d2_c600]);
        let this = e.mem.alloc(THREAD_MEMORY_SIZE);
        let allocator = e.mem.alloc(8);
        let slots: Vec<u32> = (0..12).map(|slot| double_at(4 * slot)).collect();
        e.put_vtable(ALLOCATOR_TABLE, &slots);
        e.mem.set_u32(allocator, ALLOCATOR_TABLE);
        e.mem.set_u32(this, VTABLE);
        e.mem.set_u32(this + 4, allocator);
        e.call(0x00d2_c100, &args![this]);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for slot in [4u32, 8, 0x18, 0x1c, 0x24, 0x28, 0x2c] {
            let calls = calls.clone();
            e.register_double(double_at(slot), move |e, words| {
                let mut recorded = words.to_vec();
                match slot {
                    0x18 => {
                        for index in 0..words[2].min(8) {
                            e.mem
                                .set_u32(words[1] + 4 * index, BLOCKS + 0x8000 + 0x100 * index);
                        }
                    }
                    0x1c => {
                        for index in 0..words[2].min(8) {
                            recorded.push(e.mem.u32(words[1] + 4 * index));
                        }
                    }
                    _ => {}
                }
                calls.borrow_mut().push((double_at(slot), recorded));
                let eax = match slot {
                    4 => NEW_BLOCK,
                    0x24 => 1,
                    0x2c => 0x77,
                    _ => 0,
                };
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        (this, allocator, calls)
    }
    const ALLOCATOR_TABLE: u32 = 0x0060_0000;
    const BLOCKS: u32 = 0x0090_0000;
    type Calls = crate::Observations<(u32, Vec<u32>)>;
    const NEW_BLOCK: u32 = 0xa110;
    const THREAD_MEMORY_SIZE: u32 = 0x138;
    fn double_at(slot: u32) -> u32 {
        DOUBLES + slot
    }
    const DOUBLES: u32 = 0x0060_1000;
    fn put_list(e: &mut Engine, this: u32, class: u32, count: u32) {
        for n in 0..count {
            let next = if n + 1 < count {
                BLOCKS + 0x10 * (n + 1)
            } else {
                0
            };
            e.mem.set_u32(BLOCKS + 0x10 * n, next);
        }
        e.mem
            .set_u32(this + 0xc + 8 * class, if count > 0 { BLOCKS } else { 0 });
        e.mem.set_u32(this + 0x10 + 8 * class, count);
    }
    #[test]
    fn hk_thread_memory_buf_alloc() {
        Diff::new(entry!(0x00d2_c000, spatial_ops::hkthreadmemory::hk_thread_memory_buf_alloc(Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _allocator, _calls) = fixture(e);
        let wanted = e.mem.alloc(4);
        e.mem.set_u32(wanted, 0x30);
args![this, wanted].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_thread_memory_buf_free() {
        Diff::new(entry!(
            0x00d2_c020,
            spatial_ops::hkthreadmemory::hk_thread_memory_buf_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            args![this, 0x1234u32, 0x4000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_alloc_batch() {
        Diff::new(entry!(
            0x00d2_c030,
            spatial_ops::hkthreadmemory::hk_thread_memory_block_alloc_batch(Ptr, Ptr, i32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            let out = e.mem.alloc(16);
            args![this, out, 3i32, 0x20i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_free_batch() {
        Diff::new(entry!(
            0x00d2_c090,
            spatial_ops::hkthreadmemory::hk_thread_memory_block_free_batch(Ptr, Ptr, i32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            let blocks = e.mem.alloc(8);
            e.mem.set_u32(blocks, BLOCKS + 0x40);
            e.mem.set_u32(blocks + 4, BLOCKS + 0x50);
            args![this, blocks, 2i32, 0x20i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_get_memory_statistics() {
        Diff::new(entry!(
            0x00d2_c0f0,
            spatial_ops::hkthreadmemory::hk_thread_memory_get_memory_statistics(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            args![this, 0x5555u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_get_cached_size_unchecked() {
        Diff::new(entry!(0x00d2_c350, spatial_ops::hkthreadmemory::hk_thread_memory_get_cached_size_unchecked(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _, _) = fixture(e);

        for class in 0..=16u32 {
            let count = 3 * class + 1;
            e.mem.set_u32(this + 0x10 + 8 * class, count);
        }
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head() {
        Diff::new(entry!(0x00d2_c520, spatial_ops::hkthreadmemory::the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head(Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _, _calls) = fixture(e);
        put_list(e, this, 2, 6);
args![this, 2i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_thread_memory_can_alloc_total() {
        Diff::new(entry!(0x00d2_c670, spatial_ops::hkthreadmemory::hk_thread_memory_can_alloc_total(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _allocator, _calls) = fixture(e);
args![this, 0x999u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_thread_memory_get_allocated_size() {
        Diff::new(entry!(0x00d2_c680, spatial_ops::hkthreadmemory::hk_thread_memory_get_allocated_size(Ptr, u32, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _allocator, _calls) = fixture(e);


args![this, 0x4321u32, 0x25i32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_thread_memory_buf_realloc() {
        Diff::new(entry!(0x00d2_c6d0, spatial_ops::hkthreadmemory::hk_thread_memory_buf_realloc(Ptr, u32, i32, Ptr) -> u32)).goes_by_address(&[0x00d2_caa0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _allocator, _calls) = fixture(e);
        let copies = Rc::new(RefCell::new(Vec::new()));
        let log = copies.clone();
        e.register_double(0x00d2_caa0, move |_, words| {
            log.borrow_mut().push(words.to_vec());
            Ret::default()
        });
        let wanted = e.mem.alloc(4);
        e.mem.set_u32(wanted, 0x40);
args![this, 0x7000u32, 0x20i32, wanted].to_vec()
}).run().assert_same();
    }
}

mod hkpbuildjacobianfromatoms {
    const ZERO_F32: u32 = 0x0101_1d78;
    const THREE_F32: u32 = 0x0101_7718;
    const HALF_F32: u32 = 0x0101_6248;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{spatial_ops, HAVOK};
    const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;
    const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;
    const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;
    const AXIS_TABLE: u32 = 0x0126_8370;
    const EPSILON: u32 = 0x010c_9300;
    const HALF: u32 = 0x0101_1588;
    const LIMIT_SCALE: u32 = 0x0103_c7c8;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;
    const PI: u32 = 0x0101_ff40;
    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;
    const SMALL_FLOAT: u32 = 0x0104_da4c;
    const TINY: u32 = 0x010d_33d0;
    const TWO_PI: u32 = 0x0101_ff48;
    fn cell(e: &mut Engine, value: u32) -> u32 {
        let address = e.mem.alloc(8);
        e.mem.set_u32(address, value);
        address
    }
    fn info(e: &mut Engine) -> u32 {
        let first = body(e, [1.0; 3], [0.0; 4]);
        let second = body(e, [2.0; 3], [0.0; 4]);
        let info = e.mem.alloc(0x80);
        e.mem.set_f32(info + 4, 0.5);
        e.mem.set_f32(info + 8, 1.5);
        e.mem.set_f32(info + 0x20, 2.0);
        e.mem.set_f32(info + 0x24, 5.0);
        e.mem.set_u32(info + 0x30, first);
        e.mem.set_u32(info + 0x34, second);
        info
    }
    fn spring_points() -> [Vec4; 4] {
        [
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [3.0, 1.0, 0.0, 0.0],
            [0.0, -4.0, 0.0, 0.0],
        ]
    }
    fn body(e: &mut Engine, inverse: [f32; 3], position: Vec4) -> u32 {
        let body = e.mem.alloc(0x80);
        store_vec(e, body + 0x30, [inverse[0], inverse[1], inverse[2], 0.5]);
        store_vec(e, body + 0x40, position);
        for axis in 0..3u32 {
            let mut row = [0.0f32; 4];
            row[axis as usize] = 1.0;
            store_vec(e, body + 0x50 + 0x10 * axis, row);
        }
        body
    }
    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const MAX_FLOAT: u32 = 0x0104_e138;
    #[test]
    fn the_length_record_of_three_blocks_matches_the_one_block_form() {
        Diff::new(entry!(0x00d6_e6b0, spatial_ops::hkpbuildjacobianfromatoms::the_length_record_of_three_blocks_matches_the_one_block_form(Ptr, Ptr, Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(SMALL_FLOAT, f32::EPSILON);
        e.set_global(ZERO_F32, 0.0f32);
        e.set_global(THREE_F32, 3.0f32);
        e.set_global(HALF_F32, 0.5f32);
        e.set_global(PI, f64::from_bits(0x4009_21fb_6000_0000));
        e.set_global(TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HALF, 0.5f64);
        e.set_global(TINY, 1e-16f64);
        e.set_global(LIMIT_SCALE, 0.25f64);
        e.set_global(MINUS_ONE_FLOAT, -1.0f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
        }
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for (index, offset) in [0x10u8, 0x20, 0x00, 0x10].into_iter().enumerate() {
            e.mem.set_u8(NEXT_AXIS_TABLE + index as u32, offset);
        }

        e.mem.set_f32(ANGLE_OFFSET_TABLE + 4, 0.5);
        e.mem.set_f32(AXIS_SIGN_TABLE - 4, -1.0);
        e.mem.set_f32(ANGLE_SCALE_TABLE + 4, 2.0);

        let points = spring_points();
        let info = info(e);
        let block = e.mem.alloc(0x50);
        for (index, point) in points.into_iter().enumerate() {
            store_vec(e, block + 0x10 * index as u32, point);
        }
        e.mem.set_f32(block + 0x40, 1.0);
        e.mem.set_f32(block + 0x44, 2.0);
        let record = e.mem.alloc(0x80);
        let cursor = cell(e, record);
        e.call(0x00d6_e300, &args![block, info, cursor]);
        let _expected: Vec<u32> = (0..0x10).map(|n| e.mem.u32(record + 4 * n)).collect();
        let first = e.mem.alloc(0x40);
        store_vec(e, first + 0x10, points[2]);
        store_vec(e, first + 0x20, points[3]);
        e.mem.set_f32(first + 0x30, 1.0);
        e.mem.set_f32(first + 0x34, 2.0);
        let second = e.mem.alloc(0x40);
        store_vec(e, second + 0x30, points[0]);
        let third = e.mem.alloc(0x40);
        store_vec(e, third + 0x30, points[1]);
        let other = e.mem.alloc(0x80);
        let other_cursor = cell(e, other);
args![Ptr::<()>::new(first),
            Ptr::<()>::new(second),
            Ptr::<()>::new(info),
            Ptr::<()>::new(third),
            Ptr::<()>::new(other_cursor)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn both_header_records_hold_the_ids_the_value_and_the_flag() {
        Diff::new(entry!(0x00d6_ea30, spatial_ops::hkpbuildjacobianfromatoms::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8))).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(EPSILON, f64::from(f32::EPSILON));
        e.set_global(MAX_FLOAT, f64::from(f32::MAX));
        for axis in 0..3u32 {
            let mut vector = [0.0f32; 4];
            vector[axis as usize] = 1.0;
            store_vec(e, AXIS_TABLE + 0x10 * axis, vector);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }

        let info = e.mem.alloc(0x80);
        e.mem.set_u32(info + 0x60, 0xaa);
        e.mem.set_u32(info + 0x6c, 0x1111_2222);
        e.mem.set_u32(info + 0x70, 0x3333_4444);
            let record = e.mem.alloc(0x20);
            e.mem.set_f32(record, 2.0);
            let cursor = cell(e, record);
args![Ptr::<()>::new(info), Ptr::<()>::new(cursor), 1.5f32, 7u8].to_vec()
}).run().assert_same();
    }
}

mod support_114_vector_copy {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::spatial_ops::support_114_vector_copy as vectors;
    use engine_typed::havok::{spatial_ops, HAVOK};
    pub(crate) fn vector(e: &mut Engine, lanes: [f32; 4]) -> Ptr {
        let p = e.mem.alloc(16);
        for (k, v) in lanes.iter().enumerate() {
            e.mem.set_f32(p + 4 * k as u32, *v);
        }
        Ptr::new(p)
    }

    pub(crate) fn crt(e: &mut Engine) {
        e.register(0x00ec_9e10, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).ceil(),
            ..Ret::default()
        });
        e.register(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
    }
    pub(crate) fn float_record(e: &mut Engine, values: &[f32]) -> Ptr {
        let words: Vec<u32> = values.iter().map(|v| v.to_bits()).collect();
        record(e, &words)
    }
    pub(crate) fn record(e: &mut Engine, words: &[u32]) -> Ptr {
        let data = e.mem.alloc(4 * words.len() as u32 + 16);
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *w);
        }
        let rec = e.mem.alloc(0x40);
        e.mem.set_u32(rec, data);
        e.mem.set_u32(rec + 4, words.len() as u32);
        e.mem.set_u32(rec + 8, words.len() as u32);
        Ptr::new(rec)
    }
    #[test]
    fn add_components() {
        Diff::new(entry!(0x00e5_31a0, vectors::add_components(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = vector(e, [1.5, -2.0, 0.0, 8.0]);
                let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn subtract_components() {
        Diff::new(entry!(0x00e5_31d0, vectors::subtract_components(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = vector(e, [1.5, -2.0, 0.0, 8.0]);
                let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn scale_components() {
        Diff::new(entry!(0x00e5_3200, vectors::scale_components(Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .float_sweep(32)
            .setup(|e, _| {
                let a = vector(e, [1.5, -2.0, 0.0, 8.0]);
                args![a, -2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn divide_components() {
        Diff::new(entry!(0x00e5_3230, vectors::divide_components(Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .float_sweep(32)
            .setup(|e, _| {
                let a = vector(e, [1.5, -2.0, 0.0, 8.0]);
                args![a, -2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn dot_product() {
        Diff::new(entry!(0x00e5_35a0, vectors::dot_product(Ptr, Ptr) -> f32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = vector(e, [1.5, -2.0, 0.0, 8.0]);
                let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn angle_cosine() {
        Diff::new(entry!(0x00e5_4b50,vectors::angle_cosine(Ptr,Ptr)->f32))
            .family(&HAVOK)
            .setup(|e, _| {
                crt(e);
                let first = vector(e, [1.0, 0.0, 0.0, 0.0]);
                let second = vector(e, [1.0, 1.0, 0.0, 0.0]);
                args![first, second].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn vector_copy() {
        Diff::new(
            entry!(0x00e5_3180, spatial_ops::support_114_vector_copy::vector_copy(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
            let b = vector(e, [0.0; 4]);
            args![b, a].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_sum_into_a_result() {
        Diff::new(entry!(0x00e5_3260, spatial_ops::support_114_vector_copy::vector_sum_into_a_result(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let b = vector(e, [4.0, 3.0, 2.0, 1.0]);
        let r = vector(e, [0.0; 4]);
args![a, r, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vector_difference_into_a_result() {
        Diff::new(entry!(0x00e5_32b0, spatial_ops::support_114_vector_copy::vector_difference_into_a_result(Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [5.0, 5.0, 5.0, 5.0]);
        let b = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let r = vector(e, [0.0; 4]);
args![a, r, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vector_times_scalar_into_a_result() {
        Diff::new(entry!(0x00e5_3300, spatial_ops::support_114_vector_copy::vector_times_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let r = vector(e, [0.0; 4]);
args![a, r, 3.0f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vector_over_scalar_into_a_result() {
        Diff::new(entry!(0x00e5_3350, spatial_ops::support_114_vector_copy::vector_over_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let r = vector(e, [0.0; 4]);
args![a, r, 4.0f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn scalar_times_vector() {
        Diff::new(entry!(0x00e5_33a0, spatial_ops::support_114_vector_copy::scalar_times_vector(Ptr, f32, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
        let r = vector(e, [0.0; 4]);
args![r, 2.0f32, a].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vector_ceiling_calls_the_crt_from_the_last_component() {
        Diff::new(entry!(0x00e5_34c0, spatial_ops::support_114_vector_copy::vector_ceiling_calls_the_crt_from_the_last_component(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        crt(e);

        let a = vector(e, [0.2, -0.5, 1.0, 2.1]);
        let d = vector(e, [0.0; 4]);
args![a, d].to_vec()
}).run().assert_same();
    }

    #[test]
    fn component_value() {
        Diff::new(entry!(0x00e5_3580, spatial_ops::support_114_vector_copy::component_value(Ptr, i32) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [1.0, 2.0, 3.0, 4.0]);
args![a, 2].to_vec()
}).run().assert_same();
    }

    #[test]
    fn component_address() {
        Diff::new(entry!(0x00e5_3590, spatial_ops::support_114_vector_copy::component_address(Ptr, i32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let a = vector(e, [0.0; 4]);
args![a, 3].to_vec()
}).run().assert_same();
    }

    #[test]
    fn squared_length() {
        Diff::new(
            entry!(0x00e5_4ad0, spatial_ops::support_114_vector_copy::squared_length(Ptr) -> f32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = vector(e, [3.0, 4.0, 0.0, 12.0]);
            args![a].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn length_uses_the_crt_square_root() {
        Diff::new(entry!(0x00e5_4ae0, spatial_ops::support_114_vector_copy::length_uses_the_crt_square_root(Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        crt(e);

        let a = vector(e, [3.0, 4.0, 0.0, 12.0]);
args![a].to_vec()
}).run().assert_same();
    }

    #[test]
    fn normalised_vector() {
        Diff::new(entry!(0x00e5_4b00, spatial_ops::support_114_vector_copy::normalised_vector(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        crt(e);
        let a = vector(e, [3.0, 4.0, 0.0, 0.0]);
        let r = vector(e, [0.0; 4]);
args![a, r].to_vec()
}).run().assert_same();
    }

    #[test]
    fn distance_of_two_vectors() {
        Diff::new(entry!(0x00e5_4b20, spatial_ops::support_114_vector_copy::distance_of_two_vectors(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        crt(e);
        let a = vector(e, [4.0, 6.0, 0.0, 0.0]);
        let b = vector(e, [1.0, 2.0, 0.0, 0.0]);
args![a, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn distance_with_the_difference_reversed() {
        Diff::new(entry!(0x00e5_4ba0, spatial_ops::support_114_vector_copy::distance_with_the_difference_reversed(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        crt(e);
        let a = vector(e, [1.0, 2.0, 0.0, 0.0]);
        let b = vector(e, [4.0, 6.0, 0.0, 0.0]);
args![a, b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn next_changed_knot() {
        Diff::new(entry!(0x00e5_4bd0, spatial_ops::support_114_vector_copy::next_changed_knot(i32, Ptr, i32) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let knots = float_record(e, &[0.0, 0.0, 1.0, 1.0, 2.0]);
args![0, knots, 4].to_vec()
}).run().assert_same();
    }

    #[test]
    fn remove_a_word_from_an_array() {
        Diff::new(entry!(
            0x00e5_4c10,
            spatial_ops::support_114_vector_copy::remove_a_word_from_an_array(i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let a = record(e, &[10, 20, 30, 40]);
            args![1, a].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod dense_matrix {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{spatial_ops::dense_matrix as matrix, HAVOK};
    fn dense(e: &mut Engine, values: [f32; 6]) -> Ptr {
        let m = e.mem.alloc(20);
        let data = e.mem.alloc(24);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, v.to_bits());
        }
        e.mem.set_u32(m, data);
        e.mem.set_u32(m + 4, 6);
        e.mem.set_u32(m + 8, 6);
        e.mem.set_u32(m + 12, 2);
        e.mem.set_u32(m + 16, 3);
        Ptr::new(m)
    }
    fn heap(e: &mut Engine) {
        const ROUTER: u32 = 0x7100_0000;
        e.map(ROUTER, 0x1000);
        let router = ROUTER;
        let heap = e.mem.alloc(4);
        let table = e.mem.alloc(20);
        e.mem.set_u32(router + 16, heap);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 16, 0x7100_1010);
        e.register(0x00c8_5750, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });
        e.register(0x00c9_08c0, |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register(0x00cc_0760, |e, a| Ret {
            eax: e.mem.u32(a[0] + 12),
            ..Ret::default()
        });
        e.register(0x00db_bc00, |e, a| Ret {
            eax: e.mem.u32(a[0] + 36),
            ..Ret::default()
        });
        e.register(0x00c7_b0f0, |e, a| {
            let data = e.mem.u32(a[0]);
            if data != 0 {
                e.mem.free(data);
            }
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0x8000_0000);
            Ret::default()
        });
        e.register(0x7100_1010, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
    }
    fn sparse(e: &mut Engine) -> Ptr {
        let m = e.mem.alloc(44);
        for (off, pair) in [
            (0, [2.0f32.to_bits(), (-3.0f32).to_bits()]),
            (12, [0, 1]),
            (24, [1, 0]),
        ] {
            let data = e.mem.alloc(12);
            e.mem.set_u32(data, pair[0]);
            e.mem.set_u32(data + 4, pair[1]);
            e.mem.set_u32(m + off, data);
            e.mem.set_u32(m + off + 4, 2);
            e.mem.set_u32(m + off + 8, 3);
        }
        e.mem.set_u32(m + 36, 2);
        e.mem.set_u32(m + 40, 2);
        Ptr::new(m)
    }
    #[test]
    fn element_address() {
        Diff::new(entry!(0x00e5_8780, matrix::element_address(Ptr, i32, i32) -> Ptr))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a, 1i32, 2i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn columns() {
        Diff::new(entry!(0x00e5_87a0, matrix::columns(Ptr) -> u32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn flat_address() {
        Diff::new(entry!(0x00e5_87b0, matrix::flat_address(Ptr, i32) -> Ptr))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a, 3i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn element() {
        Diff::new(entry!(0x00e5_87c0, matrix::element(Ptr, i32, i32) -> f32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a, 1i32, 2i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn subtract() {
        Diff::new(entry!(0x00e5_87e0, matrix::subtract(Ptr, Ptr)))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn fill() {
        Diff::new(entry!(0x00e5_8820, matrix::fill_matrix(Ptr, Ptr)))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let scale = e.mem.alloc(4);
                e.mem.set_u32(scale, (-2.5f32).to_bits());
                args![a, scale].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn flat_value() {
        Diff::new(entry!(0x00e5_8880, matrix::flat_value(Ptr, i32) -> f32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a, 4i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn element_count() {
        Diff::new(entry!(0x00e5_8890, matrix::element_count(Ptr) -> i32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn dot() {
        Diff::new(entry!(0x00e5_88a0, matrix::dot(Ptr, Ptr) -> f32))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn multiply_add() {
        Diff::new(entry!(
            0x00e5_8900,
            matrix::multiply_add(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .setup(|e, _| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let scale = e.mem.alloc(4);
            e.mem.set_u32(scale, (-2.5f32).to_bits());
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![a, b, scale, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn scaled_add() {
        Diff::new(entry!(0x00e5_8960, matrix::scaled_add(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                let scale = e.mem.alloc(4);
                e.mem.set_u32(scale, (-2.5f32).to_bits());
                args![a, scale, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn negate_into() {
        Diff::new(entry!(0x00e5_89a0, matrix::negate_into(Ptr, Ptr)))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn negate() {
        Diff::new(entry!(0x00e5_89e0, matrix::negate(Ptr)))
            .family(&HAVOK)
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn new_sparse() {
        Diff::new(entry!(0x00e5_8b50, matrix::new_sparse(Ptr, u32, u32)))
            .family(&HAVOK)
            .setup(|e, _| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                args![out, 2u32, 3u32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn clear_sparse() {
        Diff::new(entry!(0x00e5_8b90, matrix::clear_sparse(Ptr)))
            .goes_by_address(&[0x00c8_5750])
            .setup(|e, _| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                for off in [0, 12, 24] {
                    let p = out.addr() + off;
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(p, data);
                    e.mem.set_u32(p + 4, 2);
                    e.mem
                        .set_u32(p + 8, if off == 12 { 0x8000_0004 } else { 4 });
                }
                args![out].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn filled() {
        Diff::new(entry!(0x00e5_8cf0, matrix::filled(Ptr, i32, i32, u32) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .setup(|e, _| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                args![out, 2i32, 3i32, 0xc020_0000u32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn unfilled() {
        Diff::new(entry!(0x00e5_8d90, matrix::unfilled(Ptr, i32, i32) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
            .setup(|e, _| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                args![out, 3i32, 2i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn copy_matrix() {
        Diff::new(entry!(0x00e5_8df0, matrix::copy_matrix(Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00e5_8890, 0x00c8_5750, 0x00c9_08c0])
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                args![out, a].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn difference() {
        Diff::new(entry!(0x00e5_8e80, matrix::difference(Ptr, Ptr, Ptr) -> Ptr))
            .goes_by_address(&[0x00e5_8df0, 0x00e5_87e0])
            .setup(|e, _| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, out, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn append_sparse() {
        Diff::new(entry!(0x00e5_8c30, matrix::append_sparse(Ptr, u32, u32, f32) -> u32))
            .goes_by_address(&[0x00c8_5750])
            .setup(|e, _| {
                let sp = sparse(e);
                heap(e);
                args![sp, 1u32, 0u32, 0.5f32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn normal_product() {
        Diff::new(entry!(
            0x00e5_8a20,
            matrix::normal_product(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .setup(|e, _| {
            let sp = sparse(e);
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![sp, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cleared_product() {
        Diff::new(entry!(
            0x00e5_8b10,
            matrix::cleared_product(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .setup(|e, _| {
            let sp = sparse(e);
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![sp, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn new_product() {
        Diff::new(entry!(0x00e5_8ea0, matrix::new_product(Ptr, Ptr, Ptr) -> Ptr))
            // Compare the scalar or first matrix word without adjacent caller arguments.
            .stack_bytes(4)
            .setup(|e, _| {
                let sp = sparse(e);
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                args![sp, out, a].to_vec()
            })
            .goes_by_address(&[
                0x00e5_87a0,
                0x00e5_8cf0,
                0x00db_bc00,
                0x00e5_8a20,
                0x00c7_b0f0,
            ])
            .run()
            .assert_same();
    }
    #[test]
    fn solve() {
        Diff::new(entry!(0x00e5_8f10, matrix::solve(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr))
            // Compare the scalar or first matrix word without adjacent caller arguments.
            .stack_bytes(4)
            .setup(|e, _| {
                let sp = sparse(e);
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                e.mem.set_u32(a.addr() + 16, 1);
                e.mem.set_u32(b.addr() + 16, 1);
                args![out, sp, a, b, 8i32, 0.001f32].to_vec()
            })
            .goes_by_address(&[
                0x00e5_8ea0,
                0x00e5_8e80,
                0x00c7_b0f0,
                0x00e5_8df0,
                0x00e5_8d90,
                0x00db_bc00,
                0x00e5_88a0,
                0x00e5_8b10,
                0x00e5_8960,
                0x00e5_8900,
            ])
            .run()
            .assert_same();
    }
    #[test]
    fn solve_columns() {
        Diff::new(entry!(0x00e5_90f0, matrix::solve_columns(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr))
            // The convergence flag occupies one byte next to an unrelated temporary float.
            .stack_bytes(1)
            .setup(|e, _| {
                let sp = sparse(e);
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![out, sp, a, b, 8i32, 0.001f32].to_vec()
            })
            .goes_by_address(&[
                0x00e5_8d90,
                0x00e5_87a0,
                0x00e5_8780,
                0x00e5_87b0,
                0x00e5_87c0,
                0x00e5_8f10,
                0x00c7_b0f0,
            ])
            .run()
            .assert_same();
    }
}
mod knot_search {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{spatial_ops::knot_search as knots, HAVOK};
    fn knots_table(e: &mut Engine) -> Ptr {
        let a = e.mem.alloc(32);
        let table = e.mem.alloc(12);
        e.mem.set_u32(table, a);
        e.mem.set_u32(table + 4, 8);
        e.mem.set_u32(table + 8, 8);
        for (i, v) in [0.0f32, 0.0, 0.25, 0.5, 0.5, 0.5, 1.0, 1.0]
            .iter()
            .enumerate()
        {
            e.mem.set_u32(a + 4 * i as u32, v.to_bits());
        }
        Ptr::new(table)
    }
    #[test]
    fn lower_bound() {
        Diff::new(entry!(0x00e5_4750,knots::lower_bound(f32, Ptr, i32) -> i32))
            .family(&HAVOK)
            .float_sweep(32)
            .setup(|e, _| {
                let t = knots_table(e);
                args![0.5f32, t, 7i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn multiplicity() {
        Diff::new(entry!(0x00e5_47d0,knots::multiplicity(i32, i32, Ptr) -> i32))
            .family(&HAVOK)
            .setup(|e, _| {
                let t = knots_table(e);
                args![4i32, 7i32, t].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn distinct_count() {
        Diff::new(entry!(0x00e5_4840,knots::distinct_count(Ptr, i32) -> i32))
            .family(&HAVOK)
            .setup(|e, _| {
                let t = knots_table(e);
                args![t, 7i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn mark_change() {
        Diff::new(entry!(0x00e5_48f0,knots::mark_change(Ptr, i32, Ptr, i32) -> Ptr))
            .family(&HAVOK)
            .setup(|e, _| {
                let t = knots_table(e);
                let out: Ptr = Ptr::new(e.mem.alloc(1));
                args![out, 5i32, t, 7i32].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn minimum_index() {
        Diff::new(entry!(0x00e5_4930,knots::minimum_index(Ptr, i32) -> i32))
            .family(&HAVOK)
            .setup(|e, _| {
                let t = knots_table(e);
                args![t, 8i32].to_vec()
            })
            .run()
            .assert_same();
    }
}
