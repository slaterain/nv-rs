//! The shader manager's stream creators and the shader-property vtable slots that only pass work
//! on: the creator `GetShader` calls for shader 0x18, the creator of a shader texture set, the base
//! `LinkObject` and `RegisterStreamables`, `CopyTo` and the empty `GetRenderPasses`.
//!
//! No floats; the slots store words or pass a call on unchanged.

use engine_core::abi::Unread;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The renderer (`011f9508`), `NiXenonShaderDeclaration::Create` (`00e76700`, renderer, entry count,
/// stream count), the Ni allocation (`00aa13e0`) and shader 0x18's constructor (`00ba53f0`).
const RENDERER: u32 = 0x011f_9508;
const DECLARATION_CREATE: u32 = 0x00e7_6700;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const SHADER_CONSTRUCT: u32 = 0x00ba_53f0;
/// `BSShaderTextureSet`'s constructor (`0051d0d0`), the base `LinkObject` (`00a950c0`) and the base
/// `RegisterStreamables` (`00a99e40`).
const TEXTURE_SET_CONSTRUCTOR: u32 = 0x0051_d0d0;
const BASE_LINK_OBJECT: u32 = 0x00a9_50c0;
const REGISTER_STREAMABLES: u32 = 0x00a9_9e40;

// Typed from 00ba8a00
/// The stream's creation function for `"BSShaderTextureSet"`: allocates 0x38 bytes and constructs
/// a `BSShaderTextureSet` in them, answering what the constructor answers; 0 when the allocation
/// fails.
pub fn texture_set_create_object(e: &mut Engine) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![0x38u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(TEXTURE_SET_CONSTRUCTOR, &args![block]).u32()
}

// Typed from 00ba8a70
/// `thiscall(object, stream)`: jumps to `LinkObject` (`00a950c0`) with the stream unchanged.
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00ba8a80
/// `thiscall(object, stream)`: jumps to `RegisterStreamables` (`00a99e40`) with the stream
/// unchanged; answers its `EAX`.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(REGISTER_STREAMABLES, &args![this, stream]).u32()
}

// Typed from 00ba8a90
/// `thiscall(object, six unread words)`: `GetRenderPasses`'s empty answer, 0.
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: Unread,
    _unused_2: Unread,
    _unused_3: Unread,
    _unused_4: Unread,
    _unused_5: Unread,
    _unused_6: Unread,
) -> u32 {
    0
}

// Typed from 00ba8aa0
/// `thiscall(object, destination)`: `CopyTo` passes the destination on to the object's own
/// `CopyToMembers` (slot +0x98).
pub fn copy_to(e: &mut Engine, this: Ptr, dest: u32) {
    e.vcall(this.addr(), 0x98, &args![dest]);
}

// Typed from 00ba58b0
/// The creator `GetShader` calls for shader 0x18: makes a declaration of five entries and one
/// stream, sets its entries through slot +0x8c and calls +0x94 and +0xb4, then allocates 0x12c
/// bytes and runs the constructor `00ba53f0` with the declaration (a null allocation is used as it
/// is), calls the shader's slots +0x4c, +0x13c, +0x140, +0x11c and +0xc0 with the declaration, and
/// answers the shader.
pub fn make_shader_18(e: &mut Engine) -> Ptr {
    let renderer = e.mem.u32(RENDERER);
    let declaration = e
        .call(DECLARATION_CREATE, &args![renderer, 5u32, 1u32])
        .u32();
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 3, 3, 2, 0],
        [2, 5, 4, 3, 0],
        [3, 7, 5, 1, 0],
    ] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 4u32, 6u32, 0x8000_0000u32, 0u32, 0xau32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = e.call(NI_ALLOCATE, &args![0x12cu32]).u32();
    let shader = if block != 0 {
        e.call(SHADER_CONSTRUCT, &args![block, declaration]).u32()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x140, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}
