use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn begin_commands(e: &mut Engine, this: u32) {
    let section = e.mem.u32(this + 8);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
}
fn end_commands(e: &mut Engine, this: u32) -> u32 {
    let archive = e.mem.u32(this + 4);
    let mut ok = false;
    if archive != 0 {
        let scratch = e.mem.alloc(8);
        let answer = typed_call!(
            FAMILY,
            0x00d6_07e0,
            crate::havok::object_ops::hkoarchive::hk_oarchive_is_ok(e, Ptr::new(archive), scratch)
        );
        ok = e.mem.u8(answer) != 0;
        e.mem.free(scratch);
    }
    let section = e.mem.u32(this + 8);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    u32::from(!ok)
}
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;
const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;
fn emit(e: &mut Engine, this: u32, function: u32, words: &[u32]) {
    let archive = e.mem.u32(this + 4);
    let mut all = vec![archive];
    all.extend_from_slice(words);
    e.call(function, &all);
}
const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;
const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
const WRITE_VECTOR: u32 = 0x00dd_a730;
fn sign_word(value: u32) -> u32 {
    ((value as i32) >> 31) as u32
}
const WRITE_TRANSFORM: u32 = 0x00dd_a740;
const TRIANGLE_FRAME_BELOW: u32 = 0x60;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn clamped_length(e: &mut Engine, text: u32) -> u32 {
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(text))
    );
    if length < 0xffff {
        length as u32
    } else {
        0xffff
    }
}
const UPDATE_BEHAVIOR_FRAME_BELOW: u32 = 0x70;
fn release_lengths(e: &mut Engine, lengths: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(lengths + 8);
    e.mem.set_u32(lengths + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(lengths);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
    }
}
// Typed from 00dd97e0
pub fn hk_server_debug_display_handler_add_geometry_instance(
    e: &mut Engine,
    this: u32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    begin_commands(e, this);
    end_commands(e, this)
}

// Typed from 00dd9830
pub fn hk_server_debug_display_handler_set_geometry_color(
    e: &mut Engine,
    this: u32,
    id: u32,
    color: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[0x11]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[3]);
        emit(e, this, ARCHIVE_WRITE_32U, &[id]);
        emit(e, this, ARCHIVE_WRITE_64U, &[color, 0]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd99d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_server_debug_display_handler_update_camera(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    first: f32,
    second: f32,
    third: f32,
    text: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let length = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(text))
        ) as u32;
        emit(e, this, ARCHIVE_WRITE_32U, &[length.wrapping_add(0x33)]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[0xd]);
        emit(e, this, WRITE_VECTOR, &[a]);
        emit(e, this, WRITE_VECTOR, &[b]);
        emit(e, this, WRITE_VECTOR, &[c]);
        for value in [first, second, third] {
            emit(
                e,
                this,
                ARCHIVE_WRITE_FLOAT32,
                &[x87_quiet_bits(value.to_bits())],
            );
        }
        emit(e, this, ARCHIVE_WRITE_16U, &[length]);
        emit(e, this, ARCHIVE_WRITE_RAW, &[text, length]);
    }
    end_commands(e, this)
}

// Typed from 00dd9ab0
pub fn hk_server_debug_display_handler_display_point(
    e: &mut Engine,
    this: u32,
    position: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[0x1d]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[7]);
        emit(e, this, WRITE_VECTOR, &[position]);
        emit(e, this, ARCHIVE_WRITE_32U, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9c60
pub fn hk_server_debug_display_handler_hold_immediate(e: &mut Engine, this: u32) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[1]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[0xb]);
    }
    end_commands(e, this)
}

// Typed from 00dd9df0
pub fn hk_server_debug_display_handler_add_geometry(
    e: &mut Engine,
    this: u32,
    geometries: u32,
    transform: u32,
    id: u32,
    tag: u32,
    _unused_4: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let size = typed_call!(FAMILY,0x00dd_9d70, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(e, geometries));
        emit(e, this, ARCHIVE_WRITE_32, &[size.wrapping_add(0x29) as u32]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[1]);
        typed_call!(FAMILY,0x00dd_9da0, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_is_written_inside_its_own_section_visit(e, this.wrapping_sub(8), geometries));
        emit(e, this, WRITE_TRANSFORM, &[transform]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, 0]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9fe0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_server_debug_display_handler_display_triangle(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        // The copies sit at +0x20 of the exe's frame (aligned: `SUB ESP,0x54` and three pushes
        // under the boundary, 00dda011..00dda027).
        with_aligned_frame(e, TRIANGLE_FRAME_BELOW, |e, frame| {
            let copies = frame + 0x20;
            let copy_vector = |e: &mut Engine, from: u32, to: u32| {
                for lane in 0..4 {
                    let word = e.mem.u32(from + 4 * lane);
                    e.mem.set_u32(to + 4 * lane, word);
                }
            };
            copy_vector(e, b, copies + 0x10);
            copy_vector(e, a, copies);
            copy_vector(e, c, copies + 0x20);
            copy_vector(e, a, copies + 0x30);
            for edge in 0..3u32 {
                let first = copies + 0x10 * edge;
                emit(e, this, ARCHIVE_WRITE_32U, &[0x29]);
                emit(e, this, ARCHIVE_WRITE_COMMAND, &[8]);
                emit(e, this, WRITE_VECTOR, &[first]);
                emit(e, this, WRITE_VECTOR, &[first + 0x10]);
                emit(e, this, ARCHIVE_WRITE_32U, &[color]);
                emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
                emit(e, this, ARCHIVE_WRITE_32, &[tag]);
            }
        });
    }
    end_commands(e, this)
}

// Typed from 00dda0e0
pub fn hk_server_debug_display_handler_display_text(
    e: &mut Engine,
    this: u32,
    text: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let length = clamped_length(e, text);
        emit(e, this, ARCHIVE_WRITE_32U, &[length.wrapping_add(0x13)]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[9]);
        emit(e, this, ARCHIVE_WRITE_16U, &[length]);
        emit(e, this, ARCHIVE_WRITE_RAW, &[text, length]);
        emit(e, this, ARCHIVE_WRITE_32, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dda1a0
pub fn hk_server_debug_display_handler_display3d_text(
    e: &mut Engine,
    this: u32,
    text: u32,
    position: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let length = clamped_length(e, text);
        emit(e, this, ARCHIVE_WRITE_32U, &[length.wrapping_add(0x1f)]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[0x11]);
        emit(e, this, ARCHIVE_WRITE_16U, &[length]);
        emit(e, this, ARCHIVE_WRITE_RAW, &[text, length]);
        emit(e, this, ARCHIVE_WRITE_32, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
        for lane in 0..3 {
            let bits = e.mem.u32(position + 4 * lane);
            emit(e, this, ARCHIVE_WRITE_FLOAT32, &[x87_quiet_bits(bits)]);
        }
    }
    end_commands(e, this)
}

// Typed from 00dda340
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_server_debug_display_handler_update_behavior(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    texts: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let b_size = e.mem.u32(b + 4);
        let d_size = e.mem.u32(d + 4);
        let h_size = e.mem.u32(h + 4);
        let mut record = h_size
            .wrapping_mul(7)
            .wrapping_add(b_size.wrapping_add(d_size.wrapping_mul(2)).wrapping_mul(2))
            .wrapping_add(e.mem.u32(f + 4))
            .wrapping_add(e.mem.u32(g + 4));
        record = record.wrapping_mul(4).wrapping_add(0x19);
        // The exe's frame (aligned: `SUB ESP,0x64` and three pushes under the boundary) holds
        // the lengths of the texts at +0x24, an array that starts empty without storage, and the
        // converted transform at +0x30 (00dda563).
        with_aligned_frame(e, UPDATE_BEHAVIOR_FRAME_BELOW, |e, frame| {
            let lengths = frame + 0x24;
            e.mem.set_u32(lengths, 0);
            e.mem.set_u32(lengths + 4, 0);
            e.mem.set_u32(lengths + 8, 0x8000_0000);
            let mut index = 0i32;
            if e.mem.i32(texts + 4) > 0 {
                loop {
                    let data = e.mem.u32(texts);
                    let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                    let length = if text != 0 {
                        record = record.wrapping_add(2);
                        let length = typed_call!(
                            FAMILY,
                            0x00cb_10d0,
                            crate::havok::dispatch_ops::hkstring::hk_string_str_len(
                                e,
                                Ptr::new(text)
                            )
                        ) as u32;
                        record = record.wrapping_add(length);
                        length
                    } else {
                        0
                    };
                    let router =
                        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let capacity = e.mem.u32(lengths + 8) & 0x3fff_ffff;
                    if e.mem.u32(lengths + 4) == capacity {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(
                            FAMILY,
                            0x00c9_0940,
                            crate::havok::world::reserve_more(
                                e,
                                Ptr::new(allocator),
                                Ptr::new(lengths),
                                4u32 as i32
                            )
                        );
                    }
                    let at = e
                        .mem
                        .u32(lengths)
                        .wrapping_add(e.mem.u32(lengths + 4).wrapping_mul(4));
                    e.mem.set_u32(at, length);
                    let size = e.mem.u32(lengths + 4);
                    e.mem.set_u32(lengths + 4, size.wrapping_add(1));
                    index += 1;
                    if index >= e.mem.i32(texts + 4) {
                        break;
                    }
                }
            }
            emit(e, this, ARCHIVE_WRITE_32U, &[record]);
            emit(e, this, ARCHIVE_WRITE_COMMAND, &[0x12]);
            emit(e, this, ARCHIVE_WRITE_32U, &[b_size]);
            let mut index = 0i32;
            if e.mem.i32(b + 4) > 0 {
                loop {
                    let first = e
                        .mem
                        .u32(e.mem.u32(a).wrapping_add((index as u32).wrapping_mul(4)));
                    emit(e, this, ARCHIVE_WRITE_32U, &[first]);
                    let second = e
                        .mem
                        .u32(e.mem.u32(b).wrapping_add((index as u32).wrapping_mul(4)));
                    emit(e, this, ARCHIVE_WRITE_32U, &[second]);
                    index += 1;
                    if index >= e.mem.i32(b + 4) {
                        break;
                    }
                }
            }
            emit(e, this, ARCHIVE_WRITE_32U, &[d_size]);
            let mut index = 0i32;
            if e.mem.i32(d + 4) > 0 {
                loop {
                    let key = e
                        .mem
                        .u32(e.mem.u32(c).wrapping_add((index as u32).wrapping_mul(4)));
                    emit(e, this, ARCHIVE_WRITE_32U, &[key]);
                    let vector = e.mem.u32(d).wrapping_add((index as u32).wrapping_mul(0x10));
                    emit(e, this, WRITE_VECTOR, &[vector]);
                    index += 1;
                    if index >= e.mem.i32(d + 4) {
                        break;
                    }
                }
            }
            let text_count = u32::from(e.mem.u16(texts + 4));
            emit(e, this, ARCHIVE_WRITE_32U, &[text_count]);
            let mut index = 0i32;
            if e.mem.i32(texts + 4) > 0 {
                loop {
                    let data = e.mem.u32(texts);
                    let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                    if text != 0 {
                        let length = e.mem.u32(
                            e.mem
                                .u32(lengths)
                                .wrapping_add((index as u32).wrapping_mul(4)),
                        );
                        emit(e, this, ARCHIVE_WRITE_16U, &[length]);
                        let data = e.mem.u32(texts);
                        let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                        emit(e, this, ARCHIVE_WRITE_RAW, &[text, length]);
                    }
                    index += 1;
                    if index >= e.mem.i32(texts + 4) {
                        break;
                    }
                }
            }
            emit(e, this, ARCHIVE_WRITE_32U, &[h_size]);
            let mut index = 0i32;
            if e.mem.i32(h + 4) > 0 {
                let converted = frame + 0x30;
                loop {
                    let record_at = e.mem.u32(h).wrapping_add((index as u32).wrapping_mul(0x30));
                    typed_call!(FAMILY,0x00ce_5300, crate::havok::service_ops::support_90_decomposition_copies_three_vectors_and_reports_a_zero_flag_byte::transform_is_built_from_the_product_and_the_translation(e, Ptr::new(record_at), Ptr::new(converted)));
                    emit(e, this, WRITE_TRANSFORM, &[converted]);
                    index += 1;
                    if index >= e.mem.i32(h + 4) {
                        break;
                    }
                }
            }
            for list in [f, g] {
                let count = e.mem.u32(list + 4);
                emit(e, this, ARCHIVE_WRITE_32U, &[count]);
                let mut index = 0i32;
                if e.mem.i32(list + 4) > 0 {
                    loop {
                        let word = e
                            .mem
                            .u32(e.mem.u32(list).wrapping_add((index as u32).wrapping_mul(4)));
                        emit(e, this, ARCHIVE_WRITE_32U, &[word]);
                        index += 1;
                        if index >= e.mem.i32(list + 4) {
                            break;
                        }
                    }
                }
            }
            release_lengths(e, lengths);
        });
    }
    end_commands(e, this)
}
