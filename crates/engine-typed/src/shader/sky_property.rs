//! `SkyShaderProperty`'s methods the linker placed after `skyshaderproperty.cpp`: the load and
//! save, the constructor and destructor, the RTTI getter, the factory and deleting destructor, the
//! member copy, the clamp setters, the clone and the viewer strings.
//!
//! The class is 0x90 bytes on PC (the [`SkyShaderProperty`] image in [`super::sky`]): its own
//! fields sit 8 bytes lower than the Xbox PDB's. No float maths beyond copies and one product
//! whose steps round as the running thread's x87 does (`fBlendValue`'s and the colour channels'
//! copies are `x87_quiet_bits`, the colour's product is rounded to 24 bits on the main thread).

use crate::image;
use crate::native::{float_precision, round_to_24_bits};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The class's vtable (`010b8ce0`) and RTTI record (`012005b8`).
const VTABLE: u32 = 0x010b_8ce0;
const RTTI: u32 = 0x0120_05b8;
/// The `u16` counter that numbers the cloud layers as they load (`012005b4`).
const CLOUD_LAYER_COUNTER: u32 = 0x0120_05b4;
/// The `NiColorA` the constructor copies into `VertexColor` (`011a9be0`).
const DEFAULT_VERTEX_COLOR: u32 = 0x011a_9be0;
/// `BSShaderProperty`'s constructor (`00ba8e50`), destructor body (`00baa0e0`), `LoadBinary`
/// (`00ba92c0`), member copy (`00ba8b10`), `SaveBinary` (`00ba9380`) and `GetViewerStrings`
/// (`00ba9890`).
const BASE_CONSTRUCT: u32 = 0x00ba_8e50;
const BASE_LOAD_BINARY: u32 = 0x00ba_92c0;
const BASE_COPY_MEMBERS: u32 = 0x00ba_8b10;
const BASE_SAVE_BINARY: u32 = 0x00ba_9380;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00ba_9890;
/// The stream's string read (`00a64ce0`) and write (`00a64160`), and the `BSStringT` set
/// (`004037f0`).
const STREAM_READ_STRING: u32 = 0x00a6_4ce0;
const STREAM_SAVE_STRING: u32 = 0x00a6_4160;
const STRING_SET: u32 = 0x0040_37f0;
/// The Ni free (`00aa10f0`), allocation (`00aa13e0`) and sized free (`00aa1460`); the memory
/// manager (`011f6238`) and its free (`00aa4060`).
const NI_FREE: u32 = 0x00aa_10f0;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_FREE_SIZED: u32 = 0x00aa_1460;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_FREE: u32 = 0x00aa_4060;
/// The interlocked imports.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// The viewer-string makers (`00a7d330` a name, `_ov7` `00a7d4d0` an int, `_ov9` `00a7d550` a
/// float, `_ov10` `00a7d5a0` a pointer, `_ov11` `00a7d5e0` a text), the string array's grow
/// (`0096ad30`) and set (`0096ae90`), the texture name (`00c4bb40`), the formatter
/// (`00406d00`) and `_ftol2_sse` (`00ec62c0`).
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const GET_TEXTURE_NAME: u32 = 0x00c4_bb40;
const FORMAT: u32 = 0x0040_6d00;
const FTOL: u32 = 0x00ec_62c0;
/// The viewer-string labels and the `double` 255 the colour channels are scaled by.
const SO_TYPE_LABEL: u32 = 0x010b_8de8;
const BLEND_TEXTURE_LABEL: u32 = 0x010b_8dd8;
const BLEND_VALUE_LABEL: u32 = 0x010b_8dcc;
const BASE_TEXTURE_LABEL: u32 = 0x010a_e79c;
const BLEND_COLOR_LABEL: u32 = 0x010b_8db4;
const COLOR_FORMAT: u32 = 0x010b_8dc0;
const EMPTY_TEXT: u32 = 0x0101_1584;
const CHANNEL_SCALE: u32 = 0x0101_e568;

image! {
    /// `SkyShaderProperty` on PC, 0x90 bytes: the fields this module reads, the rest unnamed.
    pub struct SkyShaderProperty / SkyShaderPropertyImage: 0x90 {
        0x00 vtable: u32,
        0x04 base: [u8; 0x18],
        /// `iShaderPropertyType`.
        0x1c shader_property_type: u32,
        0x20 base_2: [u8; 0x40],
        /// `VertexColor`: four floats.
        0x60 vertex_color: [u32; 4],
        /// `spBaseMap`.
        0x70 sp_base_map: u32,
        /// `TextureFilename`: the text pointer and its length word.
        0x74 texture_name: u32,
        0x78 texture_length: u16,
        0x7a texture_capacity: u16,
        /// `TextureClampMode`.
        0x7c clamp_mode: u32,
        /// `spBlendTexture` and `fBlendValue`.
        0x80 blend_texture: u32,
        0x84 blend_value: u32,
        /// `usCloudLayer` and its padding.
        0x88 cloud_layer: u16,
        0x8a padding_8a: u16,
        /// `soType`.
        0x8c so_type: u32,
    }
}

fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// A reference-counted object released: `InterlockedDecrement` on its count at +4, and deleted
/// through its vtable slot +4 when that answers 0.
fn release_reference(e: &mut Engine, object: u32) {
    let left = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// One read through the stream's reader (`+0x24c`): its function at `+8` called with (reader,
/// destination, 4, the address of the count word, 1), the answer added to the reader's `+4`.
fn stream_read_word(e: &mut Engine, stream: u32, dest: u32, count: u32) {
    let reader = word(e, stream + 0x24c);
    let read = word(e, reader + 8);
    let done = e.call(read, &args![reader, dest, 4u32, count, 1u32]).u32();
    let total = word(e, reader + 4).wrapping_add(done);
    e.mem.set_u32(reader + 4, total);
}

/// One write through the stream's writer (`+0x250`): its function at `+0xc` called with (writer,
/// source, 4, the address of a count word holding 4, 1), the answer added to the writer's `+4`.
fn stream_write_word(e: &mut Engine, stream: u32, source: u32) {
    e.with_stack(4, |e, count| {
        let writer = word(e, stream + 0x250);
        let write = word(e, writer + 0xc);
        e.mem.set_u32(count.addr(), 4);
        let done = e
            .call(write, &args![writer, source, 4u32, count, 1u32])
            .u32();
        let total = word(e, writer + 4).wrapping_add(done);
        e.mem.set_u32(writer + 4, total);
    });
}

/// An `NiPointer` assignment from this property's slot to the clone's, as the copy inlines it.
fn copy_pointer(e: &mut Engine, source: u32, target: u32) {
    let old = word(e, target);
    if old == word(e, source) {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    let new = word(e, source);
    e.mem.set_u32(target, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

/// Adds `text` at the end of the viewer-string array: grown first when full.
fn add_viewer_string(e: &mut Engine, strings: u32, element: u32, text: u32) {
    e.mem.set_u32(element, text);
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    if size >= capacity {
        let grow = u32::from(e.mem.u16(strings + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow.wrapping_add(size)]);
    }
    e.call(ARRAY_SET_AT, &args![strings, size, element]);
}

// Typed from 00baea50
/// `LoadBinary` (slot +0x4c), one word (the stream): the base load, four bytes into the clamp
/// mode, the texture file name (read into a stack slot, set with length 0, freed), four bytes
/// into `soType`; a cloud property (type 3) takes the cloud layer counter and counts it up.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    e.call(BASE_LOAD_BINARY, &args![base, stream]);
    e.with_stack(8, |e, frame| {
        let count = frame.addr();
        let slot = count + 4;
        e.mem.set_u32(slot, stream);
        e.mem.set_u32(count, 4);
        stream_read_word(e, stream, base + SkyShaderProperty::clamp_mode.off, count);
        e.mem.set_u32(slot, 0);
        e.call(STREAM_READ_STRING, &args![stream, slot]);
        let text = word(e, slot);
        e.call(
            STRING_SET,
            &args![base + SkyShaderProperty::texture_name.off, text, 0u32],
        );
        let text = word(e, slot);
        e.call(NI_FREE, &args![text]);
        e.mem.set_u32(count, 4);
        stream_read_word(e, stream, base + SkyShaderProperty::so_type.off, count);
    });
    if word(e, base + SkyShaderProperty::so_type.off) == 3 {
        let layer = e.mem.u16(CLOUD_LAYER_COUNTER);
        e.mem
            .set_u16(base + SkyShaderProperty::cloud_layer.off, layer);
        e.mem.set_u16(CLOUD_LAYER_COUNTER, layer.wrapping_add(1));
    }
}

// Typed from 00baeb80
/// The class's constructor: the base constructor, the vtable, `VertexColor` zeroed, no base map,
/// an empty file name, clamp mode 3, no blend texture, blend value 0, cloud layer 0, `soType` 8,
/// `VertexColor` copied from `011a9be0`, property type 0xd. (The compiler's `NiPointer` release
/// of the blend texture's old value runs on the 0 it just stored, so it never releases;
/// translated as the code has it.) Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(BASE_CONSTRUCT, &args![base]);
    e.mem.set_u32(base, VTABLE);
    for offset in [0x60u32, 0x64, 0x68, 0x6c] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + SkyShaderProperty::sp_base_map.off, 0);
    e.mem.set_u32(base + SkyShaderProperty::texture_name.off, 0);
    e.mem.set_u16(base + 0x78, 0);
    e.mem.set_u16(base + 0x7a, 0);
    e.mem.set_u32(base + SkyShaderProperty::clamp_mode.off, 3);
    e.mem
        .set_u32(base + SkyShaderProperty::blend_texture.off, 0);
    let old_blend = 0u32;
    if old_blend != 0 {
        release_reference(e, old_blend);
        e.mem
            .set_u32(base + SkyShaderProperty::blend_texture.off, 0);
    }
    e.mem.set_u32(base + SkyShaderProperty::blend_value.off, 0);
    e.mem.set_u16(base + SkyShaderProperty::cloud_layer.off, 0);
    e.mem.set_u32(base + SkyShaderProperty::so_type.off, 8);
    for word in 0..4 {
        let value = e.mem.u32(DEFAULT_VERTEX_COLOR + 4 * word);
        e.mem
            .set_u32(base + SkyShaderProperty::vertex_color.off + 4 * word, value);
    }
    e.mem
        .set_u32(base + SkyShaderProperty::shader_property_type.off, 0xd);
    this
}

// Typed from 00baec70
/// `GetRTTI` (slot +8): the RTTI record `012005b8`.
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 00baec90
/// The destructor body: the vtable; the blend texture released and cleared, blend value 0,
/// `soType` 8, cloud layer 0; the base map released and cleared; the blend texture's `NiPointer`
/// destructor (null by then); the file name's text freed when set and the string emptied; the
/// base map's `NiPointer` destructor (null by then); the base destructor.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let blend = word(e, base + SkyShaderProperty::blend_texture.off);
    if blend != 0 {
        release_reference(e, blend);
        e.mem
            .set_u32(base + SkyShaderProperty::blend_texture.off, 0);
    }
    e.mem.set_u32(base + SkyShaderProperty::blend_value.off, 0);
    e.mem.set_u32(base + SkyShaderProperty::so_type.off, 8);
    e.mem.set_u16(base + SkyShaderProperty::cloud_layer.off, 0);
    let map = word(e, base + SkyShaderProperty::sp_base_map.off);
    if map != 0 {
        release_reference(e, map);
        e.mem.set_u32(base + SkyShaderProperty::sp_base_map.off, 0);
    }
    let blend = word(e, base + SkyShaderProperty::blend_texture.off);
    if blend != 0 {
        release_reference(e, blend);
    }
    let text = word(e, base + SkyShaderProperty::texture_name.off);
    if text != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, text]);
    }
    e.mem.set_u32(base + SkyShaderProperty::texture_name.off, 0);
    e.mem.set_u16(base + 0x7a, 0);
    e.mem.set_u16(base + 0x78, 0);
    let map = word(e, base + SkyShaderProperty::sp_base_map.off);
    if map != 0 {
        release_reference(e, map);
    }
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        super::effects::property_destroy(e, Ptr::new(base))
    );
}

// Typed from 00baee40
/// The class's factory function (`cdecl`, no words): allocates 0x90 bytes and answers a property
/// constructed there, 0 when the allocation fails.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![0x90u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00ba_eb80, construct(e, Ptr::new(block))).addr()
}

// Typed from 00baeeb0
/// The scalar deleting destructor (slot 0): the destructor body, then the 0x90 bytes freed when
/// `flags & 1`. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ba_ec90, destroy(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE_SIZED, &args![this, 0x90u32]);
    }
    this
}

// Typed from 00bae980
/// The member copy into a clone, two words (the clone and the cloning process): the base copy;
/// the blend texture assigned; `fBlendValue` and `soType` copied; the base map assigned;
/// `TextureClampMode` copied (the file name and the cloud layer are not).
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, process: u32) {
    let base = this.addr();
    e.call(BASE_COPY_MEMBERS, &args![base, clone, process]);
    copy_pointer(
        e,
        base + SkyShaderProperty::blend_texture.off,
        clone.wrapping_add(SkyShaderProperty::blend_texture.off),
    );
    let blend =
        engine_core::x87::x87_quiet_bits(word(e, base + SkyShaderProperty::blend_value.off));
    e.mem.set_u32(
        clone.wrapping_add(SkyShaderProperty::blend_value.off),
        blend,
    );
    let kind = word(e, base + SkyShaderProperty::so_type.off);
    e.mem
        .set_u32(clone.wrapping_add(SkyShaderProperty::so_type.off), kind);
    copy_pointer(
        e,
        base + SkyShaderProperty::sp_base_map.off,
        clone.wrapping_add(SkyShaderProperty::sp_base_map.off),
    );
    let mode = word(e, base + SkyShaderProperty::clamp_mode.off);
    e.mem
        .set_u32(clone.wrapping_add(SkyShaderProperty::clamp_mode.off), mode);
}

// Typed from 00baeb00
/// `SaveBinary` (slot +0x58), one word (the stream): the base save, four bytes from the clamp
/// mode, the file name, four bytes from `soType`.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    e.call(BASE_SAVE_BINARY, &args![base, stream]);
    stream_write_word(e, stream, base + SkyShaderProperty::clamp_mode.off);
    let name = word(e, base + SkyShaderProperty::texture_name.off);
    e.call(STREAM_SAVE_STRING, &args![stream, name]);
    stream_write_word(e, stream, base + SkyShaderProperty::so_type.off);
}

// Typed from 00baec80
/// `SetClampNI` (slot +0xd0), one word: stores it in `TextureClampMode`.
pub fn set_clamp_mode(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem
        .set_u32(this.addr() + SkyShaderProperty::clamp_mode.off, mode);
}

// Typed from 00baedc0
/// `CreateClone` (slot +0x48), one word (the cloning process): 0x90 bytes from `00aa13e0`
/// constructed as the class (null when the allocation gave none) get this property's members.
/// Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![0x90u32]).u32();
    let clone = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00ba_eb80, construct(e, Ptr::new(block))).addr()
    };
    typed_call!(FAMILY, 0x00ba_e980, copy_members(e, this, clone, process));
    clone
}

/// One colour channel times the scale, rounded as the x87 rounds it on this thread.
fn channel(e: &Engine, at: u32, scale: f64) -> f64 {
    let product = f64::from(f32::from_bits(e.mem.u32(at))) * scale;
    if float_precision() {
        round_to_24_bits(product)
    } else {
        product
    }
}

// Typed from 00baeee0
/// `GetViewerStrings` (slot +0x60), one word (the string array): after the base's strings it
/// adds the class name, `"SOType"` with the type, `"Blend Texture"` with the blend texture's
/// name, `"Blend Value"`, the base map's texture name (or the map as a pointer), and for a
/// cloud (`soType` 3) `"Blend Color"` with the vertex colour's channels times 255 formatted
/// `"%d %d %d %d"` into a 0x100-byte stack buffer.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    e.call(BASE_GET_VIEWER_STRINGS, &args![base, strings]);
    e.with_stack(0x104, |e, frame| {
        let element = frame.addr();
        let buffer = frame.addr() + 4;
        let name = word(e, RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
        add_viewer_string(e, strings, element, text);

        let kind = word(e, base + SkyShaderProperty::so_type.off);
        let text = e.call(VIEWER_STRING_INT, &args![SO_TYPE_LABEL, kind]).u32();
        add_viewer_string(e, strings, element, text);

        let blend = word(e, base + SkyShaderProperty::blend_texture.off);
        let blend_name = if blend != 0 { word(e, blend + 8) } else { 0 };
        let blend_name = if blend_name != 0 {
            blend_name
        } else {
            EMPTY_TEXT
        };
        let text = e
            .call(VIEWER_STRING_TEXT, &args![BLEND_TEXTURE_LABEL, blend_name])
            .u32();
        add_viewer_string(e, strings, element, text);

        let value =
            engine_core::x87::x87_quiet_bits(word(e, base + SkyShaderProperty::blend_value.off));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![BLEND_VALUE_LABEL, value])
            .u32();
        add_viewer_string(e, strings, element, text);

        let map = word(e, base + SkyShaderProperty::sp_base_map.off);
        let map_name = e.call(GET_TEXTURE_NAME, &args![map]).u32();
        let text = if map_name != 0 {
            e.call(VIEWER_STRING_TEXT, &args![BASE_TEXTURE_LABEL, map_name])
                .u32()
        } else {
            let map = word(e, base + SkyShaderProperty::sp_base_map.off);
            e.call(VIEWER_STRING_POINTER, &args![BASE_TEXTURE_LABEL, map])
                .u32()
        };
        add_viewer_string(e, strings, element, text);

        if word(e, base + SkyShaderProperty::so_type.off) == 3 {
            let scale = e.mem.f64(CHANNEL_SCALE);
            let alpha = e.call(FTOL, &args![channel(e, base + 0x6c, scale)]).u32();
            let blue = e.call(FTOL, &args![channel(e, base + 0x68, scale)]).u32();
            let green = e.call(FTOL, &args![channel(e, base + 0x64, scale)]).u32();
            let red = e.call(FTOL, &args![channel(e, base + 0x60, scale)]).u32();
            e.call(
                FORMAT,
                &args![buffer, 0x100u32, COLOR_FORMAT, red, green, blue, alpha],
            );
            let text = e
                .call(VIEWER_STRING_TEXT, &args![BLEND_COLOR_LABEL, buffer])
                .u32();
            add_viewer_string(e, strings, element, text);
        }
    });
}
