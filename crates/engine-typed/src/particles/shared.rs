//! Steps several class functions of this family share: appending to a viewer-string array, one read
//! or write through an `NiStream`'s binary stream, a word copy, and the field-to-system transform
//! the field modifiers build.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiStream`'s input stream (+0x24c) and output stream (+0x250), a binary stream's position (+4),
/// its read function (+8) and its write function (+0xc).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x04;
const BINARY_STREAM_READ: u32 = 0x08;
const BINARY_STREAM_WRITE: u32 = 0x0c;
/// The viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// Appends `text` to the viewer-string array (the inlined `Add`): grown to size plus step when the
/// 16-bit size (+0xa) has reached the capacity (+8), then stored at the old size through a stack
/// word.
pub(super) fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// One read through the stream's read function into `buffer`: the word at `slot` set to
/// `component` and passed as the component size; the position advances by the bytes read.
pub(super) fn stream_read(
    e: &mut Engine,
    stream: u32,
    buffer: u32,
    size: u32,
    component: u32,
    slot: u32,
) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// One write through the stream's output: `size` bytes from `source`, the count word at `count`
/// set to `size` first; the result is added to the output's position.
pub(super) fn stream_write(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(count, size);
    let put = e
        .call(write, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(put),
    );
}

/// The field modifier's target system (+0x10) and field object (+0x18), an `NiAVObject`'s world
/// transform (+0x68), `NiTransform::Invert` (`004b4880`) and the transform product (`0062c250`).
const FIELD_TARGET: u32 = 0x10;
const FIELD_OBJECT: u32 = 0x18;
const WORLD: u32 = 0x68;
const TRANSFORM_INVERT: u32 = 0x004b_4880;
const TRANSFORM_TIMES_TRANSFORM: u32 = 0x0062_c250;

/// The field object's transform in the particle system's space, as the field modifiers build it:
/// the field object's world copied to `field`, the system's to `system`, the system's inverted into
/// `inverse` and the product `inverse * field` written over `system`.
pub(super) fn field_in_system_space(
    e: &mut Engine,
    this: u32,
    field: u32,
    system: u32,
    inverse: u32,
) {
    let field_object = e.mem.u32(this.wrapping_add(FIELD_OBJECT));
    copy_words(e, field, field_object.wrapping_add(WORLD), 13);
    let target = e.mem.u32(this.wrapping_add(FIELD_TARGET));
    copy_words(e, system, target.wrapping_add(WORLD), 13);
    e.call(TRANSFORM_INVERT, &args![system, inverse]);
    e.call(TRANSFORM_TIMES_TRANSFORM, &args![inverse, system, field]);
}

/// `words` words from `from` to `to`.
pub(super) fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), value);
    }
}
