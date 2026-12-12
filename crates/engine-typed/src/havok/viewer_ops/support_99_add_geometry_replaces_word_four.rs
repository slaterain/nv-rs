use engine_core::prelude::*;
fn process_id(e: &Engine) -> u32 {
    e.global::<u32>(PROCESS_ID)
}
fn target_object(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_sub(8))
}
const PROCESS_ID: u32 = 0x0126_9cdc;
// Typed from 00ddc8e0
pub fn add_geometry_replaces_word_four(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
    arg_5: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x4, &args![arg_1, arg_2, arg_3, tag, arg_5])
        .u32()
}

// Typed from 00ddc900
pub fn add_geometry_instance_replaces_word_four(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
    arg_5: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x8, &args![arg_1, arg_2, arg_3, tag, arg_5])
        .u32()
}

// Typed from 00ddc920
pub fn second_display_geometry_replaces_word_five(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x3c, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}

// Typed from 00ddc940
pub fn first_display_geometry_replaces_word_four(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x38, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddc960
pub fn set_geometry_color_replaces_word_three(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    _unused_3: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0xc, &args![arg_1, arg_2, tag]).u32()
}

// Typed from 00ddc980
pub fn update_geometry_replaces_word_three(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    _unused_3: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x10, &args![arg_1, arg_2, tag]).u32()
}

// Typed from 00ddc9a0
pub fn remove_geometry_replaces_word_two(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    _unused_2: u32,
    arg_3: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x14, &args![arg_1, tag, arg_3]).u32()
}

// Typed from 00ddca10
pub fn display_point_replaces_word_four(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x20, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddca30
pub fn display_line_replaces_word_five(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x24, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}

// Typed from 00ddca50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn display_triangle_replaces_word_six(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    arg_5: u32,
    _unused_6: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(
        handler,
        0x28,
        &args![arg_1, arg_2, arg_3, arg_4, arg_5, tag],
    )
    .u32()
}

// Typed from 00ddca70
pub fn display_text_replaces_word_four(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x2c, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddca90
pub fn display_3d_text_replaces_word_five(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    let handler = target_object(e, this);
    let tag = process_id(e);
    e.vcall(handler, 0x30, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}
