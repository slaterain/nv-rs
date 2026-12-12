use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn child_at(e: &Engine, children: u32, index: u32) -> u32 {
    let array = e.mem.u32(children + 0xa0);
    e.mem.u32(array + index * 4)
}
fn child_count(e: &Engine, children: u32) -> u32 {
    u32::from(e.mem.u16(children + 0xa6))
}
fn constraint_step(e: &mut Engine, cell: u32, item: u32) {
    let mut rtti = e.vcall(item, 8, &args![]).u32();
    let mut is_constraint = false;
    while rtti != 0 {
        if rtti == TYPE_CONSTRAINT {
            is_constraint = true;
            break;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    if !is_constraint {
        return;
    }
    let data = constraint_data(e, item);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    match kind.wrapping_sub(2) {
        0 | 5 | 11 => {
            let havok = e.mem.u32(item + 8);
            if e.mem.u32(havok + 8) == 0 {
                let id = first_body_id(e, item);
                e.vcall(item, 0x9c, &args![id]);
            }
            let havok = e.mem.u32(item + 8);
            if e.mem.u32(havok + 8) != 0 {
                let inner = e.mem.u32(havok + 8);
                e.call(ENABLE_CONSTRAINT, &args![havok, inner]);
            }
        }
        6 => {
            let first = e.vcall(item, 0xcc, &args![]).u32();
            if first != 0 {
                let object = e.mem.u32(first + 0xc);
                if object != 0 {
                    let id_holder = e.vcall(object, 0x94, &args![]).u32();
                    let id = if id_holder != 0 {
                        e.mem.u32(id_holder + 0x350)
                    } else {
                        0
                    };
                    e.call(ATTACH_BODY, &args![id, item]);
                }
            }
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![item + 4]);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                typed_call!(FAMILY,0x00c8_0570, crate::havok::dispatch_ops::bhkutilfunctions::list_removal_handles_middle_head_and_sole_nodes(e, Ptr::new(cell), slot));
            });
            if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![item + 4]).u32() == 0 {
                e.vcall(item, 4, &args![]);
            }
        }
        _ => {}
    }
}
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
const ATTACH_BODY: u32 = 0x0053_80d0;
const CAST: u32 = 0x0065_3290;
const ENABLE_CONSTRAINT: u32 = 0x00ce_0020;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const TYPE_CONSTRAINT: u32 = 0x0126_818c;
const TYPE_HOLDER: u32 = 0x0120_43f8;
fn constraint_data(e: &Engine, constraint: u32) -> u32 {
    let havok = e.mem.u32(constraint + 8);
    if havok != 0 {
        return e.mem.u32(havok + 0xc);
    }
    let other = e.mem.u32(constraint + 0xc);
    if other != 0 {
        e.mem.u32(other)
    } else {
        0
    }
}
fn first_body_id(e: &mut Engine, constraint: u32) -> u32 {
    let first = e.vcall(constraint, 0xcc, &args![]).u32();
    let object = if first != 0 {
        e.mem.u32(first + 0xc)
    } else {
        0
    };
    let id_holder = e.vcall(object, 0x94, &args![]).u32();
    if id_holder != 0 {
        e.mem.u32(id_holder + 0x350)
    } else {
        0
    }
}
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
fn replace_one(e: &mut Engine, cell: u32, item: u32, frame: u32) {
    let constraint = e.call(CAST, &args![item, TYPE_CONSTRAINT]).u32();
    if constraint == 0 {
        return;
    }
    let data = constraint_data(e, constraint);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    let (first, second) = match kind {
        2 | 7 => {
            copy_bytes(e, frame + 0x44, data + 0x50, 0x10);
            copy_bytes(e, frame + 0x54, data + 0x90, 0x10);
            (body_of(e, constraint, 0xcc), body_of(e, constraint, 0xd0))
        }
        13 => {
            let wrapped = typed_call!(
                FAMILY,
                0x00cd_f6c0,
                crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                    e,
                    Ptr::new(data)
                )
            )
            .addr();
            let mut kept = 0;
            let mut second = 0;
            if e.vcall(wrapped, 0x20, &args![]).u32() == 7 {
                copy_bytes(e, frame + 0x44, wrapped + 0x50, 0x10);
                copy_bytes(e, frame + 0x54, wrapped + 0x90, 0x10);
                kept = body_of(e, constraint, 0xcc);
                second = body_of(e, constraint, 0xd0);
            }
            if e.vcall(wrapped, 0x20, &args![]).u32() == 2 {
                copy_bytes(e, frame + 0x44, wrapped + 0x50, 0x10);
                copy_bytes(e, frame + 0x54, wrapped + 0x90, 0x10);
                (body_of(e, constraint, 0xcc), body_of(e, constraint, 0xd0))
            } else {
                (kept, second)
            }
        }
        _ => return,
    };
    if first == 0 || second == 0 {
        return;
    }
    let cinfo = frame + 0x24;
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 1);
    e.mem.set_u32(cinfo + 0xc, 0);
    e.mem.set_u32(cinfo + 0x10, 0);
    e.mem.set_u32(cinfo, VTABLE_STIFF_SPRING_CINFO);
    typed_call!(FAMILY,0x00cc_5ae0, crate::havok::state_ops::bhkstiffspringconstraint::hk_stiff_spring_constraint_cinfo_create_data(e, Ptr::new(cinfo)));
    let spring = e.mem.u32(cinfo + 4);
    let body_a = e.mem.u32(first + 8);
    let body_b = e.mem.u32(second + 8);
    e.mem.set_u32(cinfo + 0xc, body_a);
    e.mem.set_u32(cinfo + 0x10, body_b);
    if spring != 0 {
        copy_bytes(e, spring + 0x20, frame + 0x44, 0x10);
        let spring = e.mem.u32(cinfo + 4);
        copy_bytes(e, spring + 0x30, frame + 0x54, 0x10);
    }
    e.vcall(first, 0xf4, &args![frame + 0x84]);
    e.vcall(second, 0xf4, &args![frame + 0xc4]);
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(frame + 0x64),
            Ptr::new(frame + 0x84),
            Ptr::new(frame + 0x44)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(frame + 0x74),
            Ptr::new(frame + 0xc4),
            Ptr::new(frame + 0x54)
        )
    );
    let mut difference = [0u32; 4];
    for (lane, slot) in difference.iter_mut().enumerate() {
        let lane = u32::try_from(lane).expect("index fits in a game word");
        let a = e.mem.u32(frame + 0x64 + lane * 4);
        let b = e.mem.u32(frame + 0x74 + lane * 4);
        *slot = sse(a, b, |x, y| x - y);
        e.mem.set_u32(frame + 0x64 + lane * 4, *slot);
    }
    let squares = difference.map(|lane| mulps_lane(lane, lane));
    let pair = sse(squares[1], squares[0], |x, y| x + y);
    let sum = sse(squares[2], pair, |x, y| x + y);
    let length = sqrtss(sum);
    e.mem.set_u32(frame + 0x38, length);
    let mut rest = x87_quiet_bits(length);

    if f32::from_bits(length) == 0.0 {
        rest = x87_quiet_bits(e.mem.u32(MINIMUM_LENGTH));
    }
    e.mem.set_u32(frame + 0x18, rest);
    let spring = e.mem.u32(cinfo + 4);
    if spring != 0 {
        let stored = x87_quiet_bits(e.mem.u32(frame + 0x18));
        e.mem.set_u32(spring + 0x44, stored);
    }
    let block = e.call(ALLOCATE, &args![0x10u32]).u32();
    let created = if block != 0 {
        typed_call!(FAMILY,0x00c7_f9e0, crate::havok::dispatch_ops::bhkutilfunctions::stiff_spring_constructor_chains_the_vtables_and_counts(e, Ptr::new(block), cinfo))
    } else {
        0
    };
    let holder = e.vcall(first, 0x94, &args![]).u32();
    let id = if holder != 0 {
        e.mem.u32(holder + 0x350)
    } else {
        0
    };
    let havok = e.mem.u32(constraint + 8);
    if e.mem.u32(havok + 8) != 0 {
        let inner = e.mem.u32(havok + 8);
        e.call(DISABLE_CONSTRAINT, &args![havok, inner]);
    }
    e.mem.set_u32(frame + 0x18, created);
    let next = e.mem.u32(cell + 4);
    if next == 0 {
        if created != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![created + 4]);
        }
        typed_call!(FAMILY,0x00c8_0aa0, crate::havok::dispatch_ops::bhkutilfunctions::bs_simple_list_ni_pointer_bhk_serializable_add_tail(e, Ptr::new(cell), Ptr::<()>::new(frame + 0x18)));
    } else {
        if created != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![created + 4]);
        }
        let next = e.mem.u32(cell + 4);
        typed_call!(FAMILY,0x00c8_0a30, crate::havok::dispatch_ops::bhkutilfunctions::bs_simple_list_ni_pointer_bhk_serializable_add_head(e, Ptr::new(next), Ptr::<()>::new(frame + 0x18)));
    }
    e.call(RELEASE_SLOT, &args![frame + 0x18]);
    if created != 0 {
        e.vcall(created, 0x9c, &args![id]);
    }
    e.mem.set_u32(cinfo, VTABLE_CINFO);
    e.call(CINFO_SET_DATA, &args![cinfo, 0u32]);
}
const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
const DISABLE_CONSTRAINT: u32 = 0x00cd_ff60;
const MINIMUM_LENGTH: u32 = 0x0101_7d00;
const RELEASE_SLOT: u32 = 0x0045_cec0;
const VTABLE_CINFO: u32 = 0x0108_ffb4;
const VTABLE_STIFF_SPRING_CINFO: u32 = 0x010c_5398;
fn body_of(e: &mut Engine, constraint: u32, slot: u32) -> u32 {
    let object = e.vcall(constraint, slot, &args![]).u32();
    if object != 0 {
        e.mem.u32(object + 0xc)
    } else {
        0
    }
}
fn sqrtss(bits: u32) -> u32 {
    let value = f32::from_bits(bits);
    if value.is_nan() {
        bits | 0x0040_0000
    } else if value < 0.0 {
        0xffc0_0000
    } else {
        value.sqrt().to_bits()
    }
}
fn sse(dest: u32, source: u32, op: impl Fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
const ALLOCATE: u32 = 0x00aa_13e0;
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}
const SCOPE_WORD: u32 = 0x2b4;
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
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
// Typed from 00c7fc60
pub fn array_room_grows_an_empty_full_and_nearly_full_array(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    let count = e.mem.u32(me + 8);
    let capacity = e.mem.u32(me + 0xc);
    if count == capacity {
        if capacity == 0 {
            let block = e.vcall(me, 4, &args![4u32]).u32();
            let used = e.mem.u32(me + 8);
            e.mem.set_u32(me + 8, used.wrapping_add(1));
            e.mem.set_u32(me + 4, block);
            e.mem.set_u32(me + 0xc, 4);
            return e.mem.u32(me + 8).wrapping_sub(1);
        }
        let bigger = if capacity > 0x400 {
            capacity.wrapping_add(0x400)
        } else {
            capacity.wrapping_mul(2)
        };
        typed_call!(FAMILY,0x00c7_f970, crate::havok::dispatch_ops::bhkutilfunctions::array_reallocation_follows_the_three_cases(e, this, bigger, count));
        e.mem.set_u32(me + 0xc, bigger);
    }
    let used = e.mem.u32(me + 8);
    e.mem.set_u32(me + 8, used.wrapping_add(1));
    e.mem.u32(me + 8).wrapping_sub(1)
}

// Typed from 00c80020
pub fn owner_slot_gets_the_objects_fourth_word(e: &mut Engine, object: Ptr) -> u32 {
    let owner = typed_call!(
        FAMILY,
        0x00c7_ffd0,
        crate::havok::dispatch_ops::bhkutilfunctions::reads_the_word_at_8_for_kind_9(e, object)
    );
    if owner == 0 {
        return 0x24;
    }
    let argument = e.mem.u32(object.addr() + 4);
    e.vcall(owner, 0xe0, &args![argument]).u32()
}

// Typed from 00c806b0
pub fn nearest_hit_wrapper_is_answered_by_the_wrapper_function(
    e: &mut Engine,
    node: Ptr,
    ray: u32,
    flag: u32,
) -> u32 {
    e.with_stack(0x3c, |e, best| {
        e.mem.set_u32(best.addr(), 0);
        typed_call!(
            FAMILY,
            0x00c7_fcc0,
            crate::havok::dispatch_ops::bhkutilfunctions::ray_test_keeps_the_nearest_hit(
                e, node, ray, best, flag
            )
        );
        e.mem.u32(best.addr())
    })
}

// Typed from 00c80700
pub fn constraint_enabling_leaves_owned_and_other_constraints_alone(e: &mut Engine, node: Ptr) {
    visit_constraint_enabling_leaves_owned_and_other_constraints_alone(e, node)
}

fn visit_constraint_enabling_leaves_owned_and_other_constraints_alone(e: &mut Engine, node: Ptr) {
    let me = node.addr();
    if me == 0 {
        return;
    }
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let mut cell = wrapper + 0x14;
        while cell != 0 {
            let item = e.mem.u32(cell);
            if item == 0 {
                break;
            }
            constraint_step(e, cell, item);
            cell = e.mem.u32(cell + 4);
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        visit_constraint_enabling_leaves_owned_and_other_constraints_alone(e, Ptr::new(child));
        index += 1;
    }
}

// Typed from 00c809e0
pub fn chain_end_gathering_appends_the_answer_for_the_node(e: &mut Engine, node: Ptr, array: Ptr) {
    let found = typed_call!(FAMILY,0x00c7_fb50, crate::havok::dispatch_ops::bhkutilfunctions::chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, node));
    push_word(e, array.addr(), found);
}

// Typed from 00c80ce0
pub fn bhk_util_functions_replace_constraints(e: &mut Engine, node: Ptr, mode: u32) {
    visit_bhk_util_functions_replace_constraints(e, node, mode)
}

fn visit_bhk_util_functions_replace_constraints(e: &mut Engine, node: Ptr, mode: u32) {
    let old = enter_scope(e);
    if node.is_null() || mode != 8 {
        leave_scope(e, old);
        return;
    }
    let me = node.addr();
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let mut cell = wrapper + 0x14;
        while cell != 0 {
            let item = e.mem.u32(cell);
            if item == 0 {
                break;
            }
            e.with_stack(0x150, |e, frame| {
                replace_one(e, cell, item, frame.addr());
            });
            cell = e.mem.u32(cell + 4);
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            visit_bhk_util_functions_replace_constraints(e, Ptr::new(child), 8);
            index += 1;
        }
    }
    leave_scope(e, old);
}
