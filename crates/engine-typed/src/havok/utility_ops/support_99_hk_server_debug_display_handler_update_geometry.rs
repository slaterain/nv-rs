use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;
const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;
const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;
const WRITE_TRANSFORM: u32 = 0x00dd_a740;
fn begin_commands(e: &mut Engine, this: u32) {
    let section = e.mem.u32(this + 8);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
}
fn emit(e: &mut Engine, this: u32, function: u32, words: &[u32]) {
    let archive = e.mem.u32(this + 4);
    let mut all = vec![archive];
    all.extend_from_slice(words);
    e.call(function, &all);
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
const WRITE_VECTOR: u32 = 0x00dd_a730;
fn sign_word(value: u32) -> u32 {
    ((value as i32) >> 31) as u32
}
const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;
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
// Typed from 00dd98c0
pub fn hk_server_debug_display_handler_update_geometry(
    e: &mut Engine,
    this: u32,
    transform: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[0x29]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[2]);
        emit(e, this, WRITE_TRANSFORM, &[transform]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, 0]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9950
pub fn hk_server_debug_display_handler_remove_geometry(
    e: &mut Engine,
    this: u32,
    id: u32,
    tag: u32,
    _unused_2: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[0xd]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[4]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, 0]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9b40
pub fn hk_server_debug_display_handler_display_line(
    e: &mut Engine,
    this: u32,
    from: u32,
    to: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[0x29]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[8]);
        emit(e, this, WRITE_VECTOR, &[from]);
        emit(e, this, WRITE_VECTOR, &[to]);
        emit(e, this, ARCHIVE_WRITE_32U, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9be0
pub fn hk_server_debug_display_handler_send_mem_stats_dump(
    e: &mut Engine,
    this: u32,
    data: u32,
    size: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        emit(e, this, ARCHIVE_WRITE_32U, &[size.wrapping_add(5)]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[0xf]);
        emit(e, this, ARCHIVE_WRITE_32, &[size]);
        emit(e, this, ARCHIVE_WRITE_RAW, &[data, size]);
    }
    end_commands(e, this)
}

// Typed from 00dd9e90
pub fn hk_server_debug_display_handler_display_geometry_ov2(
    e: &mut Engine,
    this: u32,
    geometries: u32,
    transform: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let size = typed_call!(FAMILY,0x00dd_9d70, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(e, geometries));
        emit(e, this, ARCHIVE_WRITE_32, &[size.wrapping_add(0x2d) as u32]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[5]);
        typed_call!(FAMILY,0x00dd_9da0, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_is_written_inside_its_own_section_visit(e, this.wrapping_sub(8), geometries));
        emit(e, this, WRITE_TRANSFORM, &[transform]);
        emit(e, this, ARCHIVE_WRITE_32U, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dd9f40
pub fn hk_server_debug_display_handler_display_geometry(
    e: &mut Engine,
    this: u32,
    geometries: u32,
    color: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let size = typed_call!(FAMILY,0x00dd_9d70, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(e, geometries));
        emit(e, this, ARCHIVE_WRITE_32, &[size.wrapping_add(0x11) as u32]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[6]);
        typed_call!(FAMILY,0x00dd_9da0, crate::havok::group_ops::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it::the_geometry_array_is_written_inside_its_own_section_visit(e, this.wrapping_sub(8), geometries));
        emit(e, this, ARCHIVE_WRITE_32U, &[color]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}

// Typed from 00dda290
pub fn hk_server_debug_display_handler_display_annotation(
    e: &mut Engine,
    this: u32,
    text: u32,
    id: u32,
    tag: u32,
) -> u32 {
    begin_commands(e, this);
    if e.mem.u32(this + 4) != 0 {
        let length = clamped_length(e, text);
        emit(e, this, ARCHIVE_WRITE_32U, &[length.wrapping_add(0xf)]);
        emit(e, this, ARCHIVE_WRITE_COMMAND, &[0x14]);
        emit(e, this, ARCHIVE_WRITE_16U, &[length]);
        emit(e, this, ARCHIVE_WRITE_RAW, &[text, length]);
        emit(e, this, ARCHIVE_WRITE_64U, &[id, sign_word(id)]);
        emit(e, this, ARCHIVE_WRITE_32, &[tag]);
    }
    end_commands(e, this)
}
