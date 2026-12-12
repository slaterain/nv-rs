use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_ELEMENTS: u32 = 0x00c7_f900;
const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
const CAST: u32 = 0x0065_3290;
const TYPE_HOLDER: u32 = 0x0120_43f8;
fn child_at(e: &Engine, children: u32, index: u32) -> u32 {
    let array = e.mem.u32(children + 0xa0);
    e.mem.u32(array + index * 4)
}
fn child_count(e: &Engine, children: u32) -> u32 {
    u32::from(e.mem.u16(children + 0xa6))
}
#[allow(clippy::too_many_arguments)] // Matches the layout of the solver or track inputs.
fn ray_test(
    e: &mut Engine,
    node: u32,
    ray: u32,
    best: u32,
    flag: u32,
    holder: u32,
    wrapper: u32,
    frame: u32,
) {
    let body = e.mem.u32(wrapper + 8);
    let filter = if body != 0 && body.wrapping_add(0x10) != 0 {
        e.mem.u32(body.wrapping_add(0x10) + 0x1c)
    } else {
        0
    };
    let kind = filter & 0x7f;
    if kind != 8 && kind != 0x1d {
        return;
    }
    let layer = (filter >> 8) & 0x1f;
    if layer == 1 {
        if flag.to_le_bytes()[0] != 0 {
            return;
        }
    } else if layer.wrapping_sub(2) > 0xe {
        return;
    }
    let query = e.call(QUERY_SHAPE, &args![wrapper]).u32();
    if query == 0 {
        return;
    }
    let shape = e.call(CAST_CDECL, &args![TYPE_RAY_SHAPE, query]).u32();
    if shape == 0 {
        return;
    }
    e.vcall(wrapper, 0xf4, &args![frame + 0x20]);
    if e.call(CAST_TEST, &args![TYPE_SCALED_HOLDER, holder]).bool() {
        let scaled = e.call(IS_SCALED, &args![wrapper]).bool();
        let scale = e.mem.u32(holder + 0x18);
        if !scaled || scale == 1.0f32.to_bits() {
            e.call(NI_TO_HAVOK, &args![frame + 0x20, node + 0x68]);
            if e.call(CAST_TEST, &args![TYPE_TRANSFORMED, wrapper]).bool() {
                copy_bytes(e, frame + 0x80, frame + 0x20, 0x40);
                typed_call!(
                    FAMILY,
                    0x00cb_2d90,
                    crate::havok::maths::rotation_from_quaternion(
                        e,
                        Ptr::new(frame + 0xc0),
                        Ptr::new(wrapper + 0x20)
                    )
                );
                copy_bytes(e, frame + 0xf0, wrapper + 0x30, 0x10);
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(frame + 0x20),
                        Ptr::new(frame + 0x80),
                        Ptr::new(frame + 0xc0)
                    )
                );
            }
        }
    } else {
        e.vcall(wrapper, 0xf4, &args![frame + 0x20]);
    }
    if !e
        .call(RAY_CAST, &args![shape, ray, frame + 0x20, frame + 0x60])
        .bool()
    {
        return;
    }
    if e.mem.u32(best) != 0 {
        let current = f32::from_bits(x87_quiet_bits(e.mem.u32(best + 0x2c)));
        let new = f32::from_bits(x87_quiet_bits(e.mem.u32(frame + 0x7c)));

        if new.partial_cmp(&current) != Some(std::cmp::Ordering::Less) {
            return;
        }
    }
    e.mem.set_u32(best, wrapper);
    copy_bytes(e, best + 0x10, frame + 0x60, 0x10);
    copy_bytes(e, best + 0x20, frame + 0x70, 0x10);
}
const CAST_CDECL: u32 = 0x0065_3270;
const CAST_TEST: u32 = 0x0043_b300;
const IS_SCALED: u32 = 0x008c_ffa0;
const NI_TO_HAVOK: u32 = 0x0056_df80;
const QUERY_SHAPE: u32 = 0x004a_e6a0;
const RAY_CAST: u32 = 0x00ca_b3c0;
const TYPE_RAY_SHAPE: u32 = 0x0126_832c;
const TYPE_SCALED_HOLDER: u32 = 0x0126_7e64;
const TYPE_TRANSFORMED: u32 = 0x0126_83c8;
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}
const NO_OP: u32 = 0x00a2_9680;
const ZERO_VECTOR: u32 = 0x0126_7e30;
fn wrapper_of(e: &mut Engine, node: u32) -> u32 {
    let tracker = e.mem.u32(node + 0x1c);
    if tracker == 0 {
        return 0;
    }
    let holder = e.call(CAST, &args![tracker, TYPE_HOLDER]).u32();
    if holder == 0 {
        return 0;
    }
    e.mem.u32(holder + 0x10)
}
fn mulps_lane(dest: u32, source: u32) -> u32 {
    let quiet_bit = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet_bit
    } else if f32::from_bits(source).is_nan() {
        source | quiet_bit
    } else {
        (f32::from_bits(dest) * f32::from_bits(source)).to_bits()
    }
}
const SET_FILTER_INFO: u32 = 0x0062_6cb0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LIST_ASSIGN: u32 = 0x006e_5cc0;
const LIST_NODE_DESTRUCT: u32 = 0x004e_e840;
const POOL_FREE: u32 = 0x00aa_4060;
const POOL_OBJECT: u32 = 0x011f_6238;
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let count = e.mem.u32(array + 4);
    if count == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let count = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
}
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00c7f970
pub fn array_reallocation_follows_the_three_cases(
    e: &mut Engine,
    this: Ptr,
    new_capacity: u32,
    count: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(me + 4);
    if data == 0 {
        let block = e.vcall(me, 4, &args![new_capacity]).u32();
        e.mem.set_u32(me + 0xc, new_capacity);
        e.mem.set_u32(me + 4, block);
        return;
    }
    if count == e.mem.u32(me + 0xc) {
        let block = e.vcall(me, 0xc, &args![data, new_capacity]).u32();
        e.mem.set_u32(me + 4, block);
        return;
    }
    let block = e.vcall(me, 4, &args![new_capacity]).u32();
    // 00c7f9ae: `00c7f900` is stdcall (RET 0xc) and does not read ECX.
    e.call(COPY_ELEMENTS, &args![block, data, count]);
    let old = e.mem.u32(me + 4);
    e.vcall(me, 8, &args![old]);
    e.mem.set_u32(me + 4, block);
}

// Typed from 00c7f9e0
pub fn stiff_spring_constructor_chains_the_vtables_and_counts(
    e: &mut Engine,
    this: Ptr,
    cinfo: u32,
) -> u32 {
    let me = this.addr();
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me, VTABLE_CONSTRAINT);
    let count = e.global::<u32>(COUNT_CONSTRAINT);
    e.set_global(COUNT_CONSTRAINT, count.wrapping_add(1));
    e.mem.set_u32(me, VTABLE_STIFF_SPRING);
    let field = if cinfo == 0 { 0 } else { cinfo + 4 };
    e.call(CONSTRAINT_INIT, &args![this, field]);
    let count = e.global::<u32>(COUNT_STIFF_SPRING);
    e.set_global(COUNT_STIFF_SPRING, count.wrapping_add(1));
    me
}

// Typed from 00c7fb50
pub fn chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(
    e: &mut Engine,
    object: Ptr,
) -> u32 {
    let mut current = object.addr();
    if current == 0 {
        return 0;
    }
    loop {
        let count = i32::from(e.mem.u16(current + 0xb0));
        if count == 0 {
            return current;
        }
        let mut all_eleven = true;
        let mut index = 0;
        let mut offset = 0u32;
        while all_eleven {
            let entries = e.mem.u32(current + 0xac);
            let entry = e.mem.u32(entries + offset);
            let inner = e.mem.u32(entry + 0xc);
            let kind = e.vcall(inner, 0x20, &args![]).u32();
            let total = i32::from(e.mem.u16(current + 0xb0));
            all_eleven = kind == 0xb;
            index += 1;
            offset += 0x30;
            if index >= total {
                break;
            }
        }
        if all_eleven {
            return current;
        }
        let mut index = 0;
        let mut offset = 0u32;
        let entry = loop {
            let total = i32::from(e.mem.u16(current + 0xb0));
            if index >= total {
                return current;
            }
            let entries = e.mem.u32(current + 0xac);
            let entry = e.mem.u32(entries + offset);
            let inner = e.mem.u32(entry + 0xc);
            if e.vcall(inner, 0x20, &args![]).u32() != 0xb {
                let kind = e.vcall(inner, 0x20, &args![]).u32();
                if kind != 0xc {
                    break entry;
                }
                let flag_index = u32::from(e.mem.u16(inner + 0x1c));
                let table = e.mem.u32(e.mem.u32(entry + 0x30) + 0x1c);
                if e.mem.u8(flag_index + table) == 0 {
                    break entry;
                }
            }
            index += 1;
            offset += 0x30;
        };
        let first = e.mem.u32(entry + 0x14);
        let next = if first == current {
            e.mem.u32(entry + 0x18)
        } else {
            first
        };
        current = next;
        if current == 0 {
            return 0;
        }
    }
}

// Typed from 00c7fcc0
pub fn ray_test_keeps_the_nearest_hit(
    e: &mut Engine,
    node: Ptr,
    ray: u32,
    best: Ptr,
    flag: u32,
) -> bool {
    visit_ray_test_keeps_the_nearest_hit(e, node, ray, best, flag)
}

fn visit_ray_test_keeps_the_nearest_hit(
    e: &mut Engine,
    node: Ptr,
    ray: u32,
    best: Ptr,
    flag: u32,
) -> bool {
    let me = node.addr();
    if me == 0 {
        return false;
    }
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let holder = e.call(CAST, &args![tracker, TYPE_HOLDER]).u32();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                e.with_stack(0x100, |e, frame| {
                    ray_test(e, me, ray, best.addr(), flag, holder, wrapper, frame.addr());
                });
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    let mut result = false;
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            result |= visit_ray_test_keeps_the_nearest_hit(e, Ptr::new(child), ray, best, flag);
            index += 1;
        }
    }
    result
}

// Typed from 00c7ff40
pub fn layer_search_finds_the_first_wrapper_with_the_layer(
    e: &mut Engine,
    object: Ptr,
    layer: u32,
) -> u32 {
    visit_layer_search_finds_the_first_wrapper_with_the_layer(e, object, layer)
}

fn visit_layer_search_finds_the_first_wrapper_with_the_layer(
    e: &mut Engine,
    object: Ptr,
    layer: u32,
) -> u32 {
    let me = object.addr();
    if me == 0 {
        return 0;
    }
    if e.mem.u32(me + 0x1c) != 0 {
        let holder = e
            .call(CAST, &args![e.mem.u32(me + 0x1c), TYPE_HOLDER])
            .u32();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                let body = e.mem.u32(wrapper + 8);
                let filter = if body == 0 || body.wrapping_add(0x10) == 0 {
                    0
                } else {
                    e.mem.u32(body.wrapping_add(0x10) + 0x1c)
                };
                if (filter >> 8) & 0x1f == layer {
                    return wrapper;
                }
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    let mut found = 0;
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            found = visit_layer_search_finds_the_first_wrapper_with_the_layer(
                e,
                Ptr::new(child),
                layer,
            );
            index += 1;
            if found != 0 {
                break;
            }
        }
    }
    found
}

// Typed from 00c7ffd0
pub fn reads_the_word_at_8_for_kind_9(e: &mut Engine, object: Ptr) -> u32 {
    let mut holder = e.mem.u32(object.addr() + 0xc);
    if holder == 0 {
        holder = object.addr();
    }
    if holder == 0 {
        return 0;
    }
    let inner = e.mem.u32(holder);
    let kind = e.mem.u32(inner + 0xc);
    if kind == 8 || kind == 10 {
        let result = e.vcall(inner, 0x10, &args![]).u32();
        if result == 0 || result == 0x10 {
            return 0;
        }
        return e.mem.u32(result.wrapping_sub(8));
    }
    if inner != 0 && kind == 9 {
        return e.mem.u32(inner + 8);
    }
    0
}

// Typed from 00c802d0
pub fn bhk_util_functions_find_next_collision_object(e: &mut Engine, object: Ptr) -> u32 {
    visit_bhk_util_functions_find_next_collision_object(e, object)
}

fn visit_bhk_util_functions_find_next_collision_object(e: &mut Engine, object: Ptr) -> u32 {
    let me = object.addr();
    let mut found = e.mem.u32(me + 0x1c);
    if found != 0 {
        return found;
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return found;
    }
    let mut index = 0;
    while index < child_count(e, children) && found == 0 {
        let child = child_at(e, children, index);
        if child != 0 {
            found = visit_bhk_util_functions_find_next_collision_object(e, Ptr::new(child));
        }
        index += 1;
    }
    found
}

// Typed from 00c80330
pub fn bhk_util_functions_set_c_o_use_vel(e: &mut Engine, flag: u32, object: Ptr) {
    visit_bhk_util_functions_set_c_o_use_vel(e, flag, object)
}

fn visit_bhk_util_functions_set_c_o_use_vel(e: &mut Engine, flag: u32, object: Ptr) {
    let me = object.addr();
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let word = e.mem.u16(tracker + 0xc);
        e.mem.set_u16(
            tracker + 0xc,
            if flag.to_le_bytes()[0] != 0 {
                word | 0x20
            } else {
                word & 0xffdf
            },
        );
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        if child != 0 {
            visit_bhk_util_functions_set_c_o_use_vel(e, flag, Ptr::new(child));
        }
        index += 1;
    }
}

// Typed from 00c803a0
pub fn bhk_util_functions_damp_bodies_velocity(e: &mut Engine, object: Ptr, scale: f32) {
    visit_bhk_util_functions_damp_bodies_velocity(e, object, scale)
}

fn visit_bhk_util_functions_damp_bodies_velocity(e: &mut Engine, object: Ptr, scale: f32) {
    let me = object.addr();
    if me == 0 {
        return;
    }
    let scale_bits = scale.to_bits();
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let body = e.mem.u32(wrapper + 8);
        let linear = if body != 0 { body + 0x1b0 } else { ZERO_VECTOR };
        let angular = if body != 0 { body + 0x1c0 } else { ZERO_VECTOR };
        e.with_stack(0x30, |e, frame| {
            let frame = frame.addr();
            for lane in 0..4 {
                let first = mulps_lane(scale_bits, e.mem.u32(linear + lane * 4));
                e.mem.set_u32(frame + 0x10 + lane * 4, first);
                let second = mulps_lane(scale_bits, e.mem.u32(angular + lane * 4));
                e.mem.set_u32(frame + 0x20 + lane * 4, second);
            }
            if body != 0 {
                e.call(NO_OP, &args![wrapper]);
                typed_call!(
                    FAMILY,
                    0x0056_16d0,
                    crate::havok::keyframe::rigid_set_linear_velocity(
                        e,
                        Ptr::new(body),
                        Ptr::new(frame + 0x10)
                    )
                );
                e.call(NO_OP, &args![wrapper]);
            }
            let body = e.mem.u32(wrapper + 8);
            if body != 0 {
                e.call(NO_OP, &args![wrapper]);
                typed_call!(
                    FAMILY,
                    0x0056_1800,
                    crate::havok::keyframe::rigid_set_angular_velocity(
                        e,
                        Ptr::new(body),
                        Ptr::new(frame + 0x20)
                    )
                );
                e.call(NO_OP, &args![wrapper]);
            }
        });
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        let passed = f32::from_bits(x87_quiet_bits(scale_bits));
        visit_bhk_util_functions_damp_bodies_velocity(e, Ptr::new(child), passed);
        index += 1;
    }
}

// Typed from 00c804d0
pub fn filter_word_low_bits_are_replaced(e: &mut Engine, object: Ptr, value: u32) {
    visit_filter_word_low_bits_are_replaced(e, object, value)
}

fn visit_filter_word_low_bits_are_replaced(e: &mut Engine, object: Ptr, value: u32) {
    let me = object.addr();
    if me == 0 {
        return;
    }
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let holder = e.call(CAST, &args![tracker, TYPE_HOLDER]).u32();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                let body = e.mem.u32(wrapper + 8);
                let current = if body != 0 && body.wrapping_add(0x10) != 0 {
                    e.mem.u32(body.wrapping_add(0x10) + 0x1c)
                } else {
                    0
                };
                let word = ((current ^ value) & 0x7f) ^ current;
                e.call(SET_FILTER_INFO, &args![wrapper, word]);
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        visit_filter_word_low_bits_are_replaced(e, Ptr::new(child), value);
        index += 1;
    }
}

// Typed from 00c80570
pub fn list_removal_handles_middle_head_and_sole_nodes(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    let item = e.mem.u32(slot.addr());
    if item == 0 {
        return;
    }
    let next = e.mem.u32(me + 4);
    if next == 0 && e.mem.u32(me) == 0 {
        return;
    }
    let mut node = me;
    let mut previous = me;
    while e.mem.u32(node) != item {
        previous = node;
        node = e.mem.u32(node + 4);
        if node == 0 {
            return;
        }
    }
    if node == me {
        if next != 0 {
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(me + 4, after);
            e.call(LIST_ASSIGN, &args![me, next]);
            e.mem.set_u32(next + 4, 0);
            e.call(LIST_NODE_DESTRUCT, &args![next]);
            e.call(POOL_FREE, &args![POOL_OBJECT, next]);
            return;
        }
        let held = e.mem.u32(me);
        if held == 0 {
            return;
        }
        if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![held + 4]).u32() == 0 {
            e.vcall(held, 4, &args![]);
        }
        e.mem.set_u32(me, 0);
        return;
    }
    let after = e.mem.u32(node + 4);
    e.mem.set_u32(previous + 4, after);
    e.mem.set_u32(node + 4, 0);
    e.call(LIST_NODE_DESTRUCT, &args![node]);
    e.call(POOL_FREE, &args![POOL_OBJECT, node]);
}

// Typed from 00c80930
pub fn bhk_util_functions_gather_rigid_bodies(e: &mut Engine, node: Ptr, array: Ptr) {
    visit_bhk_util_functions_gather_rigid_bodies(e, node, array)
}

fn visit_bhk_util_functions_gather_rigid_bodies(e: &mut Engine, node: Ptr, array: Ptr) {
    let me = node.addr();
    if me == 0 {
        return;
    }
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let body = e.mem.u32(wrapper + 8);
        push_word(e, array.addr(), body);
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        visit_bhk_util_functions_gather_rigid_bodies(e, Ptr::new(child), array);
        index += 1;
    }
}

// Typed from 00c80a30
pub fn bs_simple_list_ni_pointer_bhk_serializable_add_head(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    if e.mem.u32(slot.addr()) == 0 {
        return;
    }
    if e.mem.u32(me) == 0 {
        e.call(LIST_ASSIGN, &args![me, slot]);
        return;
    }
    let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 8u32]).u32();
    let mut node = 0;
    if block != 0 {
        let head = e.mem.u32(me);
        e.mem.set_u32(block, head);
        if head != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![head + 4]);
        }
        e.mem.set_u32(block + 4, 0);
        node = block;
    }
    let next = e.mem.u32(me + 4);
    e.mem.set_u32(node + 4, next);
    e.mem.set_u32(me + 4, node);
    e.call(LIST_ASSIGN, &args![me, slot]);
}

// Typed from 00c80aa0
pub fn bs_simple_list_ni_pointer_bhk_serializable_add_tail(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    let item = e.mem.u32(slot.addr());
    if item == 0 {
        return;
    }
    let mut last = me;
    while e.mem.u32(last + 4) != 0 {
        last = e.mem.u32(last + 4);
    }
    if e.mem.u32(last) == 0 {
        e.call(LIST_ASSIGN, &args![last, slot]);
        return;
    }
    let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 8u32]).u32();
    if block == 0 {
        e.mem.set_u32(last + 4, 0);
        return;
    }
    let item = e.mem.u32(slot.addr());
    e.mem.set_u32(block, item);
    if item != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![item + 4]);
    }
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(last + 4, block);
}
