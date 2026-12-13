use super::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const KIND_LIST: u32 = 9;
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn add_reference(e: &mut Engine, object: u32) {
    e.call(ADD_REFERENCE, &args![object]);
}
fn entry_address(e: &Engine, array: u32, index: u32) -> u32 {
    e.mem.u32(array).wrapping_add(index.wrapping_mul(12))
}
fn find_entry(e: &Engine, array: u32, key: u32, either: bool) -> Option<u32> {
    let size = signed_size(e, array);
    let data = e.mem.u32(array);
    let mut entry = data;
    for index in 0..size {
        if e.mem.u32(entry) == key || (either && e.mem.u32(entry + 4) == key) {
            return Some(index as u32);
        }
        entry = entry.wrapping_add(12);
    }
    None
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) -> u32 {
    let allocator = allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity_word & NOT_OWNED != 0 {
        return capacity_word;
    }
    let data = e.mem.u32(array);
    let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element_size);
    e.vcall(allocator, 0x10, &args![data, bytes]).u32()
}
fn set_empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn signed_size(e: &Engine, array: u32) -> i32 {
    e.mem.u32(array + 4) as i32
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const NOT_OWNED: u32 = 0x8000_0000;
struct Collapse {
    shape: u32,
    shape_type: u32,
    policy: u32,
    shared: u32,
    counters: u32,
    frame: u32,
    child: u32,
    child_type: u32,
}
const EPSILON: u32 = 0x0101_7d00;
const FRAME_FLAG: u32 = 0x17;
const FRAME_SIZE: u32 = 0xc0;
const FRAME_TRANSFORM: u32 = 0x70;
const FRAME_TRANSLATION: u32 = 0xa0;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const KIND_CONVEX_TRANSFORM: u32 = 0xc;
const KIND_CONVEX_TRANSLATE: u32 = 0xb;
const KIND_SPHERE: u32 = 1;
const KIND_TRANSFORM: u32 = 0xf;
const TRANSFORM_IS_APPROX_EQUAL: u32 = 0x00cb_2160;
fn add_reference_and_answer(e: &mut Engine, object: u32) -> u32 {
    add_reference(e, object);
    object
}
fn bump_counter(e: &mut Engine, counters: u32, index: u32) {
    let address = counters + 4 * index;
    let value = e.mem.u32(address).wrapping_add(1);
    e.mem.set_u32(address, value);
}
fn comparison_holds(e: &mut Engine, function: u32, words: &[u32]) -> bool {
    let flag = e.call(function, words).u32();
    e.mem.u8(flag) != 0
}
fn quiet_bits(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}
fn set_replacement(e: &mut Engine, shared: u32, shape: u32, replacement: u32) {
    typed_call!(
        FAMILY,
        0x00d7_49c0,
        crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_set_replacement(
            e,
            Ptr::new(shared),
            Ptr::new(shape),
            Ptr::new(replacement)
        )
    );
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

struct Recursion {
    policy: u32,
    shared: u32,
    counters: u32,
}
fn make_convex_transform_shape(e: &mut Engine, child: u32, transform: u32) -> u32 {
    let block = allocate_object(e, 0x60);
    e.call(
        CONVEX_TRANSFORM_SHAPE_CONSTRUCT,
        &args![block, child, transform, 1u32],
    )
    .u32()
}
fn make_convex_translate(e: &mut Engine, child: u32, translation: u32) -> u32 {
    let block = allocate_object(e, 0x30);
    let radius = quiet_bits(e, child + 0x10);
    typed_call!(
        FAMILY,
        0x00c9_e340,
        crate::havok::sdk::hkpconvexshape::hkp_convex_transform_shape_base_ctor(
            e,
            Ptr::new(block),
            0xbu32,
            f32::from_bits(radius),
            Ptr::new(child),
            1u32
        )
    );
    e.mem.set_u32(block, CONVEX_TRANSLATE_VTABLE);
    let mask = load_bits(e, TRANSLATION_MASK);
    let source = load_bits(e, translation);
    store_bits(
        e,
        block + 0x20,
        std::array::from_fn(|lane| source[lane] & mask[lane]),
    );
    e.mem.set_u32(block + 0x1c, 0);
    block
}
fn make_transform_shape(e: &mut Engine, shape: u32, transform: u32) -> u32 {
    let block = allocate_object(e, 0x70);
    e.call(TRANSFORM_SHAPE_CONSTRUCT, &args![block, shape, transform])
        .u32()
}
const CONVEX_TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00d5_d7a0;
const CONVEX_TRANSLATE_VTABLE: u32 = 0x010d_0e5c;
const TRANSFORM_SHAPE_CONSTRUCT: u32 = 0x00cf_5990;
const TRANSLATION_MASK: u32 = 0x010c_4c10;
fn allocate_object(e: &mut Engine, size: u16) -> u32 {
    let allocator = allocator(e);
    let block = e.vcall(allocator, 4, &args![u32::from(size)]).u32();
    e.mem.set_u16(block + 4, size);
    block
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn remove_reference(e: &mut Engine, object: u32) {
    e.call(REMOVE_REFERENCE, &args![object]);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00d737d0
pub fn collect_child_shapes(e: &mut Engine, array: Ptr, shape: Ptr) {
    let (array, shape) = (array.addr(), shape.addr());
    match e.mem.u32(shape + 0xc).wrapping_sub(KIND_LIST) {
        0 => {
            let list = shape + 0x10;
            let count = e.vcall(list, 4, &args![]).i32();
            if count > 0 {
                let mut index = 0i32;
                let mut offset = 0u32;
                loop {
                    let children = e.mem.u32(shape + 0x18);
                    let child = e.mem.u32(children.wrapping_add(offset));
                    array_push_word(e, array, child);
                    index += 1;
                    offset = offset.wrapping_add(0x10);
                    let count = e.vcall(list, 4, &args![]).i32();
                    if index >= count {
                        break;
                    }
                }
            }
        }
        2 | 3 => {
            let child = e.mem.u32(shape + 0x18);
            array_push_word(e, array, child);
        }
        6 => {
            let child = e.mem.u32(shape + 0x14);
            array_push_word(e, array, child);
        }
        _ => {}
    }
}

// Typed from 00d738f0
pub fn shared_shapes_add_shape(e: &mut Engine, this: Ptr, shape: Ptr) -> u32 {
    let (array, shape) = (this.addr(), shape.addr());
    if let Some(index) = find_entry(e, array, shape, false) {
        let entry = entry_address(e, array, index);
        let count = e.mem.u32(entry + 8).wrapping_add(1);
        e.mem.set_u32(entry + 8, count);
        return entry + 8;
    }
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                12u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(12));
    if entry != 0 {
        e.mem.set_u32(entry, shape);
        e.mem.set_u32(entry + 4, 0);
        e.mem.set_u32(entry + 8, 1);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    add_reference(e, shape);
    e.with_stack(0xc, |e, children| {
        let children = children.addr();
        set_empty_array(e, children);
        typed_call!(
            FAMILY,
            0x00d7_37d0,
            crate::havok::agent_ops::hkptransformcollapseutil::collect_child_shapes(
                e,
                Ptr::new(children),
                Ptr::new(shape)
            )
        );
        let mut index = 0i32;
        let mut offset = 0u32;
        while index < signed_size(e, children) {
            let child = e.mem.u32(e.mem.u32(children).wrapping_add(offset));
            typed_call!(
                FAMILY,
                0x00d7_38f0,
                crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_add_shape(
                    e,
                    Ptr::new(array),
                    Ptr::new(child)
                )
            );
            index += 1;
            offset = offset.wrapping_add(4);
        }
        release_array(e, children, 4)
    })
}

// Typed from 00d739f0
pub fn collapse_transform_shape(
    e: &mut Engine,
    shape: Ptr,
    policy: Ptr,
    shared: Ptr,
    counters: Ptr,
) -> u32 {
    let (shape, policy, shared, counters) =
        (shape.addr(), policy.addr(), shared.addr(), counters.addr());
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let shape_type = e.mem.u32(shape + 0xc);
        let transform = frame + FRAME_TRANSFORM;
        let child = match shape_type {
            KIND_CONVEX_TRANSLATE => {
                store_vec(e, transform, [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
                copy_vec(e, shape + 0x20, frame + FRAME_TRANSLATION);
                e.mem.u32(shape + 0x18)
            }
            KIND_CONVEX_TRANSFORM => {
                for column in 0..4 {
                    copy_vec(e, shape + 0x20 + 0x10 * column, transform + 0x10 * column);
                }
                e.mem.u32(shape + 0x18)
            }
            KIND_TRANSFORM => {
                for column in 0..4 {
                    copy_vec(e, shape + 0x30 + 0x10 * column, transform + 0x10 * column);
                }
                e.mem.u32(shape + 0x14)
            }
            _ => return add_reference_and_answer(e, shape),
        };
        let child_type = e.mem.u32(child + 0xc);
        if child_type == KIND_SPHERE {
            for column in 0..3 {
                copy_vec(
                    e,
                    IDENTITY_TRANSFORM + 0x10 * column,
                    transform + 0x10 * column,
                );
            }
        }
        let state = Collapse {
            shape,
            shape_type,
            policy,
            shared,
            counters,
            frame,
            child,
            child_type,
        };
        let epsilon = quiet_bits(e, EPSILON);
        let identity = comparison_holds(
            e,
            TRANSFORM_IS_APPROX_EQUAL,
            &args![transform, frame + FRAME_FLAG, IDENTITY_TRANSFORM, epsilon],
        );
        if identity {
            bump_counter(e, counters, 1);
            add_reference(e, child);
            set_replacement(e, shared, shape, child);
            return child;
        }
        let allowed = match e.mem.u32(policy) {
            1 => false,
            2 => {
                let uses = typed_call!(
                    FAMILY,
                    0x00d7_4980,
                    crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_get_use_count(
                        e,
                        Ptr::new(shared),
                        Ptr::new(child)
                    )
                ) as i32;
                uses < e.mem.u32(policy + 4) as i32
            }
            _ => true,
        };
        if child_type == KIND_LIST {
            return state.rebuild_list(e, allowed);
        }
        if !allowed {
            return state.matrix_case(e);
        }
        match child_type.wrapping_sub(2) {
            0 => state.cylinder_case(e),
            2 => state.box_case(e, epsilon),
            3 => state.capsule_case(e),
            4 => state.convex_vertices_case(e),
            _ => state.matrix_case(e),
        }
    })
}

// Typed from 00d74420
pub fn collapse_shape_with_new_shared_data(
    e: &mut Engine,
    shape: Ptr,
    policy: Ptr,
    counters: Ptr,
    out: Ptr,
) -> u32 {
    let (shape, policy, counters, out) = (shape.addr(), policy.addr(), counters.addr(), out.addr());
    e.with_stack(0xc, |e, shared| {
        let shared = shared.addr();
        set_empty_array(e, shared);
        typed_call!(FAMILY,0x00d7_38f0, crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_add_shape(e, Ptr::new(shared), Ptr::new(shape)));
        typed_call!(FAMILY,0x00d7_4a20, crate::havok::object_ops::support_96_elements_below_two_are_released_and_replaced_by_the_last::elements_below_two_are_released_and_replaced_by_the_last(e, Ptr::new(shared)));
        let collapsed = typed_call!(FAMILY,0x00d7_39f0, crate::havok::agent_ops::hkptransformcollapseutil::collapse_transform_shape(e, Ptr::new(shape), Ptr::new(policy), Ptr::new(shared), Ptr::new(counters)));
        e.mem.set_u32(out, collapsed);
        typed_call!(FAMILY,0x00d7_4aa0, crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_clear(e, Ptr::new(shared)));
    });
    0
}

// Typed from 00d74480
pub fn collapse_shapes_recursively(
    e: &mut Engine,
    shape: Ptr,
    policy: Ptr,
    shared: Ptr,
    counters: Ptr,
) -> u32 {
    let (shape, policy, shared, counters) =
        (shape.addr(), policy.addr(), shared.addr(), counters.addr());
    if let Some(index) = find_entry(e, shared, shape, false) {
        let replacement = e.mem.u32(entry_address(e, shared, index) + 4);
        if replacement != 0 {
            return add_reference_and_answer(e, replacement);
        }
    }
    let recursion = Recursion {
        policy,
        shared,
        counters,
    };
    match e.mem.u32(shape + 0xc).wrapping_sub(KIND_LIST) {
        0 => recursion.collapse_list(e, shape),
        2 => {
            let child = e.mem.u32(shape + 0x18);
            recursion.through_child(e, shape, child, |e, collapsed, shape| {
                make_convex_translate(e, collapsed, shape + 0x20)
            })
        }
        3 => {
            let child = e.mem.u32(shape + 0x18);
            recursion.through_child(e, shape, child, |e, collapsed, shape| {
                make_convex_transform_shape(e, collapsed, shape + 0x20)
            })
        }
        6 => {
            let child = e.mem.u32(shape + 0x14);
            recursion.through_child(e, shape, child, |e, collapsed, shape| {
                make_transform_shape(e, collapsed, shape + 0x30)
            })
        }
        _ => add_reference_and_answer(e, shape),
    }
}

// Typed from 00d74850
pub fn collapse_holders(e: &mut Engine, holders: Ptr, policy: Ptr, counters: Ptr) -> u32 {
    let (holders, policy, counters) = (holders.addr(), policy.addr(), counters.addr());
    typed_call!(FAMILY,0x00d7_3400, crate::havok::dispatch_ops::support_96_jump_thunk_passes_both_words_to_the_decomposition::clearing_functions_zero_four_words(e, Ptr::new(counters)));
    e.with_stack(0xc, |e, shared| {
        let shared = shared.addr();
        typed_call!(
            FAMILY,
            0x00d7_4b20,
            crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_build(
                e,
                Ptr::new(shared),
                Ptr::new(holders)
            )
        );
        let mut index = 0i32;
        while index < signed_size(e, holders) {
            let holder = e.mem.u32(e.mem.u32(holders).wrapping_add(index as u32 * 4));
            let old = e.mem.u32(holder + 0x10);
            let new = typed_call!(
                FAMILY,
                0x00d7_4480,
                crate::havok::agent_ops::hkptransformcollapseutil::collapse_shapes_recursively(
                    e,
                    Ptr::new(old),
                    Ptr::new(policy),
                    Ptr::new(shared),
                    Ptr::new(counters)
                )
            );
            remove_reference(e, old);
            e.mem.set_u32(holder + 0x10, new);
            index += 1;
        }
        typed_call!(
            FAMILY,
            0x00d7_4aa0,
            crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_clear(
                e,
                Ptr::new(shared)
            )
        );
    });
    0
}

// Typed from 00d74980
pub fn shared_shapes_get_use_count(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    let this = this.addr();
    match find_entry(e, this, key.addr(), true) {
        Some(index) => {
            let entry = entry_address(e, this, index);
            e.mem.u32(entry + 8)
        }
        None => 0,
    }
}

// Typed from 00d749c0
pub fn shared_shapes_set_replacement(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    replacement: Ptr,
) -> u32 {
    let this = this.addr();
    let replacement = replacement.addr();
    let Some(index) = find_entry(e, this, shape.addr(), true) else {
        return 1;
    };
    add_reference(e, replacement);
    let old = e.mem.u32(entry_address(e, this, index) + 4);
    if old != 0 {
        remove_reference(e, old);
    }
    let entry = entry_address(e, this, index);
    e.mem.set_u32(entry + 4, replacement);
    0
}

// Typed from 00d74aa0
pub fn shared_shapes_clear(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = 0i32;
    let mut offset = 0u32;
    while index < signed_size(e, this) {
        let shape = e.mem.u32(e.mem.u32(this).wrapping_add(offset));
        if shape != 0 {
            remove_reference(e, shape);
        }
        let replacement = e
            .mem
            .u32(e.mem.u32(this).wrapping_add(offset).wrapping_add(4));
        if replacement != 0 {
            remove_reference(e, replacement);
        }
        index += 1;
        offset = offset.wrapping_add(12);
    }
    release_array(e, this, 12);
    e.mem.set_u32(this + 8, NOT_OWNED);
    e.mem.set_u32(this, 0);
}

// Typed from 00d74b20
pub fn shared_shapes_build(e: &mut Engine, this: Ptr, holders: Ptr) -> Ptr {
    let (array, holders) = (this.addr(), holders.addr());
    set_empty_array(e, array);
    let mut index = 0i32;
    while index < signed_size(e, holders) {
        let holder = e.mem.u32(e.mem.u32(holders).wrapping_add(index as u32 * 4));
        let shape = e.mem.u32(holder + 0x10);
        typed_call!(
            FAMILY,
            0x00d7_38f0,
            crate::havok::agent_ops::hkptransformcollapseutil::shared_shapes_add_shape(
                e,
                Ptr::new(array),
                Ptr::new(shape)
            )
        );
        index += 1;
    }
    typed_call!(FAMILY,0x00d7_4a20, crate::havok::object_ops::support_96_elements_below_two_are_released_and_replaced_by_the_last::elements_below_two_are_released_and_replaced_by_the_last(e, Ptr::new(array)));
    this
}

impl Recursion {
    fn collapse(&self, e: &mut Engine, shape: u32) -> u32 {
        typed_call!(
            FAMILY,
            0x00d7_4480,
            crate::havok::agent_ops::hkptransformcollapseutil::collapse_shapes_recursively(
                e,
                Ptr::new(shape),
                Ptr::new(self.policy),
                Ptr::new(self.shared),
                Ptr::new(self.counters)
            )
        )
    }

    /// The case of a shape with one child: the child collapses; when it changed, `rebuild`
    /// `(collapsed child, shape)` makes the new shape that becomes the replacement. Either way
    /// the shape (new or old) then goes through `collapseTransformShape` and the reference
    /// taken for it goes again.
    fn through_child(
        &self,
        e: &mut Engine,
        shape: u32,
        child: u32,
        rebuild: fn(&mut Engine, u32, u32) -> u32,
    ) -> u32 {
        let collapsed = self.collapse(e, child);
        let current = if collapsed == child {
            remove_reference(e, collapsed);
            add_reference(e, shape);
            shape
        } else {
            let replacement = rebuild(e, collapsed, shape);
            remove_reference(e, collapsed);
            set_replacement(e, self.shared, shape, replacement);
            replacement
        };
        let answer = typed_call!(
            FAMILY,
            0x00d7_39f0,
            crate::havok::agent_ops::hkptransformcollapseutil::collapse_transform_shape(
                e,
                Ptr::new(current),
                Ptr::new(self.policy),
                Ptr::new(self.shared),
                Ptr::new(self.counters)
            )
        );
        remove_reference(e, current);
        answer
    }

    /// The case of a list shape: its children collapse one by one. When any changed, a new list
    /// shape (`0x70` bytes) of the results becomes the replacement; otherwise the shape stays.
    fn collapse_list(&self, e: &mut Engine, shape: u32) -> u32 {
        let list = shape + 0x10;
        let count = e.vcall(list, 4, &args![]).i32();
        e.with_stack(0xc, |e, results| {
            let results = results.addr();
            set_empty_array(e, results);
            let mut unchanged = true;
            if count > 0 {
                let mut offset = 0u32;
                let mut remaining = count;
                loop {
                    let children = e.mem.u32(shape + 0x18);
                    let child = e.mem.u32(children.wrapping_add(offset));
                    let collapsed = self.collapse(e, child);
                    array_push_word(e, results, collapsed);
                    if collapsed != child {
                        unchanged = false;
                    }
                    offset = offset.wrapping_add(0x10);
                    remaining -= 1;
                    if remaining == 0 {
                        break;
                    }
                }
            }
            if !unchanged {
                let block = allocate_object(e, 0x70);
                let data = e.mem.u32(results);
                let replacement = e
                    .call(LIST_SHAPE_CONSTRUCT, &args![block, data, count, 1u32])
                    .u32();
                release_results(e, results, count);
                set_replacement(e, self.shared, shape, replacement);
                release_array(e, results, 4);
                return replacement;
            }
            release_results(e, results, count);
            add_reference(e, shape);
            release_array(e, results, 4);
            shape
        })
    }
}
impl Collapse {
    fn transform(&self) -> u32 {
        self.frame + FRAME_TRANSFORM
    }

    fn translation(&self) -> u32 {
        self.frame + FRAME_TRANSLATION
    }

    /// The exit of the shapes that cannot be collapsed: the shape itself, one more reference.
    fn keep_shape(&self, e: &mut Engine) -> u32 {
        add_reference_and_answer(e, self.shape)
    }

    /// The shape gets `replacement` and counter `counter` goes up; the answer is the new shape.
    fn replace_with(&self, e: &mut Engine, replacement: u32, counter: u32) -> u32 {
        set_replacement(e, self.shared, self.shape, replacement);
        bump_counter(e, self.counters, counter);
        replacement
    }

    /// List child (kind 9): unless the policy forbids it (byte flag at `+8`, or `allowed` is
    /// false) a transform shape (`0x70` bytes) is made for each child of the list: the child
    /// under the shape's transform, collapsed on its own. The results become a new list shape,
    /// the replacement of the shape (counter 3).
    fn rebuild_list(&self, e: &mut Engine, allowed: bool) -> u32 {
        if e.mem.u8(self.policy + 8) != 0 || !allowed {
            return self.keep_shape(e);
        }
        bump_counter(e, self.counters, 3);
        let (shape, child) = (self.shape, self.child);
        let list = child + 0x10;
        e.with_stack(0xc, |e, results| {
            let results = results.addr();
            set_empty_array(e, results);
            let count = e.vcall(list, 4, &args![]).i32();
            if count > 0 {
                let mut index = 0i32;
                let mut offset = 0u32;
                loop {
                    let children = e.mem.u32(child + 0x18);
                    let element = e.mem.u32(children.wrapping_add(offset));
                    let wrapper = make_transform_shape(e, element, self.transform());
                    let collapsed = typed_call!(
                        FAMILY,
                        0x00d7_39f0,
                        crate::havok::agent_ops::hkptransformcollapseutil::collapse_transform_shape(
                            e,
                            Ptr::new(wrapper),
                            Ptr::new(self.policy),
                            Ptr::new(self.shared),
                            Ptr::new(self.counters)
                        )
                    );
                    array_push_word(e, results, collapsed);
                    remove_reference(e, wrapper);
                    index += 1;
                    offset = offset.wrapping_add(0x10);
                    let count = e.vcall(list, 4, &args![]).i32();
                    if index >= count {
                        break;
                    }
                }
            }
            let block = allocate_object(e, 0x70);
            let size = e.mem.u32(results + 4);
            let data = e.mem.u32(results);
            let replacement = e
                .call(LIST_SHAPE_CONSTRUCT, &args![block, data, size, 1u32])
                .u32();
            let mut index = 0i32;
            while index < signed_size(e, results) {
                let data = e.mem.u32(results);
                let collapsed = e.mem.u32(data.wrapping_add(index as u32 * 4));
                remove_reference(e, collapsed);
                index += 1;
            }
            set_replacement(e, self.shared, shape, replacement);
            release_array(e, results, 4);
            replacement
        })
    }

    /// Capsule child (kind 5): both end points go through the transform, the radius stays.
    fn capsule_case(&self, e: &mut Engine) -> u32 {
        let (frame, child) = (self.frame, self.child);
        let radius = quiet_bits(e, child + 0x10);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame + FRAME_STRIDED),
                Ptr::new(self.transform()),
                Ptr::new(child + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame + FRAME_PLANE),
                Ptr::new(self.transform()),
                Ptr::new(child + 0x30)
            )
        );
        let block = allocate_object(e, 0x40);
        let capsule = e
            .call(
                CAPSULE_SHAPE_CONSTRUCT,
                &args![block, frame + FRAME_STRIDED, frame + FRAME_PLANE, radius],
            )
            .u32();
        self.replace_with(e, capsule, 0)
    }

    /// Cylinder child (kind 2): both end points go through the transform; the cylinder radius
    /// (`00d571a0`) and the convex radius (`+0x10`) stay.
    fn cylinder_case(&self, e: &mut Engine) -> u32 {
        let (frame, child) = (self.frame, self.child);
        let cylinder_radius = x87_quiet(typed_call!(
            FAMILY,
            0x00d5_71a0,
            crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(
                e,
                Ptr::new(child)
            )
        ));
        let radius = quiet_bits(e, child + 0x10);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame + FRAME_STRIDED),
                Ptr::new(self.transform()),
                Ptr::new(child + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(frame + FRAME_PLANE),
                Ptr::new(self.transform()),
                Ptr::new(child + 0x30)
            )
        );
        let block = allocate_object(e, 0x60);
        let cylinder = typed_call!(
            FAMILY,
            0x00d5_7aa0,
            crate::havok::link_ops::hkpcylindershape::hkp_cylinder_shape_constructor(
                e,
                Ptr::new(block),
                frame + FRAME_STRIDED,
                frame + FRAME_PLANE,
                cylinder_radius,
                f32::from_bits(radius)
            )
        )
        .addr();
        self.replace_with(e, cylinder, 0)
    }

    /// Box child (kind 4) under a transform whose rotation is orthonormal and not the
    /// identity: when every column holds one entry of magnitude 1 (within 0.0001) and the
    /// others 0, the rotation is a permutation of the axes, and a new box (radius 0.05) with the
    /// half extents permuted replaces the shape; a translation of 0.0001 or more is kept by a
    /// convex translate around the box. Any other rotation falls to `matrix_case`.
    fn box_case(&self, e: &mut Engine, epsilon: u32) -> u32 {
        let (frame, child) = (self.frame, self.child);
        let orthonormal = comparison_holds(
            e,
            MATRIX3_IS_ORTHONORMAL,
            &args![self.transform(), frame + 0x43, epsilon],
        );
        if !orthonormal {
            return self.matrix_case(e);
        }
        let valid = comparison_holds(e, MATRIX3_IS_OK, &args![self.transform(), frame + 0x42]);
        if !valid {
            return self.matrix_case(e);
        }
        let identity = comparison_holds(
            e,
            MATRIX3_IS_APPROX_EQUAL,
            &args![self.transform(), frame + 0x3b, IDENTITY_TRANSFORM, epsilon],
        );
        if identity {
            return self.matrix_case(e);
        }
        let tolerance = e.mem.f64(AXIS_TOLERANCE);
        // The axis each row of the rotation picks, filled in while the columns are scanned. An
        // orthonormal rotation fills all three; for any other the exe would read the stack.
        let picks = frame + FRAME_STRIDED;
        let mut column = self.transform();
        for outer in 0..3u32 {
            let mut found = false;
            for inner in 0..3u32 {
                let magnitude = e.mem.f32(column + 4 * inner).abs();
                let near_zero = f64::from(magnitude) < tolerance;
                let near_one = f64::from((magnitude - 1.0).abs()) < tolerance;
                if near_one {
                    e.mem.set_u32(picks + 4 * inner, outer);
                    found = true;
                } else if !near_zero {
                    // An entry that is neither 0 nor 1: the scan of this column stops here.
                    return self.matrix_case(e);
                }
            }
            if !found {
                return self.matrix_case(e);
            }
            let by_y = e.mem.f32(column + 4).abs();
            let by_x = e.mem.f32(column).abs();
            let by_z = e.mem.f32(column + 8).abs();
            let total = (by_y + by_x) + by_z;
            let within = f64::from(total) - 1.0 < tolerance;
            if !within {
                return self.matrix_case(e);
            }
            column += 0x10;
        }
        let extent =
            |e: &Engine, row: u32| e.mem.u32(child + 0x20 + 4 * e.mem.u32(picks + 4 * row));
        let half_extents = [
            extent(e, 0),
            extent(e, 1),
            extent(e, 2),
            e.mem.u32(ZERO_F32),
        ];
        store_bits(e, frame + FRAME_COPY, half_extents);
        let block = allocate_object(e, 0x30);
        let radius = quiet_bits(e, BOX_RADIUS);
        let new_box = e
            .call(
                BOX_SHAPE_CONSTRUCT,
                &args![block, frame + FRAME_COPY, radius],
            )
            .u32();
        let translation = load_vec(e, self.translation());
        let length = sum3(mul(translation, translation)).sqrt();
        if f64::from(length) < tolerance {
            return self.replace_with(e, new_box, 0);
        }
        let wrapper = make_convex_translate(e, new_box, self.translation());
        remove_reference(e, new_box);
        self.replace_with(e, wrapper, 2)
    }

    /// Convex vertices child (kind 6): the vertices go through the transform, the plane
    /// equations are rotated and their offsets moved by the translation, and a new convex
    /// vertices shape (`0x70` bytes, the old radius) replaces the shape.
    fn convex_vertices_case(&self, e: &mut Engine) -> u32 {
        let (frame, child) = (self.frame, self.child);
        let vertices = frame + FRAME_VERTICES;
        set_empty_array(e, vertices);
        typed_call!(FAMILY,0x00d5_9200, crate::havok::dispatch_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_get_original_vertices(e, Ptr::new(child), Ptr::new(vertices)));
        let columns = [
            load_vec(e, self.transform()),
            load_vec(e, self.transform() + 0x10),
            load_vec(e, self.transform() + 0x20),
            load_vec(e, self.translation()),
        ];
        // The loop runs from the last vertex to the first and tests after the body, so an
        // empty array is read one vertex before its start, as the exe does.
        let mut remaining = (e.mem.u32(vertices + 4) as i32).wrapping_sub(1);
        let mut address = (remaining as u32)
            .wrapping_shl(4)
            .wrapping_add(e.mem.u32(vertices));
        loop {
            let vertex = load_vec(e, address);
            let by_xy = add(
                mul(splat(vertex, 1), columns[1]),
                mul(splat(vertex, 0), columns[0]),
            );
            let by_z = add(mul(splat(vertex, 2), columns[2]), columns[3]);
            store_vec(e, address, add(by_xy, by_z));
            remaining = remaining.wrapping_sub(1);
            address = address.wrapping_sub(0x10);
            if remaining < 0 {
                break;
            }
        }
        let strided = frame + FRAME_STRIDED;
        let data = e.mem.u32(vertices);
        let size = e.mem.u32(vertices + 4);
        e.mem.set_u32(strided, data);
        e.mem.set_u32(strided + 4, size);
        e.mem.set_u32(strided + 8, 0x10);
        let source = typed_call!(FAMILY,0x00d5_8d50, crate::havok::sdk::hkpconvexverticesshape::hkp_convex_vertices_shape_get_plane_equations(e, Ptr::new(child))).addr();
        let planes = frame + FRAME_PLANES;
        set_empty_array(e, planes);
        let plane_count = e.mem.u32(source + 4) as i32;
        let allocator = allocator(e);
        let capacity = (e.mem.u32(planes + 8) & CAPACITY_MASK) as i32;
        if capacity < plane_count {
            let wanted = capacity.wrapping_add(capacity).max(plane_count);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(planes),
                    wanted,
                    0x10u32 as i32
                )
            );
        }
        copy_vec(e, self.translation(), frame + FRAME_COPY);
        e.mem.set_u32(planes + 4, plane_count as u32);
        if e.mem.u32(source + 4) as i32 > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let plane = e.mem.u32(source).wrapping_add(offset);
                copy_vec(e, plane, frame + FRAME_PLANE);
                let distance = e.mem.f32(frame + FRAME_PLANE + 0xc);
                let moved = mul(
                    load_vec(e, frame + FRAME_PLANE),
                    load_vec(e, frame + FRAME_COPY),
                );
                let adjusted = x87_quiet(distance) - sum3(moved);
                typed_call!(
                    FAMILY,
                    0x00c7_f700,
                    crate::havok::maths::set_rotated_dir(
                        e,
                        Ptr::new(frame + FRAME_PLANE),
                        Ptr::new(self.transform()),
                        Ptr::new(frame + FRAME_PLANE)
                    )
                );
                e.mem.set_u32(
                    frame + FRAME_PLANE + 0xc,
                    x87_quiet_bits(adjusted.to_bits()),
                );
                let out = e.mem.u32(planes);
                copy_vec(e, frame + FRAME_PLANE, out.wrapping_add(offset));
                index += 1;
                offset = offset.wrapping_add(0x10);
                if index >= e.mem.u32(source + 4) as i32 {
                    break;
                }
            }
        }
        let block = allocate_object(e, 0x70);
        let radius = quiet_bits(e, child + 0x10);
        let shape = typed_call!(
            FAMILY,
            0x00d5_9bd0,
            crate::havok::service_ops::hkpconvexverticesshape::hkp_convex_vertices_shape_ctor(
                e,
                Ptr::new(block),
                Ptr::new(strided),
                Ptr::new(planes),
                f32::from_bits(radius)
            )
        )
        .addr();
        let answer = self.replace_with(e, shape, 0);
        release_array(e, planes, 0x10);
        e.mem.set_u32(planes, 0);
        e.mem.set_u32(planes + 8, NOT_OWNED);
        release_array(e, vertices, 0x10);
        answer
    }

    /// What is left for the kinds without a case of their own (and for every case that could
    /// not be collapsed): a sphere, cylinder, box, capsule, convex vertices or kind-0x12 child
    /// under a transform with the identity rotation is wrapped in a convex translate (counter
    /// 2), unless the shape is itself a convex translate; a transform shape (kind 0xf) becomes
    /// a convex transform shape (counter 2); anything else is kept.
    fn matrix_case(&self, e: &mut Engine) -> u32 {
        // The exe checks `kind - 1 <= 0x11` and then a table of bytes; the kinds it picks are
        // the sphere (1), cylinder (2), box (4), capsule (5), convex vertices (6) and 0x12.
        let picked = matches!(self.child_type, 1 | 2 | 4 | 5 | 6 | 0x12);
        if !picked {
            return self.keep_shape(e);
        }
        let frame = self.frame;
        let epsilon = quiet_bits(e, EPSILON);
        typed_call!(
            FAMILY,
            0x00cd_4e00,
            crate::havok::maths::matrix_approximately_equal(
                e,
                Ptr::new(self.transform()),
                Ptr::new(frame + FRAME_FLAG),
                Ptr::new(IDENTITY_TRANSFORM),
                f32::from_bits(epsilon)
            )
        );
        let identity_rotation = e.mem.u8(frame + FRAME_FLAG) != 0;
        if identity_rotation && self.shape_type != KIND_CONVEX_TRANSLATE {
            let wrapper = make_convex_translate(e, self.child, self.translation());
            return self.replace_with(e, wrapper, 2);
        }
        if self.shape_type != KIND_TRANSFORM {
            return self.keep_shape(e);
        }
        let replacement = make_convex_transform_shape(e, self.child, self.transform());
        self.replace_with(e, replacement, 2)
    }
}
const AXIS_TOLERANCE: u32 = 0x0103_2980;
const BOX_RADIUS: u32 = 0x011b_153c;
const BOX_SHAPE_CONSTRUCT: u32 = 0x00c9_ddb0;
const CAPSULE_SHAPE_CONSTRUCT: u32 = 0x00d2_2590;
const FRAME_COPY: u32 = 0xb0;
const FRAME_PLANE: u32 = 0x60;
const FRAME_PLANES: u32 = 0x24;
const FRAME_STRIDED: u32 = 0x50;
const FRAME_VERTICES: u32 = 0x44;
const LIST_SHAPE_CONSTRUCT: u32 = 0x00cf_5640;
const MATRIX3_IS_APPROX_EQUAL: u32 = 0x00cd_4e00;
const MATRIX3_IS_OK: u32 = 0x00cb_2d70;
const MATRIX3_IS_ORTHONORMAL: u32 = 0x00cb_2e70;
fn release_results(e: &mut Engine, results: u32, count: i32) {
    let mut index = 0i32;
    while index < count {
        let data = e.mem.u32(results);
        let collapsed = e.mem.u32(data.wrapping_add(index as u32 * 4));
        remove_reference(e, collapsed);
        index += 1;
    }
}
use super::{load_vec, mul, Vec4};
const ZERO_F32: u32 = 0x0101_1d78;
fn add(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    [v[usize::from(lane)]; 4]
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
