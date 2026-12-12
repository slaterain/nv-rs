use super::layouts::HkDebugDisplay;
use engine_core::prelude::*;
const SLOT_UPDATE_GEOMETRY: u32 = 0x10;
fn forward_to_handlers(e: &mut Engine, this: Ptr<HkDebugDisplay>, slot: u32, words: &[u32]) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let mut index = 0i32;
    while e.get(this, HkDebugDisplay::handlerCount) > index {
        let handlers = e.get(this, HkDebugDisplay::handlers).addr();
        let handler = e
            .mem
            .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(handler, slot, words);
        index = index.wrapping_add(1);
    }
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const SLOT_REMOVE_GEOMETRY: u32 = 0x14;
const SLOT_UPDATE_BEHAVIOR: u32 = 0x1c;
const SLOT_DISPLAY_POINT: u32 = 0x20;
const SLOT_DISPLAY_LINE: u32 = 0x24;
const SLOT_DISPLAY_TRIANGLE: u32 = 0x28;
const SLOT_DISPLAY_TEXT: u32 = 0x2c;
const SLOT_DISPLAY_3D_TEXT: u32 = 0x30;
const SLOT_DISPLAY_GEOMETRY_WITH_TAG: u32 = 0x3c;
const SLOT_DISPLAY_GEOMETRY: u32 = 0x38;
// Typed from 00c984f0
pub fn hk_debug_display_update_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_UPDATE_GEOMETRY, &[a, b, c]);
}

// Typed from 00c98540
pub fn hk_debug_display_remove_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_REMOVE_GEOMETRY, &[a, b, c]);
}

// Typed from 00c98600
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_debug_display_update_behavior(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
) {
    forward_to_handlers(e, this, SLOT_UPDATE_BEHAVIOR, &[a, b, c, d, f, g, h, i]);
}

// Typed from 00c98670
pub fn hk_debug_display_display_point(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_POINT, &[a, b, c, d]);
}

// Typed from 00c986c0
pub fn hk_debug_display_display_line(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_LINE, &[a, b, c, d, f]);
}

// Typed from 00c98720
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_debug_display_display_triangle(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_TRIANGLE, &[a, b, c, d, f, g]);
}

// Typed from 00c990b0
pub fn hk_debug_display_display_text(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_TEXT, &[a, b, c, d]);
}

// Typed from 00c99100
pub fn hk_debug_display_display_3d_text(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_3D_TEXT, &[a, b, c, d, f]);
}

// Typed from 00c99160
pub fn hk_debug_display_display_geometry_with_tag(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_GEOMETRY_WITH_TAG, &[a, b, c, d, f]);
}

// Typed from 00c991c0
pub fn hk_debug_display_display_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_GEOMETRY, &[a, b, c, d]);
}

// The camera handler takes the original seven argument words.
#[allow(clippy::too_many_arguments)]
// Typed from 00c98590
pub fn update_camera(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
) {
    forward_to_handlers(
        e,
        this,
        0x18,
        &[
            a,
            b,
            c,
            x87_quiet_bits(d),
            x87_quiet_bits(f),
            x87_quiet_bits(g),
            h,
        ],
    );
}
