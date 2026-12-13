//! Tests with doubles for other registered members isolate the entry being compared.
//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkaabbtree {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{tree_ops, HAVOK};
    const ABS_MASK: u32 = 0x0101_7d10;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;
    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const BOUNDS_START_MAX: u32 = 0x0104_e148;
    const BOUNDS_START_MIN: u32 = 0x0104_da48;
    pub(crate) const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const CLAMP_LIMIT: u32 = 0x011b_6d70;
    const DOUBLE_HALF: u32 = 0x0101_1588;
    const FIX_UP_NARROW: u32 = 0x00d9_b450;
    const FIX_UP_WIDE: u32 = 0x00d9_af30;
    const FLOAT_HALF: u32 = 0x0101_6248;
    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;
    pub(crate) const FLOAT_ZERO: u32 = 0x0101_1d78;
    pub(crate) const LEAF_WIDE: u32 = 0x8000_0000;
    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;
    pub(crate) const NODE_AT_NARROW: u32 = 0x00d9_a4d0;
    pub(crate) const NODE_AT_WIDE: u32 = 0x00d9_a4c0;
    pub(crate) const NONE_WIDE: u32 = 0x7fff_ffff;
    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;
    const SPLIT_TOLERANCE: u32 = 0x010d_409c;
    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;
    const FREE_ARRAY: u32 = 0x00cc_0010;
    const FREE_BLOCK: u32 = 0x00cc_0008;
    fn prepare_tree(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_HALF, 0.5);
        e.mem.set_f64(DOUBLE_HALF, 0.5);
        e.mem.set_f32(SPLIT_TOLERANCE, 2.0f32.powi(-22));
        e.mem.set_f32(BOUNDS_START_MIN, f32::MAX);
        e.mem.set_f32(BOUNDS_START_MAX, -f32::MAX);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            e.mem.set_f32(CLAMP_LIMIT + 4 * lane, 2.0e9);
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
        }
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY, FIX_UP_WIDE, FIX_UP_NARROW] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(ARRAY_RESERVE, move |e, a| {
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        e.register_double(NODE_AT_WIDE, |e, a| Ret {
            eax: e.mem.u32(a[0]).wrapping_add(a[1].wrapping_mul(0x30)),
            ..Ret::default()
        });
        e.register_double(NODE_AT_NARROW, |e, a| Ret {
            eax: e.mem.u32(a[0]).wrapping_add(u32::from(a[1] as u16) * 0x14),
            ..Ret::default()
        });
    }
    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let bytes = capacity * element;
        let data = e.mem.alloc(bytes.max(4));
        for at in 0..bytes {
            e.mem.set_u8(data + at, 0xaa);
        }
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        if old != 0 {
            for at in 0..size * element {
                let byte = e.mem.u8(old + at);
                e.mem.set_u8(data + at, byte);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }
    fn new_wide(e: &mut Engine, nodes: i32) -> u32 {
        let tree = new_wide_empty(e);
        e.call(
            0x00d9_c450,
            &args![
                Ptr::<()>::new(tree + 0x1c),
                nodes,
                Ptr::<()>::new(tree + 0x10),
                Ptr::<()>::new(tree + 0x14),
            ],
        );
        tree
    }
    fn put_wide(
        e: &mut Engine,
        tree: u32,
        index: u32,
        bounds: Bounds,
        links: (u32, u32),
        flags: u32,
        next: u32,
    ) {
        let node = wide_at(e, tree, index);
        for (lane, (low, high)) in bounds.0.iter().zip(bounds.1.iter()).enumerate() {
            e.mem.set_f32(node + 4 * lane as u32, *low);
            e.mem.set_f32(node + 0x10 + 4 * lane as u32, *high);
        }
        e.mem.set_u32(node + 0x20, links.0);
        e.mem.set_u32(node + 0x24, links.1);
        e.mem.set_u32(node + 0x28, flags);
        e.mem.set_u32(node + 0x2c, next);
    }
    fn set_wide_root(e: &mut Engine, tree: u32, index: u32) {
        let node = wide_at(e, tree, index);
        e.mem.set_u32(tree + 0x10, node);
        e.mem.set_u32(tree + 0x14, index);
    }
    fn span(low: f32, high: f32) -> Bounds {
        ([low, 0.0, 0.0], [high, 1.0, 1.0])
    }
    type Bounds = ([f32; 3], [f32; 3]);
    fn new_wide_empty(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x80);
        e.call(0x00d9_c110, &args![tree]);
        tree
    }
    fn wide_at(e: &Engine, tree: u32, index: u32) -> u32 {
        e.mem.u32(tree + 0x1c) + index * 0x30
    }
    fn three_leaf_wide(e: &mut Engine) -> u32 {
        let tree = new_wide(e, 8);

        put_wide(e, tree, 5, span(0.0, 21.0), (3, 2), NONE_WIDE, NONE_WIDE);
        put_wide(e, tree, 3, span(0.0, 11.0), (0, 1), 5, 2);
        put_wide(e, tree, 0, span(0.0, 1.0), (0, 0), LEAF_WIDE | 3, 1);
        put_wide(e, tree, 1, span(10.0, 11.0), (0, 0), LEAF_WIDE | 3, 2);
        put_wide(
            e,
            tree,
            2,
            span(20.0, 21.0),
            (0, 0),
            LEAF_WIDE | 5,
            NONE_WIDE,
        );
        set_wide_root(e, tree, 5);
        tree
    }
    pub(crate) const LEAF_NARROW: u16 = 0x8000;
    pub(crate) const NONE_NARROW: u16 = 0x7fff;
    fn new_narrow(e: &mut Engine, nodes: u32) -> u32 {
        let tree = new_narrow_empty(e);
        e.call(
            0x00d9_bf30,
            &args![
                Ptr::<()>::new(tree + 0x1c),
                nodes,
                Ptr::<()>::new(tree + 0x10),
                Ptr::<()>::new(tree + 0x14),
            ],
        );
        tree
    }
    fn put_narrow(
        e: &mut Engine,
        tree: u32,
        index: u32,
        words: [u16; 6],
        links: (u16, u16),
        flags: u16,
        next: u16,
    ) {
        let node = narrow_at(e, tree, index);
        for (word, value) in words.into_iter().enumerate() {
            e.mem.set_u16(node + 2 * word as u32, value);
        }
        e.mem.set_u16(node + 0xc, links.0);
        e.mem.set_u16(node + 0xe, links.1);
        e.mem.set_u16(node + 0x10, flags);
        e.mem.set_u16(node + 0x12, next);
    }
    fn set_narrow_root(e: &mut Engine, tree: u32, index: u32) {
        let node = narrow_at(e, tree, index);
        e.mem.set_u32(tree + 0x10, node);
        e.mem.set_u16(tree + 0x14, index as u16);
    }
    fn narrow_at(e: &Engine, tree: u32, index: u32) -> u32 {
        e.mem.u32(tree + 0x1c) + index * 0x14
    }
    fn new_narrow_empty(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x80);
        let vectors = e.mem.alloc(0x30);
        for lane in 0..4u32 {
            e.mem.set_f32(vectors + 0x20 + 4 * lane, 1.0);
        }
        e.call(
            0x00d9_c180,
            &args![
                tree,
                vectors,
                Ptr::<()>::new(vectors + 0x10),
                Ptr::<()>::new(vectors + 0x20),
            ],
        )
        .ptr::<()>();
        tree
    }
    fn three_leaf_narrow(e: &mut Engine) -> u32 {
        let tree = new_narrow(e, 8);

        put_narrow(
            e,
            tree,
            5,
            [42, 2, 2, 0, 0, 0],
            (3, 2),
            NONE_NARROW,
            NONE_NARROW,
        );
        put_narrow(e, tree, 3, [22, 2, 2, 0, 0, 0], (0, 1), 5, 2);
        put_narrow(e, tree, 0, [2, 2, 2, 0, 0, 0], (0, 0), LEAF_NARROW | 3, 1);
        put_narrow(e, tree, 1, [22, 2, 2, 20, 0, 0], (0, 0), LEAF_NARROW | 3, 2);
        put_narrow(
            e,
            tree,
            2,
            [42, 2, 2, 40, 0, 0],
            (0, 0),
            LEAF_NARROW | 5,
            NONE_NARROW,
        );
        set_narrow_root(e, tree, 5);
        tree
    }
    fn narrow_float_primitives(e: &mut Engine) -> (u32, u32) {
        let aabbs = e.mem.alloc(0x60);
        for (i, cell) in [1.0f32, 20.0, 22.0].into_iter().enumerate() {
            let at = aabbs + 0x20 * i as u32;
            for (lane, (low, high)) in [
                (cell * 32768.0, (cell + 1.0) * 32768.0),
                (0.0, 32768.0),
                (0.0, 32768.0),
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_f32(at + 4 * lane as u32, low);
                e.mem.set_f32(at + 0x10 + 4 * lane as u32, high);
            }
        }
        let userdata = e.mem.alloc(12);
        for i in 0..3u32 {
            e.mem.set_u32(userdata + 4 * i, 0xa0 + i);
        }
        (aabbs, userdata)
    }
    fn wide_primitives(e: &mut Engine) -> (u32, u32) {
        let aabbs = e.mem.alloc(0x60);
        for (i, centre) in [0.5f32, 10.5, 11.5].into_iter().enumerate() {
            let at = aabbs + 0x20 * i as u32;
            for (lane, (low, high)) in [(centre - 0.5, centre + 0.5), (0.0, 1.0), (0.0, 1.0)]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(at + 4 * lane as u32, low);
                e.mem.set_f32(at + 0x10 + 4 * lane as u32, high);
            }
        }
        let userdata = e.mem.alloc(12);
        for i in 0..3u32 {
            e.mem.set_u32(userdata + 4 * i, 0xa0 + i);
        }
        (aabbs, userdata)
    }
    #[test]
    fn wide_partition_swaps_misplaced_primitives() {
        Diff::new(entry!(
            0x00d9_a520,
            tree_ops::hkaabbtree::wide_partition_swaps_misplaced_primitives(
                Ptr, Ptr, Ptr, i32, i32, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(FLOAT_ZERO, 0.0);
            e.mem.set_f32(FLOAT_HALF, 0.5);
            e.mem.set_f64(DOUBLE_HALF, 0.5);
            e.mem.set_f32(SPLIT_TOLERANCE, 2.0f32.powi(-22));
            e.mem.set_f32(BOUNDS_START_MIN, f32::MAX);
            e.mem.set_f32(BOUNDS_START_MAX, -f32::MAX);
            e.mem.set_f32(FLOAT_ONE, 1.0);
            for lane in 0..4u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                e.mem.set_f32(CLAMP_LIMIT + 4 * lane, 2.0e9);
                e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
                e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            }
            let boxes = e.mem.alloc(128);
            let indices = e.mem.alloc(16);
            let header = e.mem.alloc(4);
            e.mem.set_u32(header, indices);
            for (i, x) in (0..4u32).zip([0.0, 1.0, 8.0, 9.0]) {
                e.mem.set_u32(indices + 4 * i, 3 - i);
                e.mem.set_f32(boxes + 32 * i, x - 0.5);
                e.mem.set_f32(boxes + 32 * i + 16, x + 0.5);
            }
            let bounds = e.mem.alloc(32);
            e.mem.set_f32(bounds + 16, 9.0);
            let out = e.mem.alloc(72);
            args![
                bounds,
                boxes,
                header,
                0,
                4,
                out,
                out + 32,
                out + 64,
                out + 68
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn wide_leaf_joins_a_root_leaf_under_a_new_root() {
        Diff::new(entry!(
            0x00d9_afe0,
            tree_ops::hkaabbtree::wide_leaf_joins_a_root_leaf_under_a_new_root(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide(e, 8);

            put_wide(
                e,
                tree,
                0,
                span(0.0, 1.0),
                (0, 0),
                LEAF_WIDE | NONE_WIDE,
                NONE_WIDE,
            );
            put_wide(
                e,
                tree,
                1,
                span(10.0, 11.0),
                (0, 0),
                LEAF_WIDE | NONE_WIDE,
                77,
            );
            set_wide_root(e, tree, 0);
            args![Ptr::<()>::new(tree), 0, 1, 2].to_vec()
        })
        .goes_by_address(&[0x00d9_a4c0])
        .run()
        .assert_same();
    }

    #[test]
    fn wide_remove_leaf_replaces_the_parent_by_the_sibling() {
        Diff::new(entry!(0x00d9_b240, tree_ops::hkaabbtree::wide_remove_leaf_replaces_the_parent_by_the_sibling(Ptr, u32, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = three_leaf_wide(e);
        let out = e.mem.alloc(4);
args![Ptr::<()>::new(tree), 1, Ptr::<()>::new(out)].to_vec()
}).goes_by_address(&[0x00d9_a4c0]).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_add_leaf_internal() {
        Diff::new(entry!(
            0x00d9_b580,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb16_add_leaf_internal(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 8);

            put_narrow(
                e,
                tree,
                0,
                [2, 2, 2, 0, 0, 0],
                (0, 0),
                LEAF_NARROW | NONE_NARROW,
                NONE_NARROW,
            );
            put_narrow(
                e,
                tree,
                1,
                [22, 2, 2, 20, 0, 0],
                (0, 0),
                LEAF_NARROW | NONE_NARROW,
                77,
            );
            set_narrow_root(e, tree, 0);
            args![Ptr::<()>::new(tree), 0, 1, 2].to_vec()
        })
        .goes_by_address(&[0x00d9_a4d0])
        .run()
        .assert_same();
    }

    #[test]
    fn narrow_remove_leaf_replaces_the_parent_by_the_sibling() {
        Diff::new(entry!(0x00d9_bb50, tree_ops::hkaabbtree::narrow_remove_leaf_replaces_the_parent_by_the_sibling(Ptr, u32, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = three_leaf_narrow(e);
        let out = e.mem.alloc(4);
args![Ptr::<()>::new(tree), 1, Ptr::<()>::new(out)].to_vec()
}).goes_by_address(&[0x00d9_a4d0]).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb_uint_clear() {
        Diff::new(entry!(
            0x00d9_be30,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_clear(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide(e, 4);
            e.mem.set_u32(tree + 0x10, 0x1234);
            e.mem.set_u32(tree + 0x14, 2);
            e.mem.set_u32(tree + 0x18, 7);
            args![Ptr::<()>::new(tree)].to_vec()
        })
        .goes_by_address(&[0x00d9_be20])
        .run()
        .assert_same();
    }

    #[test]
    fn set_bounds_of_the_root_leaf_only_overwrites() {
        Diff::new(entry!(
            0x00d9_be50,
            tree_ops::hkaabbtree::set_bounds_of_the_root_leaf_only_overwrites(Ptr, u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide(e, 4);
            put_wide(
                e,
                tree,
                0,
                span(0.0, 1.0),
                (0, 0),
                LEAF_WIDE | NONE_WIDE,
                NONE_WIDE,
            );
            set_wide_root(e, tree, 0);
            let bounds = e.mem.alloc(0x20);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0, 4.0, 5.0, 6.0, 0.0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(bounds + 4 * lane as u32, value);
            }
            args![Ptr::<()>::new(tree), 0, Ptr::<()>::new(bounds)].to_vec()
        })
        .goes_by_address(&[0x00d9_a4c0])
        .run()
        .assert_same();
    }

    #[test]
    fn clear_empties_the_narrow_tree_and_keeps_the_high_word() {
        Diff::new(entry!(
            0x00d9_bed0,
            tree_ops::hkaabbtree::clear_empties_the_narrow_tree_and_keeps_the_high_word(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 4);
            e.mem.set_u32(tree + 0x10, 0x1234);
            e.mem.set_u32(tree + 0x14, 0xdead_0002);
            e.mem.set_u32(tree + 0x18, 7);
            args![Ptr::<()>::new(tree)].to_vec()
        })
        .goes_by_address(&[0x00d9_be20])
        .run()
        .assert_same();
    }

    #[test]
    fn free_list_push_grows_only_when_full() {
        Diff::new(entry!(
            0x00d9_bef0,
            tree_ops::hkaabbtree::free_list_push_grows_only_when_full(Ptr, u16)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 2);
            let manager = tree + 0x1c;
            args![Ptr::<()>::new(manager), 7].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_node_manager_reserve() {
        Diff::new(entry!(
            0x00d9_bf30,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_reserve(Ptr, u32, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow_empty(e);
            let manager = tree + 0x1c;
            args![
                Ptr::<()>::new(manager),
                5,
                Ptr::<()>::new(tree + 0x10),
                Ptr::<()>::new(tree + 0x14)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb_uint_node_manager_destruct() {
        Diff::new(entry!(
            0x00d9_c010,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_node_manager_destruct(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);

            let fresh = new_wide_empty(e);
            args![Ptr::<()>::new(fresh + 0x1c)].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn narrow_manager_destructor_frees_words_and_nodes() {
        Diff::new(entry!(
            0x00d9_c090,
            tree_ops::hkaabbtree::narrow_manager_destructor_frees_words_and_nodes(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 3);
            let manager = tree + 0x1c;
            args![Ptr::<()>::new(manager)].to_vec()
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_node_manager_push_back() {
        Diff::new(entry!(0x00d9_c210, tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_push_back(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_narrow(e, 4);
        let manager = tree + 0x1c;
        let node = e.mem.alloc(0x14);
        for word in 0..5u32 {
            e.mem.set_u32(node + 4 * word, 0x100 + word);
        }
args![Ptr::<()>::new(manager),
            Ptr::<()>::new(tree + 0x10),
            Ptr::<()>::new(tree + 0x14),
            Ptr::<()>::new(node)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_node_manager_new_node() {
        Diff::new(entry!(0x00d9_c280, tree_ops::hkaabbtree::hk_aabb_tree_aabb16_node_manager_new_node(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_narrow(e, 4);
        let manager = tree + 0x1c;
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, 0xffff_ffff);
args![Ptr::<()>::new(manager),
            Ptr::<()>::new(tree + 0x10),
            Ptr::<()>::new(tree + 0x14),
            Ptr::<()>::new(slot)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn free_list_push_grows_only_when_full_ov2() {
        Diff::new(entry!(
            0x00d9_c2d0,
            tree_ops::hkaabbtree::free_list_push_grows_only_when_full_ov2(Ptr, u16)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 2);
            let manager = tree + 0x1c;

            e.call(0x00d9_bef0, &args![manager, 7]);

            args![Ptr::<()>::new(manager), 9].to_vec()
        })
        .goes_by_address(&[0x00d9_bef0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb_uint_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d9_c2e0, tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let wide = new_wide(e, 2);
        e.mem.set_u32(wide + 0x18, 5);
args![Ptr::<()>::new(wide), 0].to_vec()
}).goes_by_address(&[0x00d9_be30,0x00d9_c010]).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_scalar_deleting_destructor() {
        Diff::new(entry!(0x00d9_c320, tree_ops::hkaabbtree::hk_aabb_tree_aabb16_scalar_deleting_destructor(Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let wide = new_wide(e, 2);
        e.mem.set_u32(wide + 0x18, 5);






        let narrow = new_narrow(e, 2);
args![Ptr::<()>::new(narrow), 3].to_vec()
}).goes_by_address(&[0x00d9_bed0,0x00d9_c090,0x00c8_5750]).run().assert_same();
    }

    #[test]
    fn walks_leave_the_tree_alone_and_ignore_a_null_start() {
        Diff::new(entry!(
            0x00d9_c360,
            tree_ops::hkaabbtree::walks_leave_the_tree_alone_and_ignore_a_null_start(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = three_leaf_wide(e);
            let root = wide_at(e, tree, 5);
            args![Ptr::<()>::new(tree), root, 0].to_vec()
        })
        .goes_by_address(&[0x00d9_a4c0, 0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn wide_manager_reserve_adds_nodes_and_refreshes_the_root() {
        Diff::new(entry!(
            0x00d9_c450,
            tree_ops::hkaabbtree::wide_manager_reserve_adds_nodes_and_refreshes_the_root(
                Ptr, i32, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide_empty(e);
            let manager = tree + 0x1c;
            args![
                Ptr::<()>::new(manager),
                4,
                Ptr::<()>::new(tree + 0x10),
                Ptr::<()>::new(tree + 0x14)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .run()
        .assert_same();
    }

    #[test]
    fn walks_leave_the_tree_alone_and_ignore_a_null_start_ov2() {
        Diff::new(entry!(
            0x00d9_c520,
            tree_ops::hkaabbtree::walks_leave_the_tree_alone_and_ignore_a_null_start_ov2(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = three_leaf_wide(e);
            let root = wide_at(e, tree, 5);
            e.call(0x00d9_c360, &args![tree, root, 0]);
            e.call(0x00d9_c360, &args![tree, 0, 0]);

            let tree = three_leaf_narrow(e);
            let root = narrow_at(e, tree, 5);
            args![Ptr::<()>::new(tree), root, 0].to_vec()
        })
        .goes_by_address(&[0x00d9_a4d0, 0x00c8_5750])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_add() {
        Diff::new(entry!(0x00d9_c610, tree_ops::hkaabbtree::hk_aabb_tree_aabb16_add(Ptr, Ptr, u32) -> u16)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_narrow(e, 8);
        let bounds = e.mem.alloc(0x20);
        for (lane, value) in [
            32768.0f32, 65536.0, 98304.0, 0.0, 131072.0, 163840.0, 196608.0, 0.0,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_f32(bounds + 4 * lane as u32, value);
        }
args![Ptr::<()>::new(tree), Ptr::<()>::new(bounds), 0xcafe].to_vec()
}).goes_by_address(&[0x00d9_c210,0x00d9_a4d0]).run().assert_same();
    }

    #[test]
    fn narrow_remove_empties_a_single_leaf_tree_and_frees_two_nodes_otherwise() {
        Diff::new(entry!(0x00d9_c7d0, tree_ops::hkaabbtree::narrow_remove_empties_a_single_leaf_tree_and_frees_two_nodes_otherwise(Ptr, u32))).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_narrow(e, 8);
        let manager = tree + 0x1c;
        e.mem.set_u32(manager + 0x10, 0);
        put_narrow(
            e,
            tree,
            0,
            [2, 2, 2, 0, 0, 0],
            (0, 0),
            LEAF_NARROW | NONE_NARROW,
            NONE_NARROW,
        );
        set_narrow_root(e, tree, 0);
        e.mem.set_u32(tree + 0x18, 1);
args![Ptr::<()>::new(tree), 0].to_vec()
}).goes_by_address(&[0x00d9_c2d0]).run().assert_same();
    }

    #[test]
    fn narrow_core_can_reuse_the_nodes_named_in_the_output_array() {
        Diff::new(entry!(
            0x00d9_c840,
            tree_ops::hkaabbtree::narrow_core_can_reuse_the_nodes_named_in_the_output_array(
                Ptr, Ptr, Ptr, i32, u32, Ptr, bool
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 8);
            let (_, userdata) = narrow_float_primitives(e);

            let boxes = e.mem.alloc(0x18);
            for (i, source) in [[2u16, 1, 1, 1, 0, 0], [21, 1, 1, 20, 0, 0]]
                .iter()
                .enumerate()
            {
                for (word, value) in source.iter().enumerate() {
                    e.mem
                        .set_u16(boxes + 0xc * i as u32 + 2 * word as u32, *value);
                }
            }
            put_narrow(e, tree, 0, [0; 6], (0, 0), NONE_NARROW, NONE_NARROW);
            let header = e.mem.alloc(0x10);
            let data = e.mem.alloc(4);
            e.mem.set_u32(header, data);
            e.mem.set_u16(data, 5);
            e.mem.set_u16(data + 2, 6);
            let root = narrow_at(e, tree, 0);
            args![
                Ptr::<()>::new(tree),
                Ptr::<()>::new(boxes),
                Ptr::<()>::new(userdata),
                2,
                root,
                Ptr::<()>::new(header),
                true
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d9_a4d0])
        .run()
        .assert_same();
    }

    #[test]
    fn wide_push_back_copies_the_whole_node() {
        Diff::new(entry!(0x00d9_cd80, tree_ops::hkaabbtree::wide_push_back_copies_the_whole_node(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_wide(e, 4);
        let manager = tree + 0x1c;
        let node = e.mem.alloc(0x30);
        for word in 0..12u32 {
            e.mem.set_u32(node + 4 * word, 0x200 + word);
        }
args![Ptr::<()>::new(manager),
            Ptr::<()>::new(tree + 0x10),
            Ptr::<()>::new(tree + 0x14),
            Ptr::<()>::new(node)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn wide_new_node_returns_the_node_and_its_index() {
        Diff::new(entry!(0x00d9_ce00, tree_ops::hkaabbtree::wide_new_node_returns_the_node_and_its_index(Ptr, Ptr, Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_wide(e, 4);
        let manager = tree + 0x1c;
        let slot = e.mem.alloc(4);
args![Ptr::<()>::new(manager),
            Ptr::<()>::new(tree + 0x10),
            Ptr::<()>::new(tree + 0x14),
            Ptr::<()>::new(slot)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb16_build() {
        Diff::new(entry!(
            0x00d9_ce50,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb16_build(Ptr, Ptr, Ptr, i32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_narrow(e, 2);
            let out = e.mem.alloc(0x10);
            args![
                Ptr::<()>::new(tree),
                Ptr::<()>::new(0),
                Ptr::<()>::new(0),
                0,
                Ptr::<()>::new(out)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn wide_add_makes_the_first_leaf_the_root_and_joins_later_ones() {
        Diff::new(entry!(0x00d9_d110, tree_ops::hkaabbtree::wide_add_makes_the_first_leaf_the_root_and_joins_later_ones(Ptr, Ptr, u32) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        prepare_tree(e);
        let tree = new_wide(e, 8);
        let bounds = e.mem.alloc(0x20);
        for (lane, value) in [1.0f32, 2.0, 3.0, 0.0, 4.0, 5.0, 6.0, 0.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(bounds + 4 * lane as u32, value);
        }
args![Ptr::<()>::new(tree), Ptr::<()>::new(bounds), 0xcafe].to_vec()
}).goes_by_address(&[0x00d9_cd80,0x00d9_a4c0]).run().assert_same();
    }

    #[test]
    fn wide_core_can_reuse_the_nodes_named_in_the_output_array() {
        Diff::new(entry!(
            0x00d9_d1c0,
            tree_ops::hkaabbtree::wide_core_can_reuse_the_nodes_named_in_the_output_array(
                Ptr, Ptr, Ptr, i32, u32, Ptr, bool
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide(e, 8);
            let (aabbs, userdata) = wide_primitives(e);
            put_wide(e, tree, 0, span(0.0, 1.0), (0, 0), NONE_WIDE, NONE_WIDE);
            let header = e.mem.alloc(0x10);
            let data = e.mem.alloc(8);
            e.mem.set_u32(header, data);
            e.mem.set_u32(data, 5);
            e.mem.set_u32(data + 4, 6);
            let root = wide_at(e, tree, 0);
            args![
                Ptr::<()>::new(tree),
                Ptr::<()>::new(aabbs),
                Ptr::<()>::new(userdata),
                2,
                root,
                Ptr::<()>::new(header),
                true
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d9_a4c0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_tree_aabb_uint_build() {
        Diff::new(entry!(
            0x00d9_d650,
            tree_ops::hkaabbtree::hk_aabb_tree_aabb_uint_build(Ptr, Ptr, Ptr, i32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            prepare_tree(e);
            let tree = new_wide(e, 2);
            let out = e.mem.alloc(0x10);
            args![
                Ptr::<()>::new(tree),
                Ptr::<()>::new(0),
                Ptr::<()>::new(0),
                0,
                Ptr::<()>::new(out)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
