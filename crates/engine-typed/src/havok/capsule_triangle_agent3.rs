//! `hkCapsuleTriangleAgent3::process`: a capsule against a triangle, working on caller-held
//! state - three 16-bit contact point ids (`0xFFFF` = none) and three 8-byte cache entries
//! per triangle, a contact manager and an output block whose cursor (`+0`) takes the
//! 0x30-byte contact records and whose `+0x3080` may hold a list of requests.
//!
//! The vector maths is SSE (`f32` lane by lane); the gap comparisons are x87 compares,
//! mirrored as ordered `f32` comparisons (NaN unordered).

use super::capsule_capsule_agent::{
    load_matrix, low_id, radius_bits, store_ends, transform_point, world_ends, LABEL_END,
};
use super::sdk;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// The profiling label `"TtCapsTri3"`.
const LABEL_PROCESS: u32 = 0x010c_eeec;
/// `hkCollideCapsuleUtilCapsVsTri` (cdecl, nine words).
const CAPS_VS_TRI: u32 = 0x00cd_6520;
/// The `float` large enough to mean "no limit" (`0104da48`).
const LARGE_FLOAT: u32 = 0x0104_da48;

/// The frame of the function: the cache entries the utility answers with (8 bytes each),
/// the capsule's end points and the triangle's vertices in world space, the three contacts
/// (0x20 bytes each: a point and a normal whose lane 3 is the gap), a count byte and a copy
/// of a normal.
const CACHE_OUT: u32 = 0x78;
const ENDS: u32 = 0x90;
const TRIANGLE: u32 = 0xb0;
const CONTACTS: u32 = 0xe0;
const COUNT: u32 = 0x13;
const COPY: u32 = 0x20;
const FRAME_SIZE: u32 = 0x140;
/// The id of "no contact point".
const NO_ID: u32 = 0xffff;

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

// Typed from 00d39390
/// `hkCapsuleTriangleAgent3::process` (name from the engine map, unconfirmed; cdecl): profiled
/// (`"TtCapsTri3"`). The capsule of body A (`[input]`) and the triangle of body B
/// (`[input + 4]`) are moved to world space and given to `hkCollideCapsuleUtilCapsVsTri`
/// (`00cd6520`) with the radii, the cache entries at `ids + 8`, the large float, the search
/// flag 1, a frame for three contacts and a frame for three new cache entries. Each contact
/// whose gap is below the tolerance is kept, asking the contact manager for an id when it has
/// none (or adding a request to the list at `[output + 0x3080]`), asking the triangle shape
/// about features, appending the kept contact to the output and counting it; contacts at or
/// above the tolerance give their id back. The closest of the first two has its normal copied
/// to `closest`. Answers `ids + 0x20`.
pub fn process(
    e: &mut Engine,
    input: Ptr,
    counts: Ptr,
    ids: Ptr,
    closest: Ptr,
    output: Ptr,
) -> u32 {
    sdk::monitor_record(e, LABEL_PROCESS);
    let (input, counts, ids, closest, output) = (
        input.addr(),
        counts.addr(),
        ids.addr(),
        closest.addr(),
        output.addr(),
    );
    let body_a = e.mem.u32(input);
    let body_b = e.mem.u32(input + 4);
    let shape_a = e.mem.u32(body_a);
    let shape_b = e.mem.u32(body_b);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let ends = world_ends(e, body_a);
        store_ends(e, frame + ENDS, ends);
        let rows = load_matrix(e, e.mem.u32(body_b + 8));
        for (offset, vertex_offset) in [0x20u32, 0x30, 0x40].into_iter().zip([0u32, 0x10, 0x20]) {
            let vertex = transform_point(&rows, sdk::load4(e, shape_b + offset));
            sdk::store4(e, frame + TRIANGLE + vertex_offset, vertex);
        }
        let large = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
        let radius_b = radius_bits(e, body_b);
        let radius_a = radius_bits(e, body_a);
        e.call(
            CAPS_VS_TRI,
            &args![
                frame + ENDS,
                radius_a,
                frame + TRIANGLE,
                radius_b,
                ids + 8,
                large,
                1u32,
                frame + CONTACTS,
                frame + CACHE_OUT
            ],
        );
        let gap_of = |e: &Engine, n: u32| e.mem.f32(frame + CONTACTS + 0x20 * n + 0x1c);
        let flag = u32::from(!matches!(
            gap_of(e, 1).partial_cmp(&gap_of(e, 0)),
            Some(std::cmp::Ordering::Greater)
        ));
        let mut kept = 0u8;
        for n in 0..3u32 {
            let contact = frame + CONTACTS + 0x20 * n;
            let normal = contact + 0x10;
            let entry = frame + CACHE_OUT + 8 * n;
            let object = e.mem.u32(input + 0xc);
            let tolerance = e.mem.f32(object + 8);
            let mut id = u32::from(e.mem.u16(ids + 2 * n));
            let manager = e.mem.u32(input + 0x10);
            if tolerance > e.mem.f32(normal + 0xc) {
                if id == NO_ID {
                    let list = e.mem.u32(output + 0x3080);
                    if list != 0 {
                        if e.vcall(manager, 0x10, &args![1u32]).u32() != 0 {
                            e.mem.set_u16(ids + 2 * n, low_id(id));
                            continue;
                        }
                        let cursor = e.mem.u32(list);
                        e.mem.set_u32(list, cursor + 0xc);
                        let first = e.mem.u32(output);
                        e.mem.set_u32(cursor, first);
                        e.mem.set_u32(cursor + 8, ids);
                        e.mem.set_u32(cursor + 4, counts);
                    } else {
                        let first = e.mem.u32(input);
                        let second = e.mem.u32(input + 4);
                        id = e
                            .vcall(
                                manager,
                                0xc,
                                &args![first, second, object, output, 0u32, contact],
                            )
                            .u32()
                            & 0xffff;
                        if id == NO_ID {
                            e.mem.set_u16(ids + 2 * n, low_id(id));
                            continue;
                        }
                    }
                }
                let features = e.mem.u8(entry);
                e.mem.set_u8(frame + COUNT, features);
                if features != 0 {
                    copy_vec(e, normal, frame + COPY);
                    let motion_b = e.mem.u32(e.mem.u32(input + 4) + 8);
                    let motion_a = e.mem.u32(e.mem.u32(input) + 8);
                    let answer = e
                        .vcall(
                            shape_b,
                            0x40,
                            &args![
                                entry + 2,
                                frame + COUNT,
                                contact,
                                motion_b,
                                shape_a,
                                motion_a,
                                frame + COPY
                            ],
                        )
                        .u32();
                    if answer == 0 {
                        if id == NO_ID {
                            continue;
                        }
                        let manager = e.mem.u32(input + 0x10);
                        let word = e.mem.u32(output + 4);
                        e.vcall(manager, 0x14, &args![id, word]);
                        e.mem.set_u16(ids + 2 * n, low_id(NO_ID));
                        continue;
                    }
                    if answer == 1 {
                        for lane in 0..3 {
                            let word = e.mem.u32(frame + COPY + 4 * lane);
                            e.mem.set_u32(normal + 4 * lane, word);
                        }
                    }
                }
                let cursor = e.mem.u32(output);
                e.mem.set_u32(output, cursor + 0x30);
                kept += 1;
                copy_vec(e, contact, cursor);
                copy_vec(e, normal, cursor + 0x10);
                e.mem.set_u32(cursor + 0x20, id);
                if n == flag {
                    let list = e.mem.u32(output + 0x3080);
                    if list != 0 {
                        let slot = e.mem.u32(list + 4);
                        e.mem.set_u32(slot, cursor);
                        e.mem.set_u32(list + 4, slot + 4);
                    }
                }
            } else if id != NO_ID {
                let word = e.mem.u32(output + 4);
                e.vcall(manager, 0x14, &args![id, word]);
                id = NO_ID;
            }
            e.mem.set_u16(ids + 2 * n, low_id(id));
        }
        copy_vec(e, frame + CONTACTS + 0x20 * flag + 0x10, closest);
        e.mem.set_u8(counts + 2, kept);
    });
    sdk::monitor_record(e, LABEL_END);
    ids + 0x20
}
