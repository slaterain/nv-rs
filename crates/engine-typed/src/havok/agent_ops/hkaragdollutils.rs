use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_UNSUPPORTED: u32 = 0x010c_bd50;
fn constraint_type(e: &mut Engine, constraint: Ptr) -> (u32, u32) {
    let data = e.mem.u32(constraint.addr() + 0xc);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    (data, kind)
}
fn report_unsupported(e: &mut Engine, text: u32, line: u32) {
    with_builder(e, |e, builder, buffer| {
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(builder),
                Ptr::new(text)
            )
        );
        report(e, ID_UNSUPPORTED, buffer, line);
    });
}
const ID_UNSUPPORTED: u32 = 0xabba_bf3b;
fn report(e: &mut Engine, id: u32, buffer: u32, line: u32) {
    let sink = e.mem.u32(SINK);
    e.vcall(sink, 0xc, &args![1u32, id, buffer, SOURCE_FILE, line]);
}
fn with_builder(e: &mut Engine, body: impl FnOnce(&mut Engine, u32, u32)) {
    e.with_stack(0x20c, |e, block| {
        let builder = block.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        body(e, builder, buffer);
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
const SINK: u32 = 0x0126_8360;
const SOURCE_FILE: u32 = 0x010c_bd34;
const TEXT_UNSUPPORTED_STOP: u32 = 0x010c_bd7c;
const TEXT_STIFF_SPRING: u32 = 0x010c_bda8;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const TEXT_AND: u32 = 0x010c_bee8;
const TEXT_DUPLICATE_BODY: u32 = 0x010c_bef0;
const TEXT_MORE_THAN_ONE: u32 = 0x010c_beb0;
const TEXT_NO_BODIES: u32 = 0x010c_be70;
const TEXT_NO_BONE_NAME: u32 = 0x010c_be18;
const TEXT_NO_CONSTRAINT: u32 = 0x010c_be48;
fn local_ints_empty(e: &mut Engine, capacity: u32) -> LocalInts {
    let header = e.mem.alloc(12);
    e.mem.set_u32(header + 8, NOT_OWNED);
    let start = reserve_bytes(e, capacity.wrapping_mul(4));
    e.mem.set_u32(header, start);
    e.mem.set_u32(header + 8, capacity | NOT_OWNED);
    LocalInts { header, start }
}
fn push_back_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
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
fn release_creation_arrays(
    e: &mut Engine,
    bodies: &LocalInts,
    constraints: &LocalInts,
    parents: &LocalInts,
) {
    local_ints_release(e, parents);
    local_ints_release(e, constraints);
    local_ints_release(e, bodies);
}
fn report_creation(e: &mut Engine, id: u32, line: u32, build: impl FnOnce(&mut Engine, u32)) {
    with_builder(e, |e, builder, buffer| {
        build(e, builder);
        report(e, id, buffer, line);
    });
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
struct LocalInts {
    header: u32,
    start: u32,
}
const NOT_OWNED: u32 = 0x8000_0000;
fn local_ints_release(e: &mut Engine, array: &LocalInts) {
    let header = array.header;
    if array.start == e.mem.u32(header) {
        e.mem.set_u32(header + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, array.start);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(header + 8);
    e.mem.set_u32(header + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(header);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(header, 0);
    e.mem.set_u32(header + 8, NOT_OWNED);
    e.mem.free(header);
}
fn reserve_bytes(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let start = e.mem.u32(router);
    e.mem.set_u32(
        router,
        start.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    start
}
// Typed from 00ce9ba0
pub fn an_unsupported_constraint_type_is_reported_when_asked(
    e: &mut Engine,
    constraint: Ptr,
    report_error: u8,
) -> bool {
    let (_, kind) = constraint_type(e, constraint);
    if matches!(kind, 0 | 1 | 2 | 6 | 7 | 8) {
        return true;
    }
    if report_error != 0 {
        report_unsupported(e, TEXT_UNSUPPORTED, 0x81);
    }
    false
}

// Typed from 00ce9c40
pub fn the_pivots_sit_at_a_type_dependent_offset_of_the_data(
    e: &mut Engine,
    constraint: Ptr,
) -> u32 {
    let (data, kind) = constraint_type(e, constraint);
    match kind {
        0 | 8 => data.wrapping_add(0x20),
        1 | 2 | 6 | 7 => data.wrapping_add(0x50),
        _ => {
            report_unsupported(e, TEXT_UNSUPPORTED, 0xb4);
            0
        }
    }
}

// Typed from 00ce9cf0
pub fn the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2(
    e: &mut Engine,
    constraint: Ptr,
) -> u32 {
    let (data, kind) = constraint_type(e, constraint);
    match kind {
        0 => data.wrapping_add(0x30),
        1 | 2 | 6 | 7 => data.wrapping_add(0x90),
        8 => data.wrapping_add(0x20),
        _ => {
            report_unsupported(e, TEXT_UNSUPPORTED_STOP, 0xe6);
            0
        }
    }
}

// Typed from 00ce9e90
pub fn aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space(
    e: &mut Engine,
    constraints: Ptr,
) -> u32 {
    // The exe aligns ESP, then `SUB ESP,0x224` and three pushes: a 0x230-byte frame under the
    // boundary, the body vector at +0x10 (00ce9f0d).
    with_aligned_frame(e, 0x230, |e, frame| {
        let list = constraints.addr();
        let size = e.mem.i32(list + 4);
        let mut index: i32 = 0;
        if size > 0 {
            loop {
                let data = e.mem.u32(list);
                let constraint = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if typed_call!(FAMILY,0x00ce_9ba0, crate::havok::agent_ops::hkaragdollutils::an_unsupported_constraint_type_is_reported_when_asked(e, Ptr::new(constraint), 1)) {
                    let body_a = e.mem.u32(constraint + 0x14);
                    let local = frame + 0x10;
                    for lane in 0..4 {
                        let word = e.mem.u32(body_a + 0x120 + 4 * lane);
                        e.mem.set_u32(local + 4 * lane, word);
                    }
                    let body_b = e.mem.u32(constraint + 0x18);
                    let pivot_a = typed_call!(FAMILY,0x00ce_9c40, crate::havok::agent_ops::hkaragdollutils::the_pivots_sit_at_a_type_dependent_offset_of_the_data(e, Ptr::new(constraint)));
                    for lane in 0..4 {
                        e.mem.set_u32(pivot_a + 4 * lane, 0);
                    }
                    let pivot_b = typed_call!(FAMILY,0x00ce_9cf0, crate::havok::agent_ops::hkaragdollutils::the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2(e, Ptr::new(constraint)));
                    typed_call!(FAMILY,0x00c7_f690, crate::havok::sdk::hkvector4::set_transformed_inverse_pos(e, Ptr::new(pivot_b), Ptr::new(body_b + 0xf0), Ptr::new(local)));
                }
                let (_, kind) = constraint_type(e, Ptr::new(constraint));
                if kind == 8 {
                    with_builder(e, |e, builder, buffer| {
                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_STIFF_SPRING)));
                        report(e, 0xabba_876d, buffer, 0x134);
                    });
                }
                index += 1;
                if index >= size {
                    break;
                }
            }
        }
        0
    })
}

// Typed from 00cea810
pub fn hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(
    e: &mut Engine,
    skeleton: Ptr,
    bodies: Ptr,
    constraints: Ptr,
) -> u32 {
    let skeleton = skeleton.addr();
    let rigid_bodies = bodies.addr();
    let rigid_constraints = constraints.addr();
    let n = e.mem.u32(skeleton + 0x1c);
    let found_bodies = local_ints_empty(e, n);
    let found_constraints = local_ints_empty(e, n.wrapping_sub(1));
    let parents = local_ints_empty(e, n);
    let n_signed = n as i32;
    if n_signed > 0 {
        let mut bone_index: i32 = 0;
        loop {
            let bones = e.mem.u32(skeleton + 0x18);
            let bone = bones.wrapping_add((bone_index as u32).wrapping_mul(8));
            let parent_bone = u32::from(
                e.mem.u16(
                    e.mem
                        .u32(skeleton + 0xc)
                        .wrapping_add((bone_index as u32).wrapping_mul(2)),
                ),
            );
            if e.mem.u32(bone) & 0xffff_fffe == 0 {
                report_creation(e, 0xabba_e6a2, 0x2a3, |e, builder| {
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_NO_BONE_NAME)));
                });
                release_creation_arrays(e, &found_bodies, &found_constraints, &parents);
                return 0;
            }
            let mut matched: u32 = 0;
            if e.mem.i32(rigid_bodies + 4) > 0 {
                let mut index: i32 = 0;
                loop {
                    let candidate = e.mem.u32(
                        e.mem
                            .u32(rigid_bodies)
                            .wrapping_add((index as u32).wrapping_mul(4)),
                    );
                    let name = e.mem.u32(candidate + 0x74) & 0xffff_fffe;
                    if name != 0 {
                        let bone_name = e.mem.u32(bone) & 0xffff_fffe;
                        if typed_call!(
                            FAMILY,
                            0x00cb_0fa0,
                            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                                e,
                                Ptr::new(name),
                                Ptr::new(bone_name)
                            )
                        ) as u32
                            == 0
                        {
                            if matched == 0 {
                                matched = candidate;
                            } else {
                                report_creation(e, 0xabba_98aa, 0x26b, |e, builder| {
                                    let b = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_DUPLICATE_BODY))).addr();
                                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(b), Ptr::new(name)));
                                });
                            }
                        }
                    }
                    index += 1;
                    if index >= e.mem.i32(rigid_bodies + 4) {
                        break;
                    }
                }
            }
            if matched == 0 {
                push_back_word(e, parents.header, 0xffff_ffff);
            } else {
                let body_count = e.mem.u32(found_bodies.header + 4);
                push_back_word(e, parents.header, body_count);
                push_back_word(e, found_bodies.header, matched);
                if u16::from_le_bytes([parent_bone.to_le_bytes()[0], parent_bone.to_le_bytes()[1]])
                    != 0xffff
                {
                    let parent_slot = e.mem.i32(
                        e.mem.u32(parents.header).wrapping_add(
                            ((u16::from_le_bytes([
                                parent_bone.to_le_bytes()[0],
                                parent_bone.to_le_bytes()[1],
                            ]) as i16 as i32) as u32)
                                .wrapping_mul(4),
                        ),
                    );
                    let parent_body = e.mem.u32(
                        e.mem
                            .u32(found_bodies.header)
                            .wrapping_add((parent_slot as u32).wrapping_mul(4)),
                    );
                    let mut chosen: u32 = 0;
                    if e.mem.i32(rigid_constraints + 4) > 0 {
                        let mut index: i32 = 0;
                        loop {
                            let candidate = e.mem.u32(
                                e.mem
                                    .u32(rigid_constraints)
                                    .wrapping_add((index as u32).wrapping_mul(4)),
                            );
                            let first = e.mem.u32(candidate + 0x14);
                            let second = e.mem.u32(candidate + 0x18);
                            if first == matched && second == parent_body {
                                if chosen == 0 {
                                    chosen = candidate;
                                } else {
                                    report_creation(e, 0xabba_82ff, 0x291, |e, builder| {
                                        let b = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_MORE_THAN_ONE))).addr();
                                        let first_name = e.mem.u32(first + 0x74) & 0xffff_fffe;
                                        let second_name = e.mem.u32(second + 0x74) & 0xffff_fffe;
                                        let b = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(b), Ptr::new(first_name))).addr();
                                        let b =
                                            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(b), Ptr::new(TEXT_AND))).addr();
                                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(b), Ptr::new(second_name)));
                                    });
                                }
                            }
                            index += 1;
                            if index >= e.mem.i32(rigid_constraints + 4) {
                                break;
                            }
                        }
                    }
                    if chosen == 0 {
                        report_creation(e, 0xabba_9f9f, 0x298, |e, builder| {
                            let b = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_NO_CONSTRAINT))).addr();
                            typed_call!(
                                FAMILY,
                                0x00cc_05a0,
                                crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                                    e,
                                    Ptr::new(b),
                                    Ptr::new(bone)
                                )
                            );
                        });
                        release_creation_arrays(e, &found_bodies, &found_constraints, &parents);
                        return 0;
                    }
                    push_back_word(e, found_constraints.header, chosen);
                }
            }
            bone_index += 1;
            if bone_index >= n_signed {
                break;
            }
        }
    }
    if e.mem.u32(found_bodies.header + 4) == 0 {
        report_creation(e, 0xabba_e6e4, 0x2aa, |e, builder| {
            typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(builder),
                    Ptr::new(TEXT_NO_BODIES)
                )
            );
        });
        release_creation_arrays(e, &found_bodies, &found_constraints, &parents);
        return 0;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block + 4, 0x30);
    let instance = typed_call!(
        FAMILY,
        0x00ce_2510,
        crate::havok::sdk::hkaragdollinstance::hka_ragdoll_instance_constructor(
            e,
            Ptr::new(block),
            Ptr::new(found_bodies.header),
            Ptr::new(found_constraints.header),
            Ptr::new(skeleton),
            Ptr::new(parents.header)
        )
    )
    .addr();
    release_creation_arrays(e, &found_bodies, &found_constraints, &parents);
    instance
}
