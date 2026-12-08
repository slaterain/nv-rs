//! `bhkConvexShape` (`bhkconvexshape.obj`): the destructor, the Cinfo copy, the binary load and
//! save and the viewer strings. It is the base of the box, capsule, convex list, convex sweep,
//! convex transform and convex vertices shapes.
//!
//! `bhkConvexShape` (0x14 bytes) is a `bhkShape`: the Havok shape at `+8`, the Cinfo at `+0xC`.
//! Its Cinfo (answered by virtual slot `0xB4`) keeps the radius at `+4`; the Havok shape keeps it
//! at `+0x10`.
//!
//! **Threads.** Shapes are built, streamed and queried on the main thread and the Havok threads:
//! [`Threads::Both`] as the family. **Floats.** The radius is moved as a word through the x87
//! stack ([`x87_quiet_bits`]); the viewer string multiplies it by a scale in one `f32` multiply.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// `bhkSerializable::Kill` (`00c876a0`), the `bhkSphereRepShape` destructor body (`00ca0540`)
/// and its `GetViewerStrings` (`00ca05b0`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SPHERE_REP_SHAPE_DESTRUCT: u32 = 0x00ca_0540;
const SPHERE_REP_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00ca_05b0;
/// `bhkShape`'s `CopyCinfo` (`00c84e20`), `LoadBinary` (`00c84d00`) and `SaveBinary`
/// (`00c84d50`).
const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
/// `NiGetViewerString` for a text (`00a7d330`) and for a float under a name (`00a7d550`).
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
/// The string array's grow (`0096ad30`) and store (`0096ae90`).
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The vtable the destructor writes, the live-object count it lowers, the global holding the
/// class text and the float constants of the radius string.
const CONVEX_SHAPE_VTABLE: u32 = 0x0103_0a24;
const CONVEX_SHAPE_COUNT: u32 = 0x0126_8250;
const CLASS_TEXT: u32 = 0x0126_8254;
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const RADIUS_SCALE: u32 = 0x011b_15c0;
const RADIUS_NAME: u32 = 0x0101_5a9c;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

/// Raises the per-thread allocation word to 0x10 and answers the old value.
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}

/// Puts the per-thread allocation word back.
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

/// The Cinfo of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// The bits of the radius of `this`: the Havok shape's float at `+0x10` through the x87 stack,
/// or the default when there is no `this` or no Havok shape.
fn radius_bits(e: &Engine, this: Ptr) -> u32 {
    let shape = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    if shape == 0 {
        x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS))
    } else {
        x87_quiet_bits(e.mem.u32(shape + 0x10))
    }
}

/// Appends `text` to the viewer-string list: grows it by its grow-by (`0096ad30`) when the
/// count (`+0xA`) has reached the capacity (`+8`), then stores at the count's index
/// (`0096ae90`).
fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    let index = u32::from(e.mem.u16(list + 0xa));
    let capacity = u32::from(e.mem.u16(list + 8));
    if index >= capacity {
        let grow_by = u32::from(e.mem.u16(list + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![list, grow_by + index]);
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![list, index, value]);
    });
}

// Typed from 00c9fb00
/// `bhkConvexShape::~bhkConvexShape`: sets the class vtable, runs `bhkSerializable::Kill`,
/// decrements the live-object count at `01268250` and runs the `bhkSphereRepShape` destructor
/// body (`00ca0540`).
pub fn bhk_convex_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CONVEX_SHAPE_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(CONVEX_SHAPE_COUNT);
    e.set_global(CONVEX_SHAPE_COUNT, count.wrapping_sub(1));
    e.call(SPHERE_REP_SHAPE_DESTRUCT, &args![this]);
}

// Typed from 00c9fb70
/// `bhkConvexShape::CopyCinfo`: `bhkShape::CopyCinfo`, then the radius into the Cinfo's `+4`:
/// the Havok shape's float at `+0x10`, or the default at `010c72bc` when there is no `this` or
/// no Havok shape (both through the x87 stack).
pub fn bhk_convex_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    e.call(SHAPE_COPY_CINFO, &args![this, cinfo]);
    let radius = radius_bits(e, this);
    e.mem.set_u32(cinfo + 4, radius);
}

// Typed from 00c9fbc0
/// `bhkConvexShape::LoadBinary`: `bhkShape::LoadBinary`, then, when the stream's byte at
/// `+0x1E5` is not 1, the Cinfo's radius (`+4`) is byte-swapped.
pub fn bhk_convex_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        let radius = e.mem.u32(cinfo + 4);
        e.mem.set_u32(cinfo + 4, radius.swap_bytes());
    }
}

// Typed from 00c9fc00
/// `bhkConvexShape::SaveBinary`: takes the Cinfo, byte-swaps its radius (`+4`) when the
/// stream's byte at `+0x1E4` is not 1, runs `bhkShape::SaveBinary`, and swaps the radius back
/// under the same condition.
pub fn bhk_convex_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let radius = e.mem.u32(cinfo + 4);
        e.mem.set_u32(cinfo + 4, radius.swap_bytes());
    }
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let radius = e.mem.u32(cinfo + 4);
        e.mem.set_u32(cinfo + 4, radius.swap_bytes());
    }
}

// Typed from 00c9fc50
/// `bhkConvexShape::GetViewerStrings`: in the Havok allocation scope runs
/// `bhkSphereRepShape::GetViewerStrings`, then appends the viewer string of the text in the
/// global at `01268254` and the viewer string made under the name at `01015a9c` from the
/// radius (see `CopyCinfo`) times the float at `011b15c0`.
pub fn bhk_convex_shape_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    e.call(SPHERE_REP_SHAPE_GET_VIEWER_STRINGS, &args![this, list]);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    let radius = f32::from_bits(radius_bits(e, this));
    let scaled = radius * e.global::<f32>(RADIUS_SCALE);
    let text = e
        .call(VIEWER_STRING_FLOAT, &args![RADIUS_NAME, scaled.to_bits()])
        .u32();
    add_viewer_string(e, list, text);
    leave_scope(e, old);
}
