//! The code the compiler expands in place in the shaders' loaders (the `shader_inline` set of the
//! translation in `engine-bs`'s `geometrydecalshader`): the `NiPointer` assignment and release,
//! the reference counts of passes and texture stages, the source blocks of a loader's stack frame,
//! and the indexed compile loop.
//!
//! The loaders (`00bb01c0`, `00bb0360`, `00bb13d0`) fill source blocks on their stack frame and
//! compile each into a global or member `NiPointer`. Everything goes through the engine's calls by
//! address, so the differential test compares this code with the translation call by call.

use engine_core::{args, Engine};

/// Imported `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// CRT `_memset` (`00ec61c0`, `cdecl`).
const MEMSET: u32 = 0x00ec_61c0;
/// `BSShader::MakePath` (`00be0c00`, `cdecl`: the HLSL file name, the 0x104-byte path buffer) and
/// the formatter `00406d00` (`cdecl`: buffer, size, format, then the format's words).
pub(crate) const MAKE_PATH: u32 = 0x00be_0c00;
pub(crate) const FORMAT: u32 = 0x0040_6d00;
/// `BSShader::CompileVertexShaderHLSL` (`00be0fe0`) and `::CompilePixelShaderHLSL` (`00be1750`)
/// (engine map; `thiscall` on the shader: path, macros, profile, compiled file name; they answer
/// the shader object).
pub(crate) const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;
pub(crate) const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

/// A reference-counted object released: `InterlockedDecrement` on its count at +4, and deleted
/// through its vtable slot +4 when that answers 0.
pub(crate) fn release_reference(e: &mut Engine, object: u32) {
    let left = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// `NiPointer<T>::operator=(T *)` expanded: nothing when the slot already holds `object`; else
/// the old object is released when not null, the slot set and the new object's count at +4
/// incremented when it is not null.
pub(crate) fn ni_pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// `NiPointer<T>::operator=(0)` expanded as the shaders have it: when the slot holds an object,
/// the object is released and the slot cleared.
pub(crate) fn ni_pointer_clear(e: &mut Engine, slot: u32) {
    let old = e.mem.u32(slot);
    if old != 0 {
        release_reference(e, old);
        e.mem.set_u32(slot, 0);
    }
}

/// One source block of a loader's stack frame: at `offset` the explicit words (the HLSL file
/// name, then the macro name/value pairs, then the null name that ends them), then `cleared`
/// bytes cleared through `memset` (none when 0).
pub(crate) struct ShaderSource {
    pub(crate) offset: u32,
    pub(crate) words: &'static [u32],
    pub(crate) cleared: u32,
}

/// The frame offsets of a loader's compiled-name buffer and path buffer (0x104 bytes each).
pub(crate) struct ShaderBuffers {
    pub(crate) name: u32,
    pub(crate) path: u32,
}

/// The source blocks written into the frame, in the exe's order: the explicit words, then
/// `memset` of the rest of the block.
pub(crate) fn set_up_sources(e: &mut Engine, frame: u32, sources: &[ShaderSource]) {
    for source in sources {
        let block = frame + source.offset;
        for (index, word) in source.words.iter().enumerate() {
            let index = u32::try_from(index).expect("a source block's words fit");
            e.mem.set_u32(block + 4 * index, *word);
        }
        if source.cleared != 0 {
            let words = u32::try_from(source.words.len()).expect("a source block's words fit");
            let rest = block + 4 * words;
            e.call(MEMSET, &args![rest, 0u32, source.cleared]);
        }
    }
}

/// One indexed compile of a loader: `MakePath` of the file at `frame + block` into the path
/// buffer, the compiled name formatted from `format` with `index` (`00406d00`: buffer, 0x104,
/// format, index), the vertex or pixel compile (`this`, path, the block's macros at +4, profile,
/// name); answers the compiled shader.
#[allow(clippy::too_many_arguments)]
fn compile_indexed(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    block: u32,
    format: u32,
    index: u32,
    profile: u32,
    pixel: bool,
) -> u32 {
    let file = e.mem.u32(frame + block);
    let path = frame + buffers.path;
    let name = frame + buffers.name;
    e.call(MAKE_PATH, &args![file, path]);
    e.call(FORMAT, &args![name, 0x104u32, format, index]);
    let compile = if pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    e.call(
        compile,
        &args![this, path, frame + block + 4, profile, name],
    )
    .u32()
}

/// The loaders' loop step: a block with a file is compiled ([`compile_indexed`]) into the
/// `NiPointer` at `slot`; a block without one clears that pointer (releasing what it held).
#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_indexed_or_clear(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    block: u32,
    slot: u32,
    format: u32,
    index: u32,
    profile: u32,
    pixel: bool,
) {
    if e.mem.u32(frame + block) == 0 {
        ni_pointer_clear(e, slot);
        return;
    }
    let shader = compile_indexed(
        e, this, frame, buffers, block, format, index, profile, pixel,
    );
    ni_pointer_assign(e, slot, shader);
}

/// A pixel compile of a block with its name formatted from `format`, `MakePath` of the block's
/// file, the compile (`this`, path, the block's macros, profile, name) into `slot`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_pixel_block(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    block: u32,
    slot: u32,
    format: u32,
    index: u32,
    profile: u32,
) {
    let name = frame + buffers.name;
    let path = frame + buffers.path;
    e.call(FORMAT, &args![name, 0x104u32, format, index]);
    let file = e.mem.u32(block);
    e.call(MAKE_PATH, &args![file, path]);
    let shader = e
        .call(
            COMPILE_PIXEL_SHADER,
            &args![this, path, block + 4, profile, name],
        )
        .u32();
    ni_pointer_assign(e, slot, shader);
}
