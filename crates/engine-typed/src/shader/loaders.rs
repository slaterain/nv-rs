//! The precipitation and leaf shaders' source loaders (`run_00bb04b0`): each fills source blocks
//! on a stack frame and compiles them into the shader's `NiPointer`s.
//!
//! The inline code they share (the `NiPointer` assignment and release, the source blocks, the
//! indexed compile loop) is in [`super::shader_inline`]. No float maths: the frame is filled with
//! words and the compiles are calls by address.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

use super::shader_inline::{
    compile_indexed_or_clear, compile_pixel_block, ni_pointer_assign, ni_pointer_clear,
    set_up_sources, ShaderBuffers, ShaderSource, COMPILE_VERTEX_SHADER, FORMAT, MAKE_PATH,
};

/// The vertex profile chooser `00b4f3e0` (no arguments) and the pixel one `00b4f380` (`cdecl`,
/// a byte) (unnamed functions of the shader manager; they answer a profile string).
const VERTEX_PROFILE: u32 = 0x00b4_f3e0;
const PIXEL_PROFILE: u32 = 0x00b4_f380;

/// The precipitation shader's global vertex shaders (`012005d0`, four `NiPointer`s) and pixel
/// shaders (`012005c8`, two).
const VERTEX_SHADERS: u32 = 0x0120_05d0;
const PIXEL_SHADERS: u32 = 0x0120_05c8;

/// Strings of the precipitation loaders: `"precipitation\\precipitation.v.hlsl"`,
/// `"precipitation\\precipitation.p.hlsl"`, the macros `"BILLBOARD_UP"`, `"BILLBOARD_FACE"`,
/// `"SNOW"`, and the formats `"PRECIP%03i.vso"`, `"PRECIP%03i.pso"`.
const PRECIPITATION_VERTEX: u32 = 0x010b_8e28;
const PRECIPITATION_PIXEL: u32 = 0x010b_8e5c;
const MACRO_BILLBOARD_UP: u32 = 0x010b_8e18;
const MACRO_BILLBOARD_FACE: u32 = 0x010b_8e08;
const MACRO_SNOW: u32 = 0x010b_8e00;
const FORMAT_PRECIP_VERTEX: u32 = 0x010b_8df0;
const FORMAT_PRECIP_PIXEL: u32 = 0x010b_8e4c;

/// The vertex loader's frame (saved registers up to the cookie), its buffers and its four
/// source blocks.
const PRECIP_VERTEX_FRAME_BYTES: u32 = 0x350;
const PRECIP_VERTEX_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0x144,
    path: 0x248,
};
const PRECIP_VERTEX_SOURCES: [ShaderSource; 4] = [
    ShaderSource {
        offset: 0x14,
        words: &[PRECIPITATION_VERTEX, MACRO_BILLBOARD_UP, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x60,
        words: &[PRECIPITATION_VERTEX, MACRO_BILLBOARD_FACE, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xac,
        words: &[
            PRECIPITATION_VERTEX,
            MACRO_BILLBOARD_UP,
            0,
            MACRO_SNOW,
            0,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xf8,
        words: &[
            PRECIPITATION_VERTEX,
            MACRO_BILLBOARD_FACE,
            0,
            MACRO_SNOW,
            0,
            0,
        ],
        cleared: 0x34,
    },
];

// Typed from 00bb01c0
/// The precipitation shader's vertex shaders (vtable `010b8e80` slot +0x140), no stack words:
/// fills four source blocks on its stack and compiles each (`MakePath`, the name
/// `"PRECIP%03i.vso"` with the index, the profile from `00b4f3e0`, `CompileVertexShaderHLSL`)
/// into the global `NiPointer`s at `012005d0`.
pub fn precipitation_vertex_shaders(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(PRECIP_VERTEX_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &PRECIP_VERTEX_SOURCES);
        let path = frame + PRECIP_VERTEX_BUFFERS.path;
        let name = frame + PRECIP_VERTEX_BUFFERS.name;
        for (index, source) in PRECIP_VERTEX_SOURCES.iter().enumerate() {
            let index = u32::try_from(index).expect("four sources");
            let block = frame + source.offset;
            let file = e.mem.u32(block);
            e.call(MAKE_PATH, &args![file, path]);
            e.call(FORMAT, &args![name, 0x104u32, FORMAT_PRECIP_VERTEX, index]);
            let profile = e.call(VERTEX_PROFILE, &args![]).u32();
            let shader = e
                .call(
                    COMPILE_VERTEX_SHADER,
                    &args![this, path, block + 4, profile, name],
                )
                .u32();
            ni_pointer_assign(e, VERTEX_SHADERS + 4 * index, shader);
        }
    });
}

/// The pixel loader's frame and buffers, and its two source blocks.
const PRECIP_PIXEL_FRAME_BYTES: u32 = 0x2b8;
const PRECIP_PIXEL_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xac,
    path: 0x1b0,
};
const PRECIP_PIXEL_SOURCES: [ShaderSource; 2] = [
    ShaderSource {
        offset: 0x14,
        words: &[PRECIPITATION_PIXEL, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x60,
        words: &[PRECIPITATION_PIXEL, MACRO_SNOW, 0, 0],
        cleared: 0x3c,
    },
];

// Typed from 00bb0360
/// The precipitation shader's pixel shaders (vtable `010b8e80` slot +0x144), no stack words:
/// fills two source blocks on its stack and compiles each (`MakePath`, `"PRECIP%03i.pso"` with
/// the index, the profile from `00b4f380(0)`, `CompilePixelShaderHLSL`) into the global
/// `NiPointer`s at `012005c8`.
pub fn precipitation_pixel_shaders(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(PRECIP_PIXEL_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &PRECIP_PIXEL_SOURCES);
        let path = frame + PRECIP_PIXEL_BUFFERS.path;
        let name = frame + PRECIP_PIXEL_BUFFERS.name;
        for (index, source) in PRECIP_PIXEL_SOURCES.iter().enumerate() {
            let index = u32::try_from(index).expect("two sources");
            let block = frame + source.offset;
            let file = e.mem.u32(block);
            e.call(MAKE_PATH, &args![file, path]);
            e.call(FORMAT, &args![name, 0x104u32, FORMAT_PRECIP_PIXEL, index]);
            let profile = e.call(PIXEL_PROFILE, &args![0u32]).u32();
            let shader = e
                .call(
                    super::shader_inline::COMPILE_PIXEL_SHADER,
                    &args![this, path, block + 4, profile, name],
                )
                .u32();
            ni_pointer_assign(e, PIXEL_SHADERS + 4 * index, shader);
        }
    });
}

/// Strings of the leaf loader (read in Ghidra): `speedtree\\leaf.v.hlsl`,
/// `speedtree\\leaf.p.hlsl`, the macros `PT`, `FOG` and `TRANSPARENCYMS`, the empty string and
/// the name formats `"STLEAF%03i.vso"`, `"STLEAF%03i.pso"`, `"STLEAF2%03i.pso"` and
/// `"STLEAF2%03iTMS.pso"`.
const LEAF_VERTEX: u32 = 0x010b_9178;
const LEAF_PIXEL: u32 = 0x010b_915c;
const LEAF_MACRO_PT: u32 = 0x010b_9174;
const LEAF_MACRO_FOG: u32 = 0x010a_ece0;
const LEAF_MACRO_TRANSPARENCYMS: u32 = 0x010b_8afc;
const LEAF_EMPTY: u32 = 0x0101_1584;
const FORMAT_LEAF_VERTEX: u32 = 0x010b_914c;
const FORMAT_LEAF_PIXEL: u32 = 0x010b_9118;
const FORMAT_LEAF2_PIXEL: u32 = 0x010b_9128;
const FORMAT_LEAF2_TMS_PIXEL: u32 = 0x010b_9138;
/// The vertex profile `vs_2_0`, the shader model setting, the byte that switches the pixel
/// compile between its two multisampling forms, and the multisampling byte.
const LEAF_PROFILE_VS_2_0: u32 = 0x010a_93e4;
const LEAF_SHADER_MODEL: u32 = 0x011f_91c0;
const MULTISAMPLING_SWITCH: u32 = 0x011f_948b;
const TRANSPARENCY_MULTISAMPLING: u32 = 0x011f_9421;
/// The leaf loader's frame (saved registers up to the cookie) and its name and path buffers.
const LEAF_FRAME_BYTES: u32 = 0x3f8;
const LEAF_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0x1ec,
    path: 0x2f0,
};
/// The leaf loader's six source blocks (0x4c bytes apart: two pixel blocks from +0x24, four
/// vertex blocks from +0xbc), in the exe's order.
const LEAF_SOURCES: [ShaderSource; 6] = [
    ShaderSource {
        offset: 0xbc,
        words: &[LEAF_VERTEX, 0, 0],
        cleared: 0x40,
    },
    ShaderSource {
        offset: 0x108,
        words: &[LEAF_VERTEX, LEAF_MACRO_FOG, LEAF_EMPTY, 0, 0],
        cleared: 0x38,
    },
    ShaderSource {
        offset: 0x154,
        words: &[LEAF_VERTEX, LEAF_MACRO_PT, LEAF_EMPTY, 0, 0],
        cleared: 0x38,
    },
    ShaderSource {
        offset: 0x1a0,
        words: &[
            LEAF_VERTEX,
            LEAF_MACRO_PT,
            LEAF_EMPTY,
            LEAF_MACRO_FOG,
            LEAF_EMPTY,
            0,
            0,
        ],
        cleared: 0x30,
    },
    ShaderSource {
        offset: 0x24,
        words: &[LEAF_PIXEL, 0, 0],
        cleared: 0x40,
    },
    ShaderSource {
        offset: 0x70,
        words: &[LEAF_PIXEL, LEAF_MACRO_FOG, LEAF_EMPTY, 0, 0],
        cleared: 0x38,
    },
];

/// One shader model 2 leaf pixel shader: with `multisampling` the macro pair
/// (`TRANSPARENCYMS`, "") is written over the first pair of the block whose name is null and
/// the name format is `"STLEAF2%03iTMS.pso"`, otherwise `"STLEAF2%03i.pso"`; the name
/// formatted with the index, `MakePath` of the block's file, the pixel compile (`this`, path,
/// the block's macros, the profile, the name) into the `NiPointer` at `slot`.
#[allow(clippy::too_many_arguments)]
fn leaf_pixel_shader(
    e: &mut Engine,
    this: u32,
    frame: u32,
    block: u32,
    slot: u32,
    index: u32,
    profile: u32,
    multisampling: bool,
) {
    let block = frame + block;
    let format = if multisampling {
        let mut pair = block + 4;
        while e.mem.u32(pair) != 0 {
            pair += 8;
        }
        e.mem.set_u32(pair, LEAF_MACRO_TRANSPARENCYMS);
        e.mem.set_u32(pair + 4, LEAF_EMPTY);
        FORMAT_LEAF2_TMS_PIXEL
    } else {
        FORMAT_LEAF2_PIXEL
    };
    compile_pixel_block(
        e,
        this,
        frame,
        &LEAF_BUFFERS,
        block,
        slot,
        format,
        index,
        profile,
    );
}

// Typed from 00bb13d0
/// The leaf shader's `LoadShaders`, no stack words: fills six source blocks on its stack and
/// compiles the four vertex blocks (`"STLEAF%03i.vso"` with the index, `vs_2_0`) into the
/// `NiPointer`s +0x36c to +0x378, a block without a file clearing its pointer instead. Takes
/// the pixel profile from `00b4f380(1)`. Below shader model 2 the two pixel blocks are compiled
/// the same way (`"STLEAF%03i.pso"`) into +0x37c and +0x380. At model 2 or more, for each pixel
/// block with a file (a block without one clears its pointer): when the switch byte is set,
/// two compiles into the same pointer, each first flipping the multisampling byte (the first
/// time from a forced 1, so it is 0, then 1) and appending `TRANSPARENCYMS` when the flipped
/// byte is set; when it is clear, one compile, with `TRANSPARENCYMS` when the byte is set.
pub fn leaf_shaders(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(LEAF_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &LEAF_SOURCES);
        for index in 0..4u32 {
            compile_indexed_or_clear(
                e,
                this,
                frame,
                &LEAF_BUFFERS,
                0xbc + 0x4c * index,
                this + 0x36c + 4 * index,
                FORMAT_LEAF_VERTEX,
                index,
                LEAF_PROFILE_VS_2_0,
                false,
            );
        }
        let profile = e.call(PIXEL_PROFILE, &args![1u32]).u32();
        if e.global::<i32>(LEAF_SHADER_MODEL) < 2 {
            for index in 0..2u32 {
                compile_indexed_or_clear(
                    e,
                    this,
                    frame,
                    &LEAF_BUFFERS,
                    0x24 + 0x4c * index,
                    this + 0x37c + 4 * index,
                    FORMAT_LEAF_PIXEL,
                    index,
                    profile,
                    true,
                );
            }
            return;
        }
        for index in 0..2u32 {
            let block = 0x24 + 0x4c * index;
            let slot = this + 0x37c + 4 * index;
            if e.mem.u32(frame + block) == 0 {
                ni_pointer_clear(e, slot);
                continue;
            }
            if e.global::<u8>(MULTISAMPLING_SWITCH) != 0 {
                let mut previous = 1u8;
                for _ in 0..2 {
                    let flipped = u8::from(previous == 0);
                    e.set_global(TRANSPARENCY_MULTISAMPLING, flipped);
                    leaf_pixel_shader(e, this, frame, block, slot, index, profile, flipped != 0);
                    previous = e.global::<u8>(TRANSPARENCY_MULTISAMPLING);
                }
            } else {
                let multisampling = e.global::<u8>(TRANSPARENCY_MULTISAMPLING) != 0;
                leaf_pixel_shader(e, this, frame, block, slot, index, profile, multisampling);
            }
        }
    });
}
