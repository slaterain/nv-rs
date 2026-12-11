//! `Stars`: the star field's node, its geometry and its rotation.

use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::Stars;
use super::FAMILY;
use crate::{dispatch, draw_f, pathing, scene};

/// `Stars`' vtable (the one the destructor sets).
const STARS_VTABLE: u32 = 0x0104_f1d8;
/// A node's flag setter `00635fe0` (node, flag).
const NODE_SET_FLAG_635FE0: u32 = 0x0063_5fe0;
/// `BSStringT` constructor and destructor; cdecl format into one.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// The format and the two words `LoadGeometry` formats the file name with.
const PATH_FORMAT: u32 = 0x0104_f208;
const PATH_PART_A: u32 = 0x0101_dccc;
const PATH_PART_B: u32 = 0x0101_3444;
/// The stream: constructor, destructor, load, object count and object.
const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;
const STREAM_DESTROY: u32 = 0x0043_d090;
const STREAM_LOAD: u32 = 0x00c3_a8a0;
const STREAM_OBJECT_COUNT: u32 = 0x0043_b1e0;
const STREAM_OBJECT: u32 = 0x0043_b200;
/// `IS_KIND_OF` and the node type `LoadGeometry` checks against; the message printed when
/// the stars file does not load as one node.
const NODE_TYPE: u32 = 0x011f_4428;
const LOAD_FAILED_MESSAGE: u32 = 0x0104_f1e8;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `Model::Model`, `Model::~Model` and the model's root.
const MODEL_CONSTRUCT: u32 = 0x0043_aaf0;
const MODEL_DESTROY: u32 = 0x0043_ab70;
/// The new stars node's flag setter `004902f0`.
const NODE_SET_FLAG_4902F0: u32 = 0x0049_02f0;
/// `NiAVObject::UpdateProperties`.
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// The root's vtable slots: detach a child (+0xE8, one word) and attach a child (+0xDC,
/// child and 1).
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;
const NODE_SLOT_ATTACH_CHILD: u32 = 0xdc;
/// The sky: a value `Update` returns early on when 0 (`0044edb0`) and the hour (`+0xEC`).
const SKY_CHECK_44EDB0: u32 = 0x0044_edb0;
const SKY_HOUR: u32 = 0x0096_6a20;
/// The guard word (bit 0) and the `NiPoint3` of `Update`'s function-local static: the last
/// position given to the stars.
const LAST_POSITION_GUARD: u32 = 0x011c_ce48;
const LAST_POSITION: u32 = 0x011c_ce3c;
/// The base update (`008d0600`), the sky's mode (`00476c90`) and the root's visibility
/// test (`006366b0`).
const BASE_UPDATE: u32 = 0x008d_0600;
const SKY_MODE: u32 = 0x0047_6c90;
const ROOT_SHOWABLE: u32 = 0x0063_66b0;
/// The four hours of the stars' fade, in the order `Update` reads them.
const SKY_HOUR_595FC0: u32 = 0x0059_5fc0;
const SKY_HOUR_63BA30: u32 = 0x0063_ba30;
const SKY_HOUR_595F50: u32 = 0x0059_5f50;
const SKY_HOUR_63B9B0: u32 = 0x0063_b9b0;
/// The `double` fraction of the fade spans (`01011588`).
const FADE_FRACTION: u32 = 0x0101_1588;
/// The `double` the alpha must exceed for the stars to show (`01012060`).
const VISIBLE_ALPHA: u32 = 0x0101_2060;
/// A pointer to the position (three floats) on the sky.
const SKY_POSITION: u32 = 0x0057_eef0;
/// A node's child count and child.
const NODE_CHILD_COUNT: u32 = 0x0045_3470;
const NODE_CHILD: u32 = 0x0043_b4a0;
/// The child's vtable slot answering its geometry (+0x18, no words).
const CHILD_SLOT_GEOMETRY: u32 = 0x18;
/// `NiAVObject::GetProperty`.
const GET_PROPERTY: u32 = 0x00a5_9d30;
/// `thiscall (point, other)`: a comparison of two points (the negation of `004390c0`'s
/// answer).
const POINTS_DIFFER: u32 = 0x0043_9090;
/// The calendar (`011de7b8`) and its days passed.
const CALENDAR_DAYS_PASSED: u32 = 0x0086_7de0;
const CALENDAR: u32 = 0x011d_e7b8;
/// The `double` 24.0 (hours per day) and the `double` factor of the rotation.
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const ROTATION_FACTOR: u32 = 0x0101_ff48;
/// A game setting's `float` address; the rotation period and the axis settings.
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_PERIOD: u32 = 0x011c_ce0c;
const SETTING_AXIS_X: u32 = 0x011c_cdc4;
const SETTING_AXIS_Y: u32 = 0x011c_ce30;
const SETTING_AXIS_Z: u32 = 0x011c_cddc;
/// A float remainder (`004b1520`), the point normalisation (`004a0c10`) and the stars
/// node's rotation (`006404b0`).
const FLOAT_REMAINDER: u32 = 0x004b_1520;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const NODE_ROTATE: u32 = 0x0064_04b0;

/// `spStars` of `this` (a `NiPointer` read).
fn stars_node(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this + Stars::spStars.off)
    )
}

/// `spRoot` of `this`.
fn root_node(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this + Stars::spRoot.off)
    )
}

// Typed from 0063fd90
/// `Stars::Initialize`: forwards `this` and the node pointer to the base body `0063f940`
/// (`SkyObject::Initialize`).
pub fn stars_initialize(e: &mut Engine, this: Ptr, root: Ptr) {
    typed_call!(
        FAMILY,
        0x0063_f940,
        super::skyobject::sky_object_initialize(e, this, root.addr())
    );
}

// Typed from 0063fcf0
/// `Stars`' scalar deleting destructor: runs the destructor and, when bit 0 of the flags is
/// set, frees the object. Answers `this`.
pub fn stars_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0063_fd20, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0063fd20
/// `Stars::~Stars`: sets the vtable, releases `spStars` (assigns 0, then its destructor) and
/// destroys the `SkyObject` base.
pub fn stars_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, STARS_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(base + Stars::spStars.off), Ptr::new(0))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(base + Stars::spStars.off))
    );
    typed_call!(
        FAMILY,
        0x0063_f8d0,
        super::skyobject::sky_object_destructor(e, Ptr::new(base))
    );
}

// Typed from 0063fdb0
/// `Stars::LoadGeometry` `(name)`: with no name (or an empty one) calls `00635fe0(0)` on the
/// root. Otherwise formats the file name into a string, loads it into a stream (a 0x5D4-byte
/// local); unless the stream holds exactly one object of the node type at `011f4428`,
/// prints the failure message and calls `00635fe0(0)` on the root. When it does, builds a
/// `Model` from the stream, calls `00635fe0(1)` on the root, detaches the old stars node from
/// the root, takes the model's node as `spStars`, calls `004902f0(1)` on it, attaches it to
/// the root and updates its properties. The locals are destroyed in reverse order.
pub fn stars_load_geometry(e: &mut Engine, this: Ptr, name: u32) {
    let base = this.addr();
    if name == 0 || e.mem.u8(name) == 0 {
        let root = root_node(e, base);
        e.call(NODE_SET_FLAG_635FE0, &args![root, 0u32]);
        return;
    }
    e.with_stack(8, |e, path| {
        e.call(STRING_CONSTRUCT, &args![path.addr()]);
        e.call(
            STRING_FORMAT,
            &args![path.addr(), PATH_FORMAT, PATH_PART_A, PATH_PART_B, name],
        );
        e.with_stack(0x5d4, |e, stream| {
            e.call(STREAM_CONSTRUCT, &args![stream.addr()]);
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path.addr()));
            let loaded = e
                .call(STREAM_LOAD, &args![stream.addr(), text, 0u32])
                .bool()
                && e.call(STREAM_OBJECT_COUNT, &args![stream.addr()]).u32() == 1
                && {
                    let object = e.call(STREAM_OBJECT, &args![stream.addr(), 0u32]).u32();
                    typed_call!(
                        draw_f::FAMILY,
                        0x0043_b300,
                        draw_f::helpers::is_kind_of(e, NODE_TYPE, Ptr::new(object))
                    )
                };
            if !loaded {
                e.call(PRINT_MESSAGE, &args![LOAD_FAILED_MESSAGE]);
                let root = root_node(e, base);
                e.call(NODE_SET_FLAG_635FE0, &args![root, 0u32]);
            } else {
                e.with_stack(0x10, |e, model| {
                    let text =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path.addr()));
                    e.call(
                        MODEL_CONSTRUCT,
                        &args![model.addr(), text, stream.addr(), 1u32, 0u32],
                    );
                    let root = root_node(e, base);
                    e.call(NODE_SET_FLAG_635FE0, &args![root, 1u32]);
                    let root = root_node(e, base);
                    let old = stars_node(e, base);
                    e.vcall(root, NODE_SLOT_DETACH_CHILD, &args![old]);
                    let node = typed_call!(
                        dispatch::FAMILY,
                        0x0043_b230,
                        dispatch::scene::first_controller(e, Ptr::new(model.addr()))
                    )
                    .addr();
                    typed_call!(
                        scene::FAMILY,
                        0x0066_b0d0,
                        scene::helpers::pointer_assign(
                            e,
                            Ptr::new(base + Stars::spStars.off),
                            Ptr::new(node)
                        )
                    );
                    let node = stars_node(e, base);
                    e.call(NODE_SET_FLAG_4902F0, &args![node, 1u32]);
                    let root = root_node(e, base);
                    let node = stars_node(e, base);
                    e.vcall(root, NODE_SLOT_ATTACH_CHILD, &args![node, 1u32]);
                    let node = stars_node(e, base);
                    e.call(UPDATE_PROPERTIES, &args![node]);
                    e.call(MODEL_DESTROY, &args![model.addr()]);
                });
            }
            e.call(STREAM_DESTROY, &args![stream.addr()]);
        });
        e.call(STRING_DESTROY, &args![path.addr()]);
    });
}

/// A float the code keeps after `FSTP dword` of a callee's `ST0`.
fn float_result(e: &mut Engine, callee: u32, object: u32) -> u32 {
    x87_store32(e.call(callee, &args![object]).f64())
}

// Typed from 00640020
/// `Stars::Update` `(sky, seconds)`: unless the sky's `0044edb0` answers 0, clears `fAlpha`,
/// constructs the function-local last position (0, 0, 0) once, runs the base update, and in
/// sky modes 3 and 2 only: culls the root when `006366b0` says the stars may not show;
/// otherwise computes `fAlpha` from the hour and the four fade hours `a`, `b`, `c`, `d`
/// (`b - (b - a) * k` and `c - (c - d) * k` with the `double` `k` at `01011588`): the
/// fraction of one of the two fades, 0 between them and 1 otherwise ([`fade_alpha`] has the
/// exact tests). With `fAlpha` above the `double` at `01012060` it shows the root, gives
/// each child geometry's property of type 3 and kind 0xD the sky's position (when it moved)
/// and the alpha, keeps the position, and rotates the stars node by the angle of the day
/// (days passed plus hour / 24, a remainder of the period setting, times the factor at
/// `0101ff48`, over the period) about the normalized axis setting; otherwise culls the
/// root.
pub fn stars_update(e: &mut Engine, this: Ptr, sky: u32, seconds: u32) {
    let base = this.addr();
    if e.call(SKY_CHECK_44EDB0, &args![sky]).u32() == 0 {
        return;
    }
    let hour = float_result(e, SKY_HOUR, sky);
    e.mem.set_u32(base + Stars::fAlpha.off, 0.0f32.to_bits());
    let guard: u32 = e.global(LAST_POSITION_GUARD);
    if guard & 1 == 0 {
        e.set_global(LAST_POSITION_GUARD, guard | 1);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, LAST_POSITION, 0u32, 0u32, 0u32)
        );
    }
    e.call(BASE_UPDATE, &args![base, sky, x87_quiet_bits(seconds)]);
    if e.call(SKY_MODE, &args![sky]).u32() != 3 && e.call(SKY_MODE, &args![sky]).u32() != 2 {
        return;
    }
    let root = root_node(e, base);
    if !e.call(ROOT_SHOWABLE, &args![root]).bool() {
        let root = root_node(e, base);
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(root), 1)
        );
        return;
    }
    let a = float_result(e, SKY_HOUR_595FC0, sky);
    let b = float_result(e, SKY_HOUR_63BA30, sky);
    let c = float_result(e, SKY_HOUR_595F50, sky);
    let d = float_result(e, SKY_HOUR_63B9B0, sky);
    let fraction: f64 = e.global(FADE_FRACTION);
    let from_b = x87_store32(x87_sub(
        x87_m32(b),
        x87_mul(x87_sub(x87_load32(b), x87_m32(a)), fraction),
    ));
    let from_c = x87_store32(x87_sub(
        x87_m32(c),
        x87_mul(x87_sub(x87_load32(c), x87_m32(d)), fraction),
    ));
    let alpha = fade_alpha(hour, b, d, from_b, from_c);
    e.mem.set_u32(base + Stars::fAlpha.off, alpha);
    let visible: f64 = e.global(VISIBLE_ALPHA);
    let shows = x87_load32(e.mem.u32(base + Stars::fAlpha.off)) > visible;
    if !shows {
        let root = root_node(e, base);
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(root), 1)
        );
        return;
    }
    let root = root_node(e, base);
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(root), 0)
    );
    let at = e.call(SKY_POSITION, &args![sky]).u32();
    e.with_stack(0xc, |e, position| {
        let position = position.addr();
        for word in 0..3 {
            let value = e.mem.u32(at + 4 * word);
            e.mem.set_u32(position + 4 * word, value);
        }
        update_children(e, base, position);
        for word in 0..3 {
            let value = e.mem.u32(position + 4 * word);
            e.set_global(LAST_POSITION + 4 * word, value);
        }
    });
    rotate_stars(e, base, sky);
}

/// `fAlpha` of [`stars_update`] (bits of the stored float) from the hour and the fade hours,
/// with the exe's comparisons (a NaN takes the last branch of each test).
fn fade_alpha(hour: u32, b: u32, d: u32, from_b: u32, from_c: u32) -> u32 {
    let (hour_value, b_value, d_value) = (x87_load32(hour), x87_load32(b), x87_load32(d));
    let (from_b_value, from_c_value) = (x87_load32(from_b), x87_load32(from_c));
    if hour_value > d_value && from_c_value > hour_value {
        let rest = x87_sub(x87_load32(from_c), x87_m32(hour));
        let span = x87_sub(x87_load32(from_c), x87_m32(d));
        return x87_store32(x87_div(rest, span));
    }
    if hour_value >= from_c_value && from_b_value >= hour_value {
        return 0.0f32.to_bits();
    }
    if hour_value > from_b_value && b_value > hour_value {
        let done = x87_sub(x87_load32(hour), x87_m32(from_b));
        let span = x87_sub(x87_load32(b), x87_m32(from_b));
        return x87_store32(x87_div(done, span));
    }
    1.0f32.to_bits()
}

/// The children loop of [`stars_update`]: each child of the stars node with a geometry whose
/// property of type 3 is of kind 0xD gets the position (when it differs from the last one)
/// and the alpha.
fn update_children(e: &mut Engine, base: u32, position: u32) {
    let count = if stars_node(e, base) != 0 {
        let node = stars_node(e, base);
        e.call(NODE_CHILD_COUNT, &args![node]).u32()
    } else {
        0
    };
    let mut index = 0u32;
    while index < count {
        let node = stars_node(e, base);
        let child = e.call(NODE_CHILD, &args![node, index]).u32();
        if child != 0 {
            let geometry = e.vcall(child, CHILD_SLOT_GEOMETRY, &args![]).u32();
            if geometry != 0 {
                let property = matching_property(e, geometry);
                if property != 0 {
                    if e.call(POINTS_DIFFER, &args![LAST_POSITION, position])
                        .bool()
                    {
                        for word in 0..3 {
                            let value = x87_quiet_bits(e.mem.u32(position + 4 * word));
                            e.mem.set_u32(property + 0x60 + 4 * word, value);
                        }
                    }
                    let alpha = x87_quiet_bits(e.mem.u32(base + Stars::fAlpha.off));
                    e.mem.set_u32(property + 0x6c, alpha);
                }
            }
        }
        index = index.wrapping_add(1);
    }
}

/// The geometry's property of type 3 when its kind is 0xD, else 0.
fn matching_property(e: &mut Engine, geometry: u32) -> u32 {
    if e.call(GET_PROPERTY, &args![geometry, 3u32]).u32() == 0 {
        return 0;
    }
    let property = e.call(GET_PROPERTY, &args![geometry, 3u32]).u32();
    if typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(property))
    ) != 0xd
    {
        return 0;
    }
    e.call(GET_PROPERTY, &args![geometry, 3u32]).u32()
}

/// The rotation of [`stars_update`].
fn rotate_stars(e: &mut Engine, base: u32, sky: u32) {
    let days = f64::from(e.call(CALENDAR_DAYS_PASSED, &args![CALENDAR]).u32());
    let hour = e.call(SKY_HOUR, &args![sky]).f64();
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let day = x87_store32(x87_add(x87_div(hour, hours_per_day), days));
    let period_at = e.call(SETTING_FLOAT, &args![SETTING_PERIOD]).u32();
    let period = x87_quiet_bits(e.mem.u32(period_at));
    let remainder = e
        .call(FLOAT_REMAINDER, &args![x87_quiet_bits(day), period])
        .f64();
    let factor: f64 = e.global(ROTATION_FACTOR);
    let scaled = x87_mul(remainder, factor);
    let period_at = e.call(SETTING_FLOAT, &args![SETTING_PERIOD]).u32();
    let angle = x87_store32(x87_div(scaled, x87_load32(e.mem.u32(period_at))));
    let z_at = e.call(SETTING_FLOAT, &args![SETTING_AXIS_Z]).u32();
    let z = x87_quiet_bits(e.mem.u32(z_at));
    let y_at = e.call(SETTING_FLOAT, &args![SETTING_AXIS_Y]).u32();
    let y = x87_quiet_bits(e.mem.u32(y_at));
    let x_at = e.call(SETTING_FLOAT, &args![SETTING_AXIS_X]).u32();
    let x = x87_quiet_bits(e.mem.u32(x_at));
    e.with_stack(0xc, |e, axis| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, axis.addr(), x, y, z)
        );
        e.call(POINT_NORMALIZE, &args![axis.addr()]);
        if stars_node(e, base) != 0 {
            let axis = axis.addr();
            let (x, y, z) = (
                x87_quiet_bits(e.mem.u32(axis)),
                x87_quiet_bits(e.mem.u32(axis + 4)),
                x87_quiet_bits(e.mem.u32(axis + 8)),
            );
            let node = stars_node(e, base);
            e.call(NODE_ROTATE, &args![node, x87_quiet_bits(angle), x, y, z]);
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_fd90, stars_initialize(Ptr, Ptr)),
        entry!(0x0063_fcf0, stars_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0063_fd20, stars_destructor(Ptr)),
        entry!(0x0063_fdb0, stars_load_geometry(Ptr, u32)),
        entry!(0x0064_0020, stars_update(Ptr, u32, u32)),
    ]
}
