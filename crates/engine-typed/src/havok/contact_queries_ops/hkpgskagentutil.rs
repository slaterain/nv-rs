use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_words(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn negate_xyz(e: &mut Engine, address: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(address + 4 * lane) ^ e.mem.u32(NEGATE_XYZ_MASK + 4 * lane);
        e.mem.set_u32(address + 4 * lane, word);
    }
}
fn transform_vertices(e: &mut Engine, count: u32, top: u32, matrix: u32) {
    let rows: [Vec4; 4] = std::array::from_fn(|row| {
        load_vec(
            e,
            matrix + 0x10 * u32::try_from(row).expect("index fits in a game word"),
        )
    });
    let mut index = count as i32 - 1;
    let mut address = top;
    loop {
        let v = load_vec(e, address);
        let first = add_lanes(mul([v[1]; 4], rows[1]), mul([v[0]; 4], rows[0]));
        let second = add_lanes(mul([v[2]; 4], rows[2]), rows[3]);
        store_vec(e, address, add_lanes(first, second));
        index -= 1;
        address = address.wrapping_sub(0x10);
        if index < 0 {
            break;
        }
    }
}
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
type Vec4 = [f32; 4];
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00db4180
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkgsk_agent_util_process_collision_no_tim(
    e: &mut Engine,
    collision: Ptr,
    user_a: u32,
    contact: Ptr,
    simplex: Ptr,
    manifold: Ptr,
    closest: Ptr,
    output: Ptr,
) {
    let me = collision.addr();
    let (contact, simplex) = (contact.addr(), simplex.addr());
    let (manifold, closest, output) = (manifold.addr(), closest.addr(), output.addr());
    e.with_stack(0x1c4, |e, frame| {
        // The frame's slots are addressed from the stack pointer after the prologue; the
        // block starts 0xc bytes above it.
        let f = frame.addr().wrapping_sub(0xc);
        let body_a = e.mem.u32(me);
        let body_b = e.mem.u32(me + 4);
        let shape_a = e.mem.u32(body_a);
        let shape_b = e.mem.u32(body_b);
        let input = e.mem.u32(me + 0xc);
        let manager = e.mem.u32(me + 0x10);
        let motion_a = e.mem.u32(body_a + 8);
        e.mem.set_u32(f + 0x94, shape_a);
        e.mem.set_u32(f + 0x98, shape_b);
        e.mem.set_u32(f + 0x8c, me + 0x20);
        e.mem.set_u32(f + 0x90, motion_a);
        let limit = crate::havok::quiet_bits(e.mem.u32(input + 8));
        e.mem.set_u32(f + 0x9c, limit);
        let flags = e.mem.u8(contact + 0xb);
        e.mem.set_u8(contact + 0xb, flags & 0xef);
        let answer = typed_call!(FAMILY,0x00da_bca0, crate::havok::gsk::closest_point(e, Ptr::new(f + 0x8c), Ptr::new(simplex), Ptr::new(closest), Ptr::new(f + 0xa0)));
        if answer == 1 {
            if e.mem.u8(manifold + 2) == 0 {
                return;
            }
            let flag = e.mem.u32(output + 4);
            typed_call!(FAMILY,0x00da_d640, crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(e, Ptr::new(manifold), Ptr::new(manager), flag));
            return;
        }
        copy_words(e, closest, f + 0x20);
        let mut verdict = None;
        if e.mem.u32(shape_b + 0xc) == 3 {
            let motion_b = e.mem.u32(e.mem.u32(me + 4) + 8);
            let motion_a = e.mem.u32(e.mem.u32(me) + 8);
            let vertices = simplex + u32::from(e.mem.u8(simplex + 8)) * 2;
            verdict = Some(
                e.vcall(
                    shape_b,
                    0x40,
                    &args![
                        vertices,
                        simplex + 9,
                        f + 0xa0,
                        motion_b,
                        shape_a,
                        motion_a,
                        f + 0x20
                    ],
                )
                .u32(),
            );
        } else if e.mem.u32(shape_a + 0xc) == 3 && e.mem.u8(shape_a + 0x16) != 6 {
            negate_xyz(e, f + 0x20);
            let motion_b = e.mem.u32(e.mem.u32(me + 4) + 8);
            let motion_a = e.mem.u32(e.mem.u32(me) + 8);
            verdict = Some(
                e.vcall(
                    shape_a,
                    0x40,
                    &args![
                        simplex,
                        simplex + 8,
                        f + 0xa0,
                        motion_a,
                        shape_b,
                        motion_b,
                        f + 0x20
                    ],
                )
                .u32(),
            );
            negate_xyz(e, f + 0x20);
        }
        if let Some(verdict) = verdict {
            if verdict == 0 {
                let flag = e.mem.u32(output + 4);
                typed_call!(FAMILY,0x00da_d640, crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(e, Ptr::new(manifold), Ptr::new(manager), flag));
                return;
            }
            if verdict == 1 {
                let flags = e.mem.u8(contact + 0xb);
                e.mem.set_u8(contact + 0xb, flags | 0x10);
            }
        }
        let mut index = u32::from(typed_call!(FAMILY,0x00da_d4d0, crate::havok::vertex_match_ops::support_98_closest_segment_points::match_vertex_key(e, manifold, simplex)));
        let first_record = e.mem.u32(output);
        e.mem.set_u32(f + 0x1c, first_record);
        let count = u32::from(e.mem.u8(manifold + 2));
        e.mem.set_u32(f + 0xc, index);
        e.mem.set_u32(f + 0x18, count);
        if count as i32 > index as i32 {
            let body_a = e.mem.u32(me);
            let body_b = e.mem.u32(me + 4);
            e.mem.set_u32(f + 0x3c, body_a);
            // The block above the vertices that 00dae3a0 reads: the normal at +0x100, the radii,
            // the tolerance and the square of their sum.
            let input = e.mem.u32(me + 0xc);
            let extra = crate::havok::quiet_bits(e.mem.u32(input + 8));
            let shape_a = e.mem.u32(body_a);
            let radius_a = crate::havok::quiet_bits(e.mem.u32(shape_a + 0x10));
            e.mem.set_u32(f + 0x14, body_b);
            let shape_b = e.mem.u32(body_b);
            e.mem.set_u32(f + 0x1c8, extra);
            e.mem.set_u32(f + 0x1c0, radius_a);
            let radius_b = crate::havok::quiet_bits(e.mem.u32(shape_b + 0x10));
            e.mem.set_u32(f + 0x10, shape_b);
            e.mem.set_u32(f + 0x1c4, radius_b);
            copy_words(e, f + 0x20, f + 0x1b0);
            let sum = (f64::from(f32::from_bits(radius_a)) + f64::from(f32::from_bits(extra)))
                + f64::from(f32::from_bits(radius_b));
            let stored = crate::native::to_float(sum);
            e.mem.set_f32(f + 0x88, stored);
            let loaded = f64::from(stored);
            e.mem.set_f32(f + 0x1cc, crate::native::to_float(loaded * loaded));
            if count != 0 {
                let vertices = manifold + count * 8 + 4;
                let first_group = u32::from(e.mem.u8(manifold));
                e.mem.set_u32(f + 0x18, vertices);
                e.vcall(shape_a, 0x3c, &args![vertices, first_group, f + 0xb0]);
                let motion = e.mem.u32(e.mem.u32(f + 0x3c) + 8);
                let first_group = u32::from(e.mem.u8(manifold));
                let top = (f + 0xb0).wrapping_add(first_group.wrapping_sub(1) << 4);
                transform_vertices(e, first_group, top, motion);
                let second_buffer = (f + 0xb0).wrapping_add(first_group << 4);
                let second_group = u32::from(e.mem.u8(manifold + 1));
                let shape_b = e.mem.u32(f + 0x10);
                let vertices = e.mem.u32(f + 0x18);
                e.vcall(
                    shape_b,
                    0x3c,
                    &args![vertices + first_group * 2, second_group, second_buffer],
                );
                let motion = e.mem.u32(e.mem.u32(f + 0x14) + 8);
                let second_group = u32::from(e.mem.u8(manifold + 1));
                let top = second_buffer.wrapping_add(second_group.wrapping_sub(1) << 4);
                transform_vertices(e, second_group, top, motion);
            }
            let index_now = e.mem.u32(f + 0xc);
            typed_call!(FAMILY,0x00da_e3a0, crate::havok::dispatch_ops::support_98_a_segment_entry_that_passes_writes_its_output_record::a_segment_entry_that_passes_writes_its_output_record(e, manifold, f + 0xb0, index_now, output, manager));
            index = e.mem.u32(f + 0xc);
        }
        // The record: the closest point's 16 bytes, then the normal.
        let record = e.mem.u32(output);
        copy_words(e, f + 0xa0, record);
        copy_words(e, f + 0x20, record + 0x10);
        let mut cursor = record;
        if index != 0 {
            let id = u32::from(e.mem.u16(manifold + 6));
            e.mem.set_u32(record + 0x20, id);
            let end = e.mem.u32(output);
            e.mem.set_u32(output, end.wrapping_add(0x30));
        } else {
            let sum = u32::from(e.mem.u8(simplex + 9)) + u32::from(e.mem.u8(simplex + 8));
            let input = e.mem.u32(me + 0xc);
            let limits = e.mem.u32(input + 0x60);
            let limit = e.mem.f32(limits + if sum == 4 { 4 } else { 8 });
            let distance = e.mem.f32(closest + 0xc);
            if limit > distance {
                let flag = u32::from(e.mem.u8(input + 0x6c) != 0);
                let body_a = e.mem.u32(me);
                let body_b = e.mem.u32(me + 4);
                let manager = e.mem.u32(me + 0x10);
                let result = typed_call!(FAMILY,0x00da_f1e0, crate::havok::geometry_ops::support_98_the_first_entry_is_written_with_its_vertices_in_the_tables::the_first_entry_is_written_with_its_vertices_in_the_tables(e, manifold, body_a, body_b, input, output, simplex, record, first_record, manager, flag)) as i32;
                if result == 4 {
                    if e.mem.u32(record + 0x20) != 0xffff {
                        let end = e.mem.u32(output);
                        e.mem.set_u32(output, end.wrapping_add(0x30));
                    } else {
                        let collector = e.mem.u32(output + 0x3080);
                        let mut remove = true;
                        if collector != 0 && user_a != 0 {
                            let manager = e.mem.u32(me + 0x10);
                            if e.vcall(manager, 0x10, &args![1u32]).u32() == 0 {
                                let collector = e.mem.u32(output + 0x3080);
                                let slot = e.mem.u32(collector);
                                e.mem.set_u32(collector, slot + 0xc);
                                e.mem.set_u32(slot + 4, user_a);
                                e.mem.set_u32(slot, record);
                                e.mem.set_u32(slot + 8, contact);
                                let end = e.mem.u32(output);
                                e.mem.set_u32(output, end.wrapping_add(0x30));
                                remove = false;
                            }
                        } else {
                            let body_a = e.mem.u32(me);
                            let body_b = e.mem.u32(me + 4);
                            let input = e.mem.u32(me + 0xc);
                            let manager = e.mem.u32(me + 0x10);
                            let id = e
                                .vcall(
                                    manager,
                                    0xc,
                                    &args![body_a, body_b, input, output, simplex, record],
                                )
                                .u32()
                                & 0xffff;
                            e.mem.set_u32(record + 0x20, id);
                            if id != 0xffff {
                                e.mem.set_u16(manifold + 6, u16::from_le_bytes([id.to_le_bytes()[0],id.to_le_bytes()[1]]));
                                let end = e.mem.u32(output);
                                e.mem.set_u32(output, end.wrapping_add(0x30));
                                remove = false;
                            }
                        }
                        if remove {
                            typed_call!(FAMILY,0x00da_e340, crate::havok::scene_ops::hkpgskfagent::hkp_gskf_agent_remove_point(e, Ptr::new(manifold), 0u32));
                            cursor = e.mem.u32(f + 0x1c);
                        }
                    }
                } else if result == 5 {
                    cursor = e.mem.u32(f + 0x1c);
                } else if result == 6 {
                    let end = e.mem.u32(output);
                    e.mem.set_u32(output, end.wrapping_add(0xffff_ffd0));
                    cursor = e.mem.u32(f + 0x1c);
                } else {
                    cursor = (result as u32)
                        .wrapping_mul(0x30)
                        .wrapping_add(e.mem.u32(f + 0x1c));
                }
            }
        }
        let collector = e.mem.u32(output + 0x3080);
        if collector != 0 && cursor < e.mem.u32(output) {
            let slot = e.mem.u32(collector + 4);
            e.mem.set_u32(slot, cursor);
            let collector = e.mem.u32(output + 0x3080);
            let next = e.mem.u32(collector + 4).wrapping_add(4);
            e.mem.set_u32(collector + 4, next);
        }
    });
}
