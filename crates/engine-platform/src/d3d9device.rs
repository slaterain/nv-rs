//! The platform's Direct3D 9 device (ADR-0007): `IDirect3D9::CreateDevice` and the
//! `IDirect3DDevice9` it makes, with its surfaces, following the documented Direct3D 9
//! semantics (the DirectX 9.0c SDK documentation of each method). Answers that depend on the
//! player's hardware come from the machine table (`super::d3d9`, `scripts/d3d9-capture`).
//!
//! As in `super::d3d9`, each object lives in engine memory with its vtable pointer at `+0`, each
//! provided slot a platform function at a code address from [`DEVICE_CODE`] (the device) or
//! [`SURFACE_CODE`] (surfaces); a slot not provided is left unregistered, so a call to it stops
//! the run as an open function with its address (slot = (address - the code base) / 4, named
//! in [`DEVICE_SLOTS`] and [`SURFACE_SLOTS`]). Nothing is drawn yet: the viewer still draws.
//!
//! Provided so far, as the game's start-up reaches them: windowed devices of the HAL type with
//! hardware or mixed vertex processing, without multisampling (anything else stops the run as
//! not provided); the device's reference counting, `GetDirect3D`, `GetDeviceCaps`,
//! `GetDisplayMode`, `GetCreationParameters`, `GetBackBuffer`, the render target and
//! depth-stencil slots, the viewport and `CreateTexture`; a surface's reference counting,
//! `GetDevice`, `GetType`, `GetContainer`, `GetDesc` and `LockRect`/`UnlockRect`; a texture's
//! reference counting, priority, LOD, levels, their descriptions, surfaces and locks.
//! Measured with the retail runtime (`scripts/d3d9-capture device fixed`): `SetMaterial`, `SetLight`,
//! `LightEnable`, `SetSoftwareVertexProcessing`, `UpdateTexture` and `StretchRect`.

use super::d3d9::{CODE_BASE, D3DERR_INVALIDCALL, D3D_OK, E_NOINTERFACE};
use crate::{Engine, Ptr};

pub(super) mod native;
pub(super) mod native_texture;

/// A reach of the device state while a native section is open ([`crate::device_mut`]): the model
/// takes the section's state and its packets go into the stream first ([`native`]).
#[cold]
#[inline(never)]
pub(crate) fn native_boundary(state: &mut super::d3d9::DeviceState) {
    native::boundary(state);
}

/// Where the device's slots sit (after `IDirect3D9`'s).
pub const DEVICE_CODE: u32 = CODE_BASE + 0x0200;
/// Where a surface's slots sit.
pub const SURFACE_CODE: u32 = CODE_BASE + 0x0400;
/// Where a texture's slots sit.
pub const TEXTURE_CODE: u32 = CODE_BASE + 0x0500;
/// `IDirect3DCubeTexture9`'s slots (the texture's names, with `GetCubeMapSurface` at 18).
pub const CUBE_CODE: u32 = CODE_BASE + 0x0900;

/// `D3DERR_NOTFOUND` (d3d9.h).
pub const D3DERR_NOTFOUND: u32 = 0x8876_0866;

/// `IDirect3DDevice9`'s slots (d3d9.h order).
pub const DEVICE_SLOTS: [&str; 119] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "TestCooperativeLevel",
    "GetAvailableTextureMem",
    "EvictManagedResources",
    "GetDirect3D",
    "GetDeviceCaps",
    "GetDisplayMode",
    "GetCreationParameters",
    "SetCursorProperties",
    "SetCursorPosition",
    "ShowCursor",
    "CreateAdditionalSwapChain",
    "GetSwapChain",
    "GetNumberOfSwapChains",
    "Reset",
    "Present",
    "GetBackBuffer",
    "GetRasterStatus",
    "SetDialogBoxMode",
    "SetGammaRamp",
    "GetGammaRamp",
    "CreateTexture",
    "CreateVolumeTexture",
    "CreateCubeTexture",
    "CreateVertexBuffer",
    "CreateIndexBuffer",
    "CreateRenderTarget",
    "CreateDepthStencilSurface",
    "UpdateSurface",
    "UpdateTexture",
    "GetRenderTargetData",
    "GetFrontBufferData",
    "StretchRect",
    "ColorFill",
    "CreateOffscreenPlainSurface",
    "SetRenderTarget",
    "GetRenderTarget",
    "SetDepthStencilSurface",
    "GetDepthStencilSurface",
    "BeginScene",
    "EndScene",
    "Clear",
    "SetTransform",
    "GetTransform",
    "MultiplyTransform",
    "SetViewport",
    "GetViewport",
    "SetMaterial",
    "GetMaterial",
    "SetLight",
    "GetLight",
    "LightEnable",
    "GetLightEnable",
    "SetClipPlane",
    "GetClipPlane",
    "SetRenderState",
    "GetRenderState",
    "CreateStateBlock",
    "BeginStateBlock",
    "EndStateBlock",
    "SetClipStatus",
    "GetClipStatus",
    "GetTexture",
    "SetTexture",
    "GetTextureStageState",
    "SetTextureStageState",
    "GetSamplerState",
    "SetSamplerState",
    "ValidateDevice",
    "SetPaletteEntries",
    "GetPaletteEntries",
    "SetCurrentTexturePalette",
    "GetCurrentTexturePalette",
    "SetScissorRect",
    "GetScissorRect",
    "SetSoftwareVertexProcessing",
    "GetSoftwareVertexProcessing",
    "SetNPatchMode",
    "GetNPatchMode",
    "DrawPrimitive",
    "DrawIndexedPrimitive",
    "DrawPrimitiveUP",
    "DrawIndexedPrimitiveUP",
    "ProcessVertices",
    "CreateVertexDeclaration",
    "SetVertexDeclaration",
    "GetVertexDeclaration",
    "SetFVF",
    "GetFVF",
    "CreateVertexShader",
    "SetVertexShader",
    "GetVertexShader",
    "SetVertexShaderConstantF",
    "GetVertexShaderConstantF",
    "SetVertexShaderConstantI",
    "GetVertexShaderConstantI",
    "SetVertexShaderConstantB",
    "GetVertexShaderConstantB",
    "SetStreamSource",
    "GetStreamSource",
    "SetStreamSourceFreq",
    "GetStreamSourceFreq",
    "SetIndices",
    "GetIndices",
    "CreatePixelShader",
    "SetPixelShader",
    "GetPixelShader",
    "SetPixelShaderConstantF",
    "GetPixelShaderConstantF",
    "SetPixelShaderConstantI",
    "GetPixelShaderConstantI",
    "SetPixelShaderConstantB",
    "GetPixelShaderConstantB",
    "DrawRectPatch",
    "DrawTriPatch",
    "DeletePatch",
    "CreateQuery",
];

/// `IDirect3DSurface9`'s slots (d3d9.h order: `IUnknown`, `IDirect3DResource9`, its own).
pub const SURFACE_SLOTS: [&str; 17] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "GetDevice",
    "SetPrivateData",
    "GetPrivateData",
    "FreePrivateData",
    "SetPriority",
    "GetPriority",
    "PreLoad",
    "GetType",
    "GetContainer",
    "GetDesc",
    "LockRect",
    "UnlockRect",
    "GetDC",
    "ReleaseDC",
];

/// `IDirect3DTexture9`'s slots (d3d9.h order: `IUnknown`, `IDirect3DResource9`,
/// `IDirect3DBaseTexture9`, its own).
pub const TEXTURE_SLOTS: [&str; 22] = [
    "QueryInterface",
    "AddRef",
    "Release",
    "GetDevice",
    "SetPrivateData",
    "GetPrivateData",
    "FreePrivateData",
    "SetPriority",
    "GetPriority",
    "PreLoad",
    "GetType",
    "SetLOD",
    "GetLOD",
    "GetLevelCount",
    "SetAutoGenFilterType",
    "GetAutoGenFilterType",
    "GenerateMipSubLevels",
    "GetLevelDesc",
    "GetSurfaceLevel",
    "LockRect",
    "UnlockRect",
    "AddDirtyRect",
];

/// `D3DDEVTYPE_HAL`, the vertex-processing behaviour flags (`D3DCREATE_SOFTWARE_`,
/// `HARDWARE_`, `MIXED_VERTEXPROCESSING`), `D3DFMT_UNKNOWN`, `D3DRTYPE_SURFACE`, the surface
/// usages `D3DUSAGE_RENDERTARGET` and `D3DUSAGE_DEPTHSTENCIL`, `D3DPRESENT_BACK_BUFFERS_MAX`.
const D3DDEVTYPE_HAL: u32 = 1;
const SOFTWARE_VERTEXPROCESSING: u32 = 0x20;
const HARDWARE_VERTEXPROCESSING: u32 = 0x40;
const MIXED_VERTEXPROCESSING: u32 = 0x80;
const D3DFMT_UNKNOWN: u32 = 0;
const D3DRTYPE_SURFACE: u32 = 1;
const D3DUSAGE_RENDERTARGET: u32 = 1;
const D3DUSAGE_DEPTHSTENCIL: u32 = 2;
const BACK_BUFFERS_MAX: u32 = 3;
/// `D3DPRESENT_PARAMETERS` (0x38 bytes) fields.
const PP_WIDTH: u32 = 0x0;
const PP_HEIGHT: u32 = 0x4;
const PP_FORMAT: u32 = 0x8;
const PP_COUNT: u32 = 0xc;
const PP_MULTISAMPLE: u32 = 0x10;
const PP_QUALITY: u32 = 0x14;
const PP_WINDOW: u32 = 0x1c;
const PP_WINDOWED: u32 = 0x20;
const PP_AUTO_DEPTH: u32 = 0x24;
const PP_DEPTH_FORMAT: u32 = 0x28;
const PP_REFRESH: u32 = 0x30;
const PRESENT_SIZE: u32 = 0x38;
/// `D3DCAPS9::NumSimultaneousRTs`.
const CAPS_SIMULTANEOUS_RTS: usize = 0xf0;
/// The render target slots a device keeps (`D3D_MAX_SIMULTANEOUS_RENDERTARGETS`).
const RENDER_TARGETS: usize = 4;

/// A GUID's 16 bytes as they lie in memory (`Data1`..`Data3` little-endian, then `Data4`).
pub(super) const fn guid(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> [u8; 16] {
    let a = d1.to_le_bytes();
    let b = d2.to_le_bytes();
    let c = d3.to_le_bytes();
    [
        a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d4[0], d4[1], d4[2], d4[3], d4[4], d4[5],
        d4[6], d4[7],
    ]
}

/// The interface identifiers (unknwn.h, d3d9.h).
pub(super) const IID_IUNKNOWN: [u8; 16] = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_DEVICE9: [u8; 16] = guid(
    0xd022_3b96,
    0xbf7a,
    0x43fd,
    [0x92, 0xbd, 0xa4, 0x3b, 0x0d, 0x82, 0xb9, 0xeb],
);
const IID_RESOURCE9: [u8; 16] = guid(
    0x05ee_c05d,
    0x8f7d,
    0x4362,
    [0xb9, 0x99, 0xd1, 0xba, 0xf3, 0x57, 0xc7, 0x04],
);
const IID_BASETEXTURE9: [u8; 16] = guid(
    0x580c_a87e,
    0x1d3c,
    0x4d54,
    [0x99, 0x1d, 0xb7, 0xd3, 0xe3, 0xc2, 0x98, 0xce],
);
const IID_TEXTURE9: [u8; 16] = guid(
    0x85c3_1227,
    0x3de5,
    0x4f00,
    [0x9b, 0x3a, 0xf1, 0x1a, 0xc3, 0x8c, 0x18, 0xb5],
);
const IID_SURFACE9: [u8; 16] = guid(
    0x0cfb_af3a,
    0x9ff6,
    0x429a,
    [0x99, 0xb3, 0xa2, 0x79, 0x6a, 0xf8, 0xb8, 0x9b],
);

/// A device of this layer.
#[derive(Debug, Clone)]
struct Device {
    references: u32,
    direct3d: u32,
    /// `D3DDEVICE_CREATION_PARAMETERS`: adapter, device type, focus window, behaviour flags.
    creation: [u32; 4],
    /// The present parameters as the device took them (after filling in the defaults).
    present: Vec<u8>,
    back_buffers: Vec<u32>,
    render_targets: [u32; RENDER_TARGETS],
    depth_stencil: u32,
    /// `D3DVIEWPORT9`: X, Y, Width, Height, then MinZ and MaxZ as `float` bits.
    viewport: [u32; 6],
    /// The states the program set: render states by type, texture stage states and sampler
    /// states by (stage or sampler, type), the textures by sampler (held, counted).
    /// The last gamma ramp `SetGammaRamp` was given (three 256-entry WORD tables, 0x600 bytes).
    gamma_ramp: Option<Vec<u16>>,
    render_states: States<RENDER_STATES>,
    stage_states: States<STAGE_STATES>,
    sampler_states: States<SAMPLER_STATES>,
    textures: engine_core::AddrMap<u32, u32>,
    /// Transforms by `D3DTRANSFORMSTATETYPE`, the scissor rectangle, user clip planes, and
    /// whether a scene is open.
    transforms: engine_core::AddrMap<u32, [u32; 16]>,
    scissor: [u32; 4],
    clip_planes: engine_core::AddrMap<u32, [u32; 4]>,
    in_scene: bool,
    /// The fixed-function material (`D3DMATERIAL9`, 17 words), the lights by index
    /// (`D3DLIGHT9`, 26 words), the enabled ones, and the software vertex processing switch.
    material: Option<[u32; 17]>,
    lights: engine_core::AddrMap<u32, [u32; 26]>,
    enabled_lights: std::collections::BTreeSet<u32>,
    software_vertex_processing: bool,
    /// After a `Reset` that failed: the device needs a successful `Reset` (`TestCooperativeLevel`
    /// answers `D3DERR_DEVICENOTRESET`; scenes and `Present` are refused).
    lost: bool,
}

/// The render states kept (numbers 0 to 255), the texture stage states (8 stages of types 1 to
/// 32) and the sampler states (21 samplers, [`sampler_index`], of types 1 to 13).
const RENDER_STATES: usize = 256;
const STAGE_STATES: usize = 8 * 32;
const SAMPLER_STATES: usize = 21 * 13;

/// States by number: each value the program set, `None` for one never set. A table rather than
/// a map: these are set thousands of times a frame.
#[derive(Debug, Clone)]
struct States<const N: usize>(Box<[Option<u32>; N]>);

impl<const N: usize> Default for States<N> {
    fn default() -> Self {
        States(Box::new([None; N]))
    }
}

impl<const N: usize> States<N> {
    fn get(&self, index: Option<usize>) -> Option<u32> {
        index.and_then(|i| self.0.get(i).copied().flatten())
    }
    fn set(&mut self, index: usize, value: u32) {
        self.0[index] = Some(value);
    }
    fn clear(&mut self) {
        self.0.fill(None);
    }
    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

/// The place of texture stage state `kind` of `stage` (0 to 7) in [`Device::stage_states`];
/// `None` for a type past 1 to 32.
fn stage_index(stage: u32, kind: u32) -> Option<usize> {
    (1..=32)
        .contains(&kind)
        .then(|| stage as usize * 32 + kind as usize - 1)
}

/// The place of sampler state `kind` of `sampler` (one [`is_sampler`] names) in
/// [`Device::sampler_states`]: samplers 0 to 15 then 256 to 260; `None` for a type past 1 to 13.
fn sampler_index(sampler: u32, kind: u32) -> Option<usize> {
    let s = if sampler < 16 { sampler } else { sampler - 240 };
    (1..=13)
        .contains(&kind)
        .then(|| s as usize * 13 + kind as usize - 1)
}

/// A surface of this layer.
#[derive(Debug, Clone)]
struct Surface {
    /// References the program holds (`AddRef`/`Release`).
    references: u32,
    device: u32,
    /// Whether the device owns it (the back buffers and the automatic depth-stencil surface):
    /// it stays while the device lives, whatever the program's count.
    implicit: bool,
    /// `D3DSURFACE_DESC`: Format, Type, Usage, Pool, MultiSampleType, MultiSampleQuality,
    /// Width, Height.
    desc: [u32; 8],
    /// The texture whose level this is (0 for none): its references are the texture's.
    container: u32,
    /// The surface's memory for `LockRect` in the game's address space (0 for none) and its
    /// pitch (the row's bytes, rows packed, for every lockable surface).
    bits: u32,
    pitch: u32,
    locked: bool,
    /// A lockable texture level's pixels kept outside the game's address space (`bits` is then
    /// 0): see [`Pixels`].
    pixels: Option<Pixels>,
    /// While such a level is locked: the block of the game's memory its lock handed out.
    staging: u32,
}

/// Where a lockable texture level keeps its pixels between locks (ADR-0015, the bulk buffers
/// first): not in the game's address space, which holds them only while the game has the level
/// locked. `LockRect` copies them into a block of the game's memory (the staging block, rows
/// packed, the pitch unchanged) and answers its address; `UnlockRect` copies the block back
/// (and to the real level, as before); the block is freed at the next `Present`, so code that
/// still reads through the lock's address just after the unlock reads the level's bytes, not
/// freed memory (at most [`KEPT_STAGING_MAX`] bytes wait, the oldest freed first). What the game
/// sees through its locks is the
/// same as with the pixels in its memory: the pitch, the bytes (zero until written), the
/// rectangle's offset; only the block's address changes from lock to lock, as Direct3D leaves
/// it to the runtime. `NV_D3D9_TEXTURES=check` also reports a staging block written after its
/// `UnlockRect` ([`Store`]).
#[derive(Debug, Clone)]
enum Pixels {
    /// In host memory; empty while every byte is 0.
    Host(Vec<u8>),
    /// In the real level behind this one (`NV_D3D9=real`; a managed or system-memory texture,
    /// whose real levels Direct3D keeps in system memory and hands back as written); `written`
    /// false while every byte is 0 (nothing unlocked yet).
    #[cfg_attr(not(windows), allow(dead_code))]
    Real { written: bool },
}

/// Where lockable texture levels keep their pixels (`NV_D3D9_TEXTURES`), and static vertex and
/// index buffers their bytes (`NV_D3D9_BUFFERS`, `super::d3d9resource`): outside the game's
/// address space ([`Pixels`], the default), or outside with checks (`check`, a diagnostic): at each `UnlockRect` (a
/// buffer's last `Unlock`) the level is read back from where it keeps its bytes (host memory or
/// the real level) and compared with the staging block, and when the block is freed (at the
/// next `Present`, or earlier past [`KEPT_STAGING_MAX`]) it is compared with what it held at
/// the unlock (a difference is game code writing through a lock's address after the unlock,
/// which nothing would carry to the texture); a summary is printed every 2,000
/// unlocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Store {
    Host,
    Check,
}

impl Store {
    fn from_env(setting: &str) -> Store {
        match std::env::var(setting).as_deref() {
            Ok("check") => Store::Check,
            _ => Store::Host,
        }
    }
}

/// The devices and their resources (`d3d9::DeviceState`).
#[derive(Debug, Default)]
pub struct Objects {
    device_vtable: u32,
    surface_vtable: u32,
    texture_vtable: u32,
    cube_vtable: u32,
    devices: engine_core::AddrMap<u32, Device>,
    surfaces: engine_core::AddrMap<u32, Surface>,
    textures: engine_core::AddrMap<u32, Texture>,
    /// The buffers, shaders and declarations (`super::d3d9resource`).
    pub(super) resources: super::d3d9resource::Resources,
    /// The queries (`super::d3d9query`).
    pub(super) queries: super::d3d9query::Queries,
    /// Where texture levels keep their pixels: read from `NV_D3D9_TEXTURES` at the first texture.
    texture_store: Option<Store>,
    /// Where static buffers keep their bytes: read from `NV_D3D9_BUFFERS` at the first buffer.
    buffer_store: Option<Store>,
    /// The staging blocks unlocked since the last `Present`, still in the game's memory
    /// ([`unstage`], [`wait_for_present`]): block, level or buffer, size, with `check` the bytes
    /// each held at its unlock, and whether it is a buffer's; and their bytes together.
    unlocked_staging: std::collections::VecDeque<(u32, u32, u32, Vec<u8>, bool)>,
    unlocked_staging_bytes: u64,
    /// `check`: the levels and buffers already reported.
    written_after_unlock: engine_core::AddrSet<u32>,
    /// `NV_D3D9_TEXTURES=check`: the unlocks whose level read back the same as its staging
    /// block, and those that did not; the bytes compared.
    round_trips: [u64; 2],
    round_trip_bytes: u64,
    /// The open cut of step 2's two producers (`super::d3d9draw`), and the drawing side's copies
    /// of the devices' state while it is open.
    pub(super) draw: super::d3d9draw::DrawSide,
    draw_devices: engine_core::AddrMap<u32, Device>,
    /// The native world draw's recording context ([`native`]), made at the first section, and
    /// whether a section is open (every [`crate::device_mut`] is then a boundary first: one load).
    pub(crate) native: Option<Box<native::Section>>,
    pub(crate) native_open: bool,
    /// Whether states set again to the value they hold still reach the backend ([`skip_repeats`]):
    /// `NV_D3D9_REPEATS=keep`, read at the first such set; tests set it ([`keep_repeats`]).
    keep_repeats: Option<bool>,
}

/// Where texture levels keep their pixels in this run ([`Store`]).
fn texture_store(e: &mut Engine) -> Store {
    *device!(e)
        .device_objects
        .texture_store
        .get_or_insert_with(|| Store::from_env("NV_D3D9_TEXTURES"))
}

/// Where static vertex and index buffers keep their bytes in this run ([`Store`]).
pub(super) fn buffer_store(e: &mut Engine) -> Store {
    *device!(e)
        .device_objects
        .buffer_store
        .get_or_insert_with(|| Store::from_env("NV_D3D9_BUFFERS"))
}

/// Sets where static buffers keep their bytes (tests), before the first buffer.
#[cfg(test)]
pub(crate) fn set_buffer_store(e: &mut Engine, store: Store) {
    device!(e).device_objects.buffer_store = Some(store);
}

/// Sets where texture levels keep their pixels (tests), before the first texture.
#[cfg(test)]
pub(crate) fn set_texture_store(e: &mut Engine, store: Store) {
    device!(e).device_objects.texture_store = Some(store);
}

fn vtable(e: &mut Engine, base: u32, slots: usize) -> u32 {
    let table = e.mem.alloc(4 * slots as u32);
    for i in 0..slots as u32 {
        e.mem.set_u32(table + 4 * i, base + 4 * i);
    }
    table
}

/// A word of a call's arguments, as the real side (`super::d3d9real`) takes it.
pub(super) trait Word: Copy {
    fn word(self) -> u32;
}
impl Word for u32 {
    fn word(self) -> u32 {
        self
    }
}
impl Word for Ptr {
    fn word(self) -> u32 {
        self.addr()
    }
}

/// The slots that change what is drawn: the model's answer, and with `NV_D3D9=real` the same
/// call made on the real device (ADR-0008, `super::d3d9real`), which gets the model's answer
/// to compare.
macro_rules! forwarded {
    ($($vis:vis fn $name:ident = $model:ident($($a:ident: $t:ty),*) => $real:ident;)*) => {$(
        $vis fn $name(e: &mut Engine, this: Ptr, $($a: $t),*) -> u32 {
            let model = $model(e, this, $($a),*);
            // A call the model refuses changes nothing, so the real device does not get it.
            if model == D3D_OK {
                super::d3d9real::$real(e, this.addr(), $(Word::word($a),)* model);
            }
            model
        }
    )*};
}
pub(super) use forwarded;

/// Whether a state set to the value it already has is left out of what the backend gets
/// ([`fwd_set_sampler_state`], `super::d3d9resource`'s constants): on, unless `NV_D3D9_REPEATS=keep`
/// (a check: the runs that show the stream's draws see the same state either way). While a drawing
/// cut is open (`super::d3d9draw`) only the drawing side leaves them out: its copy starts as main's
/// state at the cut and takes only its own sets, and its commands go into the cut's slot right after
/// the commands before the cut, so its copy is the stream's state where its next command lands. Main's
/// model is not: the drawing side's commands come between, so main sends every set until the join.
/// Direct3D 9 makes such a set a no-op: the draws see the same state. (A gate of 2026-11-21 with the
/// drawing thread on: both sides sending every repeat made the stream about 9.5 million constant sets
/// and 4.6 million sampler states longer on the short route, the only commands whose counts differed.)
#[inline]
pub(super) fn skip_repeats(e: &mut Engine) -> bool {
    skip_repeats_in(&mut device!(e).device_objects)
}

/// [`skip_repeats`] for code that holds the devices' objects already (`super::d3d9resource`'s
/// constant sets in one pass).
#[inline]
pub(super) fn skip_repeats_in(objects: &mut Objects) -> bool {
    static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let keep = *objects.keep_repeats.get_or_insert_with(|| {
        *KEEP.get_or_init(|| {
            repeats_kept(
                std::env::var("NV_D3D9_REPEATS").is_ok_and(|v| v == "keep"),
                engine_core::draw_items::mode(),
            )
        })
    });
    !keep
        && (!super::d3d9draw::cut_open_in(&objects.draw)
            || super::d3d9draw::drawing_side(&objects.draw))
}

/// Whether states set again to their value reach the backend: `NV_D3D9_REPEATS=keep`, or a kept draw records'
/// check run (`NV_DRAW_ITEMS=check`). There an item made from a record's replay comes before the set-up's old
/// form, and the model already took the item's registers: the old form's identical sets would be left out as
/// repeats, and neither form's draw would get them when the recording is replayed one way or the other.
pub(super) fn repeats_kept(asked: bool, items: engine_core::draw_items::Mode) -> bool {
    asked || items == engine_core::draw_items::Mode::Check
}

/// Tests: whether states set again to the value they hold still reach the backend on `e`
/// ([`skip_repeats`]), in place of `NV_D3D9_REPEATS`.
#[cfg(test)]
pub(crate) fn keep_repeats(e: &mut Engine, keep: bool) {
    device!(e).device_objects.keep_repeats = Some(keep);
}

/// `SetSamplerState` forwarded as the others ([`forwarded`]), except that a value the sampler
/// already holds is not passed on ([`skip_repeats`]): in a crowded street about 1,900 of the
/// frame's 2,200 sampler sets (measured 2026-11-20).
fn fwd_set_sampler_state(e: &mut Engine, this: Ptr, sampler: u32, kind: u32, value: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::sampler_state(e, this, sampler, kind, value) {
            return model;
        }
    }
    if let Some(model) = state_one_pass(e, this, StateSet::Sampler, sampler, kind, value) {
        return model;
    }
    let repeat = skip_repeats(e)
        && is_sampler(sampler)
        && device(e, this)
            .sampler_states
            .get(sampler_index(sampler, kind))
            == Some(value);
    let model = set_sampler_state(e, this, sampler, kind, value);
    if model == D3D_OK && !repeat {
        super::d3d9real::set_sampler_state(e, this.addr(), sampler, kind, value, model);
    }
    model
}

/// `SetRenderState` forwarded as the others ([`forwarded`]), in one pass when it can
/// ([`state_one_pass`]).
fn fwd_set_render_state(e: &mut Engine, this: Ptr, state: u32, value: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::render_state(e, this, state, value) {
            return model;
        }
    }
    if let Some(model) = state_one_pass(e, this, StateSet::Render, state, 0, value) {
        return model;
    }
    let model = set_render_state(e, this, state, value);
    if model == D3D_OK {
        super::d3d9real::set_render_state(e, this.addr(), state, value, model);
    }
    model
}

/// `SetTextureStageState` forwarded as the others ([`forwarded`]), in one pass when it can
/// ([`state_one_pass`]).
fn fwd_set_texture_stage_state(
    e: &mut Engine,
    this: Ptr,
    stage: u32,
    kind: u32,
    value: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::stage_state(e, this, stage, kind, value) {
            return model;
        }
    }
    if let Some(model) = state_one_pass(e, this, StateSet::Stage, stage, kind, value) {
        return model;
    }
    let model = set_texture_stage_state(e, this, stage, kind, value);
    if model == D3D_OK {
        super::d3d9real::set_texture_stage_state(e, this.addr(), stage, kind, value, model);
    }
    model
}

/// `SetTexture` forwarded as the others ([`forwarded`]), in one pass when it can
/// ([`texture_one_pass`]).
fn fwd_set_texture(e: &mut Engine, this: Ptr, sampler: u32, texture: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::texture(e, this, sampler, texture) {
            return model;
        }
    }
    if let Some(model) = texture_one_pass(e, this, sampler, texture) {
        return model;
    }
    let model = set_texture(e, this, sampler, texture);
    if model == D3D_OK {
        super::d3d9real::set_texture(e, this.addr(), sampler, texture, model);
    }
    model
}

/// A forwarded `SetTexture` ([`set_texture`], then `super::d3d9real::set_texture`) in one pass over
/// the device's state: the device and the texture found once, the sampler's texture replaced and
/// the counts kept there, and the command sent with no second look-up of the devices or the
/// backend's state. The same model state, answer and commands as the two steps: when the texture
/// let go of ends (neither the program nor a device holds it any more), its end comes first and
/// the command after it, as in the two steps. `None` (nothing done) when `NV_D3D9_ONE_PASS=0` or
/// for a texture not of this layer (the two steps then stop the run as before).
#[inline]
fn texture_one_pass(e: &mut Engine, this: Ptr, sampler: u32, texture: u32) -> Option<u32> {
    let held = crate::device_held(e);
    let crate::d3d9::DeviceState {
        device_objects: objects,
        real,
        ..
    } = crate::device_mut(&mut e.device, held);
    if !super::d3d9resource::one_pass_in(&mut objects.resources) {
        return None;
    }
    if !is_sampler(sampler) {
        return Some(D3DERR_INVALIDCALL);
    }
    let device = this.addr();
    let cmd = d3d9_stream::Cmd::SetTexture {
        device,
        sampler,
        texture,
    };
    super::d3d9draw::main_set(&mut objects.draw, super::d3d9draw::Key::Texture(sampler));
    let Objects {
        devices,
        draw_devices,
        textures,
        draw,
        ..
    } = objects;
    let devices = if super::d3d9draw::drawing_side(draw) && draw_devices.contains_key(&device) {
        draw_devices
    } else {
        devices
    };
    let d = devices
        .get_mut(&device)
        .expect("an IDirect3DDevice9 of this layer");
    // The texture the sampler holds already: counting it once more and letting go of it once
    // changes nothing (as [`set_texture`]).
    if texture != 0 && d.textures.get(&sampler) == Some(&texture) {
        super::d3d9real::record_in(real, device, cmd);
        return Some(D3D_OK);
    }
    let old = if texture != 0 {
        textures.get_mut(&texture)?.bound += 1;
        d.textures.insert(sampler, texture)
    } else {
        d.textures.remove(&sampler)
    };
    if let Some(old) = old {
        // As [`texture_unbind`]: the texture ends once neither the program nor a device holds it.
        let t = textures
            .get_mut(&old)
            .expect("an IDirect3DTexture9 of this layer");
        t.bound -= 1;
        if t.bound == 0 && t.references == 0 {
            texture_destroy(e, Ptr::new(old));
            super::d3d9real::set_texture(e, device, sampler, texture, D3D_OK);
            return Some(D3D_OK);
        }
    }
    super::d3d9real::record_in(real, device, cmd);
    Some(D3D_OK)
}

/// [`in_scene`] for code that holds the devices' objects already (`super::d3d9resource`'s draws in
/// one pass).
#[inline]
pub(super) fn in_scene_in(objects: &mut Objects, this: Ptr) -> bool {
    device_in(objects, this).in_scene
}

/// Which of the device's state tables a set in one pass writes ([`state_one_pass`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StateSet {
    Render,
    Stage,
    Sampler,
}

/// A forwarded `SetRenderState(unit, value)`, `SetTextureStageState(unit, kind, value)` or
/// `SetSamplerState(unit, kind, value)` (the model's [`set_render_state`] /
/// [`set_texture_stage_state`] / [`set_sampler_state`], then `super::d3d9real`'s command) in one
/// pass over the device's state: the device found once, the state noted for an open cut, stored
/// and (a sampler state, [`fwd_set_sampler_state`]'s repeat test) compared there, and the command
/// sent with no second look-up of the devices or the backend's state. The same model state, answer
/// and command as the two steps. `None` (nothing done) when `NV_D3D9_ONE_PASS=0` or for a call the
/// model does not provide (the two steps then stop the run as before).
#[inline]
fn state_one_pass(
    e: &mut Engine,
    this: Ptr,
    set: StateSet,
    unit: u32,
    kind: u32,
    value: u32,
) -> Option<u32> {
    use super::d3d9draw::Key;
    use d3d9_stream::Cmd;
    let held = crate::device_held(e);
    let crate::d3d9::DeviceState {
        device_objects: objects,
        real,
        ..
    } = crate::device_mut(&mut e.device, held);
    if !super::d3d9resource::one_pass_in(&mut objects.resources) {
        return None;
    }
    let device = this.addr();
    let (key, index, cmd) = match set {
        StateSet::Render => {
            if unit >= 256 {
                return None;
            }
            let cmd = Cmd::SetRenderState {
                device,
                state: unit,
                value,
            };
            (Key::Render(unit), unit as usize, cmd)
        }
        StateSet::Stage => {
            if unit >= 8 {
                return Some(D3DERR_INVALIDCALL);
            }
            let index = stage_index(unit, kind)?;
            let cmd = Cmd::SetTextureStageState {
                device,
                stage: unit,
                kind,
                value,
            };
            (Key::Stage(index as u32), index, cmd)
        }
        StateSet::Sampler => {
            if !is_sampler(unit) {
                return Some(D3DERR_INVALIDCALL);
            }
            let index = sampler_index(unit, kind)?;
            let cmd = Cmd::SetSamplerState {
                device,
                sampler: unit,
                kind,
                value,
            };
            (Key::Sampler(index as u32), index, cmd)
        }
    };
    // Only sampler states leave repeats out ([`fwd_set_sampler_state`]); read before the device
    // is borrowed, as the two steps read it before the model's set.
    let skip = set == StateSet::Sampler && skip_repeats_in(objects);
    if super::d3d9draw::any_cut() {
        super::d3d9draw::main_set(&mut objects.draw, key);
    }
    let d = device_in(objects, this);
    let table: &mut [Option<u32>] = match set {
        StateSet::Render => &mut d.render_states.0[..],
        StateSet::Stage => &mut d.stage_states.0[..],
        StateSet::Sampler => &mut d.sampler_states.0[..],
    };
    let old = table[index].replace(value);
    if !(skip && old == Some(value)) {
        super::d3d9real::record_in(real, device, cmd);
    }
    Some(D3D_OK)
}

/// Why [`bulk_update`] took none of a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// A drawing cut is open (`super::d3d9draw`): the per-call path keeps two copies of the state then.
    Cut,
    /// No device of this layer.
    NoDevice,
    /// Command `n` (counted from 0) is not a state set the per-call path takes as given: another device's, no
    /// setter's ([`d3d9_stream::kept::is_state`]), a unit or kind past the model's, an object not of this layer or of
    /// another kind, or a payload of another size.
    Command(usize),
}

/// The device model's mirror brought, in one pass, to where the per-call path leaves it after the state sets `cmds`
/// (commands as the stream carries them, each a setter's: [`d3d9_stream::kept::is_state`]): the render, texture
/// stage and sampler states, the textures the samplers hold (with each texture's count of the samplers holding it),
/// the clip planes, the material, the lights and which are on, and through `super::d3d9resource::Bulk` the
/// declaration, FVF, shaders, stream sources and indices (counted alike) and the constant registers; each set taken
/// in order, as its setter takes it. No command goes for the sets: the caller sends what carries them out (the item
/// form's sets and `DrawPatched`, in the order given here). The objects that neither the program nor the device holds
/// any more after the pass are answered, in the order the per-call path ends them: the caller ends them
/// ([`end_after_bulk`]) once it has sent the item, so the backend never gets a set of an object it has ended (review
/// of #1227).
///
/// Every command is checked before any is taken: a list holding one that the per-call path refuses or stops at is
/// not taken at all ([`Refused::Command`]); nor is any list while a drawing cut is open. The device and its bindings
/// are looked up once for the whole list; an object bound is looked up once to check it and once to count it. (An
/// object a list lets go of for good and binds again later stays: the per-call path refuses that list.)
///
/// Under the device lock: the caller holds `engine_core::real_threads::device_guard` (as the per-call setters run
/// under the dispatcher's).
pub(super) fn bulk_update<'a, I>(e: &mut Engine, device: u32, cmds: I) -> Result<Vec<u32>, Refused>
where
    I: Iterator<Item = d3d9_stream::Cmd<d3d9_stream::Data<'a>>> + Clone,
{
    use d3d9_stream::Cmd;
    debug_assert!(
        engine_core::real_threads::device_lock_held(e),
        "a bulk update without the device lock"
    );
    {
        let objects = &mut device!(e).device_objects;
        if super::d3d9draw::cut_open_in(&objects.draw) {
            return Err(Refused::Cut);
        }
        if !objects.devices.contains_key(&device) {
            return Err(Refused::NoDevice);
        }
    }
    // The caps' clip plane count, asked as the per-call path asks it, only for a list with a clip plane.
    let planes = if cmds.clone().any(|c| matches!(c, Cmd::SetClipPlane { .. })) {
        max_user_clip_planes(e, Ptr::new(device))
    } else {
        0
    };
    let mut ending = Vec::new();
    {
        let Objects {
            devices,
            textures,
            resources,
            ..
        } = &mut device!(e).device_objects;
        let d = devices.get_mut(&device).expect("checked above");
        let mut bulk = super::d3d9resource::bulk_in(resources, device);
        for (n, cmd) in cmds.clone().enumerate() {
            let (on, ok) = match cmd {
                Cmd::SetRenderState { device, state, .. } => (device, state < 256),
                Cmd::SetTextureStageState {
                    device,
                    stage,
                    kind,
                    ..
                } => (device, stage < 8 && stage_index(stage, kind).is_some()),
                Cmd::SetSamplerState {
                    device,
                    sampler,
                    kind,
                    ..
                } => (device, is_sampler(sampler) && (1..=13).contains(&kind)),
                Cmd::SetTexture {
                    device,
                    sampler,
                    texture,
                } => {
                    let held = texture == 0
                        || d.textures.get(&sampler) == Some(&texture)
                        || textures.contains_key(&texture);
                    (device, is_sampler(sampler) && held)
                }
                Cmd::SetClipPlane { device, index, .. } => (device, index < planes),
                Cmd::SetMaterial { device, material } => (device, material.len() == 4 * 17),
                Cmd::SetLight { device, light, .. } => (device, light.len() == 4 * 26),
                Cmd::LightEnable { device, .. } => (device, true),
                other => (device, bulk.check(&other)),
            };
            if !ok || on != device {
                return Err(Refused::Command(n));
            }
        }
        for cmd in cmds {
            match cmd {
                Cmd::SetRenderState { state, value, .. } => {
                    d.render_states.set(state as usize, value)
                }
                Cmd::SetTextureStageState {
                    stage, kind, value, ..
                } => d
                    .stage_states
                    .set(stage_index(stage, kind).expect("checked"), value),
                Cmd::SetSamplerState {
                    sampler,
                    kind,
                    value,
                    ..
                } => d
                    .sampler_states
                    .set(sampler_index(sampler, kind).expect("checked"), value),
                Cmd::SetTexture {
                    sampler, texture, ..
                } => {
                    // As [`texture_one_pass`]: the texture held already changes nothing.
                    if texture != 0 && d.textures.get(&sampler) == Some(&texture) {
                        continue;
                    }
                    let old = if texture != 0 {
                        textures.get_mut(&texture).expect("checked").bound += 1;
                        d.textures.insert(sampler, texture)
                    } else {
                        d.textures.remove(&sampler)
                    };
                    if let Some(old) = old {
                        let t = textures
                            .get_mut(&old)
                            .expect("an IDirect3DTexture9 of this layer");
                        t.bound -= 1;
                        if t.bound == 0 && t.references == 0 {
                            ending.push(old);
                        }
                    }
                }
                Cmd::SetClipPlane { index, plane, .. } => {
                    d.clip_planes.insert(index, plane);
                }
                Cmd::SetMaterial { material, .. } => d.material = Some(payload_words(&material)),
                Cmd::LightEnable { index, enable, .. } => {
                    d.lights.entry(index).or_insert_with(default_light);
                    if enable != 0 {
                        d.enabled_lights.insert(index);
                    } else {
                        d.enabled_lights.remove(&index);
                    }
                }
                Cmd::SetLight { index, light, .. } => {
                    d.lights.insert(index, payload_words(&light));
                }
                other => bulk.take(other, &mut ending),
            }
        }
    }
    Ok(ending)
}

/// Ends the objects a [`bulk_update`] let go of (its answer), in its order, as the per-call path ends them
/// ([`texture_unbind`], `super::d3d9resource`'s `unbind`): each that neither the program nor a device holds now, its
/// end going to the backend. Under the device lock.
pub(super) fn end_after_bulk(e: &mut Engine, ending: Vec<u32>) {
    for object in ending {
        if !super::d3d9resource::end_if_unheld(e, object) {
            end_if_unheld(e, object);
        }
    }
}

/// A payload's first `N` words (little-endian), the payload checked to hold them.
fn payload_words<const N: usize>(data: &d3d9_stream::Data<'_>) -> [u32; N] {
    let bytes = data.bytes();
    std::array::from_fn(|i| {
        u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().expect("4 bytes"))
    })
}

/// `SetRenderTarget` forwarded ([`forwarded`]), or taken by a native section on this thread
/// ([`native`]).
fn fwd_set_render_target(e: &mut Engine, this: Ptr, index: u32, surface: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::render_target(e, this, index, surface) {
            return model;
        }
    }
    model_set_render_target(e, this, index, surface)
}

/// `SetDepthStencilSurface` forwarded ([`forwarded`]), or taken by a native section on this thread
/// ([`native`]).
fn fwd_set_depth_stencil_surface(e: &mut Engine, this: Ptr, surface: u32) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::depth_stencil(e, this, surface) {
            return model;
        }
    }
    model_set_depth_stencil_surface(e, this, surface)
}

/// `StretchRect` forwarded ([`forwarded`]), or taken by a native section on this thread
/// ([`native`]).
fn fwd_stretch_rect(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    source_rect: u32,
    destination: u32,
    destination_rect: u32,
    filter: u32,
) -> u32 {
    if engine_core::native_draw::in_section() {
        let rects = (source_rect, destination_rect);
        if let Some(model) = native::stretch_rect(e, this, source, rects, destination, filter) {
            return model;
        }
    }
    model_stretch_rect(
        e,
        this,
        source,
        source_rect,
        destination,
        destination_rect,
        filter,
    )
}

forwarded! {
    fn model_set_render_target = set_render_target(index: u32, surface: u32) => set_render_target;
    fn model_set_depth_stencil_surface = set_depth_stencil_surface(surface: u32)
        => set_depth_stencil_surface;
    fn model_set_viewport = set_viewport(viewport: Ptr) => set_viewport;
    fn model_set_transform = set_transform(state: u32, matrix: Ptr) => set_transform;
    fn model_set_scissor_rect = set_scissor_rect(rect: Ptr) => set_scissor_rect;
    fn fwd_set_clip_plane = set_clip_plane(index: u32, plane: Ptr) => set_clip_plane;
    fn fwd_set_gamma_ramp = set_gamma_ramp(swap_chain: u32, flags: u32, ramp: Ptr)
        => set_gamma_ramp;
    fn fwd_set_material = set_material(material: Ptr) => set_material;
    fn fwd_set_light = set_light(index: u32, light: Ptr) => set_light;
    fn fwd_light_enable = light_enable(index: u32, enable: u32) => light_enable;
    fn fwd_set_software_vertex_processing = set_software_vertex_processing(software: u32)
        => set_software_vertex_processing;
    fn fwd_update_texture = update_texture(source: u32, destination: u32) => update_texture;
    fn model_stretch_rect = stretch_rect(
        source: u32, source_rect: u32, destination: u32, destination_rect: u32, filter: u32
    ) => stretch_rect;
}

/// `SetViewport` forwarded ([`forwarded`]), or taken by a native section on this thread ([`native`]).
fn fwd_set_viewport(e: &mut Engine, this: Ptr, viewport: Ptr) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::viewport(e, this, viewport) {
            return model;
        }
    }
    model_set_viewport(e, this, viewport)
}

/// `SetTransform`, as [`fwd_set_viewport`].
fn fwd_set_transform(e: &mut Engine, this: Ptr, state: u32, matrix: Ptr) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::transform(e, this, state, matrix) {
            return model;
        }
    }
    model_set_transform(e, this, state, matrix)
}

/// `SetScissorRect`, as [`fwd_set_viewport`].
fn fwd_set_scissor_rect(e: &mut Engine, this: Ptr, rect: Ptr) -> u32 {
    if engine_core::native_draw::in_section() {
        if let Some(model) = native::scissor(e, this, rect) {
            return model;
        }
    }
    model_set_scissor_rect(e, this, rect)
}

/// The device's `CreateTexture` slot: [`fwd_create_texture`], counted for the log while the run
/// makes textures natively (stage 4, PR 4.3: what still makes one the old way; a texture drawn
/// into is PR 4.4's and not counted).
#[allow(clippy::too_many_arguments)]
fn slot_create_texture(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if usage & (D3DUSAGE_RENDERTARGET | D3DUSAGE_DEPTHSTENCIL) == 0 {
        super::d3d9resource::old_way(e, native_texture::KIND_TEXTURE);
    }
    fwd_create_texture(
        e, this, width, height, levels, usage, format, pool, out, shared,
    )
}

/// The device's `CreateCubeTexture` slot, as [`slot_create_texture`].
#[allow(clippy::too_many_arguments)]
fn slot_create_cube_texture(
    e: &mut Engine,
    this: Ptr,
    edge: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if usage & (D3DUSAGE_RENDERTARGET | D3DUSAGE_DEPTHSTENCIL) == 0 {
        super::d3d9resource::old_way(e, native_texture::KIND_CUBE);
    }
    fwd_create_cube_texture(e, this, edge, levels, usage, format, pool, out, shared)
}

/// `CreateTexture`, then (`NV_D3D9=real`) the real texture of the same arguments.
#[allow(clippy::too_many_arguments)]
fn fwd_create_texture(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    let model = create_texture(
        e, this, width, height, levels, usage, format, pool, out, shared,
    );
    if model == D3D_OK {
        let texture = e.mem.u32(out.addr());
        let surfaces = device!(e).device_objects.textures[&texture].levels.clone();
        super::d3d9real::texture_created(
            e,
            this.addr(),
            texture,
            &surfaces,
            width,
            height,
            usage,
            format,
            pool,
        );
        pixels_to_real_levels(e, pool, &surfaces);
    }
    model
}

/// `CreateCubeTexture`, then (`NV_D3D9=real`) the real cube texture of the same arguments.
#[allow(clippy::too_many_arguments)]
fn fwd_create_cube_texture(
    e: &mut Engine,
    this: Ptr,
    edge: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    let model = create_cube_texture(e, this, edge, levels, usage, format, pool, out, shared);
    if model == D3D_OK {
        let texture = e.mem.u32(out.addr());
        let surfaces = device!(e).device_objects.textures[&texture].levels.clone();
        super::d3d9real::cube_created(
            e,
            this.addr(),
            texture,
            &surfaces,
            edge,
            usage,
            format,
            pool,
        );
        pixels_to_real_levels(e, pool, &surfaces);
    }
    model
}

/// `CreateRenderTarget` / `CreateDepthStencilSurface`, then (`NV_D3D9=real`) the real surface.
#[allow(clippy::too_many_arguments)]
fn fwd_create_surface(
    e: &mut Engine,
    this: Ptr,
    depth: bool,
    width: u32,
    height: u32,
    format: u32,
    multisample: u32,
    quality: u32,
    flag: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    let model = if depth {
        create_depth_stencil_surface(
            e,
            this,
            width,
            height,
            format,
            multisample,
            quality,
            flag,
            out,
            shared,
        )
    } else {
        create_render_target(
            e,
            this,
            width,
            height,
            format,
            multisample,
            quality,
            flag,
            out,
            shared,
        )
    };
    if model == D3D_OK {
        let surface = e.mem.u32(out.addr());
        super::d3d9real::surface_created(
            e,
            this.addr(),
            surface,
            depth,
            width,
            height,
            format,
            multisample,
            quality,
            flag,
        );
    }
    model
}

#[allow(clippy::too_many_arguments)]
fn fwd_create_render_target(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    format: u32,
    multisample: u32,
    quality: u32,
    lockable: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    fwd_create_surface(
        e,
        this,
        false,
        width,
        height,
        format,
        multisample,
        quality,
        lockable,
        out,
        shared,
    )
}

#[allow(clippy::too_many_arguments)]
fn fwd_create_depth_stencil_surface(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    format: u32,
    multisample: u32,
    quality: u32,
    discard: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    fwd_create_surface(
        e,
        this,
        true,
        width,
        height,
        format,
        multisample,
        quality,
        discard,
        out,
        shared,
    )
}

/// The device functions the world draw calls most, for the typed draw code's writer
/// (`engine_core::real_threads::DeviceWriter`, `NV_DRAW_WRITER`): each the function registered at
/// its slot below (the words form) and the same one taking its arguments as they are.
static WRITER: engine_core::real_threads::DeviceWriter = {
    use super::d3d9resource as r;
    engine_core::real_threads::DeviceWriter {
        code: DEVICE_CODE,
        render_state: (
            crate::entry!(0, fwd_set_render_state(Ptr, u32, u32) -> u32).1,
            |e, this, state, value| fwd_set_render_state(e, Ptr::new(this), state, value),
        ),
        stage_state: (
            crate::entry!(0, fwd_set_texture_stage_state(Ptr, u32, u32, u32) -> u32).1,
            |e, this, stage, kind, value| {
                fwd_set_texture_stage_state(e, Ptr::new(this), stage, kind, value)
            },
        ),
        sampler_state: (
            crate::entry!(0, fwd_set_sampler_state(Ptr, u32, u32, u32) -> u32).1,
            |e, this, sampler, kind, value| {
                fwd_set_sampler_state(e, Ptr::new(this), sampler, kind, value)
            },
        ),
        texture: (
            crate::entry!(0, fwd_set_texture(Ptr, u32, u32) -> u32).1,
            |e, this, sampler, texture| fwd_set_texture(e, Ptr::new(this), sampler, texture),
        ),
        stream_source: (
            crate::entry!(0, r::fwd_set_stream_source(Ptr, u32, u32, u32, u32) -> u32).1,
            |e, this, stream, buffer, offset, stride| {
                r::fwd_set_stream_source(e, Ptr::new(this), stream, buffer, offset, stride)
            },
        ),
        draw_primitive: (
            crate::entry!(0, r::fwd_draw_primitive(Ptr, u32, u32, u32) -> u32).1,
            |e, this, kind, start, count| r::fwd_draw_primitive(e, Ptr::new(this), kind, start, count),
        ),
        draw_indexed_primitive: (
            crate::entry!(0, r::fwd_draw_indexed_primitive(Ptr, u32, u32, u32, u32, u32, u32) -> u32).1,
            |e, this, kind, base, min, vertices, start, count| {
                r::fwd_draw_indexed_primitive(
                    e,
                    Ptr::new(this),
                    kind,
                    base,
                    min,
                    vertices,
                    start,
                    count,
                )
            },
        ),
        vertex_constants: (
            crate::entry!(0, r::fwd_set_vertex_constant_f(Ptr, u32, Ptr, u32) -> u32).1,
            |e, this, start, data, count| {
                r::fwd_set_vertex_constant_f(e, Ptr::new(this), start, Ptr::new(data), count)
            },
        ),
        pixel_constants: (
            crate::entry!(0, r::fwd_set_pixel_constant_f(Ptr, u32, Ptr, u32) -> u32).1,
            |e, this, start, data, count| {
                r::fwd_set_pixel_constant_f(e, Ptr::new(this), start, Ptr::new(data), count)
            },
        ),
    }
};

/// The device functions a native section takes ([`native`]) that the writer ([`WRITER`]) does not
/// have: each the function registered at its slot below, so the device entry can tell the layer's
/// own from a function registered over it ([`native_own`]).
struct Own {
    transform: crate::AbiFn,
    viewport: crate::AbiFn,
    scissor: crate::AbiFn,
    draw_up: crate::AbiFn,
    declaration: crate::AbiFn,
    fvf: crate::AbiFn,
    vertex_shader: crate::AbiFn,
    vertex_constants_i: crate::AbiFn,
    vertex_constants_b: crate::AbiFn,
    indices: crate::AbiFn,
    pixel_shader: crate::AbiFn,
    pixel_constants_i: crate::AbiFn,
    pixel_constants_b: crate::AbiFn,
}

static OWN: Own = {
    use super::d3d9resource as r;
    Own {
        transform: crate::entry!(0, fwd_set_transform(Ptr, u32, Ptr) -> u32).1,
        viewport: crate::entry!(0, fwd_set_viewport(Ptr, Ptr) -> u32).1,
        scissor: crate::entry!(0, fwd_set_scissor_rect(Ptr, Ptr) -> u32).1,
        draw_up: crate::entry!(0, r::fwd_draw_primitive_up(Ptr, u32, u32, u32, u32) -> u32).1,
        declaration: crate::entry!(0, r::fwd_set_vertex_declaration(Ptr, u32) -> u32).1,
        fvf: crate::entry!(0, r::fwd_set_fvf(Ptr, u32) -> u32).1,
        vertex_shader: crate::entry!(0, r::fwd_set_vertex_shader(Ptr, u32) -> u32).1,
        vertex_constants_i:
            crate::entry!(0, r::fwd_set_vertex_constant_i(Ptr, u32, Ptr, u32) -> u32).1,
        vertex_constants_b:
            crate::entry!(0, r::fwd_set_vertex_constant_b(Ptr, u32, Ptr, u32) -> u32).1,
        indices: crate::entry!(0, r::fwd_set_indices(Ptr, u32) -> u32).1,
        pixel_shader: crate::entry!(0, r::fwd_set_pixel_shader(Ptr, u32) -> u32).1,
        pixel_constants_i: crate::entry!(0, r::fwd_set_pixel_constant_i(Ptr, u32, Ptr, u32) -> u32)
            .1,
        pixel_constants_b: crate::entry!(0, r::fwd_set_pixel_constant_b(Ptr, u32, Ptr, u32) -> u32)
            .1,
    }
};

/// The device's create slots of the resources the layer can make natively (stage 4: `CreateVertexBuffer`
/// 26, `CreateIndexBuffer` 27, `CreateVertexDeclaration` 86, `CreateVertexShader` 91,
/// `CreatePixelShader` 106) and the layer's function registered at each: a native creation is made only
/// while the slot still reaches it (REVIEW-1303 low 3, `super::d3d9resource`'s `native_slot_own`).
pub(super) static CREATE: [(u32, crate::AbiFn); 7] = {
    use super::d3d9resource as r;
    [
        (
            23,
            crate::entry!(0, slot_create_texture(Ptr, u32, u32, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            25,
            crate::entry!(0, slot_create_cube_texture(Ptr, u32, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            26,
            crate::entry!(0, r::create_vertex_buffer(Ptr, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            27,
            crate::entry!(0, r::create_index_buffer(Ptr, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            86,
            crate::entry!(0, r::create_vertex_declaration(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            91,
            crate::entry!(0, r::create_vertex_shader(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (
            106,
            crate::entry!(0, r::create_pixel_shader(Ptr, Ptr, Ptr) -> u32).1,
        ),
    ]
};

/// The slots a native section takes, for the device entry (`engine_core::native_draw::Hooks::own`):
/// the function registered at each and the words after the device it takes.
fn native_own(slot: u32) -> Option<(crate::AbiFn, usize)> {
    let w = &WRITER;
    Some(match slot {
        0xb0 => (OWN.transform, 2),
        0xbc => (OWN.viewport, 1),
        0xe4 => (w.render_state.0, 2),
        0x104 => (w.texture.0, 2),
        0x10c => (w.stage_state.0, 3),
        0x114 => (w.sampler_state.0, 3),
        0x12c => (OWN.scissor, 1),
        0x144 => (w.draw_primitive.0, 3),
        0x148 => (w.draw_indexed_primitive.0, 6),
        0x14c => (OWN.draw_up, 4),
        0x15c => (OWN.declaration, 1),
        0x164 => (OWN.fvf, 1),
        0x170 => (OWN.vertex_shader, 1),
        0x178 => (w.vertex_constants.0, 3),
        0x180 => (OWN.vertex_constants_i, 3),
        0x188 => (OWN.vertex_constants_b, 3),
        0x190 => (w.stream_source.0, 4),
        0x1a0 => (OWN.indices, 1),
        0x1ac => (OWN.pixel_shader, 1),
        0x1b4 => (w.pixel_constants.0, 3),
        0x1bc => (OWN.pixel_constants_i, 3),
        0x1c4 => (OWN.pixel_constants_b, 3),
        _ => return None,
    })
}

/// The function [`native_own`] names for `slot` called with the words `a` as it takes them
/// (`engine_core::native_draw::Hooks::entry`; the words' count checked by the caller).
fn native_entry(e: &mut Engine, this: u32, slot: u32, a: &[u32]) -> u32 {
    use super::d3d9resource as r;
    let this = Ptr::new(this);
    match slot {
        0xb0 => fwd_set_transform(e, this, a[0], Ptr::new(a[1])),
        0xbc => fwd_set_viewport(e, this, Ptr::new(a[0])),
        0xe4 => fwd_set_render_state(e, this, a[0], a[1]),
        0x104 => fwd_set_texture(e, this, a[0], a[1]),
        0x10c => fwd_set_texture_stage_state(e, this, a[0], a[1], a[2]),
        0x114 => fwd_set_sampler_state(e, this, a[0], a[1], a[2]),
        0x12c => fwd_set_scissor_rect(e, this, Ptr::new(a[0])),
        0x144 => r::fwd_draw_primitive(e, this, a[0], a[1], a[2]),
        0x148 => r::fwd_draw_indexed_primitive(e, this, a[0], a[1], a[2], a[3], a[4], a[5]),
        0x14c => r::fwd_draw_primitive_up(e, this, a[0], a[1], a[2], a[3]),
        0x15c => r::fwd_set_vertex_declaration(e, this, a[0]),
        0x164 => r::fwd_set_fvf(e, this, a[0]),
        0x170 => r::fwd_set_vertex_shader(e, this, a[0]),
        0x178 => r::fwd_set_vertex_constant_f(e, this, a[0], Ptr::new(a[1]), a[2]),
        0x180 => r::fwd_set_vertex_constant_i(e, this, a[0], Ptr::new(a[1]), a[2]),
        0x188 => r::fwd_set_vertex_constant_b(e, this, a[0], Ptr::new(a[1]), a[2]),
        0x190 => r::fwd_set_stream_source(e, this, a[0], a[1], a[2], a[3]),
        0x1a0 => r::fwd_set_indices(e, this, a[0]),
        0x1ac => r::fwd_set_pixel_shader(e, this, a[0]),
        0x1b4 => r::fwd_set_pixel_constant_f(e, this, a[0], Ptr::new(a[1]), a[2]),
        0x1bc => r::fwd_set_pixel_constant_i(e, this, a[0], Ptr::new(a[1]), a[2]),
        0x1c4 => r::fwd_set_pixel_constant_b(e, this, a[0], Ptr::new(a[1]), a[2]),
        _ => unreachable!("{slot:#x}: not a slot native_own names"),
    }
}

fn register_code(e: &mut Engine) {
    engine_core::real_threads::install_device_writer(&WRITER);
    engine_core::draw_items::install(&super::d3d9items::HOOKS);
    engine_core::native_draw::install(&native::HOOKS);
    let device: [(u32, crate::AbiFn); 48] = [
        (16, crate::entry!(0, reset(Ptr, Ptr) -> u32).1),
        (
            32,
            crate::entry!(0, get_render_target_data(Ptr, u32, u32) -> u32).1,
        ),
        (35, crate::entry!(0, color_fill(Ptr, u32, Ptr, u32) -> u32).1),
        (
            36,
            crate::entry!(0, create_offscreen_plain_surface(Ptr, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            118,
            crate::entry!(0, super::d3d9query::create_query(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            0,
            crate::entry!(0, device_query_interface(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (1, crate::entry!(0, device_add_ref(Ptr) -> u32).1),
        (2, crate::entry!(0, device_release(Ptr) -> u32).1),
        (6, crate::entry!(0, get_direct3d(Ptr, Ptr) -> u32).1),
        (7, crate::entry!(0, get_device_caps(Ptr, Ptr) -> u32).1),
        (
            8,
            crate::entry!(0, get_display_mode(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            9,
            crate::entry!(0, get_creation_parameters(Ptr, Ptr) -> u32).1,
        ),
        (
            18,
            crate::entry!(0, get_back_buffer(Ptr, u32, u32, u32, Ptr) -> u32).1,
        ),
        (23, CREATE[0].1),
        (25, CREATE[1].1),
        (
            28,
            crate::entry!(0, fwd_create_render_target(Ptr, u32, u32, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            29,
            crate::entry!(0, fwd_create_depth_stencil_surface(Ptr, u32, u32, u32, u32, u32, u32, Ptr, u32) -> u32).1,
        ),
        (
            37,
            crate::entry!(0, fwd_set_render_target(Ptr, u32, u32) -> u32).1,
        ),
        (
            38,
            crate::entry!(0, get_render_target(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            39,
            crate::entry!(0, fwd_set_depth_stencil_surface(Ptr, u32) -> u32).1,
        ),
        (
            40,
            crate::entry!(0, get_depth_stencil_surface(Ptr, Ptr) -> u32).1,
        ),
        (47, OWN.viewport),
        (
            21,
            crate::entry!(0, fwd_set_gamma_ramp(Ptr, u32, u32, Ptr) -> u32).1,
        ),
        (3, crate::entry!(0, test_cooperative_level(Ptr) -> u32).1),
        (
            17,
            crate::entry!(0, present(Ptr, u32, u32, u32, u32) -> u32).1,
        ),
        (41, crate::entry!(0, begin_scene(Ptr) -> u32).1),
        (42, crate::entry!(0, end_scene(Ptr) -> u32).1),
        (
            43,
            crate::entry!(0, clear(Ptr, u32, Ptr, u32, u32, u32, u32) -> u32).1,
        ),
        (44, OWN.transform),
        (45, crate::entry!(0, get_transform(Ptr, u32, Ptr) -> u32).1),
        (55, crate::entry!(0, fwd_set_clip_plane(Ptr, u32, Ptr) -> u32).1),
        (75, OWN.scissor),
        (76, crate::entry!(0, get_scissor_rect(Ptr, Ptr) -> u32).1),
        (
            57,
            WRITER.render_state.0,
        ),
        (
            58,
            crate::entry!(0, get_render_state(Ptr, u32, Ptr) -> u32).1,
        ),
        (64, crate::entry!(0, get_texture(Ptr, u32, Ptr) -> u32).1),
        (65, WRITER.texture.0),
        (
            66,
            crate::entry!(0, get_texture_stage_state(Ptr, u32, u32, Ptr) -> u32).1,
        ),
        (
            67,
            WRITER.stage_state.0,
        ),
        (
            68,
            crate::entry!(0, get_sampler_state(Ptr, u32, u32, Ptr) -> u32).1,
        ),
        (
            69,
            WRITER.sampler_state.0,
        ),
        (48, crate::entry!(0, get_viewport(Ptr, Ptr) -> u32).1),
        (49, crate::entry!(0, fwd_set_material(Ptr, Ptr) -> u32).1),
        (51, crate::entry!(0, fwd_set_light(Ptr, u32, Ptr) -> u32).1),
        (53, crate::entry!(0, fwd_light_enable(Ptr, u32, u32) -> u32).1),
        (
            77,
            crate::entry!(0, fwd_set_software_vertex_processing(Ptr, u32) -> u32).1,
        ),
        (
            31,
            crate::entry!(0, fwd_update_texture(Ptr, u32, u32) -> u32).1,
        ),
        (
            34,
            crate::entry!(0, fwd_stretch_rect(Ptr, u32, u32, u32, u32, u32) -> u32).1,
        ),
    ];
    for (slot, f) in device {
        e.register(DEVICE_CODE + 4 * slot, f);
    }
    use super::d3d9resource as r;
    let resource: [(u32, crate::AbiFn); 32] = [
        (26, CREATE[2].1),
        (27, CREATE[3].1),
        (86, CREATE[4].1),
        (87, OWN.declaration),
        (89, OWN.fvf),
        (90, crate::entry!(0, r::get_fvf(Ptr, Ptr) -> u32).1),
        (91, CREATE[5].1),
        (92, OWN.vertex_shader),
        (
            93,
            crate::entry!(0, r::get_vertex_shader(Ptr, Ptr) -> u32).1,
        ),
        (94, WRITER.vertex_constants.0),
        (
            95,
            crate::entry!(0, r::get_vertex_constant_f(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (96, OWN.vertex_constants_i),
        (
            97,
            crate::entry!(0, r::get_vertex_constant_i(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (98, OWN.vertex_constants_b),
        (
            99,
            crate::entry!(0, r::get_vertex_constant_b(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (100, WRITER.stream_source.0),
        (
            101,
            crate::entry!(0, r::get_stream_source(Ptr, u32, Ptr, Ptr, Ptr) -> u32).1,
        ),
        (81, WRITER.draw_primitive.0),
        (82, WRITER.draw_indexed_primitive.0),
        (83, OWN.draw_up),
        (
            88,
            crate::entry!(0, r::get_vertex_declaration(Ptr, Ptr) -> u32).1,
        ),
        (104, OWN.indices),
        (105, crate::entry!(0, r::get_indices(Ptr, Ptr) -> u32).1),
        (106, CREATE[6].1),
        (107, OWN.pixel_shader),
        (
            108,
            crate::entry!(0, r::get_pixel_shader(Ptr, Ptr) -> u32).1,
        ),
        (109, WRITER.pixel_constants.0),
        (
            110,
            crate::entry!(0, r::get_pixel_constant_f(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (111, OWN.pixel_constants_i),
        (
            112,
            crate::entry!(0, r::get_pixel_constant_i(Ptr, u32, Ptr, u32) -> u32).1,
        ),
        (113, OWN.pixel_constants_b),
        (
            114,
            crate::entry!(0, r::get_pixel_constant_b(Ptr, u32, Ptr, u32) -> u32).1,
        ),
    ];
    for (slot, f) in resource {
        e.register(DEVICE_CODE + 4 * slot, f);
    }
    let surface: [(u32, crate::AbiFn); 9] = [
        (
            0,
            crate::entry!(0, surface_query_interface(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (1, crate::entry!(0, surface_add_ref(Ptr) -> u32).1),
        (2, crate::entry!(0, surface_release(Ptr) -> u32).1),
        (3, crate::entry!(0, surface_get_device(Ptr, Ptr) -> u32).1),
        (10, crate::entry!(0, surface_get_type(Ptr) -> u32).1),
        (
            11,
            crate::entry!(0, surface_get_container(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (12, crate::entry!(0, surface_get_desc(Ptr, Ptr) -> u32).1),
        (
            13,
            crate::entry!(0, surface_lock_rect(Ptr, Ptr, Ptr, u32) -> u32).1,
        ),
        (14, crate::entry!(0, surface_unlock_rect(Ptr) -> u32).1),
    ];
    for (slot, f) in surface {
        e.register(SURFACE_CODE + 4 * slot, f);
    }
    let texture: [(u32, crate::AbiFn); 15] = [
        (
            0,
            crate::entry!(0, texture_query_interface(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (1, crate::entry!(0, texture_add_ref(Ptr) -> u32).1),
        (2, crate::entry!(0, texture_release(Ptr) -> u32).1),
        (3, crate::entry!(0, texture_get_device(Ptr, Ptr) -> u32).1),
        (7, crate::entry!(0, texture_set_priority(Ptr, u32) -> u32).1),
        (8, crate::entry!(0, texture_get_priority(Ptr) -> u32).1),
        (9, crate::entry!(0, texture_pre_load(Ptr)).1),
        (10, crate::entry!(0, texture_get_type(Ptr) -> u32).1),
        (11, crate::entry!(0, fwd_texture_set_lod(Ptr, u32) -> u32).1),
        (12, crate::entry!(0, texture_get_lod(Ptr) -> u32).1),
        (13, crate::entry!(0, texture_get_level_count(Ptr) -> u32).1),
        (
            17,
            crate::entry!(0, texture_get_level_desc(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            18,
            crate::entry!(0, texture_get_surface_level(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            19,
            crate::entry!(0, texture_lock_rect(Ptr, u32, Ptr, Ptr, u32) -> u32).1,
        ),
        (20, crate::entry!(0, texture_unlock_rect(Ptr, u32) -> u32).1),
    ];
    for (slot, f) in texture {
        e.register(TEXTURE_CODE + 4 * slot, f);
    }
    // `IDirect3DCubeTexture9`: the base-texture slots are the texture's (they read the same
    // object kind); its own slots take a face.
    let cube: [(u32, crate::AbiFn); 15] = [
        (
            0,
            crate::entry!(0, cube_query_interface(Ptr, Ptr, Ptr) -> u32).1,
        ),
        (1, crate::entry!(0, texture_add_ref(Ptr) -> u32).1),
        (2, crate::entry!(0, texture_release(Ptr) -> u32).1),
        (3, crate::entry!(0, texture_get_device(Ptr, Ptr) -> u32).1),
        (7, crate::entry!(0, texture_set_priority(Ptr, u32) -> u32).1),
        (8, crate::entry!(0, texture_get_priority(Ptr) -> u32).1),
        (9, crate::entry!(0, texture_pre_load(Ptr)).1),
        (10, crate::entry!(0, cube_get_type(Ptr) -> u32).1),
        (11, crate::entry!(0, fwd_texture_set_lod(Ptr, u32) -> u32).1),
        (12, crate::entry!(0, texture_get_lod(Ptr) -> u32).1),
        (13, crate::entry!(0, texture_get_level_count(Ptr) -> u32).1),
        (
            17,
            crate::entry!(0, texture_get_level_desc(Ptr, u32, Ptr) -> u32).1,
        ),
        (
            18,
            crate::entry!(0, cube_get_surface(Ptr, u32, u32, Ptr) -> u32).1,
        ),
        (
            19,
            crate::entry!(0, cube_lock_rect(Ptr, u32, u32, Ptr, Ptr, u32) -> u32).1,
        ),
        (
            20,
            crate::entry!(0, cube_unlock_rect(Ptr, u32, u32) -> u32).1,
        ),
    ];
    for (slot, f) in cube {
        e.register(CUBE_CODE + 4 * slot, f);
    }
    if device!(e).device_objects.device_vtable == 0 {
        let device = vtable(e, DEVICE_CODE, DEVICE_SLOTS.len());
        let surface = vtable(e, SURFACE_CODE, SURFACE_SLOTS.len());
        let texture = vtable(e, TEXTURE_CODE, TEXTURE_SLOTS.len());
        let cube = vtable(e, CUBE_CODE, TEXTURE_SLOTS.len());
        let objects = &mut device!(e).device_objects;
        objects.device_vtable = device;
        objects.surface_vtable = surface;
        objects.texture_vtable = texture;
        objects.cube_vtable = cube;
    }
}

fn not_provided(what: &str) -> ! {
    panic!("IDirect3D9::CreateDevice: {what} is not provided")
}

fn new_surface(e: &mut Engine, device: u32, implicit: bool, desc: [u32; 8]) -> u32 {
    let object = e.mem.alloc(8);
    let table = device!(e).device_objects.surface_vtable;
    e.mem.set_u32(object, table);
    let references = u32::from(!implicit);
    device!(e).device_objects.surfaces.insert(
        object,
        Surface {
            references,
            device,
            implicit,
            desc,
            container: 0,
            bits: 0,
            pitch: 0,
            locked: false,
            pixels: None,
            staging: 0,
        },
    );
    object
}

// Platform: replaces D3D9.DLL IDirect3D9::CreateDevice (vtable +0x40)
/// `CreateDevice(adapter, device type, focus window, behaviour flags, present parameters,
/// device out)`. A null present parameters or out, another adapter, or behaviour flags without
/// exactly one of the vertex-processing flags answer `D3DERR_INVALIDCALL`; so does a windowed
/// device with neither a device window nor a focus window, or with a full-screen refresh rate,
/// and a back buffer count above `D3DPRESENT_BACK_BUFFERS_MAX` (3; the count is set to 3, so a
/// second call can succeed). A count of 0 becomes 1 and the format `D3DFMT_UNKNOWN` the
/// display mode's format, written back into the caller's parameters as Direct3D does. The
/// device gets its back buffers (render-target surfaces of the parameters' size and format;
/// the first is render target 0), the automatic depth-stencil surface when asked for, the
/// viewport of the whole back buffer (depth 0 to 1), a reference to this `IDirect3D9`, and its
/// creation runs [`crate::direct3d_device_created`] (the calling thread's
/// x87 precision). Not provided (the run stops): other device types, software vertex
/// processing, full-screen devices, a zero width or height (the window's client area),
/// multisampling, and a back buffer format the table's `CheckDeviceType` refuses.
#[allow(clippy::too_many_arguments)]
pub fn create_device(
    e: &mut Engine,
    this: Ptr,
    adapter: u32,
    device_type: u32,
    focus: u32,
    behavior: u32,
    present: Ptr,
    out: Ptr,
) -> u32 {
    if present.is_null() || out.is_null() || adapter != 0 {
        return D3DERR_INVALIDCALL;
    }
    let processing =
        behavior & (SOFTWARE_VERTEXPROCESSING | HARDWARE_VERTEXPROCESSING | MIXED_VERTEXPROCESSING);
    if processing.count_ones() != 1 {
        return D3DERR_INVALIDCALL;
    }
    if device_type != D3DDEVTYPE_HAL {
        not_provided(&format!("device type {device_type}"));
    }
    if processing == SOFTWARE_VERTEXPROCESSING {
        not_provided("software vertex processing");
    }
    let p = present.addr();
    let field = |e: &Engine, offset: u32| e.mem.u32(p + offset);
    if field(e, PP_WINDOWED) == 0 {
        not_provided("a full-screen device");
    }
    if field(e, PP_WINDOW) == 0 && focus == 0 {
        return D3DERR_INVALIDCALL;
    }
    if field(e, PP_REFRESH) != 0 {
        return D3DERR_INVALIDCALL;
    }
    if field(e, PP_COUNT) > BACK_BUFFERS_MAX {
        e.mem.set_u32(p + PP_COUNT, BACK_BUFFERS_MAX);
        return D3DERR_INVALIDCALL;
    }
    if field(e, PP_WIDTH) == 0 || field(e, PP_HEIGHT) == 0 {
        not_provided("a back buffer size taken from the window");
    }
    if field(e, PP_MULTISAMPLE) != 0 {
        not_provided("multisampling");
    }
    // The display mode's format (`D3DDISPLAYMODE` +0xC).
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(this.addr(), 4 * 8, &[0, mode.addr()]).u32();
        assert_eq!(hr, D3D_OK, "GetAdapterDisplayMode for CreateDevice");
        e.mem.u32(mode.addr() + 0xc)
    });
    if field(e, PP_COUNT) == 0 {
        e.mem.set_u32(p + PP_COUNT, 1);
    }
    if field(e, PP_FORMAT) == D3DFMT_UNKNOWN {
        e.mem.set_u32(p + PP_FORMAT, display_format);
    }
    let format = field(e, PP_FORMAT);
    let check = e
        .vcall(
            this.addr(),
            4 * 9,
            &[adapter, device_type, display_format, format, 1],
        )
        .u32();
    if check != D3D_OK {
        not_provided(&format!(
            "a windowed back buffer of format {format} (CheckDeviceType answers {check:#x})"
        ));
    }
    register_code(e);
    let object = e.mem.alloc(8);
    let table = device!(e).device_objects.device_vtable;
    e.mem.set_u32(object, table);
    let (width, height) = (field(e, PP_WIDTH), field(e, PP_HEIGHT));
    let quality = field(e, PP_QUALITY);
    let back_buffers: Vec<u32> = (0..field(e, PP_COUNT))
        .map(|_| {
            let desc = [
                format,
                D3DRTYPE_SURFACE,
                D3DUSAGE_RENDERTARGET,
                0,
                0,
                quality,
                width,
                height,
            ];
            new_surface(e, object, true, desc)
        })
        .collect();
    let depth_stencil = if field(e, PP_AUTO_DEPTH) != 0 {
        let depth_format = field(e, PP_DEPTH_FORMAT);
        let desc = [
            depth_format,
            D3DRTYPE_SURFACE,
            D3DUSAGE_DEPTHSTENCIL,
            0,
            0,
            quality,
            width,
            height,
        ];
        new_surface(e, object, true, desc)
    } else {
        0
    };
    let mut render_targets = [0; RENDER_TARGETS];
    render_targets[0] = back_buffers[0];
    // The device holds its render target and depth surface (counted, as `SetRenderTarget` and
    // `SetDepthStencilSurface` do).
    surface_add_ref(e, Ptr::new(back_buffers[0]));
    if depth_stencil != 0 {
        surface_add_ref(e, Ptr::new(depth_stencil));
    }
    e.vcall(this.addr(), 4, &[]);
    let device = Device {
        references: 1,
        direct3d: this.addr(),
        creation: [adapter, device_type, focus, behavior],
        present: e.mem.bytes(p, PRESENT_SIZE),
        back_buffers,
        render_targets,
        depth_stencil,
        viewport: [0, 0, width, height, 0f32.to_bits(), 1f32.to_bits()],
        gamma_ramp: None,
        render_states: Default::default(),
        stage_states: Default::default(),
        sampler_states: Default::default(),
        textures: Default::default(),
        transforms: Default::default(),
        scissor: [0, 0, width, height],
        clip_planes: Default::default(),
        in_scene: false,
        material: None,
        lights: Default::default(),
        enabled_lights: std::collections::BTreeSet::new(),
        software_vertex_processing: false,
        lost: false,
    };
    device!(e).device_objects.devices.insert(object, device);
    // A device made (again, perhaps at the address of one that ended): a native section knows
    // nothing of what its render-side block holds.
    native::reset(e);
    crate::direct3d_device_created(e, behavior);
    {
        let d = &device!(e).device_objects.devices[&object];
        let (present, back_buffers, depth) =
            (d.present.clone(), d.back_buffers.clone(), d.depth_stencil);
        super::d3d9real::device_created(e, object, focus, behavior, &present, &back_buffers, depth);
    }
    e.mem.set_u32(out.addr(), object);
    D3D_OK
}

/// The device's state as this call sees it: the drawing side's copy for a call from the drawing
/// side of an open cut (`super::d3d9draw`), main's otherwise.
fn device(e: &mut Engine, this: Ptr) -> &mut Device {
    device_in(&mut device!(e).device_objects, this)
}

/// [`device`] for code that holds the devices' objects already (the state sets in one pass,
/// [`state_one_pass`]).
#[inline]
fn device_in(objects: &mut Objects, this: Ptr) -> &mut Device {
    if super::d3d9draw::drawing_side(&objects.draw) {
        if let Some(d) = objects.draw_devices.get_mut(&this.addr()) {
            return d;
        }
    }
    objects
        .devices
        .get_mut(&this.addr())
        .expect("an IDirect3DDevice9 of this layer")
}

/// The device itself (its references, its present parameters, whether it is lost): main's, from
/// either side.
fn main_device(e: &mut Engine, this: Ptr) -> &mut Device {
    device!(e)
        .device_objects
        .devices
        .get_mut(&this.addr())
        .expect("an IDirect3DDevice9 of this layer")
}

/// Notes that main set `key` while a cut is open (`super::d3d9draw::main_set`).
fn mark(e: &mut Engine, key: super::d3d9draw::Key) {
    if super::d3d9draw::any_cut() {
        super::d3d9draw::main_set(&mut device!(e).device_objects.draw, key);
    }
}

/// Whether the device is between `BeginScene` and `EndScene`.
pub(super) fn in_scene(e: &mut Engine, this: Ptr) -> bool {
    device(e, this).in_scene
}

pub(super) fn iid_is(e: &Engine, iid: Ptr, ids: &[[u8; 16]]) -> bool {
    if iid.is_null() || ids.is_empty() {
        return false;
    }
    let mut asked = [0u8; 16];
    e.mem.read(iid.addr(), &mut asked);
    ids.contains(&asked)
}

/// `QueryInterface(iid, out)`: `IUnknown` and `IDirect3DDevice9` answer the device (counted);
/// others `E_NOINTERFACE` with a null out.
fn device_query_interface(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if iid_is(e, iid, &[IID_IUNKNOWN, IID_DEVICE9]) {
        device_add_ref(e, this);
        e.mem.set_u32(out.addr(), this.addr());
        return D3D_OK;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

pub(super) fn device_add_ref(e: &mut Engine, this: Ptr) -> u32 {
    let d = main_device(e, this);
    d.references += 1;
    d.references
}

/// `Release()`: the last reference destroys the device: its implicit surfaces go, the surfaces
/// it holds in its render target and depth slots are released, and its `IDirect3D9` reference.
pub(super) fn device_release(e: &mut Engine, this: Ptr) -> u32 {
    let d = main_device(e, this);
    d.references -= 1;
    let left = d.references;
    if left == 0 {
        let d = device!(e)
            .device_objects
            .devices
            .remove(&this.addr())
            .expect("the device");
        for held in d.render_targets.iter().chain([&d.depth_stencil]) {
            if *held != 0 {
                surface_release(e, Ptr::new(*held));
            }
        }
        for texture in d.textures.values() {
            texture_unbind(e, Ptr::new(*texture));
        }
        super::d3d9resource::release_bindings(e, this.addr());
        let implicit: Vec<u32> = device!(e)
            .device_objects
            .surfaces
            .iter()
            .filter(|(_, s)| s.device == this.addr() && s.implicit)
            .map(|(a, _)| *a)
            .collect();
        for surface in implicit {
            device!(e).device_objects.surfaces.remove(&surface);
            super::d3d9real::forget(e, surface);
            e.mem.free(surface);
        }
        super::d3d9real::forget(e, this.addr());
        e.vcall(d.direct3d, 4 * 2, &[]);
        e.mem.free(this.addr());
    }
    left
}

/// `GetDirect3D(out)`: the `IDirect3D9` that made the device, counted.
fn get_direct3d(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let direct3d = device(e, this).direct3d;
    e.vcall(direct3d, 4, &[]);
    e.mem.set_u32(out.addr(), direct3d);
    D3D_OK
}

/// `GetDeviceCaps(out)`: the adapter's caps for the device's type
/// (`IDirect3D9::GetDeviceCaps`, from the table); with hardware or mixed vertex processing the
/// device reports the same caps.
fn get_device_caps(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    e.vcall(direct3d, 4 * 14, &[adapter, device_type, out.addr()])
        .u32()
}

/// `GetDisplayMode(swap chain, out)`: for the implicit swap chain (0) of a windowed device the
/// adapter's display mode; another swap chain `D3DERR_INVALIDCALL`.
fn get_display_mode(e: &mut Engine, this: Ptr, swap_chain: u32, out: Ptr) -> u32 {
    if swap_chain != 0 || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, adapter) = (d.direct3d, d.creation[0]);
    e.vcall(direct3d, 4 * 8, &[adapter, out.addr()]).u32()
}

/// `GetCreationParameters(out)`: the adapter, device type, focus window and behaviour flags
/// `CreateDevice` was given.
fn get_creation_parameters(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let creation = device(e, this).creation;
    for (i, word) in creation.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

/// `GetBackBuffer(swap chain, index, type, out)`: back buffer `index` of the implicit swap
/// chain (0), counted; another swap chain, an index past the count, a type other than
/// `D3DBACKBUFFER_TYPE_MONO` (0) or a null out answer `D3DERR_INVALIDCALL`.
fn get_back_buffer(
    e: &mut Engine,
    this: Ptr,
    swap_chain: u32,
    index: u32,
    kind: u32,
    out: Ptr,
) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let buffers = device(e, this).back_buffers.clone();
    if swap_chain != 0 || kind != 0 || index as usize >= buffers.len() {
        return D3DERR_INVALIDCALL;
    }
    let surface = buffers[index as usize];
    surface_add_ref(e, Ptr::new(surface));
    e.mem.set_u32(out.addr(), surface);
    D3D_OK
}

fn simultaneous_render_targets(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(0x130, |e, caps| {
        let hr = get_device_caps(e, this, caps);
        assert_eq!(hr, D3D_OK, "the device's caps");
        e.mem.u32(caps.addr() + CAPS_SIMULTANEOUS_RTS as u32)
    })
}

/// `SetRenderTarget(index, surface)`: an index at or past the caps' `NumSimultaneousRTs`, a
/// null surface for index 0, or a surface without `D3DUSAGE_RENDERTARGET` answer
/// `D3DERR_INVALIDCALL`. The device holds the new surface (counted) and releases the old one;
/// setting index 0 resets the viewport to the whole surface (depth 0 to 1).
fn set_render_target(e: &mut Engine, this: Ptr, index: u32, surface: u32) -> u32 {
    if index >= simultaneous_render_targets(e, this) || index as usize >= RENDER_TARGETS {
        return D3DERR_INVALIDCALL;
    }
    if surface == 0 && index == 0 {
        return D3DERR_INVALIDCALL;
    }
    let desc = if surface != 0 {
        match device!(e).device_objects.surfaces.get(&surface) {
            Some(s) if s.desc[2] & D3DUSAGE_RENDERTARGET != 0 => Some(s.desc),
            _ => return D3DERR_INVALIDCALL,
        }
    } else {
        None
    };
    if surface != 0 {
        surface_add_ref(e, Ptr::new(surface));
    }
    mark(e, super::d3d9draw::Key::RenderTarget(index));
    let old = std::mem::replace(&mut device(e, this).render_targets[index as usize], surface);
    if old != 0 {
        surface_release(e, Ptr::new(old));
    }
    if let (0, Some(desc)) = (index, desc) {
        mark(e, super::d3d9draw::Key::Viewport);
        mark(e, super::d3d9draw::Key::Scissor);
        device(e, this).viewport = [0, 0, desc[6], desc[7], 0f32.to_bits(), 1f32.to_bits()];
        device(e, this).scissor = [0, 0, desc[6], desc[7]];
    }
    D3D_OK
}

/// `GetRenderTarget(index, out)`: the surface in that slot, counted; an empty slot answers
/// `D3DERR_NOTFOUND` (out null); an index at or past `NumSimultaneousRTs` or a null out
/// `D3DERR_INVALIDCALL`.
fn get_render_target(e: &mut Engine, this: Ptr, index: u32, out: Ptr) -> u32 {
    if out.is_null()
        || index >= simultaneous_render_targets(e, this)
        || index as usize >= RENDER_TARGETS
    {
        return D3DERR_INVALIDCALL;
    }
    let surface = device(e, this).render_targets[index as usize];
    e.mem.set_u32(out.addr(), surface);
    if surface == 0 {
        return D3DERR_NOTFOUND;
    }
    surface_add_ref(e, Ptr::new(surface));
    D3D_OK
}

/// `SetDepthStencilSurface(surface)`: null removes the depth buffer; a surface without
/// `D3DUSAGE_DEPTHSTENCIL` answers `D3DERR_INVALIDCALL`. The device holds the new surface
/// (counted) and releases the old one.
fn set_depth_stencil_surface(e: &mut Engine, this: Ptr, surface: u32) -> u32 {
    if surface != 0 {
        match device!(e).device_objects.surfaces.get(&surface) {
            Some(s) if s.desc[2] & D3DUSAGE_DEPTHSTENCIL != 0 => {}
            _ => return D3DERR_INVALIDCALL,
        }
        surface_add_ref(e, Ptr::new(surface));
    }
    mark(e, super::d3d9draw::Key::DepthStencil);
    let old = std::mem::replace(&mut device(e, this).depth_stencil, surface);
    if old != 0 {
        surface_release(e, Ptr::new(old));
    }
    D3D_OK
}

/// `GetDepthStencilSurface(out)`: the depth surface, counted; none answers `D3DERR_NOTFOUND`
/// (out null).
fn get_depth_stencil_surface(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let surface = device(e, this).depth_stencil;
    e.mem.set_u32(out.addr(), surface);
    if surface == 0 {
        return D3DERR_NOTFOUND;
    }
    surface_add_ref(e, Ptr::new(surface));
    D3D_OK
}

/// `SetViewport(viewport)`: keeps the six words of the `D3DVIEWPORT9`; a null pointer, or a
/// rectangle outside render target 0, answers `D3DERR_INVALIDCALL`.
fn set_viewport(e: &mut Engine, this: Ptr, viewport: Ptr) -> u32 {
    if viewport.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let words: [u32; 6] = std::array::from_fn(|i| e.mem.u32(viewport.addr() + 4 * i as u32));
    let target = device(e, this).render_targets[0];
    let desc = device!(e).device_objects.surfaces[&target].desc;
    let right = u64::from(words[0]) + u64::from(words[2]);
    let bottom = u64::from(words[1]) + u64::from(words[3]);
    if right > u64::from(desc[6]) || bottom > u64::from(desc[7]) {
        return D3DERR_INVALIDCALL;
    }
    mark(e, super::d3d9draw::Key::Viewport);
    let d = device(e, this);
    d.viewport.copy_from_slice(&words);
    D3D_OK
}

/// `GetViewport(out)`: the viewport's six words.
fn get_viewport(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let viewport = device(e, this).viewport;
    for (i, word) in viewport.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

fn surface(e: &mut Engine, this: Ptr) -> &mut Surface {
    device!(e)
        .device_objects
        .surfaces
        .get_mut(&this.addr())
        .expect("an IDirect3DSurface9 of this layer")
}

/// `QueryInterface(iid, out)`: `IUnknown`, `IDirect3DResource9` and `IDirect3DSurface9` answer
/// the surface (counted); others `E_NOINTERFACE` with a null out.
fn surface_query_interface(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if iid_is(e, iid, &[IID_IUNKNOWN, IID_RESOURCE9, IID_SURFACE9]) {
        surface_add_ref(e, this);
        e.mem.set_u32(out.addr(), this.addr());
        return D3D_OK;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

/// `AddRef()`; a texture's level counts its texture (Direct3D 9 sub-objects share their
/// container's count).
fn surface_add_ref(e: &mut Engine, this: Ptr) -> u32 {
    let s = surface(e, this);
    if s.container != 0 {
        let container = s.container;
        return texture_add_ref(e, Ptr::new(container));
    }
    s.references += 1;
    s.references
}

/// `Release()`: the count falls; a surface the program made goes at 0, one the device owns
/// (back buffers, the automatic depth surface) stays until the device goes, and a texture's
/// level releases its texture.
fn surface_release(e: &mut Engine, this: Ptr) -> u32 {
    let s = surface(e, this);
    if s.container != 0 {
        let container = s.container;
        return texture_release(e, Ptr::new(container));
    }
    let s = surface(e, this);
    s.references = s.references.saturating_sub(1);
    let (left, implicit) = (s.references, s.implicit);
    let surface_owner = s.device;
    if left == 0 && !implicit {
        let removed = device!(e).device_objects.surfaces.remove(&this.addr());
        if let Some(s) = removed {
            if s.bits != 0 {
                e.mem.free(s.bits);
            }
        }
        super::d3d9real::forget(e, this.addr());
        e.mem.free(this.addr());
        // A surface the program made (CreateRenderTarget, CreateDepthStencilSurface) held its
        // device.
        let owner = surface_owner;
        device_release(e, Ptr::new(owner));
    }
    left
}

/// `GetDevice(out)`: the surface's device, counted.
fn surface_get_device(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let owner = surface(e, this).device;
    device_add_ref(e, Ptr::new(owner));
    e.mem.set_u32(out.addr(), owner);
    D3D_OK
}

/// `GetType()`: `D3DRTYPE_SURFACE`.
fn surface_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    D3DRTYPE_SURFACE
}

/// `GetDesc(out)`: the 0x20-byte `D3DSURFACE_DESC`.
fn surface_get_desc(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let desc = surface(e, this).desc;
    for (i, word) in desc.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

/// The 16 words of the identity matrix (`float` 1.0 on the diagonal).
fn identity() -> [u32; 16] {
    let mut m = [0u32; 16];
    for i in 0..4 {
        m[5 * i] = 1f32.to_bits();
    }
    m
}

/// Whether `state` names a transform: `D3DTS_VIEW` (2), `D3DTS_PROJECTION` (3),
/// `D3DTS_TEXTURE0..7` (16 to 23) or `D3DTS_WORLDMATRIX(0..255)` (256 to 511).
fn is_transform(state: u32) -> bool {
    matches!(state, 2 | 3 | 16..=23 | 256..=511)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetTransform (vtable +0xB0)
/// `SetTransform(state, matrix)`: keeps the 16 words of the `D3DMATRIX`; a null matrix or a
/// state that names no transform answers `D3DERR_INVALIDCALL`.
fn set_transform(e: &mut Engine, this: Ptr, state: u32, matrix: Ptr) -> u32 {
    if matrix.is_null() || !is_transform(state) {
        return D3DERR_INVALIDCALL;
    }
    let mut m = [0u32; 16];
    for (i, word) in m.iter_mut().enumerate() {
        *word = e.mem.u32(matrix.addr() + 4 * i as u32);
    }
    mark(e, super::d3d9draw::Key::Transform(state));
    device(e, this).transforms.insert(state, m);
    D3D_OK
}

/// `GetTransform(state, out)`: the matrix set, or the identity (every transform starts as
/// the identity).
fn get_transform(e: &mut Engine, this: Ptr, state: u32, out: Ptr) -> u32 {
    if out.is_null() || !is_transform(state) {
        return D3DERR_INVALIDCALL;
    }
    let m = device(e, this)
        .transforms
        .get(&state)
        .copied()
        .unwrap_or_else(identity);
    for (i, word) in m.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

/// `SetScissorRect(rect)`: keeps the `RECT`; null answers `D3DERR_INVALIDCALL`.
fn set_scissor_rect(e: &mut Engine, this: Ptr, rect: Ptr) -> u32 {
    if rect.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let mut r = [0u32; 4];
    for (i, word) in r.iter_mut().enumerate() {
        *word = e.mem.u32(rect.addr() + 4 * i as u32);
    }
    mark(e, super::d3d9draw::Key::Scissor);
    device(e, this).scissor = r;
    D3D_OK
}

/// `GetScissorRect(out)`: the rectangle set (at first, and after `SetRenderTarget` on index 0,
/// the whole render target).
fn get_scissor_rect(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let r = device(e, this).scissor;
    for (i, word) in r.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *word);
    }
    D3D_OK
}

/// `SetClipPlane(index, plane)`: keeps the plane's four words for indices 0 to 5
/// (`D3DMAXUSERCLIPPLANES` 32 is the API's limit; the caps' `MaxUserClipPlanes` the device's);
/// a null plane or an index at or past the caps' count answers `D3DERR_INVALIDCALL`.
fn set_clip_plane(e: &mut Engine, this: Ptr, index: u32, plane: Ptr) -> u32 {
    if plane.is_null() || index >= max_user_clip_planes(e, this) {
        return D3DERR_INVALIDCALL;
    }
    let mut p = [0u32; 4];
    for (i, word) in p.iter_mut().enumerate() {
        *word = e.mem.u32(plane.addr() + 4 * i as u32);
    }
    mark(e, super::d3d9draw::Key::ClipPlane(index));
    device(e, this).clip_planes.insert(index, p);
    D3D_OK
}

/// `D3DCAPS9::MaxUserClipPlanes` (+0xA4).
fn max_user_clip_planes(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(0x130, |e, caps| {
        assert_eq!(get_device_caps(e, this, caps), D3D_OK, "the device's caps");
        e.mem.u32(caps.addr() + 0xa4)
    })
}

/// `BeginScene()`: starts a scene; inside one already, `D3DERR_INVALIDCALL`.
fn begin_scene(e: &mut Engine, this: Ptr) -> u32 {
    let model = {
        let d = device(e, this);
        if d.in_scene || d.lost {
            D3DERR_INVALIDCALL
        } else {
            d.in_scene = true;
            D3D_OK
        }
    };
    mark(e, super::d3d9draw::Key::InScene);
    super::d3d9real::begin_scene(e, this.addr(), model);
    model
}

/// `EndScene()`: ends the scene; outside one, `D3DERR_INVALIDCALL`.
fn end_scene(e: &mut Engine, this: Ptr) -> u32 {
    let model = {
        let d = device(e, this);
        if !d.in_scene || d.lost {
            D3DERR_INVALIDCALL
        } else {
            d.in_scene = false;
            D3D_OK
        }
    };
    mark(e, super::d3d9draw::Key::InScene);
    super::d3d9real::end_scene(e, this.addr(), model);
    model
}

/// `D3DCLEAR_TARGET`, `D3DCLEAR_ZBUFFER`, `D3DCLEAR_STENCIL`.
const D3DCLEAR_TARGET: u32 = 1;
const D3DCLEAR_ZBUFFER: u32 = 2;
const D3DCLEAR_STENCIL: u32 = 4;

// Platform: replaces D3D9.DLL IDirect3DDevice9::Clear (vtable +0xAC)
/// `Clear(count, rects, flags, colour, z, stencil)`: nothing is drawn yet (the viewer draws), so
/// only the call's validity is answered: rectangles without a count or a count without
/// rectangles, flags other than the three clear bits or none of them, and a depth or stencil
/// clear without a depth surface answer `D3DERR_INVALIDCALL`.
#[allow(clippy::too_many_arguments)]
fn clear(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    rects: Ptr,
    flags: u32,
    colour: u32,
    z: u32,
    stencil: u32,
) -> u32 {
    // Taken by a native section on this thread: the clear (and the new lighting's words before it)
    // as its packets' entries ([`native`]).
    if engine_core::native_draw::in_section() {
        let light = super::d3d9real::frame_reader();
        let clear = (count, rects, flags, colour, z, stencil);
        if let Some(model) = native::clear(e, this, clear, light) {
            return model;
        }
    } else {
        native::outside_clear(e);
    }
    let model = clear_answer(e, this, count, rects, flags);
    native::clear_in_half(e, flags);
    super::d3d9real::clear(
        e,
        this.addr(),
        count,
        rects.addr(),
        flags,
        colour,
        z,
        stencil,
        model,
    );
    let _ = (colour, z, stencil);
    model
}

fn clear_answer(e: &mut Engine, this: Ptr, count: u32, rects: Ptr, flags: u32) -> u32 {
    if (count == 0) != rects.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let all = D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER | D3DCLEAR_STENCIL;
    if flags == 0 || flags & !all != 0 {
        return D3DERR_INVALIDCALL;
    }
    if flags & (D3DCLEAR_ZBUFFER | D3DCLEAR_STENCIL) != 0 && device(e, this).depth_stencil == 0 {
        return D3DERR_INVALIDCALL;
    }
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::Present (vtable +0x44)
/// `Present(source, dest, window, dirty region)`: shows the back buffer; nothing is shown yet
/// (the viewer draws), so it answers `D3D_OK` outside a scene and `D3DERR_INVALIDCALL` inside
/// one.
fn present(e: &mut Engine, this: Ptr, source: u32, dest: u32, window: u32, dirty: u32) -> u32 {
    if crate::queue_check::enabled() {
        // Diagnostic only (`NV_QUEUE_CHECK`, not exe behaviour): the frame ends here.
        crate::queue_check::frame(e);
    }
    let objects = &mut device!(e).device_objects;
    if objects.draw.device.is_some() {
        // A cut is open: the drawing side may still be in the frame's blocks; they are freed at
        // the join (`super::d3d9draw::draw_join`).
        objects.draw.presented = true;
    } else if !objects.unlocked_staging.is_empty() {
        // The texture levels' and buffers' staging blocks unlocked in the frame.
        free_all_unlocked_staging(e);
    }
    let model = if device(e, this).in_scene || device(e, this).lost {
        D3DERR_INVALIDCALL
    } else {
        D3D_OK
    };
    super::d3d9real::present(e, this.addr(), source, dest, window, dirty, model);
    let _ = (source, dest, window, dirty);
    model
}

/// `TestCooperativeLevel()`: a windowed device is not lost here: `D3D_OK`, or
/// `D3DERR_DEVICENOTRESET` after a `Reset` that failed until one succeeds (measured, 2026-10-27).
const D3DERR_DEVICENOTRESET: u32 = 0x8876_0869;
fn test_cooperative_level(e: &mut Engine, this: Ptr) -> u32 {
    if device(e, this).lost {
        return D3DERR_DEVICENOTRESET;
    }
    D3D_OK
}

/// Whether `sampler` names a sampler: 0 to 15, `D3DDMAPSAMPLER` (256) or the vertex samplers
/// `D3DVERTEXTEXTURESAMPLER0..3` (257 to 260).
fn is_sampler(sampler: u32) -> bool {
    sampler < 16 || (256..=260).contains(&sampler)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetGammaRamp (vtable +0x54)
/// `SetGammaRamp(swap_chain, flags, ramp)`: the ramp (`D3DGAMMARAMP`, three tables of 256
/// WORDs) is kept for the swap chain 0, the only one the game makes. The method is `void` in
/// the SDK, so the word in `EAX` is not part of its contract; the game ignores it (004dcef0, the
/// Display menu's brightness). Swap chains other than 0 and a null ramp are not provided.
fn set_gamma_ramp(e: &mut Engine, this: Ptr, swap_chain: u32, flags: u32, ramp: Ptr) -> u32 {
    let _ = flags;
    assert!(
        swap_chain == 0 && !ramp.is_null(),
        "IDirect3DDevice9::SetGammaRamp({swap_chain}, .., {:08x}) is not provided",
        ramp.addr()
    );
    let table = (0..0x300).map(|i| e.mem.u16(ramp.addr() + 2 * i)).collect();
    mark(e, super::d3d9draw::Key::GammaRamp);
    device(e, this).gamma_ramp = Some(table);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetRenderState (vtable +0xE4)
/// `SetRenderState(state, value)`: kept; answers `D3D_OK`. A state number above 255
/// (`D3DRENDERSTATETYPE` ends at 209) is not provided.
fn set_render_state(e: &mut Engine, this: Ptr, state: u32, value: u32) -> u32 {
    assert!(
        state < 256,
        "IDirect3DDevice9::SetRenderState({state}) is not provided"
    );
    mark(e, super::d3d9draw::Key::Render(state));
    device(e, this).render_states.set(state as usize, value);
    D3D_OK
}

/// `GetRenderState(state, out)`: the value set. A state the program never set (its default)
/// is not provided yet.
fn get_render_state(e: &mut Engine, this: Ptr, state: u32, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let Some(value) = device(e, this).render_states.get(Some(state as usize)) else {
        panic!("IDirect3DDevice9::GetRenderState({state}) before a SetRenderState: its default is not provided");
    };
    e.mem.set_u32(out.addr(), value);
    D3D_OK
}

/// `SetTextureStageState(stage, type, value)`: kept for stages 0 to 7
/// (`D3DTEXTURESTAGESTATETYPE` 1 to 32); another stage answers `D3DERR_INVALIDCALL`.
fn set_texture_stage_state(e: &mut Engine, this: Ptr, stage: u32, kind: u32, value: u32) -> u32 {
    if stage >= 8 {
        return D3DERR_INVALIDCALL;
    }
    assert!(
        (1..=32).contains(&kind),
        "IDirect3DDevice9::SetTextureStageState(type {kind}) is not provided"
    );
    let index = stage_index(stage, kind).expect("a type 1 to 32");
    mark(e, super::d3d9draw::Key::Stage(index as u32));
    device(e, this).stage_states.set(index, value);
    D3D_OK
}

/// `GetTextureStageState(stage, type, out)`: the value set; one never set is not provided yet.
fn get_texture_stage_state(e: &mut Engine, this: Ptr, stage: u32, kind: u32, out: Ptr) -> u32 {
    if stage >= 8 || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let Some(value) = device(e, this).stage_states.get(stage_index(stage, kind)) else {
        panic!("IDirect3DDevice9::GetTextureStageState({stage}, {kind}) before a set: its default is not provided");
    };
    e.mem.set_u32(out.addr(), value);
    D3D_OK
}

/// `SetSamplerState(sampler, type, value)`: kept for the samplers [`is_sampler`] names
/// (`D3DSAMPLERSTATETYPE` 1 to 13); another sampler answers `D3DERR_INVALIDCALL`.
fn set_sampler_state(e: &mut Engine, this: Ptr, sampler: u32, kind: u32, value: u32) -> u32 {
    if !is_sampler(sampler) {
        return D3DERR_INVALIDCALL;
    }
    assert!(
        (1..=13).contains(&kind),
        "IDirect3DDevice9::SetSamplerState(type {kind}) is not provided"
    );
    let index = sampler_index(sampler, kind).expect("a type 1 to 13");
    mark(e, super::d3d9draw::Key::Sampler(index as u32));
    device(e, this).sampler_states.set(index, value);
    D3D_OK
}

/// `GetSamplerState(sampler, type, out)`: the value set; one never set is not provided yet.
fn get_sampler_state(e: &mut Engine, this: Ptr, sampler: u32, kind: u32, out: Ptr) -> u32 {
    if !is_sampler(sampler) || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let Some(value) = device(e, this)
        .sampler_states
        .get(sampler_index(sampler, kind))
    else {
        panic!("IDirect3DDevice9::GetSamplerState({sampler}, {kind}) before a set: its default is not provided");
    };
    e.mem.set_u32(out.addr(), value);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetTexture (vtable +0x104)
/// `SetTexture(sampler, texture)`: the device holds the texture (counted) for the sampler and
/// releases the one it held; null clears it. Another sampler answers `D3DERR_INVALIDCALL`;
/// a texture not of this layer's kinds (cube and volume textures are not provided yet) stops.
fn set_texture(e: &mut Engine, this: Ptr, sampler: u32, texture: u32) -> u32 {
    if !is_sampler(sampler) {
        return D3DERR_INVALIDCALL;
    }
    // The texture and the device are looked up once each (they are apart in `Objects`), the
    // device's state as this call sees it (main's, or the drawing side's copy).
    let objects = &mut device!(e).device_objects;
    super::d3d9draw::main_set(&mut objects.draw, super::d3d9draw::Key::Texture(sampler));
    let devices = if super::d3d9draw::drawing_side(&objects.draw)
        && objects.draw_devices.contains_key(&this.addr())
    {
        &mut objects.draw_devices
    } else {
        &mut objects.devices
    };
    // The texture the sampler holds already: it is a texture of this layer (a bound texture lives
    // on), and counting it once more and letting go of it once changes nothing, as below, without
    // looking it up.
    if texture != 0
        && devices
            .get(&this.addr())
            .is_some_and(|d| d.textures.get(&sampler) == Some(&texture))
    {
        return D3D_OK;
    }
    let held = if texture != 0 {
        let Some(t) = objects.textures.get_mut(&texture) else {
            panic!(
                "IDirect3DDevice9::SetTexture({sampler}, {texture:#x}): not a texture of this layer"
            );
        };
        Some(t)
    } else {
        None
    };
    let d = devices
        .get_mut(&this.addr())
        .expect("an IDirect3DDevice9 of this layer");
    let old = if let Some(t) = held {
        // The texture the sampler holds already: counting it once more and letting go of it
        // once changes nothing.
        if d.textures.get(&sampler) == Some(&texture) {
            return D3D_OK;
        }
        t.bound += 1;
        d.textures.insert(sampler, texture)
    } else {
        d.textures.remove(&sampler)
    };
    if let Some(old) = old {
        texture_unbind(e, Ptr::new(old));
    }
    D3D_OK
}

/// `GetTexture(sampler, out)`: the texture held for the sampler, counted, or null.
fn get_texture(e: &mut Engine, this: Ptr, sampler: u32, out: Ptr) -> u32 {
    if !is_sampler(sampler) || out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let texture = device(e, this).textures.get(&sampler).copied().unwrap_or(0);
    if texture != 0 {
        texture_add_ref(e, Ptr::new(texture));
    }
    e.mem.set_u32(out.addr(), texture);
    D3D_OK
}

/// `GetContainer(iid, out)`: a texture's level answers its texture (counted) for `IUnknown`,
/// `IDirect3DResource9`, `IDirect3DBaseTexture9` or `IDirect3DTexture9`, `E_NOINTERFACE` (out
/// null) for other interfaces; the container of other surfaces is not provided.
fn surface_get_container(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let container = surface(e, this).container;
    if container != 0
        && iid_is(
            e,
            iid,
            &[IID_IUNKNOWN, IID_RESOURCE9, IID_BASETEXTURE9, IID_TEXTURE9],
        )
    {
        texture_add_ref(e, Ptr::new(container));
        e.mem.set_u32(out.addr(), container);
        return D3D_OK;
    }
    if container != 0 {
        e.mem.set_u32(out.addr(), 0);
        return E_NOINTERFACE;
    }
    panic!("IDirect3DSurface9::GetContainer of a surface without a texture is not provided")
}

/// The block width (1, or 4 for the DXT formats) and the bytes of one block (one pixel for the
/// others) of a format; `None` for formats this layer doesn't size yet.
pub(crate) fn format_blocks(format: u32) -> Option<(u32, u32)> {
    const DXT1: u32 = u32::from_le_bytes(*b"DXT1");
    const DXT2: u32 = u32::from_le_bytes(*b"DXT2");
    const DXT3: u32 = u32::from_le_bytes(*b"DXT3");
    const DXT4: u32 = u32::from_le_bytes(*b"DXT4");
    const DXT5: u32 = u32::from_le_bytes(*b"DXT5");
    Some(match format {
        DXT1 => (4, 8),
        DXT2 | DXT3 | DXT4 | DXT5 => (4, 16),
        // R8G8B8.
        20 => (1, 3),
        // A8R8G8B8, X8R8G8B8, A2B10G10R10, A8B8G8R8, X8B8G8R8, G16R16, A2R10G10B10,
        // X8L8V8U8, Q8W8V8U8, V16U16, A2W10V10U10, G16R16F, R32F, D32, D24S8, D24X8, D24X4S4.
        21 | 22 | 31 | 32 | 33 | 34 | 35 | 62 | 63 | 64 | 67 | 112 | 114 | 71 | 75 | 77 | 79 => {
            (1, 4)
        }
        // R5G6B5, X1R5G5B5, A1R5G5B5, A4R4G4B4, A8R3G3B2, X4R4G4B4, A8P8, A8L8, V8U8, L6V5U5,
        // L16, R16F, D16, D15S1.
        23 | 24 | 25 | 26 | 29 | 30 | 40 | 51 | 60 | 61 | 81 | 111 | 80 | 73 => (1, 2),
        // R3G3B2, A8, P8, L8, A4L4.
        27 | 28 | 41 | 50 | 52 => (1, 1),
        // A16B16G16R16, A16B16G16R16F, G32R32F.
        36 | 113 | 115 => (1, 8),
        // A32B32G32R32F.
        116 => (1, 16),
        _ => return None,
    })
}

/// A level's pitch (bytes per row of blocks) and size, for a format [`format_blocks`] sizes.
fn level_layout(format: u32, width: u32, height: u32) -> (u32, u32) {
    let Some((block, bytes)) = format_blocks(format) else {
        panic!("IDirect3DDevice9: the memory layout of format {format:#x} is not provided");
    };
    let pitch = width.div_ceil(block) * bytes;
    (pitch, pitch * height.div_ceil(block))
}

/// A level of the texture `texture` described by `desc` (a `D3DSURFACE_DESC`): a surface of
/// `device` whose references are the texture's; a `lockable` one gets its pitch and pixels
/// (zero), kept outside the game's address space ([`Pixels`]).
fn new_level(e: &mut Engine, device: u32, texture: u32, desc: [u32; 8], lockable: bool) -> u32 {
    let surface = new_surface(e, device, false, desc);
    let pitch = if lockable {
        level_layout(desc[0], desc[6], desc[7]).0
    } else {
        0
    };
    let s = surface_mut(e, surface);
    s.container = texture;
    s.bits = 0;
    s.pitch = pitch;
    if lockable {
        s.pixels = Some(Pixels::Host(Vec::new()));
    }
    surface
}

/// The surface at `surface`.
fn surface_mut(e: &mut Engine, surface: u32) -> &mut Surface {
    device!(e)
        .device_objects
        .surfaces
        .get_mut(&surface)
        .expect("a surface of this layer")
}

/// A managed or system-memory texture's levels kept in host memory, still all zero, whose real
/// levels exist (`NV_D3D9=real` made them): from now on the real levels keep their pixels.
fn pixels_to_real_levels(e: &mut Engine, pool: u32, levels: &[u32]) {
    if pool != D3DPOOL_MANAGED && pool != D3DPOOL_SYSTEMMEM {
        return;
    }
    for &level in levels {
        if !super::d3d9real::has_surface(e, level) {
            continue;
        }
        let s = surface_mut(e, level);
        if matches!(&s.pixels, Some(Pixels::Host(v)) if v.is_empty()) && !s.locked {
            s.pixels = Some(Pixels::Real { written: false });
        }
    }
}

/// A texture of this layer.
#[derive(Debug, Clone)]
struct Texture {
    /// The program's references (what `AddRef` and `Release` answer).
    references: u32,
    /// The device's samplers holding it: apart from the program's count, as the retail
    /// runtime keeps them (`d3d9-capture device refs`, 2026-10-27).
    bound: u32,
    device: u32,
    pool: u32,
    /// 1, or 6 for a cube texture.
    faces: u32,
    /// The surfaces, face by face (each face's chain largest first).
    levels: Vec<u32>,
    lod: u32,
    priority: u32,
}

fn texture(e: &mut Engine, this: Ptr) -> &mut Texture {
    device!(e)
        .device_objects
        .textures
        .get_mut(&this.addr())
        .expect("an IDirect3DTexture9 of this layer")
}

/// `D3DPOOL_DEFAULT`, `D3DPOOL_MANAGED`; the usages `D3DUSAGE_DYNAMIC`, `D3DUSAGE_AUTOGENMIPMAP`;
/// `D3DRTYPE_TEXTURE`; the texture caps `D3DPTEXTURECAPS_POW2` (`D3DCAPS9::TextureCaps` +0x3C).
const D3DPOOL_DEFAULT: u32 = 0;
const D3DPOOL_MANAGED: u32 = 1;
const D3DUSAGE_DYNAMIC: u32 = 0x200;
const D3DUSAGE_AUTOGENMIPMAP: u32 = 0x400;
const D3DRTYPE_TEXTURE: u32 = 3;
const CAPS_TEXTURE_CAPS: u32 = 0x3c;
const D3DPTEXTURECAPS_POW2: u32 = 0x2;

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateTexture (vtable +0x5C)
/// `CreateTexture(width, height, levels, usage, format, pool, out, shared handle)`. A zero
/// size, a null out, a shared handle (Direct3D 9Ex only), more levels than the full chain, a
/// render-target or depth-stencil usage outside `D3DPOOL_DEFAULT`, `D3DUSAGE_DYNAMIC` in
/// `D3DPOOL_MANAGED`, or a format the table's `CheckDeviceFormat` (the device's adapter and
/// type, the display format, the usage, `D3DRTYPE_TEXTURE`) refuses answer
/// `D3DERR_INVALIDCALL`. Levels 0 is the full chain down to 1 by 1 (sides halved, rounding
/// down, at least 1). Each level is a surface of the texture (`GetSurfaceLevel`, counted with
/// the texture); levels the program can lock (any pool but `D3DPOOL_DEFAULT`, or dynamic) get
/// zeroed pixels, rows packed tightly (the pitch is the row's bytes: a value Direct3D leaves to
/// the runtime; the game copies by it), kept outside the game's address space between locks
/// ([`Pixels`]). Not provided (the run stops):
/// `D3DUSAGE_AUTOGENMIPMAP`, a side that is not a power of two on a device whose caps require
/// them, and formats [`format_blocks`] doesn't size.
#[allow(clippy::too_many_arguments)]
fn create_texture(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if width == 0 || height == 0 || out.is_null() || shared != 0 {
        return D3DERR_INVALIDCALL;
    }
    if usage & D3DUSAGE_AUTOGENMIPMAP != 0 {
        panic!("IDirect3DDevice9::CreateTexture: D3DUSAGE_AUTOGENMIPMAP is not provided");
    }
    let full = 32 - width.max(height).leading_zeros();
    if levels > full {
        return D3DERR_INVALIDCALL;
    }
    if usage & (D3DUSAGE_RENDERTARGET | D3DUSAGE_DEPTHSTENCIL) != 0 && pool != D3DPOOL_DEFAULT {
        return D3DERR_INVALIDCALL;
    }
    if usage & D3DUSAGE_DYNAMIC != 0 && pool == D3DPOOL_MANAGED {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(hr, D3D_OK, "GetAdapterDisplayMode for CreateTexture");
        e.mem.u32(mode.addr() + 0xc)
    });
    let check = e
        .vcall(
            direct3d,
            4 * 10,
            &[
                adapter,
                device_type,
                display_format,
                usage,
                D3DRTYPE_TEXTURE,
                format,
            ],
        )
        .u32();
    if check != D3D_OK {
        return D3DERR_INVALIDCALL;
    }
    if !(width.is_power_of_two() && height.is_power_of_two()) {
        let caps = e.with_stack(0x130, |e, caps| {
            assert_eq!(get_device_caps(e, this, caps), D3D_OK, "the device's caps");
            e.mem.u32(caps.addr() + CAPS_TEXTURE_CAPS)
        });
        if caps & D3DPTEXTURECAPS_POW2 != 0 {
            panic!(
                "IDirect3DDevice9::CreateTexture: a {width}x{height} texture on a device that \
                 wants powers of two is not provided"
            );
        }
    }
    let count = if levels == 0 { full } else { levels };
    let lockable = pool != D3DPOOL_DEFAULT || usage & D3DUSAGE_DYNAMIC != 0;
    let object = e.mem.alloc(8);
    let table = device!(e).device_objects.texture_vtable;
    e.mem.set_u32(object, table);
    let device_addr = this.addr();
    let surfaces: Vec<u32> = (0..count)
        .map(|level| {
            let (w, h) = ((width >> level).max(1), (height >> level).max(1));
            let desc = [format, D3DRTYPE_SURFACE, usage, pool, 0, 0, w, h];
            new_level(e, device_addr, object, desc, lockable)
        })
        .collect();
    device!(e).device_objects.textures.insert(
        object,
        Texture {
            references: 1,
            bound: 0,
            device: device_addr,
            pool,
            faces: 1,
            levels: surfaces,
            lod: 0,
            priority: 0,
        },
    );
    device_add_ref(e, this);
    note_reference(e, Ptr::new(object), "Create", 1);
    e.mem.set_u32(out.addr(), object);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateCubeTexture (vtable +0x64)
/// `CreateCubeTexture(edge, levels, usage, format, pool, out, shared handle)`: as
/// [`create_texture`] for six square faces (`D3DRTYPE_CUBETEXTURE` in the table's
/// `CheckDeviceFormat`), each face with its own chain of surfaces (counted with the cube
/// texture). Not provided (the run stops): `D3DUSAGE_AUTOGENMIPMAP`, an edge that is not a
/// power of two on a device whose caps want powers of two for cube maps, and formats
/// [`format_blocks`] doesn't size.
#[allow(clippy::too_many_arguments)]
fn create_cube_texture(
    e: &mut Engine,
    this: Ptr,
    edge: u32,
    levels: u32,
    usage: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if edge == 0 || out.is_null() || shared != 0 {
        return D3DERR_INVALIDCALL;
    }
    if usage & D3DUSAGE_AUTOGENMIPMAP != 0 {
        panic!("IDirect3DDevice9::CreateCubeTexture: D3DUSAGE_AUTOGENMIPMAP is not provided");
    }
    let full = 32 - edge.leading_zeros();
    if levels > full {
        return D3DERR_INVALIDCALL;
    }
    if usage & (D3DUSAGE_RENDERTARGET | D3DUSAGE_DEPTHSTENCIL) != 0 && pool != D3DPOOL_DEFAULT {
        return D3DERR_INVALIDCALL;
    }
    if usage & D3DUSAGE_DYNAMIC != 0 && pool == D3DPOOL_MANAGED {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(hr, D3D_OK, "GetAdapterDisplayMode for CreateCubeTexture");
        e.mem.u32(mode.addr() + 0xc)
    });
    let check = e
        .vcall(
            direct3d,
            4 * 10,
            &[
                adapter,
                device_type,
                display_format,
                usage,
                D3DRTYPE_CUBETEXTURE,
                format,
            ],
        )
        .u32();
    if check != D3D_OK {
        return D3DERR_INVALIDCALL;
    }
    if !edge.is_power_of_two() {
        let caps = e.with_stack(0x130, |e, caps| {
            assert_eq!(get_device_caps(e, this, caps), D3D_OK, "the device's caps");
            e.mem.u32(caps.addr() + CAPS_TEXTURE_CAPS)
        });
        if caps & D3DPTEXTURECAPS_CUBEMAP_POW2 != 0 {
            panic!("IDirect3DDevice9::CreateCubeTexture: an edge of {edge} on a device that wants powers of two is not provided");
        }
    }
    let count = if levels == 0 { full } else { levels };
    let lockable = pool != D3DPOOL_DEFAULT || usage & D3DUSAGE_DYNAMIC != 0;
    let object = e.mem.alloc(8);
    let table = device!(e).device_objects.cube_vtable;
    e.mem.set_u32(object, table);
    let device_addr = this.addr();
    let mut surfaces = Vec::new();
    for _face in 0..6 {
        for level in 0..count {
            let side = (edge >> level).max(1);
            let desc = [format, D3DRTYPE_SURFACE, usage, pool, 0, 0, side, side];
            surfaces.push(new_level(e, device_addr, object, desc, lockable));
        }
    }
    device!(e).device_objects.textures.insert(
        object,
        Texture {
            references: 1,
            bound: 0,
            device: device_addr,
            pool,
            faces: 6,
            levels: surfaces,
            lod: 0,
            priority: 0,
        },
    );
    device_add_ref(e, this);
    note_reference(e, Ptr::new(object), "CreateCube", 1);
    e.mem.set_u32(out.addr(), object);
    D3D_OK
}

/// Whether a surface of `format` may have `multisample` samples at `quality`: `D3DMULTISAMPLE_NONE`
/// (0) always; otherwise the device's `IDirect3D9::CheckDeviceMultiSampleType` (its adapter and
/// type, windowed as the device is) answers `D3D_OK` with more quality levels than `quality`.
fn multisample_supported(
    e: &mut Engine,
    this: Ptr,
    format: u32,
    multisample: u32,
    quality: u32,
) -> bool {
    if multisample == 0 {
        return true;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let windowed = u32::from_le_bytes(
        d.present[PP_WINDOWED as usize..PP_WINDOWED as usize + 4]
            .try_into()
            .unwrap(),
    );
    e.with_stack(4, |e, levels| {
        let hr = e
            .vcall(
                direct3d,
                4 * 11,
                &[
                    adapter,
                    device_type,
                    format,
                    windowed,
                    multisample,
                    levels.addr(),
                ],
            )
            .u32();
        hr == D3D_OK && quality < e.mem.u32(levels.addr())
    })
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateRenderTarget (vtable +0x70)
/// `CreateRenderTarget(width, height, format, multisample type, quality, lockable, out, shared
/// handle)`. A zero size, a null out, a shared handle (Direct3D 9Ex only), a format the table's
/// `CheckDeviceFormat` (the device's adapter and type, the display format,
/// `D3DUSAGE_RENDERTARGET`, `D3DRTYPE_SURFACE`) refuses, or a multisample type and quality its
/// `CheckDeviceMultiSampleType` refuses answer `D3DERR_INVALIDCALL`. The surface
/// (`D3DPOOL_DEFAULT`, usage `D3DUSAGE_RENDERTARGET`, reference count 1) holds its device until
/// released; a lockable one gets memory in the game's address space (rows packed). Not
/// provided (the run stops): a lockable multisampled target (Direct3D refuses it) and formats
/// [`format_blocks`] doesn't size.
#[allow(clippy::too_many_arguments)]
fn create_render_target(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    format: u32,
    multisample: u32,
    quality: u32,
    lockable: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if width == 0 || height == 0 || out.is_null() || shared != 0 {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(hr, D3D_OK, "GetAdapterDisplayMode for CreateRenderTarget");
        e.mem.u32(mode.addr() + 0xc)
    });
    let check = e
        .vcall(
            direct3d,
            4 * 10,
            &[
                adapter,
                device_type,
                display_format,
                D3DUSAGE_RENDERTARGET,
                D3DRTYPE_SURFACE,
                format,
            ],
        )
        .u32();
    if check != D3D_OK || !multisample_supported(e, this, format, multisample, quality) {
        return D3DERR_INVALIDCALL;
    }
    if lockable != 0 && multisample != 0 {
        panic!(
            "IDirect3DDevice9::CreateRenderTarget: a lockable multisampled target is not provided"
        );
    }
    let desc = [
        format,
        D3DRTYPE_SURFACE,
        D3DUSAGE_RENDERTARGET,
        D3DPOOL_DEFAULT,
        multisample,
        quality,
        width,
        height,
    ];
    let surface = new_surface(e, this.addr(), false, desc);
    if lockable != 0 {
        let (pitch, size) = level_layout(format, width, height);
        let bits = e.mem.alloc(size);
        let s = device!(e)
            .device_objects
            .surfaces
            .get_mut(&surface)
            .expect("the target");
        s.bits = bits;
        s.pitch = pitch;
    }
    device_add_ref(e, this);
    e.mem.set_u32(out.addr(), surface);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateDepthStencilSurface (vtable +0x74)
/// `CreateDepthStencilSurface(width, height, format, multisample type, quality, discard, out,
/// shared handle)`. A zero size, a null out, a shared handle (Direct3D 9Ex only) or a format
/// the table's `CheckDeviceFormat` (the device's adapter and type, the display format,
/// `D3DUSAGE_DEPTHSTENCIL`, `D3DRTYPE_SURFACE`) refuses answer `D3DERR_INVALIDCALL`. The
/// surface (`D3DPOOL_DEFAULT`, usage `D3DUSAGE_DEPTHSTENCIL`, reference count 1) holds its
/// device until released; it has no memory the program can lock (the depth formats the game
/// uses are not lockable), so `LockRect` answers `D3DERR_INVALIDCALL`. A multisample type and
/// quality the table's `CheckDeviceMultiSampleType` refuses answer `D3DERR_INVALIDCALL`.
#[allow(clippy::too_many_arguments)]
fn create_depth_stencil_surface(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    format: u32,
    multisample: u32,
    quality: u32,
    _discard: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if width == 0 || height == 0 || out.is_null() || shared != 0 {
        return D3DERR_INVALIDCALL;
    }
    if !multisample_supported(e, this, format, multisample, quality) {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(
            hr, D3D_OK,
            "GetAdapterDisplayMode for CreateDepthStencilSurface"
        );
        e.mem.u32(mode.addr() + 0xc)
    });
    let check = e
        .vcall(
            direct3d,
            4 * 10,
            &[
                adapter,
                device_type,
                display_format,
                D3DUSAGE_DEPTHSTENCIL,
                D3DRTYPE_SURFACE,
                format,
            ],
        )
        .u32();
    if check != D3D_OK {
        return D3DERR_INVALIDCALL;
    }
    let desc = [
        format,
        D3DRTYPE_SURFACE,
        D3DUSAGE_DEPTHSTENCIL,
        D3DPOOL_DEFAULT,
        multisample,
        quality,
        width,
        height,
    ];
    let surface = new_surface(e, this.addr(), false, desc);
    device_add_ref(e, this);
    e.mem.set_u32(out.addr(), surface);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::CreateOffscreenPlainSurface (vtable +0x90)
/// `CreateOffscreenPlainSurface(width, height, format, pool, out, shared handle)`, as the retail
/// runtime answered (`d3d9-capture device extra`, 2026-10-27): a zero side, a null out, a shared
/// handle, `D3DPOOL_MANAGED` or a format the table's `CheckDeviceFormat` (usage 0,
/// `D3DRTYPE_SURFACE`) refuses answer `D3DERR_INVALIDCALL`; in the other pools (default, system
/// memory, scratch) the surface has memory the program can lock (rows packed tightly), and holds
/// the device.
#[allow(clippy::too_many_arguments)]
fn create_offscreen_plain_surface(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    format: u32,
    pool: u32,
    out: Ptr,
    shared: u32,
) -> u32 {
    if width == 0 || height == 0 || out.is_null() || shared != 0 || pool == D3DPOOL_MANAGED {
        return D3DERR_INVALIDCALL;
    }
    let d = device(e, this);
    let (direct3d, [adapter, device_type, ..]) = (d.direct3d, d.creation);
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(
            hr, D3D_OK,
            "GetAdapterDisplayMode for CreateOffscreenPlainSurface"
        );
        e.mem.u32(mode.addr() + 0xc)
    });
    let check = e
        .vcall(
            direct3d,
            4 * 10,
            &[
                adapter,
                device_type,
                display_format,
                0,
                D3DRTYPE_SURFACE,
                format,
            ],
        )
        .u32();
    if check != D3D_OK {
        return D3DERR_INVALIDCALL;
    }
    let desc = [format, D3DRTYPE_SURFACE, 0, pool, 0, 0, width, height];
    let surface = new_surface(e, this.addr(), false, desc);
    let (pitch, size) = level_layout(format, width, height);
    let bits = e.mem.alloc(size);
    let s = device!(e)
        .device_objects
        .surfaces
        .get_mut(&surface)
        .expect("the surface");
    s.bits = bits;
    s.pitch = pitch;
    device_add_ref(e, this);
    super::d3d9real::offscreen_created(e, this.addr(), surface, width, height, format, pool);
    e.mem.set_u32(out.addr(), surface);
    D3D_OK
}

/// A rectangle (`RECT`) inside a `width` by `height` surface, or the whole surface for null.
fn rect_inside(e: &Engine, rect: Ptr, width: u32, height: u32) -> Option<[u32; 4]> {
    if rect.is_null() {
        return Some([0, 0, width, height]);
    }
    let r: [i32; 4] = std::array::from_fn(|i| e.mem.i32(rect.addr() + 4 * i as u32));
    let inside = r[0] >= 0
        && r[1] >= 0
        && r[0] <= r[2]
        && r[1] <= r[3]
        && r[2] as u32 <= width
        && r[3] as u32 <= height;
    inside.then(|| r.map(|v| v as u32))
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::ColorFill (vtable +0x8C)
/// `ColorFill(surface, rect, colour)`, as the retail runtime answered (2026-10-27): a surface
/// outside `D3DPOOL_DEFAULT` or a rectangle past its edges answers `D3DERR_INVALIDCALL`; in a
/// scene too it answers `D3D_OK`. The surface's memory, when it has some here, takes the colour
/// as the runtime wrote it: `X8R8G8B8` with the unused byte 0, `A8R8G8B8` the colour; other
/// formats with memory are not provided. A render target's pixels are the real device's
/// (`NV_D3D9=real`).
fn color_fill(e: &mut Engine, this: Ptr, surface: u32, rect: Ptr, colour: u32) -> u32 {
    let Some(s) = device!(e).device_objects.surfaces.get(&surface).cloned() else {
        return D3DERR_INVALIDCALL;
    };
    if s.desc[3] != D3DPOOL_DEFAULT {
        return D3DERR_INVALIDCALL;
    }
    let Some([left, top, right, bottom]) = rect_inside(e, rect, s.desc[6], s.desc[7]) else {
        return D3DERR_INVALIDCALL;
    };
    if s.bits != 0 || s.pixels.is_some() {
        let word = match s.desc[0] {
            22 => colour & 0x00ff_ffff,
            21 => colour,
            f => panic!("IDirect3DDevice9::ColorFill of a surface of format {f} is not provided"),
        };
        // A level kept outside the game's memory that is locked has its bytes in the lock's
        // staging block.
        let bits = if s.bits != 0 { s.bits } else { s.staging };
        if bits != 0 {
            for y in top..bottom {
                for x in left..right {
                    e.mem.set_u32(bits + y * s.pitch + 4 * x, word);
                }
            }
        } else {
            // A dynamic texture's level kept in host memory (the default pool is never the
            // real level's to keep).
            let size = level_size(&s) as usize;
            let level = surface_mut(e, surface);
            let Some(Pixels::Host(bytes)) = &mut level.pixels else {
                unreachable!("a default-pool level keeps its pixels in host memory")
            };
            bytes.resize(size, 0);
            for y in top..bottom {
                for x in left..right {
                    let at = (y * s.pitch + 4 * x) as usize;
                    bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
                }
            }
        }
    }
    super::d3d9real::color_fill(e, this.addr(), surface, rect.addr(), colour, D3D_OK);
    let _ = this;
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::GetRenderTargetData (vtable +0x80)
/// `GetRenderTargetData(render target, destination)`, as the retail runtime answered
/// (2026-10-27): the source must be a render target in `D3DPOOL_DEFAULT`, the destination a
/// `D3DPOOL_SYSTEMMEM` surface of the same size and format, else `D3DERR_INVALIDCALL`; in a
/// scene too it answers `D3D_OK`. The pixels are the real device's: with `NV_D3D9=real` they are
/// read back into the destination's memory; without it nothing is drawn and the copy is not
/// provided (the run stops).
fn get_render_target_data(e: &mut Engine, this: Ptr, source: u32, destination: u32) -> u32 {
    let surfaces = &device!(e).device_objects.surfaces;
    let (Some(from), Some(to)) = (
        surfaces.get(&source).cloned(),
        surfaces.get(&destination).cloned(),
    ) else {
        return D3DERR_INVALIDCALL;
    };
    let ok = from.desc[2] & D3DUSAGE_RENDERTARGET != 0
        && from.desc[3] == D3DPOOL_DEFAULT
        && to.desc[3] == D3DPOOL_SYSTEMMEM
        && (from.desc[0], from.desc[6], from.desc[7]) == (to.desc[0], to.desc[6], to.desc[7]);
    if !ok {
        return D3DERR_INVALIDCALL;
    }
    // Port-added (`NV_SAVE_PICTURE_LATER`, `engine_core::save_picture`): a save's picture's copy, its
    // rows taken by the save after its body, when they are packed (the picture converts them as one
    // run of pixels) and the destination is the game's own memory.
    if engine_core::save_picture::allowed()
        && to.pixels.is_none()
        && to.bits != 0
        && to.pitch == to.desc[6].wrapping_mul(4)
        && super::d3d9real::get_render_target_data_later(
            e,
            this.addr(),
            source,
            destination,
            to.pitch,
        )
    {
        engine_core::save_picture::install(super::d3d9real::take_rows_later);
        engine_core::save_picture::deferred(to.pitch);
        return D3D_OK;
    }
    if super::d3d9real::get_render_target_data(
        e,
        this.addr(),
        source,
        destination,
        to.bits,
        to.pitch,
    ) {
        // A texture level kept outside the game's memory takes the real level's bytes.
        match &to.pixels {
            Some(Pixels::Real { .. }) => {
                surface_mut(e, destination).pixels = Some(Pixels::Real { written: true });
            }
            Some(Pixels::Host(_)) => {
                let size = level_size(&to);
                let block = e.mem.alloc(size);
                let read = super::d3d9real::read_surface(e, destination, block, size);
                assert!(read, "GetRenderTargetData: the real level read back");
                let bytes = e.mem.bytes(block, size);
                e.mem.free(block);
                surface_mut(e, destination).pixels = Some(Pixels::Host(bytes));
            }
            None => {}
        }
        return D3D_OK;
    }
    let _ = this;
    panic!(
        "IDirect3DDevice9::GetRenderTargetData without NV_D3D9=real (nothing is drawn, so no \
         pixels to read back) is not provided"
    )
}

/// Whether the device has a resource of its own in `D3DPOOL_DEFAULT` alive (a texture, a
/// surface it did not make itself, a buffer). Under the device lock: its one caller is `Reset`,
/// a device function.
fn default_pool_alive(e: &Engine, device: u32) -> bool {
    let o = &device_ref!(e).device_objects;
    o.textures
        .values()
        .any(|t| t.device == device && t.pool == D3DPOOL_DEFAULT)
        || o.surfaces.values().any(|s| {
            s.device == device && !s.implicit && s.container == 0 && s.desc[3] == D3DPOOL_DEFAULT
        })
        || super::d3d9resource::default_pool_alive(e, device)
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::Reset (vtable +0x40)
/// `Reset(present parameters)`, as the retail runtime answered on a windowed device
/// (`d3d9-capture device reset`, 2026-10-27):
/// - with a resource of the device's own in `D3DPOOL_DEFAULT` alive, or more than three back
///   buffers (the count left as given), it answers `D3DERR_INVALIDCALL` and the device needs a
///   successful `Reset`: `TestCooperativeLevel` answers `D3DERR_DEVICENOTRESET`, `BeginScene`,
///   `EndScene` and `Present` are refused, also after the resource is released;
/// - else, in a scene too (which it ends), it answers `D3D_OK` with a count of 0 made 1 and
///   `D3DFMT_UNKNOWN` the display format (written back); the old back buffers and automatic
///   depth surface go (a reference the program still holds no longer names a live surface) and
///   new ones of the parameters are made, render target 0 the first back buffer, the depth
///   surface the automatic one; every state the program set returns to its default (render,
///   texture stage and sampler states, transforms, clip planes, material and lights, textures,
///   streams, indices, declaration, FVF, shaders, constants), the viewport and scissor the whole
///   back buffer.
///
/// Not provided (the run stops): a full-screen device, a size taken from the window (0),
/// multisampling.
fn reset(e: &mut Engine, this: Ptr, present: Ptr) -> u32 {
    // The drawing thread's cut is joined before a reset (piece 8 waits for the job first): the
    // drawing side's copy holds the surfaces a reset frees. One still open is joined here.
    if device!(e).device_objects.draw.device.is_some() && !super::d3d9draw::drawing_thread() {
        static NOTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !NOTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            eprintln!(
                "NV_DRAW_THREAD: IDirect3DDevice9::Reset while a drawing cut is open: joined first"
            );
        }
        super::d3d9draw::draw_finish(e);
    }
    if present.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let p = present.addr();
    let field = |e: &Engine, offset: u32| e.mem.u32(p + offset);
    if field(e, PP_WINDOWED) == 0 {
        panic!("IDirect3DDevice9::Reset to a full-screen device is not provided");
    }
    if default_pool_alive(e, this.addr()) || field(e, PP_COUNT) > BACK_BUFFERS_MAX {
        device(e, this).lost = true;
        return D3DERR_INVALIDCALL;
    }
    if field(e, PP_WIDTH) == 0 || field(e, PP_HEIGHT) == 0 {
        panic!(
            "IDirect3DDevice9::Reset with a back buffer size taken from the window is not provided"
        );
    }
    if field(e, PP_MULTISAMPLE) != 0 {
        panic!("IDirect3DDevice9::Reset with multisampling is not provided");
    }
    let (direct3d, adapter) = {
        let d = device(e, this);
        (d.direct3d, d.creation[0])
    };
    let display_format = e.with_stack(0x10, |e, mode| {
        let hr = e.vcall(direct3d, 4 * 8, &[adapter, mode.addr()]).u32();
        assert_eq!(hr, D3D_OK, "GetAdapterDisplayMode for Reset");
        e.mem.u32(mode.addr() + 0xc)
    });
    if field(e, PP_COUNT) == 0 {
        e.mem.set_u32(p + PP_COUNT, 1);
    }
    if field(e, PP_FORMAT) == D3DFMT_UNKNOWN {
        e.mem.set_u32(p + PP_FORMAT, display_format);
    }
    // A native section's context: nothing it sent is known on the render side any more.
    native::reset(e);
    // The device's bindings and states go back to their defaults.
    let old = {
        let d = device(e, this);
        let held: Vec<u32> = d
            .render_targets
            .iter()
            .chain([&d.depth_stencil])
            .copied()
            .filter(|&s| s != 0)
            .collect();
        let textures: Vec<u32> = d.textures.values().copied().collect();
        d.render_targets = [0; RENDER_TARGETS];
        d.depth_stencil = 0;
        d.textures.clear();
        d.render_states.clear();
        d.stage_states.clear();
        d.sampler_states.clear();
        d.transforms.clear();
        d.clip_planes.clear();
        d.material = None;
        d.lights.clear();
        d.enabled_lights.clear();
        d.in_scene = false;
        (held, textures)
    };
    for surface in old.0 {
        surface_release(e, Ptr::new(surface));
    }
    for texture in old.1 {
        texture_unbind(e, Ptr::new(texture));
    }
    super::d3d9resource::release_bindings(e, this.addr());
    let implicit: Vec<u32> = device!(e)
        .device_objects
        .surfaces
        .iter()
        .filter(|(_, s)| s.device == this.addr() && s.implicit)
        .map(|(a, _)| *a)
        .collect();
    for surface in implicit {
        device!(e).device_objects.surfaces.remove(&surface);
        super::d3d9real::forget(e, surface);
        e.mem.free(surface);
    }
    // The new swap chain.
    let format = field(e, PP_FORMAT);
    let (width, height, quality) = (
        field(e, PP_WIDTH),
        field(e, PP_HEIGHT),
        field(e, PP_QUALITY),
    );
    let back_buffers: Vec<u32> = (0..field(e, PP_COUNT))
        .map(|_| {
            let desc = [
                format,
                D3DRTYPE_SURFACE,
                D3DUSAGE_RENDERTARGET,
                0,
                0,
                quality,
                width,
                height,
            ];
            new_surface(e, this.addr(), true, desc)
        })
        .collect();
    let depth_stencil = if field(e, PP_AUTO_DEPTH) != 0 {
        let desc = [
            field(e, PP_DEPTH_FORMAT),
            D3DRTYPE_SURFACE,
            D3DUSAGE_DEPTHSTENCIL,
            0,
            0,
            quality,
            width,
            height,
        ];
        new_surface(e, this.addr(), true, desc)
    } else {
        0
    };
    surface_add_ref(e, Ptr::new(back_buffers[0]));
    if depth_stencil != 0 {
        surface_add_ref(e, Ptr::new(depth_stencil));
    }
    let bytes = e.mem.bytes(p, PRESENT_SIZE);
    {
        let d = device(e, this);
        d.present = bytes.clone();
        d.back_buffers = back_buffers.clone();
        d.render_targets[0] = back_buffers[0];
        d.depth_stencil = depth_stencil;
        d.viewport = [0, 0, width, height, 0f32.to_bits(), 1f32.to_bits()];
        d.scissor = [0, 0, width, height];
        d.lost = false;
    }
    super::d3d9real::device_reset(e, this.addr(), &bytes, &back_buffers, depth_stencil);
    D3D_OK
}

/// `QueryInterface(iid, out)`: `IUnknown`, `IDirect3DResource9`, `IDirect3DBaseTexture9` and
/// `IDirect3DTexture9` answer the texture (counted); others `E_NOINTERFACE` with a null out.
fn texture_query_interface(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if iid_is(
        e,
        iid,
        &[IID_IUNKNOWN, IID_RESOURCE9, IID_BASETEXTURE9, IID_TEXTURE9],
    ) {
        texture_add_ref(e, this);
        e.mem.set_u32(out.addr(), this.addr());
        return D3D_OK;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

fn texture_add_ref(e: &mut Engine, this: Ptr) -> u32 {
    let t = texture(e, this);
    t.references += 1;
    let left = t.references;
    note_reference(e, this, "AddRef", left);
    left
}

/// `NV_D3D9_REFS=FILE` (a diagnostic, not Direct3D behaviour): every count change of a texture is
/// appended to `FILE` with the count after it and the exe functions it came from (innermost
/// first), to find a reference given back once too often. Off by default.
fn note_reference(e: &Engine, this: Ptr, what: &str, left: u32) {
    static FILE: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let Some(file) = FILE.get_or_init(|| {
        let path = std::env::var_os("NV_D3D9_REFS")?;
        std::fs::File::create(path).ok().map(std::sync::Mutex::new)
    }) else {
        return;
    };
    let calls: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(14)
        .map(|a| format!("{a:08x}"))
        .collect();
    if let Ok(mut f) = file.lock() {
        use std::io::Write;
        let _ = writeln!(f, "{:08x}	{what}	{left}	{}", this.addr(), calls.join(" < "));
    }
}

/// `Release()`: the last reference frees the texture, its levels and their memory, and
/// releases the device's reference the texture held.
fn texture_release(e: &mut Engine, this: Ptr) -> u32 {
    let t = texture(e, this);
    t.references -= 1;
    let (left, bound) = (t.references, t.bound);
    note_reference(e, this, "Release", left);
    if left == 0 && bound == 0 {
        texture_destroy(e, this);
    }
    left
}

/// A sampler lets go of `this`; the texture goes once neither the program nor a sampler holds it.
fn texture_unbind(e: &mut Engine, this: Ptr) {
    let t = texture(e, this);
    t.bound -= 1;
    if t.bound == 0 && t.references == 0 {
        texture_destroy(e, this);
    }
}

fn texture_destroy(e: &mut Engine, this: Ptr) {
    // On the drawing side of an open cut the texture waits for the join (`super::d3d9draw`).
    let objects = &mut device!(e).device_objects;
    if super::d3d9draw::drawing_side(&objects.draw) {
        objects.draw.ending.push(this.addr());
        return;
    }
    note_reference(e, this, "destroyed", 0);
    {
        let t = device!(e)
            .device_objects
            .textures
            .remove(&this.addr())
            .expect("the texture");
        for level in t.levels {
            let s = device!(e)
                .device_objects
                .surfaces
                .remove(&level)
                .expect("the level");
            e.mem.free(s.bits);
            // A level destroyed while locked: its staging block goes with it.
            e.mem.free(s.staging);
            super::d3d9real::forget(e, level);
            e.mem.free(level);
        }
        super::d3d9real::forget(e, this.addr());
        e.mem.free(this.addr());
        device_release(e, Ptr::new(t.device));
    }
}

/// `GetDevice(out)`: the texture's device, counted.
fn texture_get_device(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    let owner = texture(e, this).device;
    device_add_ref(e, Ptr::new(owner));
    e.mem.set_u32(out.addr(), owner);
    D3D_OK
}

/// `SetPriority(priority)`: kept for a managed texture (others keep 0); answers the old one.
fn texture_set_priority(e: &mut Engine, this: Ptr, priority: u32) -> u32 {
    let t = texture(e, this);
    if t.pool != D3DPOOL_MANAGED {
        return 0;
    }
    std::mem::replace(&mut t.priority, priority)
}

/// `GetPriority()`.
fn texture_get_priority(e: &mut Engine, this: Ptr) -> u32 {
    texture(e, this).priority
}

/// `PreLoad()`: a hint about managed resources; nothing to do here.
fn texture_pre_load(_e: &mut Engine, _this: Ptr) {}

/// `GetType()`: `D3DRTYPE_TEXTURE`.
fn texture_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    D3DRTYPE_TEXTURE
}

/// `SetLOD(level)`: for a managed texture the most detailed level kept (at most the last);
/// answers the old one. Other pools keep 0 and answer 0.
fn texture_set_lod(e: &mut Engine, this: Ptr, lod: u32) -> u32 {
    let t = texture(e, this);
    if t.pool != D3DPOOL_MANAGED {
        return 0;
    }
    let last = t.levels.len() as u32 / t.faces - 1;
    std::mem::replace(&mut t.lod, lod.min(last))
}

/// `SetLOD`, then (`NV_D3D9=real`) the same on the real texture, whose sampling starts at that
/// level too (a managed texture; the model's answer stands).
fn fwd_texture_set_lod(e: &mut Engine, this: Ptr, lod: u32) -> u32 {
    let previous = texture_set_lod(e, this, lod);
    if texture(e, this).pool == D3DPOOL_MANAGED {
        super::d3d9real::texture_set_lod(e, this.addr(), lod, previous);
    }
    previous
}

/// `GetLOD()`.
fn texture_get_lod(e: &mut Engine, this: Ptr) -> u32 {
    texture(e, this).lod
}

/// `GetLevelCount()`.
fn texture_get_level_count(e: &mut Engine, this: Ptr) -> u32 {
    let t = texture(e, this);
    t.levels.len() as u32 / t.faces
}

/// A level's surface (face 0's for a cube texture: its levels all have the same description).
fn texture_level(e: &mut Engine, this: Ptr, level: u32) -> Option<u32> {
    let t = texture(e, this);
    if level >= t.levels.len() as u32 / t.faces {
        return None;
    }
    t.levels.get(level as usize).copied()
}

/// A cube texture's surface for (face, level).
fn cube_level(e: &mut Engine, this: Ptr, face: u32, level: u32) -> Option<u32> {
    let t = texture(e, this);
    let count = t.levels.len() as u32 / t.faces;
    if face >= t.faces || level >= count {
        return None;
    }
    t.levels.get((face * count + level) as usize).copied()
}

/// `IID_IDirect3DCubeTexture9` (d3d9.h).
const IID_CUBETEXTURE9: [u8; 16] = guid(
    0xfff3_2f81,
    0xd953,
    0x473a,
    [0x92, 0x23, 0x93, 0xd6, 0x52, 0xab, 0xa9, 0x3f],
);
/// `D3DRTYPE_CUBETEXTURE`; the cube-map caps `D3DPTEXTURECAPS_CUBEMAP_POW2`.
const D3DRTYPE_CUBETEXTURE: u32 = 5;
const D3DPTEXTURECAPS_CUBEMAP_POW2: u32 = 0x2_0000;

/// `QueryInterface(iid, out)`: `IUnknown`, `IDirect3DResource9`, `IDirect3DBaseTexture9` and
/// `IDirect3DCubeTexture9` answer the cube texture (counted); others `E_NOINTERFACE`.
fn cube_query_interface(e: &mut Engine, this: Ptr, iid: Ptr, out: Ptr) -> u32 {
    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if iid_is(
        e,
        iid,
        &[
            IID_IUNKNOWN,
            IID_RESOURCE9,
            IID_BASETEXTURE9,
            IID_CUBETEXTURE9,
        ],
    ) {
        texture_add_ref(e, this);
        e.mem.set_u32(out.addr(), this.addr());
        return D3D_OK;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

/// `GetType()`: `D3DRTYPE_CUBETEXTURE`.
fn cube_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    D3DRTYPE_CUBETEXTURE
}

/// `GetCubeMapSurface(face, level, out)`: that surface, counted (with the texture).
fn cube_get_surface(e: &mut Engine, this: Ptr, face: u32, level: u32, out: Ptr) -> u32 {
    match cube_level(e, this, face, level) {
        Some(surface) if !out.is_null() => {
            texture_add_ref(e, this);
            e.mem.set_u32(out.addr(), surface);
            D3D_OK
        }
        _ => D3DERR_INVALIDCALL,
    }
}

/// `LockRect(face, level, locked out, rectangle, flags)`: [`surface_lock_rect`] on it.
fn cube_lock_rect(
    e: &mut Engine,
    this: Ptr,
    face: u32,
    level: u32,
    locked: Ptr,
    rect: Ptr,
    flags: u32,
) -> u32 {
    match cube_level(e, this, face, level) {
        Some(surface) => surface_lock_rect(e, Ptr::new(surface), locked, rect, flags),
        None => D3DERR_INVALIDCALL,
    }
}

/// `UnlockRect(face, level)`: [`surface_unlock_rect`] on it.
fn cube_unlock_rect(e: &mut Engine, this: Ptr, face: u32, level: u32) -> u32 {
    match cube_level(e, this, face, level) {
        Some(surface) => surface_unlock_rect(e, Ptr::new(surface)),
        None => D3DERR_INVALIDCALL,
    }
}

/// `GetLevelDesc(level, out)`: that level's `D3DSURFACE_DESC`; a level past the count or a
/// null out answers `D3DERR_INVALIDCALL`.
fn texture_get_level_desc(e: &mut Engine, this: Ptr, level: u32, out: Ptr) -> u32 {
    match texture_level(e, this, level) {
        Some(surface) if !out.is_null() => surface_get_desc(e, Ptr::new(surface), out),
        _ => D3DERR_INVALIDCALL,
    }
}

/// `GetSurfaceLevel(level, out)`: that level's surface, counted (with the texture).
fn texture_get_surface_level(e: &mut Engine, this: Ptr, level: u32, out: Ptr) -> u32 {
    match texture_level(e, this, level) {
        Some(surface) if !out.is_null() => {
            texture_add_ref(e, this);
            e.mem.set_u32(out.addr(), surface);
            D3D_OK
        }
        _ => D3DERR_INVALIDCALL,
    }
}

/// `LockRect(level, locked out, rectangle, flags)`: [`surface_lock_rect`] on that level.
fn texture_lock_rect(
    e: &mut Engine,
    this: Ptr,
    level: u32,
    locked: Ptr,
    rect: Ptr,
    flags: u32,
) -> u32 {
    match texture_level(e, this, level) {
        Some(surface) => surface_lock_rect(e, Ptr::new(surface), locked, rect, flags),
        None => D3DERR_INVALIDCALL,
    }
}

/// `UnlockRect(level)`: [`surface_unlock_rect`] on that level.
fn texture_unlock_rect(e: &mut Engine, this: Ptr, level: u32) -> u32 {
    match texture_level(e, this, level) {
        Some(surface) => surface_unlock_rect(e, Ptr::new(surface)),
        None => D3DERR_INVALIDCALL,
    }
}

/// `LockRect(locked out, rectangle, flags)`: a surface with memory, not locked, answers its
/// `D3DLOCKED_RECT` (pitch, then the address of the rectangle's first block: the whole surface
/// for a null rectangle); one already locked, one without memory (`D3DPOOL_DEFAULT` and not
/// dynamic, the back buffers) or a null out answers `D3DERR_INVALIDCALL`. The flags
/// (`D3DLOCK_READONLY`, `D3DLOCK_DISCARD`, `D3DLOCK_NO_DIRTY_UPDATE`, ...) change nothing here:
/// the level's bytes are handed out as they are and every byte is kept at the unlock. A texture
/// level kept outside the game's memory ([`Pixels`]) is handed out in a staging block.
fn surface_lock_rect(e: &mut Engine, this: Ptr, locked: Ptr, rect: Ptr, _flags: u32) -> u32 {
    let s = surface(e, this);
    if locked.is_null() || (s.bits == 0 && s.pixels.is_none()) || s.locked {
        return D3DERR_INVALIDCALL;
    }
    let (bits, pitch, format) = (s.bits, s.pitch, s.desc[0]);
    s.locked = true;
    let bits = if bits != 0 { bits } else { stage(e, this) };
    let at = if rect.is_null() {
        bits
    } else {
        let (block, bytes) = format_blocks(format).expect("a sized format");
        let left = e.mem.u32(rect.addr());
        let top = e.mem.u32(rect.addr() + 4);
        bits + (top / block) * pitch + (left / block) * bytes
    };
    e.mem.set_u32(locked.addr(), pitch);
    e.mem.set_u32(locked.addr() + 4, at);
    D3D_OK
}

/// `UnlockRect()`: a locked surface is unlocked; one not locked answers `D3DERR_INVALIDCALL`.
/// (`NV_D3D9=real`) the level's bytes go to the real surface; a texture level kept outside the
/// game's memory takes its staging block's bytes back and the block is freed.
fn surface_unlock_rect(e: &mut Engine, this: Ptr) -> u32 {
    let s = surface(e, this);
    if !s.locked {
        return D3DERR_INVALIDCALL;
    }
    s.locked = false;
    let staging = std::mem::take(&mut s.staging);
    let bits = if staging != 0 { staging } else { s.bits };
    let uploaded = {
        let (pitch, desc) = (s.pitch, s.desc);
        let (_, size) = level_layout(desc[0], desc[6], desc[7]);
        super::d3d9real::surface_unlocked(e, this.addr(), bits, pitch, pitch, size / pitch.max(1))
    };
    if staging != 0 {
        unstage(e, this, staging, uploaded);
    }
    let _ = (bits, uploaded);
    D3D_OK
}

/// The bytes of a level kept outside the game's memory (rows packed, `size` of them).
fn level_size(s: &Surface) -> u32 {
    level_layout(s.desc[0], s.desc[6], s.desc[7]).1
}

/// A lock of a level kept outside the game's memory: a staging block of the game's memory
/// (zeroed) takes the level's bytes; its address, kept until the unlock.
fn stage(e: &mut Engine, this: Ptr) -> u32 {
    let size = level_size(surface(e, this));
    let block = e.mem.alloc(size);
    let s = device!(e)
        .device_objects
        .surfaces
        .get_mut(&this.addr())
        .expect("the level");
    s.staging = block;
    let from_real = match &s.pixels {
        Some(Pixels::Host(bytes)) => {
            if !bytes.is_empty() {
                e.mem.write(block, bytes);
            }
            false
        }
        Some(Pixels::Real { written }) => *written,
        // Zero until written: the block is zeroed.
        None => false,
    };
    if from_real && !super::d3d9real::read_surface(e, this.addr(), block, size) {
        panic!(
            "IDirect3DSurface9::LockRect: the real level {:#x} could not be read back (not \
             provided)",
            this.addr()
        );
    }
    let _ = from_real;
    block
}

/// The staging blocks' bytes that may wait for the next `Present` after their unlock (16 MB, the
/// largest level the game makes: 2048 by 2048 A8R8G8B8); past it the oldest are freed first,
/// the newest block always waits. A load that unlocks many levels in one frame so holds at most
/// this much more of the game's memory than with each block freed at its unlock.
const KEPT_STAGING_MAX: u64 = 16 << 20;

/// The unlock of a level kept outside the game's memory: the staging block's bytes are kept
/// (in host memory, or by the real level when `uploaded` put them there), and the block waits
/// for the next `Present` (or for [`KEPT_STAGING_MAX`]) to be freed, so code reading through the
/// lock's address just after the unlock still reads the level's bytes
/// (`NV_D3D9_TEXTURES=check`: the store read back and compared with the block, and the block
/// compared again when it is freed).
fn unstage(e: &mut Engine, this: Ptr, staging: u32, uploaded: bool) {
    let size = level_size(surface(e, this));
    let check = texture_store(e) == Store::Check;
    let s = device!(e)
        .device_objects
        .surfaces
        .get_mut(&this.addr())
        .expect("the level");
    match &mut s.pixels {
        Some(Pixels::Real { written }) if uploaded => *written = true,
        // A real level that did not take the bytes: they stay in host memory from now on.
        Some(p @ Pixels::Real { .. }) => *p = Pixels::Host(e.mem.bytes(staging, size)),
        Some(Pixels::Host(bytes)) => {
            bytes.resize(size as usize, 0);
            e.mem.read(staging, bytes);
        }
        None => unreachable!("a staged level"),
    }
    let held = if check {
        check_round_trip(e, this, staging, size)
    } else {
        Vec::new()
    };
    wait_for_present(e, (staging, this.addr(), size, held, false));
}

/// A staging block just unlocked (block, level or buffer, size, with `check` the bytes it held,
/// whether a buffer's) waits for the next `Present` to be freed; past [`KEPT_STAGING_MAX`]
/// bytes waiting the oldest are freed now (the newest always waits).
pub(super) fn wait_for_present(e: &mut Engine, unlocked: (u32, u32, u32, Vec<u8>, bool)) {
    let objects = &mut device!(e).device_objects;
    objects.unlocked_staging_bytes += u64::from(unlocked.2);
    objects.unlocked_staging.push_back(unlocked);
    loop {
        let objects = &mut device!(e).device_objects;
        if objects.unlocked_staging_bytes <= KEPT_STAGING_MAX || objects.unlocked_staging.len() < 2
        {
            break;
        }
        let oldest = objects
            .unlocked_staging
            .pop_front()
            .expect("more than one block");
        objects.unlocked_staging_bytes -= u64::from(oldest.2);
        free_unlocked_staging(e, oldest);
    }
}

/// `NV_D3D9_TEXTURES=check`, at an unlock: the level read back from where it keeps its bytes and
/// compared with the staging block; the block's bytes, to compare again when it is freed.
fn check_round_trip(e: &mut Engine, this: Ptr, staging: u32, size: u32) -> Vec<u8> {
    let held = e.mem.bytes(staging, size);
    let kept = stored_bytes(e, this, size);
    let objects = &mut device!(e).device_objects;
    let same = kept == held;
    objects.round_trips[usize::from(!same)] += 1;
    objects.round_trip_bytes += u64::from(size);
    let [same_count, differ] = objects.round_trips;
    if !same {
        eprintln!(
            "NV_D3D9_TEXTURES=check: the texture level {:#x} kept other bytes than its lock \
             handed back ({size} bytes)",
            this.addr()
        );
    }
    if (same_count + differ) % 2000 == 0 {
        eprintln!(
            "NV_D3D9_TEXTURES=check: {} unlocks ({} MB) read back from where the levels keep \
             them: {differ} differ; {} levels written after an unlock",
            same_count + differ,
            objects.round_trip_bytes >> 20,
            objects.written_after_unlock.len()
        );
    }
    held
}

/// `NV_D3D9_TEXTURES=check`: the bytes a level kept outside the game's memory holds, read back
/// from where it keeps them (`size` bytes).
fn stored_bytes(e: &mut Engine, this: Ptr, size: u32) -> Vec<u8> {
    match &surface(e, this).pixels {
        Some(Pixels::Host(bytes)) => bytes.clone(),
        Some(Pixels::Real { .. }) => {
            let block = e.mem.alloc(size);
            let read = super::d3d9real::read_surface(e, this.addr(), block, size);
            let bytes = e.mem.bytes(block, size);
            e.mem.free(block);
            if read {
                bytes
            } else {
                Vec::new()
            }
        }
        None => Vec::new(),
    }
}

/// At each `Present`: the staging blocks unlocked since the last one are freed
/// ([`free_unlocked_staging`]).
fn free_all_unlocked_staging(e: &mut Engine) {
    let objects = &mut device!(e).device_objects;
    let kept = std::mem::take(&mut objects.unlocked_staging);
    objects.unlocked_staging_bytes = 0;
    for block in kept {
        free_unlocked_staging(e, block);
    }
}

/// At the join: `object` (a texture a release or unbinding on the drawing side would have ended)
/// ends now if nothing holds it.
pub(super) fn end_if_unheld(e: &mut Engine, object: u32) {
    if let Some(t) = device!(e).device_objects.textures.get(&object) {
        if t.references == 0 && t.bound == 0 {
            texture_destroy(e, Ptr::new(object));
        }
    }
}

/// Whether `device` is a device of this layer.
pub(super) fn has_device(e: &mut Engine, device: u32) -> bool {
    device!(e).device_objects.devices.contains_key(&device)
}

/// The join of a cut during which main presented: the frame's unlocked staging blocks freed, as
/// that `Present` would have.
pub(super) fn free_frame_staging(e: &mut Engine) {
    free_all_unlocked_staging(e);
}

/// The cut (`super::d3d9draw::draw_cut`): main's state of `device` copied for the drawing side,
/// what it binds held once more by the copy: its textures (their samplers' count, which the
/// program never sees) and its render targets and depth surface (a reference each, as
/// `SetRenderTarget` takes one: while the cut is open, `AddRef` and `Release` of those surfaces
/// answer one more).
pub(super) fn copy_for_drawing(e: &mut Engine, device: u32) {
    let copy = device!(e).device_objects.devices[&device].clone();
    for &t in copy.textures.values() {
        texture(e, Ptr::new(t)).bound += 1;
    }
    for &s in copy.render_targets.iter().chain([&copy.depth_stencil]) {
        if s != 0 {
            surface_add_ref(e, Ptr::new(s));
        }
    }
    device!(e).device_objects.draw_devices.insert(device, copy);
}

/// `main`'s value for each key `take` refuses, `draw`'s for the others.
fn merge_map<V: Copy>(
    main: &mut engine_core::AddrMap<u32, V>,
    draw: &engine_core::AddrMap<u32, V>,
    take: impl Fn(u32) -> bool,
) {
    let keys: std::collections::BTreeSet<u32> = main.keys().chain(draw.keys()).copied().collect();
    for k in keys {
        if take(k) {
            match draw.get(&k) {
                Some(v) => {
                    main.insert(k, *v);
                }
                None => {
                    main.remove(&k);
                }
            }
        }
    }
}

/// The join (`super::d3d9draw::draw_join`): main's state of `device` becomes the serial order's,
/// main's value for each piece in `set` (set by main after the cut), the drawing side's copy's for
/// every other; the copy's holds are let go of, and main's for what the copy's values replace.
pub(super) fn merge_drawing(
    e: &mut Engine,
    device: u32,
    set: &std::collections::HashSet<super::d3d9draw::Key>,
) {
    use super::d3d9draw::Key;
    let Some(draw) = device!(e).device_objects.draw_devices.remove(&device) else {
        return;
    };
    let take = |k: Key| !set.contains(&k);
    let mut unbind = Vec::new();
    let mut targets = Vec::new();
    {
        let main = device!(e)
            .device_objects
            .devices
            .get_mut(&device)
            .expect("the device of the cut");
        for i in 0..RENDER_STATES {
            if take(Key::Render(i as u32)) {
                main.render_states.0[i] = draw.render_states.0[i];
            }
        }
        for i in 0..STAGE_STATES {
            if take(Key::Stage(i as u32)) {
                main.stage_states.0[i] = draw.stage_states.0[i];
            }
        }
        for i in 0..SAMPLER_STATES {
            if take(Key::Sampler(i as u32)) {
                main.sampler_states.0[i] = draw.sampler_states.0[i];
            }
        }
        merge_map(&mut main.transforms, &draw.transforms, |s| {
            take(Key::Transform(s))
        });
        merge_map(&mut main.clip_planes, &draw.clip_planes, |i| {
            take(Key::ClipPlane(i))
        });
        merge_map(&mut main.lights, &draw.lights, |i| take(Key::Light(i)));
        let lights: std::collections::BTreeSet<u32> = main
            .enabled_lights
            .union(&draw.enabled_lights)
            .copied()
            .collect();
        for i in lights {
            if take(Key::LightEnable(i)) {
                if draw.enabled_lights.contains(&i) {
                    main.enabled_lights.insert(i);
                } else {
                    main.enabled_lights.remove(&i);
                }
            }
        }
        // An index main enabled or disabled after the cut that neither side had a light for: the
        // default its LightEnable made.
        for k in set {
            if let Key::LightEnable(i) = *k {
                main.lights.entry(i).or_insert_with(default_light);
            }
        }
        if take(Key::Viewport) {
            main.viewport = draw.viewport;
        }
        if take(Key::Scissor) {
            main.scissor = draw.scissor;
        }
        if take(Key::InScene) {
            main.in_scene = draw.in_scene;
        }
        if take(Key::Material) {
            main.material = draw.material;
        }
        if take(Key::SoftwareVertexProcessing) {
            main.software_vertex_processing = draw.software_vertex_processing;
        }
        if take(Key::GammaRamp) {
            main.gamma_ramp.clone_from(&draw.gamma_ramp);
        }
        // The targets: each held by main and by the copy; the one not kept lets go.
        for i in 0..RENDER_TARGETS {
            if take(Key::RenderTarget(i as u32)) {
                targets.push(main.render_targets[i]);
                main.render_targets[i] = draw.render_targets[i];
            } else {
                targets.push(draw.render_targets[i]);
            }
        }
        if take(Key::DepthStencil) {
            targets.push(main.depth_stencil);
            main.depth_stencil = draw.depth_stencil;
        } else {
            targets.push(draw.depth_stencil);
        }
        let samplers: std::collections::BTreeSet<u32> = main
            .textures
            .keys()
            .chain(draw.textures.keys())
            .copied()
            .collect();
        for s in samplers {
            let (old, copy) = (
                main.textures.get(&s).copied(),
                draw.textures.get(&s).copied(),
            );
            if take(Key::Texture(s)) {
                match copy {
                    Some(t) => main.textures.insert(s, t),
                    None => main.textures.remove(&s),
                };
                unbind.extend(old);
            } else {
                unbind.extend(copy);
            }
        }
    }
    for surface in targets {
        if surface != 0 {
            surface_release(e, Ptr::new(surface));
        }
    }
    for t in unbind {
        texture_unbind(e, Ptr::new(t));
    }
}

/// Frees a staging block waiting since its unlock; with `check` it is first compared with what
/// it held at the unlock (a difference is printed once per level or buffer).
fn free_unlocked_staging(
    e: &mut Engine,
    (block, level, size, held, buffer): (u32, u32, u32, Vec<u8>, bool),
) {
    if !held.is_empty()
        && e.mem.bytes(block, size) != held
        && device!(e).device_objects.written_after_unlock.insert(level)
    {
        if buffer {
            eprintln!(
                "NV_D3D9_BUFFERS=check: the buffer {level:#x} was written through its lock's \
                 address after its last Unlock (staging block {block:#x}, {size} bytes)"
            );
        } else {
            eprintln!(
                "NV_D3D9_TEXTURES=check: the texture level {level:#x} was written through its \
                 lock's address after UnlockRect (staging block {block:#x}, {size} bytes)"
            );
        }
    }
    e.mem.free(block);
}

/// `check`: whether a level or buffer was written through a lock's address after its unlock
/// (tests).
#[cfg(test)]
pub(crate) fn written_after_unlock(e: &mut Engine, object: u32) -> bool {
    device!(e)
        .device_objects
        .written_after_unlock
        .contains(&object)
}

/// The present parameters a device took (tests, with no real threads: `device_ref!` checks).
#[cfg(test)]
pub(crate) fn device_present_parameters(e: &Engine, device: u32) -> Option<Vec<u8>> {
    device_ref!(e)
        .device_objects
        .devices
        .get(&device)
        .map(|d| d.present.clone())
}

// The fixed-function and copy calls below answer as the retail runtime did on this machine
// (2026-10-27, `scripts/d3d9-capture device fixed`, windowed HAL devices with hardware and with
// mixed vertex processing; cases that faulted the runtime were run one per process). Nothing is
// drawn yet: the states are kept, the copies only answered.

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetMaterial (vtable +0xC4)
/// `SetMaterial(material)`: keeps the 17 words of the `D3DMATERIAL9` and answers `D3D_OK` (the
/// runtime checks nothing in it). A null material faulted the runtime: not provided.
fn set_material(e: &mut Engine, this: Ptr, material: Ptr) -> u32 {
    if material.is_null() {
        panic!("IDirect3DDevice9::SetMaterial(NULL) is not provided (the runtime faulted)");
    }
    let words: [u32; 17] = std::array::from_fn(|i| e.mem.u32(material.addr() + 4 * i as u32));
    mark(e, super::d3d9draw::Key::Material);
    device(e, this).material = Some(words);
    D3D_OK
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetLight (vtable +0xCC)
/// `SetLight(index, light)`: keeps the 26 words of the `D3DLIGHT9` for the index and answers
/// `D3D_OK` whatever they hold: the runtime took types 0 and 4, zero attenuation, negative or
/// zero ranges, a zero direction, theta above phi, phi above pi and NaN colours alike. A null
/// light faulted the runtime: not provided.
fn set_light(e: &mut Engine, this: Ptr, index: u32, light: Ptr) -> u32 {
    if light.is_null() {
        panic!("IDirect3DDevice9::SetLight({index}, NULL) is not provided (the runtime faulted)");
    }
    let words: [u32; 26] = std::array::from_fn(|i| e.mem.u32(light.addr() + 4 * i as u32));
    mark(e, super::d3d9draw::Key::Light(index));
    device(e, this).lights.insert(index, words);
    D3D_OK
}

/// The light `LightEnable` makes for an index never set (read back with `GetLight`): a
/// directional light (type 3) with diffuse (1, 1, 1, 0) and direction (0, 0, 1), everything
/// else 0.
fn default_light() -> [u32; 26] {
    let mut l = [0u32; 26];
    l[0] = 3;
    l[1] = 1f32.to_bits();
    l[2] = 1f32.to_bits();
    l[3] = 1f32.to_bits();
    l[18] = 1f32.to_bits();
    l
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::LightEnable (vtable +0xD4)
/// `LightEnable(index, enable)`: enables (any nonzero value) or disables the light and answers
/// `D3D_OK`; an index never set first gets [`default_light`]. The runtime set no limit (ten more
/// lights than any caps count were taken).
fn light_enable(e: &mut Engine, this: Ptr, index: u32, enable: u32) -> u32 {
    // Not the light itself: the default it may make here comes after a light the drawing side set
    // for the index in the serial order, and the join makes the default where neither side has
    // one (`merge_drawing`).
    mark(e, super::d3d9draw::Key::LightEnable(index));
    let d = device(e, this);
    d.lights.entry(index).or_insert_with(default_light);
    if enable != 0 {
        d.enabled_lights.insert(index);
    } else {
        d.enabled_lights.remove(&index);
    }
    D3D_OK
}

/// `D3DCREATE_MIXED_VERTEXPROCESSING`.
const D3DCREATE_MIXED_VERTEXPROCESSING: u32 = 0x80;

// Platform: replaces D3D9.DLL IDirect3DDevice9::SetSoftwareVertexProcessing (vtable +0x134)
/// `SetSoftwareVertexProcessing(software)`: on a device with mixed vertex processing any value
/// is taken (nonzero switches to software) and `D3D_OK` answered; on one with hardware vertex
/// processing FALSE answers `D3D_OK` and anything else `D3DERR_INVALIDCALL` (measured with 1
/// and 2).
fn set_software_vertex_processing(e: &mut Engine, this: Ptr, software: u32) -> u32 {
    let d = device(e, this);
    if d.creation[3] & D3DCREATE_MIXED_VERTEXPROCESSING != 0 {
        d.software_vertex_processing = software != 0;
        mark(e, super::d3d9draw::Key::SoftwareVertexProcessing);
        return D3D_OK;
    }
    if software == 0 {
        D3D_OK
    } else {
        D3DERR_INVALIDCALL
    }
}

/// `D3DPOOL_SYSTEMMEM`.
const D3DPOOL_SYSTEMMEM: u32 = 2;

// Platform: replaces D3D9.DLL IDirect3DDevice9::UpdateTexture (vtable +0x7C)
/// `UpdateTexture(source, destination)` for textures of this layer: a system-memory source and a
/// default-pool destination answer `D3D_OK` (the runtime took mismatched sizes, formats and
/// level counts there, in a scene and outside one); any other pair of pools answers
/// `D3DERR_INVALIDCALL`. Nothing is drawn, so no level is copied (a default-pool texture is not
/// read back here). A null source faulted the runtime: not provided; so is a destination that
/// is not a texture of this layer.
fn update_texture(e: &mut Engine, _this: Ptr, source: u32, destination: u32) -> u32 {
    let pools = |e: &Engine, t: u32| {
        device_ref!(e)
            .device_objects
            .textures
            .get(&t)
            .map(|t| t.pool)
    };
    let (Some(from), Some(to)) = (pools(e, source), pools(e, destination)) else {
        panic!("IDirect3DDevice9::UpdateTexture({source:#x}, {destination:#x}) on objects that are not textures of this layer is not provided");
    };
    if from == D3DPOOL_SYSTEMMEM && to == D3DPOOL_DEFAULT {
        D3D_OK
    } else {
        D3DERR_INVALIDCALL
    }
}

// Platform: replaces D3D9.DLL IDirect3DDevice9::StretchRect (vtable +0x88)
/// `StretchRect(source, source rect, destination, destination rect, filter)` for surfaces of
/// this layer: the destination must be a render target (a render-target surface or a level of a
/// render-target texture) and the source a default-pool surface (a render target, a level of a
/// render-target or default-pool texture) other than the destination; then `D3D_OK` (stretching,
/// rectangles, a format conversion and each filter were taken, in a scene and outside one),
/// else `D3DERR_INVALIDCALL` (a system-memory source, a destination that is no render target,
/// the same surface, a null destination). Nothing is drawn, so nothing is copied. A source that
/// is not a surface of this layer is not provided.
fn stretch_rect(
    e: &mut Engine,
    _this: Ptr,
    source: u32,
    _source_rect: u32,
    destination: u32,
    _destination_rect: u32,
    _filter: u32,
) -> u32 {
    let desc = |e: &Engine, s: u32| {
        device_ref!(e)
            .device_objects
            .surfaces
            .get(&s)
            .map(|s| (s.desc, s.container))
    };
    let Some((from, from_texture)) = desc(e, source) else {
        panic!("IDirect3DDevice9::StretchRect from {source:#x}, which is not a surface of this layer, is not provided");
    };
    let Some((to, _)) = desc(e, destination) else {
        return D3DERR_INVALIDCALL;
    };
    // A depth-stencil surface on either side was not measured.
    if (from[2] | to[2]) & D3DUSAGE_DEPTHSTENCIL != 0 {
        panic!("IDirect3DDevice9::StretchRect with a depth-stencil surface is not provided");
    }
    let source_kind_measured =
        from[2] & D3DUSAGE_RENDERTARGET != 0 || from_texture != 0 || from[3] == D3DPOOL_SYSTEMMEM;
    if !source_kind_measured {
        panic!("IDirect3DDevice9::StretchRect from a kind of surface not measured is not provided");
    }
    // `D3DSURFACE_DESC`: Usage +2, Pool +3.
    let ok = source != destination
        && to[2] & D3DUSAGE_RENDERTARGET != 0
        && to[3] == D3DPOOL_DEFAULT
        && from[3] == D3DPOOL_DEFAULT;
    if ok {
        D3D_OK
    } else {
        D3DERR_INVALIDCALL
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::d3d9;

    /// TEST DATA, not a capture: a small adapter table in `scripts/d3d9-capture`'s format (a
    /// 640x480 X8R8G8B8 desktop, HAL caps with four simultaneous render targets, a windowed
    /// X8R8G8B8 back buffer accepted).
    fn test_table() -> String {
        let hex = |b: &[u8]| -> String { b.iter().map(|x| format!("{x:02x}")).collect() };
        let mut mode = vec![0u8; 16];
        mode[..4].copy_from_slice(&640u32.to_le_bytes());
        mode[4..8].copy_from_slice(&480u32.to_le_bytes());
        mode[8..12].copy_from_slice(&60u32.to_le_bytes());
        mode[12..].copy_from_slice(&0x16u32.to_le_bytes());
        let mut caps = vec![0u8; 304];
        caps[..4].copy_from_slice(&1u32.to_le_bytes());
        caps[CAPS_SIMULTANEOUS_RTS..CAPS_SIMULTANEOUS_RTS + 4].copy_from_slice(&4u32.to_le_bytes());
        [
            format!("GetAdapterDisplayMode\t0\t0\t{}", hex(&mode)),
            format!("GetDeviceCaps\t0 1\t0\t{}", hex(&caps)),
            "Domain\td0\t0,1".to_string(),
            "CheckDeviceType\t0 1 16 16\t0\t\td0".to_string(),
        ]
        .join("\n")
    }

    /// An engine with the table and an `IDirect3D9`, and windowed present parameters (640x480,
    /// format and count left for the defaults, device window 0x11c).
    fn d3d() -> (Engine, u32, u32) {
        let mut e = Engine::new();
        d3d9::load_adapter_table(&mut e, &test_table());
        let create = d3d9::proc_address(&mut e, b"Direct3DCreate9").unwrap();
        let d3d = e.call(create, &[d3d9::D3D_SDK_VERSION]).u32();
        let present = e.mem.alloc(PRESENT_SIZE);
        e.mem.set_u32(present + PP_WIDTH, 640);
        e.mem.set_u32(present + PP_HEIGHT, 480);
        e.mem.set_u32(present + PP_WINDOW, 0x11c);
        e.mem.set_u32(present + PP_WINDOWED, 1);
        (e, d3d, present)
    }

    const CREATE_DEVICE: u32 = 0x40;

    #[test]
    fn create_device_fills_the_defaults_and_makes_the_back_buffer_render_target_0() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        let hr = e
            .vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out])
            .u32();
        assert_eq!(hr, D3D_OK);
        let device = e.mem.u32(out);
        assert_eq!(e.mem.u32(device), device!(e).device_objects.device_vtable);
        assert_eq!(e.mem.u32(present + PP_COUNT), 1);
        assert_eq!(e.mem.u32(present + PP_FORMAT), 0x16);
        // The device holds a reference to the IDirect3D9.
        assert_eq!(e.vcall(d3d, 4, &[]).u32(), 3);
        e.vcall(d3d, 8, &[]);
        let slot = e.mem.alloc(4);
        assert_eq!(e.vcall(device, 4 * 38, &[0, slot]).u32(), D3D_OK);
        let target = e.mem.u32(slot);
        assert_eq!(e.vcall(device, 4 * 18, &[0, 0, 0, slot]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(slot), target);
        assert_eq!(
            e.vcall(device, 4 * 18, &[0, 1, 0, slot]).u32(),
            D3DERR_INVALIDCALL
        );
        let desc = e.mem.alloc(0x20);
        assert_eq!(e.vcall(target, 4 * 12, &[desc]).u32(), D3D_OK);
        let words: Vec<u32> = (0..8).map(|i| e.mem.u32(desc + 4 * i)).collect();
        assert_eq!(words, [0x16, 1, 1, 0, 0, 0, 640, 480]);
        assert_eq!(e.vcall(target, 4 * 10, &[]).u32(), D3DRTYPE_SURFACE);
        // Two references taken, two released; the back buffer stays with the device.
        assert_eq!(e.vcall(target, 8, &[]).u32(), 2);
        assert_eq!(e.vcall(target, 8, &[]).u32(), 1);
        assert!(device!(e).device_objects.surfaces.contains_key(&target));
        assert_eq!(e.vcall(device, 4 * 40, &[slot]).u32(), D3DERR_NOTFOUND);
        assert_eq!(e.mem.u32(slot), 0);
        assert_eq!(e.vcall(device, 4 * 38, &[1, slot]).u32(), D3DERR_NOTFOUND);
        assert_eq!(
            e.vcall(device, 4 * 38, &[4, slot]).u32(),
            D3DERR_INVALIDCALL
        );
        let viewport = e.mem.alloc(0x18);
        assert_eq!(e.vcall(device, 4 * 48, &[viewport]).u32(), D3D_OK);
        assert_eq!(
            (e.mem.u32(viewport + 8), e.mem.u32(viewport + 0xc)),
            (640, 480)
        );
        assert_eq!(e.mem.u32(viewport + 0x14), 1f32.to_bits());
        e.mem.set_u32(viewport + 8, 641);
        assert_eq!(
            e.vcall(device, 4 * 47, &[viewport]).u32(),
            D3DERR_INVALIDCALL
        );
        let params = e.mem.alloc(0x10);
        assert_eq!(e.vcall(device, 4 * 9, &[params]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(params + 0xc), 0x40);
        let caps = e.mem.alloc(304);
        assert_eq!(e.vcall(device, 4 * 7, &[caps]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(caps), 1);
        assert_eq!(e.vcall(device, 4 * 2, &[]).u32(), 0);
        assert!(device!(e).device_objects.devices.is_empty());
        assert!(device!(e).device_objects.surfaces.is_empty());
        assert_eq!(e.vcall(d3d, 4, &[]).u32(), 2);
    }

    #[test]
    fn create_device_refuses_what_direct3d_refuses() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        let create = |e: &mut Engine, behavior: u32| {
            e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, behavior, present, out])
                .u32()
        };
        assert_eq!(create(&mut e, 0), D3DERR_INVALIDCALL);
        assert_eq!(create(&mut e, 0x40 | 0x80), D3DERR_INVALIDCALL);
        e.mem.set_u32(present + PP_COUNT, 4);
        assert_eq!(create(&mut e, 0x40), D3DERR_INVALIDCALL);
        assert_eq!(e.mem.u32(present + PP_COUNT), 3);
        e.mem.set_u32(present + PP_REFRESH, 60);
        assert_eq!(create(&mut e, 0x40), D3DERR_INVALIDCALL);
        e.mem.set_u32(present + PP_REFRESH, 0);
        assert_eq!(create(&mut e, 0x40), D3D_OK);
        let device = e.mem.u32(out);
        let slot = e.mem.alloc(4);
        for i in 0..3 {
            assert_eq!(e.vcall(device, 4 * 18, &[0, i, 0, slot]).u32(), D3D_OK);
        }
        let hr = e
            .vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, 0, out])
            .u32();
        assert_eq!(hr, D3DERR_INVALIDCALL);
    }

    #[test]
    fn render_target_and_depth_slots_hold_their_surfaces() {
        let (mut e, d3d, present) = d3d();
        e.mem.set_u32(present + PP_AUTO_DEPTH, 1);
        e.mem.set_u32(present + PP_DEPTH_FORMAT, 0x4b);
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let slot = e.mem.alloc(4);
        assert_eq!(e.vcall(device, 4 * 40, &[slot]).u32(), D3D_OK);
        let depth = e.mem.u32(slot);
        assert_eq!(e.vcall(device, 4 * 38, &[0, slot]).u32(), D3D_OK);
        let target = e.mem.u32(slot);
        // The depth surface is no render target, the back buffer no depth surface.
        assert_eq!(
            e.vcall(device, 4 * 37, &[0, depth]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 39, &[target]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 37, &[0, 0]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 37, &[1, target]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 37, &[1, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 39, &[0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 40, &[slot]).u32(), D3DERR_NOTFOUND);
        assert_eq!(e.vcall(device, 4 * 39, &[depth]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 40, &[slot]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(slot), depth);
        let got = e.mem.alloc(4);
        assert_eq!(e.vcall(depth, 4 * 3, &[got]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(got), device);
        assert_eq!(e.vcall(device, 4 * 2, &[]).u32(), 1);
    }

    #[test]
    fn cube_textures_have_six_faces_of_lockable_levels() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        // TEST DATA: the table accepts A8R8G8B8 (0x15) cube textures with usage 0.
        let table =
            test_table() + "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 0 5\t0\t16=8876086a\td1";
        d3d9::load_adapter_table(&mut e, &table);
        assert_eq!(
            e.vcall(device, 4 * 25, &[4, 0, 0, 0x16, 1, out, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 25, &[4, 0, 0, 0x15, 1, out, 0]).u32(),
            D3D_OK
        );
        let cube = e.mem.u32(out);
        assert_eq!(e.vcall(cube, 4 * 10, &[]).u32(), D3DRTYPE_CUBETEXTURE);
        assert_eq!(e.vcall(cube, 4 * 13, &[]).u32(), 3, "4, 2, 1");
        let desc = e.mem.alloc(0x20);
        assert_eq!(e.vcall(cube, 4 * 17, &[1, desc]).u32(), D3D_OK);
        assert_eq!((e.mem.u32(desc + 0x18), e.mem.u32(desc + 0x1c)), (2, 2));
        assert_eq!(e.vcall(cube, 4 * 17, &[3, desc]).u32(), D3DERR_INVALIDCALL);
        let slot = e.mem.alloc(4);
        assert_eq!(e.vcall(cube, 4 * 18, &[5, 2, slot]).u32(), D3D_OK);
        let last = e.mem.u32(slot);
        assert_eq!(e.vcall(cube, 4 * 18, &[0, 2, slot]).u32(), D3D_OK);
        assert_ne!(e.mem.u32(slot), last, "each face its own surface");
        assert_eq!(
            e.vcall(cube, 4 * 18, &[6, 0, slot]).u32(),
            D3DERR_INVALIDCALL
        );
        let locked = e.mem.alloc(8);
        assert_eq!(e.vcall(cube, 4 * 19, &[5, 0, locked, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(locked), 16, "4 pixels of 4 bytes");
        assert_eq!(e.vcall(cube, 4 * 20, &[5, 0]).u32(), D3D_OK);
        // Two surfaces taken, the texture's own reference: three releases free it.
        e.vcall(cube, 8, &[]);
        e.vcall(cube, 8, &[]);
        assert_eq!(e.vcall(cube, 8, &[]).u32(), 0);
        assert!(!device!(e).device_objects.surfaces.contains_key(&last));
    }

    #[test]
    fn render_targets_check_their_format_and_multisampling() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        // TEST DATA: A8R8G8B8 render targets accepted; 4 samples with 2 quality levels.
        let table = test_table()
            + "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 1 1\t8876086a\t15=0\td1"
            + "\nDomain\td2\t0,1,2,3,4\nCheckDeviceMultiSampleType\t0 1 15 1\t8876086a/0\t0=0/1,4=0/2\td2";
        d3d9::load_adapter_table(&mut e, &table);
        let create = |e: &mut Engine, format: u32, ms: u32, q: u32, lockable: u32| {
            e.vcall(device, 4 * 28, &[640, 480, format, ms, q, lockable, out, 0])
                .u32()
        };
        assert_eq!(create(&mut e, 0x16, 0, 0, 0), D3DERR_INVALIDCALL);
        assert_eq!(create(&mut e, 0x15, 2, 0, 0), D3DERR_INVALIDCALL);
        assert_eq!(create(&mut e, 0x15, 4, 2, 0), D3DERR_INVALIDCALL);
        assert_eq!(create(&mut e, 0x15, 4, 1, 0), D3D_OK);
        let target = e.mem.u32(out);
        let desc = e.mem.alloc(0x20);
        assert_eq!(e.vcall(target, 4 * 12, &[desc]).u32(), D3D_OK);
        let words: Vec<u32> = (0..8).map(|i| e.mem.u32(desc + 4 * i)).collect();
        assert_eq!(words, [0x15, 1, 1, 0, 4, 1, 640, 480]);
        assert_eq!(create(&mut e, 0x15, 0, 0, 1), D3D_OK);
        let lockable = e.mem.u32(out);
        let locked = e.mem.alloc(8);
        assert_eq!(e.vcall(lockable, 4 * 13, &[locked, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(locked), 640 * 4);
        assert_eq!(e.vcall(lockable, 4 * 14, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(lockable, 8, &[]).u32(), 0);
        assert_eq!(e.vcall(target, 8, &[]).u32(), 0);
    }

    #[test]
    fn depth_stencil_surfaces_are_made_unlockable_and_hold_their_device() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        // TEST DATA: the table accepts D24S8 (0x4b) as a depth-stencil surface, refuses D16 (0x50).
        let table =
            test_table() + "\nDomain\td1\t4b,50\nCheckDeviceFormat\t0 1 16 2 1\t0\t50=8876086a\td1";
        d3d9::load_adapter_table(&mut e, &table);
        let refs = |e: &mut Engine| {
            e.vcall(device, 4, &[]);
            e.vcall(device, 8, &[]).u32()
        };
        let before = refs(&mut e);
        let create = |e: &mut Engine, format: u32| {
            e.vcall(device, 4 * 29, &[1920, 1080, format, 0, 0, 0, out, 0])
                .u32()
        };
        assert_eq!(create(&mut e, 0x50), D3DERR_INVALIDCALL);
        assert_eq!(
            e.vcall(device, 4 * 29, &[0, 1080, 0x4b, 0, 0, 0, out, 0])
                .u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(create(&mut e, 0x4b), D3D_OK);
        let surface = e.mem.u32(out);
        assert_eq!(refs(&mut e), before + 1);
        let desc = e.mem.alloc(0x20);
        assert_eq!(e.vcall(surface, 4 * 12, &[desc]).u32(), D3D_OK);
        let words: Vec<u32> = (0..8).map(|i| e.mem.u32(desc + 4 * i)).collect();
        assert_eq!(words, [0x4b, 1, 2, 0, 0, 0, 1920, 1080]);
        let locked = e.mem.alloc(8);
        assert_eq!(
            e.vcall(surface, 4 * 13, &[locked, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(surface, 8, &[]).u32(), 0);
        assert!(!device!(e).device_objects.surfaces.contains_key(&surface));
        assert_eq!(refs(&mut e), before);
    }

    #[test]
    fn textures_have_lockable_levels_that_count_with_the_texture() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        // TEST DATA: the table accepts R5G6B5 (0x17) and DXT1 textures with usage 0.
        let dxt1 = u32::from_le_bytes(*b"DXT1");
        let table = test_table()
            + "\nDomain\td1\t16,17,31545844\nCheckDeviceFormat\t0 1 16 0 3\t0\t16=8876086a\td1";
        d3d9::load_adapter_table(&mut e, &table);
        let hr = e
            .vcall(device, 4 * 23, &[4, 2, 0, 0, 0x17, 1, out, 0])
            .u32();
        assert_eq!(hr, D3D_OK);
        let texture = e.mem.u32(out);
        assert_eq!(e.vcall(texture, 4 * 13, &[]).u32(), 3, "4x2, 2x1, 1x1");
        assert_eq!(e.vcall(texture, 4 * 10, &[]).u32(), D3DRTYPE_TEXTURE);
        let desc = e.mem.alloc(0x20);
        assert_eq!(e.vcall(texture, 4 * 17, &[1, desc]).u32(), D3D_OK);
        assert_eq!((e.mem.u32(desc + 0x18), e.mem.u32(desc + 0x1c)), (2, 1));
        assert_eq!(e.mem.u32(desc + 0xc), 1, "managed");
        assert_eq!(
            e.vcall(texture, 4 * 17, &[3, desc]).u32(),
            D3DERR_INVALIDCALL
        );
        let slot = e.mem.alloc(4);
        assert_eq!(e.vcall(texture, 4 * 18, &[0, slot]).u32(), D3D_OK);
        let level = e.mem.u32(slot);
        // The level's reference is the texture's.
        assert_eq!(e.vcall(texture, 4, &[]).u32(), 3);
        assert_eq!(e.vcall(level, 8, &[]).u32(), 2);
        let locked = e.mem.alloc(8);
        assert_eq!(e.vcall(level, 4 * 13, &[locked, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(locked), 8, "4 pixels of 2 bytes");
        let bits = e.mem.u32(locked + 4);
        e.mem.set_u32(bits + 12, 0x1234_5678);
        assert_eq!(
            e.vcall(level, 4 * 13, &[locked, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(level, 4 * 14, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(level, 4 * 14, &[]).u32(), D3DERR_INVALIDCALL);
        let rect = e.mem.alloc(16);
        e.mem.set_u32(rect, 2);
        e.mem.set_u32(rect + 4, 1);
        assert_eq!(
            e.vcall(texture, 4 * 19, &[0, locked, rect, 0]).u32(),
            D3D_OK
        );
        // The rectangle starts 12 bytes in (row 1 of 8 bytes, pixel 2 of 2 bytes): the word
        // written there through the first lock (the lock's address itself is the runtime's).
        let at = e.mem.u32(locked + 4);
        assert_eq!(e.mem.u32(at), 0x1234_5678);
        assert_eq!(e.vcall(texture, 4 * 20, &[0]).u32(), D3D_OK);
        assert_eq!(e.vcall(level, 4 * 11, &[0, slot]).u32(), E_NOINTERFACE);
        // DXT1: blocks of 4 by 4 pixels, 8 bytes.
        let hr = e
            .vcall(device, 4 * 23, &[8, 8, 1, 0, dxt1, 1, out, 0])
            .u32();
        assert_eq!(hr, D3D_OK);
        let compressed = e.mem.u32(out);
        assert_eq!(
            e.vcall(compressed, 4 * 19, &[0, locked, 0, 0]).u32(),
            D3D_OK
        );
        assert_eq!(e.mem.u32(locked), 16);
        // Refusals: an unsupported format, too many levels, dynamic managed, a shared handle.
        let refused = |e: &mut Engine, words: [u32; 8]| e.vcall(device, 4 * 23, &words).u32();
        assert_eq!(
            refused(&mut e, [4, 4, 0, 0, 0x16, 1, out, 0]),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            refused(&mut e, [4, 4, 4, 0, 0x17, 1, out, 0]),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            refused(&mut e, [4, 4, 1, 0x200, 0x17, 1, out, 0]),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            refused(&mut e, [4, 4, 1, 0, 0x17, 1, out, 4]),
            D3DERR_INVALIDCALL
        );
        // The textures hold the device; releasing them lets it go.
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 1);
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 0);
        assert_eq!(e.vcall(compressed, 8, &[]).u32(), 0);
        assert!(device!(e).device_objects.textures.is_empty());
        assert_eq!(e.vcall(device, 8, &[]).u32(), 0);
    }

    /// The Display menu's brightness (004dcef0) sets the gamma ramp through slot 21 (+0x54);
    /// without it the game's main loop stopped on the open slot (the maintainer's freeze).
    #[test]
    fn the_gamma_ramp_is_kept() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let ramp = e.mem.alloc(0x600);
        for i in 0..0x300 {
            e.mem.set_u16(ramp + 2 * i, (i * 85) as u16);
        }
        assert_eq!(e.vcall(device, 4 * 21, &[0, 1, ramp]).u32(), D3D_OK);
        let kept = super::device(&mut e, Ptr::new(device))
            .gamma_ramp
            .clone()
            .unwrap();
        assert_eq!(kept.len(), 0x300);
        assert_eq!(kept[0x201], (0x201u32 * 85) as u16);
    }

    #[test]
    fn states_are_kept_and_textures_held_by_their_samplers() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let value = e.mem.alloc(4);
        assert_eq!(e.vcall(device, 4 * 57, &[7, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 58, &[7, value]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(value), 1);
        assert_eq!(e.vcall(device, 4 * 67, &[1, 1, 4]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 66, &[1, 1, value]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(value), 4);
        assert_eq!(
            e.vcall(device, 4 * 67, &[8, 1, 4]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 69, &[257, 5, 2]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 68, &[257, 5, value]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(value), 2);
        assert_eq!(
            e.vcall(device, 4 * 69, &[16, 5, 2]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 107, &[0]).u32(), D3D_OK);
        // TEST DATA: the table accepts R5G6B5 (0x17) textures with usage 0.
        let table = test_table() + "\nDomain\td1\t17\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        e.vcall(device, 4 * 23, &[4, 4, 1, 0, 0x17, 1, out, 0]);
        let texture = e.mem.u32(out);
        assert_eq!(e.vcall(device, 4 * 65, &[0, texture]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 64, &[0, value]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(value), texture);
        // The program's reference and GetTexture's: the sampler's binding is not counted (the
        // retail runtime, `d3d9-capture device refs`, 2026-10-27); released to 0 while bound,
        // the texture lives on until the sampler lets go.
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 1);
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 0);
        assert!(!device!(e).device_objects.textures.is_empty());
        assert_eq!(e.vcall(device, 4 * 65, &[0, 0]).u32(), D3D_OK);
        assert!(device!(e).device_objects.textures.is_empty());
        assert_eq!(e.vcall(device, 4 * 64, &[0, value]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(value), 0);
    }

    #[test]
    fn buffers_shaders_and_declarations_are_made_bound_and_released() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        // A vertex buffer of 64 bytes, locked twice, its description.
        assert_eq!(
            e.vcall(device, 4 * 26, &[64, 0, 0x142, 1, out, 0]).u32(),
            D3D_OK
        );
        let vb = e.mem.u32(out);
        let data = e.mem.alloc(4);
        assert_eq!(e.vcall(vb, 4 * 11, &[16, 0, data, 0]).u32(), D3D_OK);
        let bits = e.mem.u32(data) - 16;
        assert_eq!(e.vcall(vb, 4 * 11, &[0, 0, data, 0]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(data), bits);
        assert_eq!(
            e.vcall(vb, 4 * 11, &[60, 8, data, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(vb, 4 * 12, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(vb, 4 * 12, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(vb, 4 * 12, &[]).u32(), D3DERR_INVALIDCALL);
        let desc = e.mem.alloc(24);
        assert_eq!(e.vcall(vb, 4 * 13, &[desc]).u32(), D3D_OK);
        let words: Vec<u32> = (0..6).map(|i| e.mem.u32(desc + 4 * i)).collect();
        assert_eq!(words, [100, 6, 0, 1, 64, 0x142]);
        assert_eq!(
            e.vcall(device, 4 * 26, &[64, 0x200, 0, 1, out, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        // An index buffer; a wrong format is refused.
        assert_eq!(
            e.vcall(device, 4 * 27, &[12, 0, 101, 1, out, 0]).u32(),
            D3D_OK
        );
        let ib = e.mem.u32(out);
        assert_eq!(
            e.vcall(device, 4 * 27, &[12, 0, 0x16, 1, out, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        // A shader: its tokens up to the end token, given back by GetFunction.
        let function = e.mem.alloc(16);
        for (i, token) in [0xfffe_0300u32, 0x1234, 0x0000_ffff].iter().enumerate() {
            e.mem.set_u32(function + 4 * i as u32, *token);
        }
        assert_eq!(e.vcall(device, 4 * 91, &[function, out]).u32(), D3D_OK);
        let vs = e.mem.u32(out);
        let size = e.mem.alloc(4);
        assert_eq!(e.vcall(vs, 4 * 4, &[0, size]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(size), 12);
        // A declaration of one element and the end.
        let elements = e.mem.alloc(16);
        e.mem.set_u16(elements + 8, 0xff);
        e.mem.set_u8(elements + 12, 17);
        assert_eq!(e.vcall(device, 4 * 86, &[elements, out]).u32(), D3D_OK);
        let declaration = e.mem.u32(out);
        assert_eq!(e.vcall(declaration, 4 * 4, &[0, size]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(size), 2);
        // Binding: kinds are checked, objects are held.
        assert_eq!(e.vcall(device, 4 * 100, &[0, vb, 0, 32]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 100, &[0, ib, 0, 32]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 100, &[16, vb, 0, 32]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 104, &[ib]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 104, &[vb]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 92, &[vs]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 107, &[vs]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 87, &[declaration]).u32(), D3D_OK);
        let got = e.mem.alloc(12);
        assert_eq!(
            e.vcall(device, 4 * 101, &[0, got, got + 4, got + 8]).u32(),
            D3D_OK
        );
        assert_eq!((e.mem.u32(got), e.mem.u32(got + 8)), (vb, 32));
        // GetStreamSource's reference and the program's; the stream's binding is not counted.
        assert_eq!(e.vcall(vb, 8, &[]).u32(), 1, "the program's");
        assert_eq!(e.vcall(vb, 8, &[]).u32(), 0, "none: still bound");
        assert!(device!(e).device_objects.resources_hold(vb));
        // Constants.
        let four = e.mem.alloc(32);
        e.mem.set_u32(four + 16, 7);
        assert_eq!(
            e.vcall(device, 4 * 94, &[255, four, 2]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 109, &[3, four, 2]).u32(), D3D_OK);
        let back = e.mem.alloc(32);
        assert_eq!(e.vcall(device, 4 * 110, &[4, back, 1]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(back), 7);
        // Unbinding releases: the stream's buffer goes.
        assert_eq!(e.vcall(device, 4 * 100, &[0, 0, 0, 0]).u32(), D3D_OK);
        assert!(!device!(e).device_objects.resources_hold(vb));
    }

    /// Binding what a stream, the indices, a shader or a sampler holds already (the calls that
    /// skip looking the object up) changes only a stream's offset and stride: the object stays
    /// held once, so it goes at the one unbinding after the program let go of it, and a wrong
    /// kind is still refused.
    #[test]
    fn binding_again_what_is_bound_changes_nothing_but_the_stream_offset() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        e.vcall(device, 4 * 26, &[64, 0, 0x142, 1, out, 0]);
        let vb = e.mem.u32(out);
        e.vcall(device, 4 * 27, &[12, 0, 101, 1, out, 0]);
        let ib = e.mem.u32(out);
        let function = e.mem.alloc(16);
        for (i, token) in [0xfffe_0300u32, 0x1234, 0x0000_ffff].iter().enumerate() {
            e.mem.set_u32(function + 4 * i as u32, *token);
        }
        e.vcall(device, 4 * 91, &[function, out]);
        let vs = e.mem.u32(out);
        let table = test_table() + "\nDomain\td1\t17\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        e.vcall(device, 4 * 23, &[4, 4, 1, 0, 0x17, 1, out, 0]);
        let texture = e.mem.u32(out);
        for _ in 0..3 {
            assert_eq!(e.vcall(device, 4 * 100, &[2, vb, 0, 32]).u32(), D3D_OK);
            assert_eq!(e.vcall(device, 4 * 104, &[ib]).u32(), D3D_OK);
            assert_eq!(e.vcall(device, 4 * 92, &[vs]).u32(), D3D_OK);
            assert_eq!(e.vcall(device, 4 * 65, &[1, texture]).u32(), D3D_OK);
        }
        // Again with another offset and stride: kept for GetStreamSource.
        assert_eq!(e.vcall(device, 4 * 100, &[2, vb, 8, 16]).u32(), D3D_OK);
        let got = e.mem.alloc(12);
        assert_eq!(
            e.vcall(device, 4 * 101, &[2, got, got + 4, got + 8]).u32(),
            D3D_OK
        );
        assert_eq!(
            (e.mem.u32(got), e.mem.u32(got + 4), e.mem.u32(got + 8)),
            (vb, 8, 16)
        );
        assert_eq!(e.vcall(vb, 8, &[]).u32(), 1, "GetStreamSource's reference");
        // A wrong kind is refused as before, and leaves what is bound.
        assert_eq!(
            e.vcall(device, 4 * 100, &[2, ib, 0, 32]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 104, &[vb]).u32(), D3DERR_INVALIDCALL);
        // The program lets go of each: all live on, bound once.
        for object in [vb, ib, vs, texture] {
            assert_eq!(e.vcall(object, 8, &[]).u32(), 0, "{object:#x}");
        }
        let objects = &device!(e).device_objects;
        assert!(objects.resources_hold(vb) && objects.resources_hold(ib));
        assert!(objects.resources_hold(vs) && !objects.textures.is_empty());
        // One unbinding each lets go of them.
        assert_eq!(e.vcall(device, 4 * 100, &[2, 0, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 104, &[0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 92, &[0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 65, &[1, 0]).u32(), D3D_OK);
        let objects = &device!(e).device_objects;
        assert!(!objects.resources_hold(vb) && !objects.resources_hold(ib));
        assert!(!objects.resources_hold(vs) && objects.textures.is_empty());
    }

    #[test]
    fn draws_answer_inside_a_scene_with_their_bindings() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        e.vcall(device, 4 * 26, &[64, 0, 0x142, 1, out, 0]);
        let vb = e.mem.u32(out);
        e.vcall(device, 4 * 27, &[12, 0, 101, 1, out, 0]);
        let ib = e.mem.u32(out);
        let elements = e.mem.alloc(16);
        e.mem.set_u16(elements + 8, 0xff);
        e.mem.set_u8(elements + 12, 17);
        e.vcall(device, 4 * 86, &[elements, out]);
        let declaration = e.mem.u32(out);
        e.vcall(device, 4 * 100, &[0, vb, 0, 32]);
        e.vcall(device, 4 * 104, &[ib]);
        e.vcall(device, 4 * 87, &[declaration]);
        assert_eq!(e.vcall(device, 4 * 41, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 81, &[4, 0, 2]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 82, &[4, 0, 0, 4, 0, 2]).u32(), D3D_OK);
        let held = e.mem.alloc(4);
        assert_eq!(e.vcall(device, 4 * 88, &[held]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(held), declaration);
        assert_eq!(e.vcall(device, 4 * 88, &[0]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 42, &[]).u32(), D3D_OK);
        let outside = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.vcall(device, 4 * 81, &[4, 0, 2]);
        }));
        assert!(outside.is_err(), "a draw outside a scene stops the run");
    }

    #[test]
    fn transforms_scenes_and_clears_follow_direct3d() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let m = e.mem.alloc(64);
        assert_eq!(e.vcall(device, 4 * 45, &[256, m]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(m), 1f32.to_bits());
        assert_eq!(e.mem.u32(m + 4), 0);
        e.mem.set_u32(m + 4, 2f32.to_bits());
        assert_eq!(e.vcall(device, 4 * 44, &[2, m]).u32(), D3D_OK);
        let back = e.mem.alloc(64);
        assert_eq!(e.vcall(device, 4 * 45, &[2, back]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(back + 4), 2f32.to_bits());
        assert_eq!(e.vcall(device, 4 * 44, &[4, m]).u32(), D3DERR_INVALIDCALL);
        let rect = e.mem.alloc(16);
        assert_eq!(e.vcall(device, 4 * 76, &[rect]).u32(), D3D_OK);
        assert_eq!((e.mem.u32(rect + 8), e.mem.u32(rect + 12)), (640, 480));
        assert_eq!(e.vcall(device, 4 * 41, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 41, &[]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(
            e.vcall(device, 4 * 17, &[0, 0, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 42, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 42, &[]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 17, &[0, 0, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 43, &[0, 0, 1, 0, 0, 0]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 43, &[0, 0, 2, 0, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 43, &[1, 0, 1, 0, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 3, &[]).u32(), D3D_OK);
    }

    /// `DrawPrimitiveUP` as the retail runtime answered it (`d3d9_resource::draw_primitive_up`):
    /// refused outside a scene until one has succeeded in a scene, then taken anywhere; stride
    /// 0 refused; stream 0 left as measured.
    #[test]
    fn draws_from_memory_answer_and_leave_stream_zero_as_measured() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let vertices = e.mem.alloc(0x90);
        let stream = |e: &mut Engine| {
            let words = e.mem.alloc(12);
            assert_eq!(
                e.vcall(device, 4 * 101, &[0, words, words + 4, words + 8])
                    .u32(),
                D3D_OK
            );
            let held = e.mem.u32(words);
            if held != 0 {
                e.vcall(held, 8, &[]);
            }
            (held, e.mem.u32(words + 4), e.mem.u32(words + 8))
        };
        // Without an FVF or a declaration the run stops.
        let bare = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.vcall(device, 4 * 83, &[5, 2, vertices, 0x18]);
        }));
        assert!(bare.is_err());
        e.vcall(device, 4 * 89, &[0x104]);
        e.vcall(device, 4 * 26, &[0x90, 8, 0x104, 0, out, 0]);
        let vb = e.mem.u32(out);
        // Outside a scene on a fresh device: refused, stream 0 emptied with the stride kept.
        e.vcall(device, 4 * 100, &[0, vb, 0x18, 0x18]);
        assert_eq!(
            e.vcall(device, 4 * 83, &[5, 2, vertices, 0x18]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(stream(&mut e), (0, 0, 0x18));
        // An empty scene does not change that.
        e.vcall(device, 4 * 41, &[]);
        e.vcall(device, 4 * 42, &[]);
        assert_eq!(
            e.vcall(device, 4 * 83, &[5, 2, vertices, 0x18]).u32(),
            D3DERR_INVALIDCALL
        );
        // In a scene: taken whatever the type, count and pointer; stream 0 emptied.
        e.vcall(device, 4 * 41, &[]);
        e.vcall(device, 4 * 100, &[0, vb, 0x18, 0x18]);
        for (kind, count, data) in [
            (5u32, 2u32, vertices),
            (2, 6, vertices),
            (0, 2, vertices),
            (9, 2, vertices),
            (5, 0, vertices),
            (5, 2, 0),
        ] {
            assert_eq!(
                e.vcall(device, 4 * 83, &[kind, count, data, 0x18]).u32(),
                D3D_OK
            );
        }
        assert_eq!(stream(&mut e), (0, 0, 0));
        // Stride 0: refused, the buffer kept with offset and stride 0.
        e.vcall(device, 4 * 100, &[0, vb, 0x18, 0x18]);
        assert_eq!(
            e.vcall(device, 4 * 83, &[5, 2, vertices, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(stream(&mut e), (vb, 0, 0));
        e.vcall(device, 4 * 42, &[]);
        // After a draw from memory in a scene, taken outside one too.
        assert_eq!(
            e.vcall(device, 4 * 83, &[5, 2, vertices, 0x18]).u32(),
            D3D_OK
        );
        assert_eq!(stream(&mut e), (0, 0, 0));
        // The stream's buffer was released by the draws: only the creator's reference is left.
        assert_eq!(e.vcall(vb, 8, &[]).u32(), 0);
    }

    /// The fixed-function states and the copies as the retail runtime answered them
    /// (`set_material` .. `stretch_rect`).
    #[test]
    fn lights_materials_and_copies_answer_as_measured() {
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let material = e.mem.alloc(68);
        assert_eq!(e.vcall(device, 4 * 49, &[material]).u32(), D3D_OK);
        let light = e.mem.alloc(104);
        e.mem.set_u32(light, 4); // a type the runtime took anyway
        assert_eq!(e.vcall(device, 4 * 51, &[3, light]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 53, &[3, 2]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 53, &[7, 1]).u32(), D3D_OK);
        let d = device_state(&e, device);
        assert_eq!(d.lights[&7], default_light());
        assert_eq!(d.lights[&3][0], 4);
        assert!(d.enabled_lights.contains(&3) && d.enabled_lights.contains(&7));
        assert_eq!(e.vcall(device, 4 * 53, &[7, 0]).u32(), D3D_OK);
        assert!(!device_state(&e, device).enabled_lights.contains(&7));
        for null in [4 * 49, 4 * 51] {
            let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let args: &[u32] = if null == 4 * 49 { &[0] } else { &[0, 0] };
                e.vcall(device, null, args);
            }));
            assert!(stopped.is_err(), "a null pointer faulted the runtime");
        }
        // Software vertex processing: refused on a hardware device unless FALSE.
        assert_eq!(e.vcall(device, 4 * 77, &[1]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 4 * 77, &[0]).u32(), D3D_OK);
        let mixed = {
            e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x80, present, out]);
            e.mem.u32(out)
        };
        assert_eq!(e.vcall(mixed, 4 * 77, &[2]).u32(), D3D_OK);
        assert!(device_state(&e, mixed).software_vertex_processing);
        // TEST DATA: A8R8G8B8 (0x15) textures and render targets accepted.
        let table = test_table()
            + "\nDomain\td1\t15\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 1 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 1 1\t0\t\td1"
            + "\nDomain\td2\t0\nCheckDeviceMultiSampleType\t0 1 15 1\t0/1\t\td2";
        d3d9::load_adapter_table(&mut e, &table);
        let texture = |e: &mut Engine, levels: u32, usage: u32, pool: u32| {
            let hr = e
                .vcall(device, 4 * 23, &[64, 64, levels, usage, 0x15, pool, out, 0])
                .u32();
            assert_eq!(hr, D3D_OK);
            e.mem.u32(out)
        };
        let system = texture(&mut e, 0, 0, 2);
        let default = texture(&mut e, 1, 0, 0);
        let managed = texture(&mut e, 0, 0, 1);
        assert_eq!(e.vcall(device, 4 * 31, &[system, default]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 31, &[default, default]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 31, &[system, managed]).u32(),
            D3DERR_INVALIDCALL
        );
        let level = |e: &mut Engine, t: u32| {
            assert_eq!(e.vcall(t, 4 * 18, &[0, out]).u32(), D3D_OK);
            let s = e.mem.u32(out);
            e.vcall(s, 8, &[]);
            s
        };
        let target = |e: &mut Engine| {
            assert_eq!(
                e.vcall(device, 4 * 28, &[64, 64, 0x15, 0, 0, 0, out, 0])
                    .u32(),
                D3D_OK
            );
            e.mem.u32(out)
        };
        let (a, b) = (target(&mut e), target(&mut e));
        let render_texture = texture(&mut e, 1, 1, 0);
        let rt_level = level(&mut e, render_texture);
        let default_level = level(&mut e, default);
        let system_level = level(&mut e, system);
        let stretch = |e: &mut Engine, from: u32, to: u32| {
            e.vcall(device, 4 * 34, &[from, 0, to, 0, 2]).u32()
        };
        assert_eq!(stretch(&mut e, a, b), D3D_OK);
        assert_eq!(stretch(&mut e, a, rt_level), D3D_OK);
        assert_eq!(stretch(&mut e, default_level, a), D3D_OK);
        assert_eq!(stretch(&mut e, a, default_level), D3DERR_INVALIDCALL);
        assert_eq!(stretch(&mut e, system_level, a), D3DERR_INVALIDCALL);
        assert_eq!(stretch(&mut e, a, a), D3DERR_INVALIDCALL);
        assert_eq!(stretch(&mut e, a, 0), D3DERR_INVALIDCALL);
    }

    fn device_state(e: &Engine, device: u32) -> &Device {
        &device_ref!(e).device_objects.devices[&device]
    }

    /// The test table with what the offscreen, fill and query calls ask: `CheckDeviceFormat` of
    /// an X8R8G8B8 plain surface (usage 0, `D3DRTYPE_SURFACE`) and the query types this machine's
    /// device took (`d3d9-capture device queries`, 2026-10-27: event, occlusion and a few more).
    fn extra_device() -> (Engine, u32) {
        device_with(
            "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 0 1\t0\t\td1\
             \nCreateQuery\t1\t8876086a\nCreateQuery\t8\t0\nCreateQuery\t9\t0\nCreateQuery\ta\t0",
            0x40,
        )
    }

    /// A modelled device (adapter 0, HAL, windowed 640x480 on window 0x11c, `behavior` its
    /// creation flags) over the test table with the lines `extra` added (each after a newline).
    pub(crate) fn device_with(extra: &str, behavior: u32) -> (Engine, u32) {
        let mut e = Engine::new();
        let table = test_table() + extra;
        d3d9::load_adapter_table(&mut e, &table);
        let create = d3d9::proc_address(&mut e, b"Direct3DCreate9").unwrap();
        let d3d = e.call(create, &[d3d9::D3D_SDK_VERSION]).u32();
        let present = e.mem.alloc(PRESENT_SIZE);
        e.mem.set_u32(present + PP_WIDTH, 640);
        e.mem.set_u32(present + PP_HEIGHT, 480);
        e.mem.set_u32(present + PP_WINDOW, 0x11c);
        e.mem.set_u32(present + PP_WINDOWED, 1);
        let out = e.mem.alloc(4);
        let hr = e
            .vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, behavior, present, out])
            .u32();
        assert_eq!(hr, D3D_OK);
        let device = e.mem.u32(out);
        (e, device)
    }

    /// Not a check: the host heap allocations of the device's per-frame calls as the game makes
    /// them (through its vtable), for the frame-rate work (`cargo test --release -p engine-platform
    /// --lib allocations_per -- --ignored --nocapture`). The real device's side is measured in
    /// `d3d9real`.
    #[test]
    #[ignore]
    fn allocations_per_operation_of_the_device() {
        use crate::alloc_count::{per_run, row};
        let (mut e, device) = extra_device();
        let table = test_table()
            + "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 0 1\t0\t\td1"
            + "\nCreateQuery\t1\t8876086a\nCreateQuery\t8\t0\nCreateQuery\t9\t0\nCreateQuery\ta\t0"
            + "\nDomain\td2\t17\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td2";
        d3d9::load_adapter_table(&mut e, &table);
        let out = e.mem.alloc(4);
        let scratch = e.mem.alloc(0x400);
        e.vcall(device, 4 * 23, &[4, 4, 1, 0, 0x17, 1, out, 0]);
        let texture = e.mem.u32(out);
        e.vcall(device, 4 * 26, &[0x900, 0x208, 0, 0, out, 0]);
        let vb = e.mem.u32(out);
        e.vcall(device, 4 * 27, &[0x300, 0x208, 101, 0, out, 0]);
        let ib = e.mem.u32(out);
        let elements = e.mem.alloc(16);
        e.mem.set_u16(elements + 8, 0xff);
        e.mem.set_u8(elements + 12, 17);
        e.vcall(device, 4 * 86, &[elements, out]);
        let declaration = e.mem.u32(out);
        let function = e.mem.alloc(16);
        for (i, token) in [0xfffe_0300u32, 0x1234, 0x0000_ffff].iter().enumerate() {
            e.mem.set_u32(function + 4 * i as u32, *token);
        }
        e.vcall(device, 4 * 91, &[function, out]);
        let vs = e.mem.u32(out);
        e.vcall(device, 0x1d8, &[8, out]);
        let query = e.mem.u32(out);
        let viewport = e.mem.alloc(24);
        for (i, w) in [0u32, 0, 640, 480, 0, 1f32.to_bits()].iter().enumerate() {
            e.mem.set_u32(viewport + 4 * i as u32, *w);
        }
        let matrix = e.mem.alloc(64);
        let constants = e.mem.alloc(16 * 64);
        let rect = e.mem.alloc(16);
        e.mem.set_u32(rect + 8, 64);
        e.mem.set_u32(rect + 12, 64);
        let iid = e.mem.alloc(16);
        e.mem.write(iid, &IID_DEVICE9);
        e.vcall(device, 4 * 41, &[]);
        let mut calls: Vec<(&str, u32, Vec<u32>)> = vec![
            ("SetRenderState", device, vec![4 * 57, 7, 1]),
            ("SetTextureStageState", device, vec![4 * 67, 1, 1, 4]),
            ("SetSamplerState", device, vec![4 * 69, 0, 5, 2]),
            ("SetTransform", device, vec![4 * 44, 256, matrix]),
            ("SetViewport", device, vec![4 * 47, viewport]),
            ("SetScissorRect", device, vec![4 * 75, rect]),
            (
                "SetTexture (bind, unbind)",
                device,
                vec![4 * 65, 0, texture],
            ),
            ("SetStreamSource", device, vec![4 * 100, 0, vb, 0, 32]),
            ("SetIndices", device, vec![4 * 104, ib]),
            ("SetVertexDeclaration", device, vec![4 * 87, declaration]),
            ("SetVertexShader", device, vec![4 * 92, vs]),
            (
                "SetVertexShaderConstantF, 16",
                device,
                vec![4 * 94, 0, constants, 16],
            ),
            (
                "SetPixelShaderConstantF, 4",
                device,
                vec![4 * 109, 0, constants, 4],
            ),
            (
                "DrawIndexedPrimitive",
                device,
                vec![4 * 82, 4, 0, 0, 4, 0, 2],
            ),
            ("DrawPrimitive", device, vec![4 * 81, 4, 0, 2]),
            ("Clear", device, vec![4 * 43, 0, 0, 1, 0, 0, 0]),
            ("QueryInterface + Release", device, vec![0, iid, out]),
            (
                "vertex buffer Lock + Unlock",
                vb,
                vec![4 * 11, 0, 0x40, out, 0x2000],
            ),
            ("query Issue(END) + GetData", query, vec![0x18, 1]),
        ];
        for (what, object, words) in calls.iter_mut() {
            let (slot, args) = (words[0], words[1..].to_vec());
            let object = *object;
            let what = *what;
            row(
                &format!("IDirect3DDevice9 {what}"),
                per_run(1000, || {
                    e.vcall(object, slot, &args);
                    match what {
                        "SetTexture (bind, unbind)" => {
                            e.vcall(device, 4 * 65, &[0, 0]);
                        }
                        "QueryInterface + Release" => {
                            e.vcall(device, 8, &[]);
                        }
                        "vertex buffer Lock + Unlock" => {
                            e.vcall(vb, 4 * 12, &[]);
                        }
                        "query Issue(END) + GetData" => {
                            e.vcall(query, 0x1c, &[scratch, 4, 1]);
                        }
                        _ => {}
                    }
                }),
            );
        }
        row(
            "IDirect3DDevice9 EndScene + Present + BeginScene",
            per_run(1000, || {
                e.vcall(device, 4 * 42, &[]);
                e.vcall(device, 4 * 17, &[0, 0, 0, 0]);
                e.vcall(device, 4 * 41, &[]);
            }),
        );
    }

    /// `CreateOffscreenPlainSurface` (+0x90) and `ColorFill` (+0x8C) as the retail runtime
    /// answered (`d3d9-capture device extra`, 2026-10-27).
    #[test]
    fn offscreen_surfaces_and_fills_answer_as_measured() {
        let (mut e, device) = extra_device();
        let out = e.mem.alloc(4);
        let make = |e: &mut Engine, w: u32, pool: u32| {
            let hr = e.vcall(device, 0x90, &[w, 64, 0x16, pool, out, 0]).u32();
            (hr, e.mem.u32(out))
        };
        assert_eq!(make(&mut e, 64, 1).0, D3DERR_INVALIDCALL, "managed");
        assert_eq!(make(&mut e, 0, 2).0, D3DERR_INVALIDCALL, "a zero side");
        let (hr, system) = make(&mut e, 64, 2);
        assert_eq!(hr, D3D_OK);
        let (hr, default) = make(&mut e, 64, 0);
        assert_eq!(hr, D3D_OK);
        // Outside the default pool a fill is refused; X8R8G8B8 takes the colour with byte 3 zero.
        assert_eq!(
            e.vcall(device, 0x8c, &[system, 0, 0xff11_2233]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 0x8c, &[default, 0, 0xff11_2233]).u32(),
            D3D_OK
        );
        let locked = e.mem.alloc(8);
        assert_eq!(e.vcall(default, 4 * 13, &[locked, 0, 0]).u32(), D3D_OK);
        let bits = e.mem.u32(locked + 4);
        assert_eq!(e.mem.u32(bits), 0x0011_2233);
        assert_eq!(e.vcall(default, 4 * 14, &[]).u32(), D3D_OK);
        // A rectangle inside fills; past the edge is refused.
        let rect = e.mem.alloc(16);
        for (i, v) in [8u32, 8, 16, 16].iter().enumerate() {
            e.mem.set_u32(rect + 4 * i as u32, *v);
        }
        assert_eq!(
            e.vcall(device, 0x8c, &[default, rect, 0x0044_5566]).u32(),
            D3D_OK
        );
        e.mem.set_u32(rect + 8, 100);
        assert_eq!(
            e.vcall(device, 0x8c, &[default, rect, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        // GetRenderTargetData (+0x80): a system-memory destination of the back buffer's size and
        // format is taken (the pixels are the real device's); another size or pool is refused.
        let back = device_state(&e, device).render_targets[0];
        let (_, small) = make(&mut e, 32, 2);
        assert_eq!(
            e.vcall(device, 0x80, &[back, small]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 0x80, &[back, default]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 0x80, &[system, system]).u32(),
            D3DERR_INVALIDCALL
        );
    }

    /// A device over the test table with what a 4 by 2 X8R8G8B8 render target asks too
    /// (`CheckDeviceFormat` with usage 1, `D3DRTYPE_SURFACE`), such a render target and a system-memory
    /// surface of the same size, and a direct stream to `backend`: (engine, device, target, surface).
    fn save_picture_device(backend: Box<dyn d3d9_stream::Backend>) -> (Engine, u32, u32, u32) {
        let (mut e, device) = device_with(
            "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 0 1\t0\t\td1\
             \nCheckDeviceFormat\t0 1 16 1 1\t0\t\td1",
            0x40,
        );
        let out = e.mem.alloc(4);
        let (target, system) = {
            let mut make = |slot: u32, args: &[u32]| {
                assert_eq!(e.vcall(device, slot, args).u32(), D3D_OK, "{slot:#x}");
                e.mem.u32(out)
            };
            (
                make(0x70, &[4, 2, 0x16, 0, 0, 0, out, 0]),
                make(0x90, &[4, 2, 0x16, 2, out, 0]),
            )
        };
        super::super::d3d9real::test_stream(&mut e, device, d3d9_stream::Stream::direct(backend));
        (e, device, target, system)
    }

    /// `NV_SAVE_PICTURE_LATER`'s safety paths (review of #1037): a reply asked for later and never
    /// taken (a save that stopped before its end) is let go at the next save's copy, which gets its
    /// own rows; a copy made while the drawing side's slot is open closes the slot first, and its
    /// reply comes after the slot's commands.
    #[test]
    fn a_save_pictures_later_copy_lets_a_stale_reply_go_and_closes_the_drawing_slot() {
        use d3d9_stream::{Backend, Cmd, Data, Reply, Rows};
        use engine_core::save_picture as later;
        // A backend whose copies answer two rows of their own number (1, 2, ...).
        struct Counted(u8);
        impl Backend for Counted {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                match cmd {
                    Cmd::GetRenderTargetData { pitch, .. } => {
                        self.0 += 1;
                        Reply::Rows(Some(Rows {
                            row: pitch,
                            bytes: vec![self.0; 2 * pitch as usize],
                        }))
                    }
                    _ => Reply::None,
                }
            }
        }
        let (mut e, device, target, system) = save_picture_device(Box::new(Counted(0)));
        later::on_for_tests(Some(true));
        let copy_later = |e: &mut Engine| {
            later::begin();
            later::allow(true);
            assert_eq!(e.vcall(device, 0x80, &[target, system]).u32(), D3D_OK);
            assert!(later::is_deferred(), "asked for later");
            assert!(!later::end());
        };
        copy_later(&mut e);
        copy_later(&mut e);
        assert_eq!(
            super::super::d3d9real::take_rows_later(&mut e),
            Some((16, vec![2; 32])),
            "the second copy's own rows"
        );
        super::super::d3d9real::cut(&mut e, device);
        copy_later(&mut e);
        assert_eq!(
            super::super::d3d9real::take_rows_later(&mut e),
            Some((16, vec![3; 32]))
        );
        later::on_for_tests(None);
    }

    /// `NV_SAVE_PICTURE_LATER`: a save's picture's copy (`GetRenderTargetData`, +0x80) asked for later
    /// leaves the destination's memory as it is; its rows come at the take, once. Not allowed, the copy
    /// reads back at once as before.
    #[test]
    fn a_save_pictures_copy_asked_for_later_gives_its_rows_at_the_take() {
        use d3d9_stream::{Backend, Cmd, Data, Reply, Rows};
        use engine_core::save_picture as later;
        // A backend whose copies answer two rows of 7s.
        struct Sevens;
        impl Backend for Sevens {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                match cmd {
                    Cmd::GetRenderTargetData { pitch, .. } => Reply::Rows(Some(Rows {
                        row: pitch,
                        bytes: vec![7; 2 * pitch as usize],
                    })),
                    _ => Reply::None,
                }
            }
        }
        let (mut e, device, target, system) = save_picture_device(Box::new(Sevens));
        let locked = e.mem.alloc(8);
        assert_eq!(e.vcall(system, 4 * 13, &[locked, 0, 0]).u32(), D3D_OK);
        let (pitch, bits) = (e.mem.u32(locked), e.mem.u32(locked + 4));
        assert_eq!(e.vcall(system, 4 * 14, &[]).u32(), D3D_OK);
        assert_eq!(pitch, 16);
        later::on_for_tests(Some(true));
        later::begin();
        later::allow(true);
        assert_eq!(e.vcall(device, 0x80, &[target, system]).u32(), D3D_OK);
        assert!(later::is_deferred());
        assert_eq!(e.mem.bytes(bits, 32), vec![0; 32], "the memory as it was");
        assert_eq!(
            super::super::d3d9real::take_rows_later(&mut e),
            Some((16, vec![7; 32]))
        );
        assert_eq!(super::super::d3d9real::take_rows_later(&mut e), None);
        // Not a save's picture: read back at once.
        assert!(!later::end());
        assert_eq!(e.vcall(device, 0x80, &[target, system]).u32(), D3D_OK);
        assert_eq!(e.mem.bytes(bits, 32), vec![7; 32]);
        later::on_for_tests(None);
    }

    /// `CreateQuery` (+0x1D8) and the event query's life as the retail runtime answered
    /// (2026-10-27); without `NV_D3D9=real` an ended event query is done at once.
    #[test]
    fn queries_answer_as_measured() {
        let (mut e, device) = extra_device();
        assert_eq!(e.vcall(device, 0x1d8, &[1, 0]).u32(), 0x8876_086a);
        assert_eq!(e.vcall(device, 0x1d8, &[8, 0]).u32(), D3D_OK);
        let out = e.mem.alloc(4);
        assert_eq!(e.vcall(device, 0x1d8, &[8, out]).u32(), D3D_OK);
        let q = e.mem.u32(out);
        assert_eq!(e.vcall(q, 0x10, &[]).u32(), 8, "GetType");
        assert_eq!(e.vcall(q, 0x14, &[]).u32(), 4, "GetDataSize");
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0xaaaa_aaaa);
        // Never issued: S_OK and dddddddd.
        assert_eq!(e.vcall(q, 0x1c, &[data, 4, 1]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(data), 0xdddd_dddd);
        assert_eq!(e.vcall(q, 0x18, &[2]).u32(), D3D_OK, "BEGIN");
        e.mem.set_u32(data, 0xaaaa_aaaa);
        assert_eq!(
            e.vcall(q, 0x1c, &[data, 4, 1]).u32(),
            1,
            "S_FALSE after BEGIN"
        );
        assert_eq!(e.mem.u32(data), 0xaaaa_aaaa);
        assert_eq!(e.vcall(q, 0x18, &[1]).u32(), D3D_OK, "END");
        assert_eq!(e.vcall(q, 0x1c, &[data, 4, 1]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(data), 1);
        // Size 2 writes two bytes; size 8 zero-extends.
        e.mem.set_u32(data, 0xaaaa_aaaa);
        assert_eq!(e.vcall(q, 0x1c, &[data, 2, 0]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(data), 0xaaaa_0001);
        e.mem.set_u32(data + 4, 0xaaaa_aaaa);
        assert_eq!(e.vcall(q, 0x1c, &[data, 8, 0]).u32(), D3D_OK);
        assert_eq!([e.mem.u32(data), e.mem.u32(data + 4)], [1, 0]);
        assert_eq!(e.vcall(q, 0x1c, &[0, 0, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(q, 8, &[]).u32(), 0, "Release");
    }

    /// `Reset` (+0x40) as the retail runtime answered (`d3d9-capture device reset`, 2026-10-27).
    #[test]
    fn reset_answers_as_measured() {
        let (mut e, device) = extra_device();
        let pp = e.mem.alloc(PRESENT_SIZE);
        let fill = |e: &mut Engine, count: u32, width: u32| {
            for i in 0..PRESENT_SIZE / 4 {
                e.mem.set_u32(pp + 4 * i, 0);
            }
            e.mem.set_u32(pp + PP_WIDTH, width);
            e.mem.set_u32(pp + PP_HEIGHT, 480);
            e.mem.set_u32(pp + PP_COUNT, count);
            e.mem.set_u32(pp + PP_WINDOW, 0x11c);
            e.mem.set_u32(pp + PP_WINDOWED, 1);
        };
        // States set before Reset.
        assert_eq!(e.vcall(device, 0xe4, &[7, 0]).u32(), D3D_OK);
        // A default-pool surface alive: refused, and the device needs a Reset.
        let out = e.mem.alloc(4);
        assert_eq!(
            e.vcall(device, 0x90, &[64, 64, 0x16, 0, out, 0]).u32(),
            D3D_OK
        );
        let surface = e.mem.u32(out);
        fill(&mut e, 0, 640);
        assert_eq!(e.vcall(device, 0x40, &[pp]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(device, 0xc, &[]).u32(), D3DERR_DEVICENOTRESET);
        assert_eq!(
            e.vcall(device, 0xa4, &[]).u32(),
            D3DERR_INVALIDCALL,
            "BeginScene"
        );
        assert_eq!(
            e.vcall(device, 0x44, &[0, 0, 0, 0]).u32(),
            D3DERR_INVALIDCALL,
            "Present"
        );
        assert_eq!(e.vcall(surface, 8, &[]).u32(), 0);
        assert_eq!(
            e.vcall(device, 0xc, &[]).u32(),
            D3DERR_DEVICENOTRESET,
            "still"
        );
        // Four back buffers: refused, the count left as given.
        fill(&mut e, 4, 640);
        assert_eq!(e.vcall(device, 0x40, &[pp]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.mem.u32(pp + PP_COUNT), 4);
        // A good Reset: defaults filled in, the device usable again, its states cleared, the
        // render target the new back buffer of the new size.
        fill(&mut e, 0, 800);
        assert_eq!(e.vcall(device, 0x40, &[pp]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(pp + PP_COUNT), 1);
        assert_eq!(e.mem.u32(pp + PP_FORMAT), 0x16);
        assert_eq!(e.vcall(device, 0xc, &[]).u32(), D3D_OK);
        let d = device_state(&e, device);
        assert!(d.render_states.is_empty());
        assert_eq!(d.viewport[2..4], [800, 480]);
        let back = d.back_buffers[0];
        assert_eq!(d.render_targets[0], back);
        assert_eq!(
            device!(e).device_objects.surfaces[&back].desc[6..8],
            [800, 480]
        );
        // In a scene too; the scene ends.
        assert_eq!(e.vcall(device, 0xa4, &[]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 0x40, &[pp]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 0xa8, &[]).u32(),
            D3DERR_INVALIDCALL,
            "EndScene"
        );
    }

    /// A device with what a frame of the game binds (TEST DATA, not a capture): `n` textures,
    /// vertex and index buffers, vertex and pixel shaders and declarations (each a power of
    /// two), and 4 KB of shader constants (distinct floats).
    #[cfg(windows)]
    struct Scene {
        e: Engine,
        device: u32,
        textures: Vec<u32>,
        vertex_buffers: Vec<u32>,
        index_buffers: Vec<u32>,
        declarations: Vec<u32>,
        vertex_shaders: Vec<u32>,
        pixel_shaders: Vec<u32>,
        constants: u32,
    }

    #[cfg(windows)]
    fn scene(n: [u32; 4]) -> Scene {
        let (mut e, d3d, present) = d3d();
        let table = test_table() + "\nDomain\td1\t17\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let make = |e: &mut Engine, n: u32, slot: u32, args: &[u32]| -> Vec<u32> {
            (0..n)
                .map(|_| {
                    let mut words = args.to_vec();
                    words.push(out);
                    words.push(0);
                    assert_eq!(e.vcall(device, 4 * slot, &words).u32(), D3D_OK);
                    e.mem.u32(out)
                })
                .collect()
        };
        let textures = make(&mut e, n[0], 23, &[4, 4, 1, 0, 0x17, 1]);
        let vertex_buffers = make(&mut e, n[1], 26, &[64, 0, 0x142, 1]);
        let index_buffers = make(&mut e, n[1], 27, &[12, 0, 101, 1]);
        let function = |e: &mut Engine, version: u32| {
            let at = e.mem.alloc(8);
            e.mem.set_u32(at, version);
            e.mem.set_u32(at + 4, 0x0000_ffff);
            at
        };
        let shaders = |e: &mut Engine, slot: u32, version: u32| -> Vec<u32> {
            (0..n[2])
                .map(|_| {
                    let f = function(e, version);
                    assert_eq!(e.vcall(device, 4 * slot, &[f, out]).u32(), D3D_OK);
                    e.mem.u32(out)
                })
                .collect()
        };
        let vertex_shaders = shaders(&mut e, 91, 0xfffe_0300);
        let pixel_shaders = shaders(&mut e, 106, 0xffff_0300);
        let elements = e.mem.alloc(16);
        e.mem.set_u16(elements + 8, 0xff);
        e.mem.set_u8(elements + 12, 17);
        let declarations = (0..n[3])
            .map(|_| {
                assert_eq!(e.vcall(device, 4 * 86, &[elements, out]).u32(), D3D_OK);
                e.mem.u32(out)
            })
            .collect();
        let constants = e.mem.alloc(0x1100);
        for i in 0..0x440 {
            e.mem
                .set_u32(constants + 4 * i, (i as f32 * 1.5 - 7.25).to_bits());
        }
        Scene {
            e,
            device,
            textures,
            vertex_buffers,
            index_buffers,
            declarations,
            vertex_shaders,
            pixel_shaders,
            constants,
        }
    }

    /// A backend whose objects are stand-ins (`d3d9backend::stub`) for every object of the scene:
    /// the device `#0`, textures `#1000..`, vertex buffers `#2000..`, index buffers `#3000..`,
    /// declarations `#4000..`, vertex shaders `#5000..`, pixel shaders `#6000..`, their calls
    /// noted in `log`; and the scene's objects.
    #[cfg(windows)]
    fn stand_ins(
        s: &Scene,
        log: &std::sync::Arc<super::super::d3d9backend::stub::Log>,
    ) -> (super::super::d3d9backend::RealBackend, Vec<u32>) {
        use super::super::d3d9backend::stub::{install, Kind};
        let mut b = super::super::d3d9backend::RealBackend::new();
        install(&mut b, s.device, Kind::Device, 0, log);
        let mut all = Vec::new();
        for (kind, objects, base) in [
            (Kind::Texture, &s.textures, 1000),
            (Kind::VertexBuffer, &s.vertex_buffers, 2000),
            (Kind::IndexBuffer, &s.index_buffers, 3000),
            (Kind::Declaration, &s.declarations, 4000),
            (Kind::VertexShader, &s.vertex_shaders, 5000),
            (Kind::PixelShader, &s.pixel_shaders, 6000),
        ] {
            for (i, &o) in objects.iter().enumerate() {
                install(&mut b, o, kind, base + i as u32, log);
                all.push(o);
            }
        }
        (b, all)
    }

    /// Gives every object of the scene a stand-in real counterpart ([`stand_ins`]) as the
    /// engine's forwarding, carried out at once or on the render thread (`threaded`): the log of
    /// the calls that reach them, and the backend (shared, to look at afterwards).
    #[cfg(windows)]
    fn stand_in(
        s: &mut Scene,
        threaded: bool,
    ) -> (
        std::sync::Arc<super::super::d3d9backend::stub::Log>,
        std::sync::Arc<std::sync::Mutex<super::super::d3d9backend::RealBackend>>,
    ) {
        let log = std::sync::Arc::default();
        let (b, objects) = stand_ins(s, &log);
        let shared = std::sync::Arc::new(std::sync::Mutex::new(b));
        super::super::d3d9real::test_forwarding(
            &mut s.e,
            Box::new(super::super::d3d9real::SharedBackend(
                std::sync::Arc::clone(&shared),
            )),
            threaded,
            &[s.device],
            &objects,
        );
        (log, shared)
    }

    /// The groups of calls a [`draw`] makes, with how many calls each makes.
    #[cfg(windows)]
    const GROUPS: [(&str, u32); 9] = [
        ("SetVertexDeclaration", 1),
        ("SetVertexShader/SetPixelShader", 2),
        ("SetVertexShaderConstantF", 8),
        ("SetPixelShaderConstantF", 4),
        ("SetTexture", 2),
        ("SetSamplerState", 4),
        ("SetRenderState", 4),
        ("SetStreamSource/SetIndices", 2),
        ("DrawIndexedPrimitive", 1),
    ];

    /// One draw as the game's renderer makes them (TEST DATA, the shape of a lit, textured
    /// mesh's pass): declaration, shaders, eight vertex and four pixel float constant ranges,
    /// two textures, four sampler and four render states, stream 0, indices and the indexed
    /// draw: 28 calls, the [`GROUPS`] in order. `device` is the object called (the scene's
    /// device, or another object with the same slots). The objects are picked spread over the
    /// scene's (as a frame's meshes are).
    #[cfg(windows)]
    fn draw(s: &mut Scene, device: u32, i: usize) {
        for group in 0..GROUPS.len() {
            draw_group(s, device, i, group);
        }
    }

    #[cfg(windows)]
    fn draw_group(s: &mut Scene, device: u32, i: usize, group: usize) {
        let e = &mut s.e;
        let data = |k: usize| s.constants + 16 * (k % 64) as u32;
        let pick = |objects: &[u32], k: usize| objects[k.wrapping_mul(769) % objects.len()];
        let i32 = i as u32;
        match group {
            0 => {
                e.vcall(device, 4 * 87, &[pick(&s.declarations, i)]);
            }
            1 => {
                e.vcall(device, 4 * 92, &[pick(&s.vertex_shaders, i)]);
                e.vcall(device, 4 * 107, &[pick(&s.pixel_shaders, i / 2)]);
            }
            2 => {
                for (k, (start, count)) in [
                    (0, 4),
                    (4, 4),
                    (8, 3),
                    (12, 1),
                    (13, 1),
                    (20, 2),
                    (30, 1),
                    (40, 1),
                ]
                .into_iter()
                .enumerate()
                {
                    e.vcall(device, 4 * 94, &[start, data(3 * i + k), count]);
                }
            }
            3 => {
                for (k, (start, count)) in [(0, 1), (1, 1), (2, 2), (5, 1)].into_iter().enumerate()
                {
                    e.vcall(device, 4 * 109, &[start, data(5 * i + k), count]);
                }
            }
            4 => {
                e.vcall(device, 4 * 65, &[0, pick(&s.textures, i)]);
                e.vcall(device, 4 * 65, &[1, pick(&s.textures, 7 * i + 3)]);
            }
            5 => {
                e.vcall(device, 4 * 69, &[0, 1, 1 + (i32 & 1)]);
                e.vcall(device, 4 * 69, &[0, 2, 1]);
                e.vcall(device, 4 * 69, &[1, 5, 2]);
                e.vcall(device, 4 * 69, &[1, 6, 2]);
            }
            6 => {
                e.vcall(device, 4 * 57, &[7, 1]);
                e.vcall(device, 4 * 57, &[27, i32 & 1]);
                e.vcall(device, 4 * 57, &[22, 2 + (i32 & 1)]);
                e.vcall(device, 4 * 57, &[14, (i32 >> 1) & 1]);
            }
            7 => {
                e.vcall(device, 4 * 100, &[0, pick(&s.vertex_buffers, i), 0, 32]);
                e.vcall(device, 4 * 104, &[pick(&s.index_buffers, i)]);
            }
            _ => {
                e.vcall(device, 4 * 82, &[4, 0, 0, 100, 0, 50]);
            }
        }
    }

    /// The calls of one draw that reach the real device, as forwarded to a stand-in (the
    /// first draw of [`draw`]: index 0).
    #[cfg(windows)]
    const FIRST_DRAW: [&str; 28] = [
        "SetVertexDeclaration(#4000)",
        "SetVertexShader(#5000)",
        "SetPixelShader(#6000)",
        "vertex_constant_f(0, [c0e80000 c0b80000 c0880000 c0300000 bfa00000 3e800000 \
         3fe00000 40500000 40980000 40c80000 40f80000 41140000 412c0000 41440000 415c0000 \
         41740000], 4)",
        "vertex_constant_f(4, [bfa00000 3e800000 3fe00000 40500000 40980000 40c80000 \
         40f80000 41140000 412c0000 41440000 415c0000 41740000 41860000 41920000 419e0000 \
         41aa0000], 4)",
        "vertex_constant_f(8, [40980000 40c80000 40f80000 41140000 412c0000 41440000 \
         415c0000 41740000 41860000 41920000 419e0000 41aa0000], 3)",
        "vertex_constant_f(12, [412c0000 41440000 415c0000 41740000], 1)",
        "vertex_constant_f(13, [41860000 41920000 419e0000 41aa0000], 1)",
        "vertex_constant_f(20, [41b60000 41c20000 41ce0000 41da0000 41e60000 41f20000 \
         41fe0000 42050000], 2)",
        "vertex_constant_f(30, [41e60000 41f20000 41fe0000 42050000], 1)",
        "vertex_constant_f(40, [420b0000 42110000 42170000 421d0000], 1)",
        "pixel_constant_f(0, [c0e80000 c0b80000 c0880000 c0300000], 1)",
        "pixel_constant_f(1, [bfa00000 3e800000 3fe00000 40500000], 1)",
        "pixel_constant_f(2, [40980000 40c80000 40f80000 41140000 412c0000 41440000 \
         415c0000 41740000], 2)",
        "pixel_constant_f(5, [412c0000 41440000 415c0000 41740000], 1)",
        "SetTexture(0, #1000)",
        "SetTexture(1, #1003)",
        "SetSamplerState(0, 1, 0x1)",
        "SetSamplerState(0, 2, 0x1)",
        "SetSamplerState(1, 5, 0x2)",
        "SetSamplerState(1, 6, 0x2)",
        "SetRenderState(7, 0x1)",
        "SetRenderState(27, 0x0)",
        "SetRenderState(22, 0x2)",
        "SetRenderState(14, 0x0)",
        "SetStreamSource(0, #2000, 0, 32)",
        "SetIndices(#3000)",
        "DrawIndexedPrimitive(4, 0, 0, 100, 0, 50)",
    ];

    /// What reaches the real device is the game's calls as given, in the game's order, with
    /// the data behind their pointers as engine memory holds it; a call the model refuses does
    /// not reach it. Pins the forwarding against a stand-in device (`d3d9backend::stub`), carried
    /// out directly or from the render thread.
    #[cfg(windows)]
    #[test]
    fn forwarded_calls_reach_the_real_device_as_given() {
        forwarded_calls_through(false);
    }

    /// [`forwarded_calls_reach_the_real_device_as_given`] with the render thread: the same calls
    /// reach the real device in the same order, with the same data (the same digest), and the
    /// model answers the same.
    #[cfg(windows)]
    #[test]
    fn forwarded_calls_reach_the_real_device_as_given_from_the_render_thread() {
        forwarded_calls_through(true);
    }

    #[cfg(windows)]
    fn forwarded_calls_through(threaded: bool) {
        use super::super::d3d9real::test_finish;
        let mut s = scene([64, 16, 8, 8]);
        // Every call as given, repeats too (`NV_D3D9_REPEATS=keep`): what is left out by default
        // is pinned by `repeated_states_do_not_reach_the_real_device`.
        keep_repeats(&mut s.e, true);
        let (calls, backend) = stand_in(&mut s, threaded);
        let device = s.device;
        calls.record();
        assert_eq!(s.e.vcall(device, 4 * 41, &[]).u32(), D3D_OK);
        draw(&mut s, device, 0);
        test_finish(&mut s.e);
        let log = calls.take();
        assert_eq!(log[0], "BeginScene");
        let first: Vec<String> = log[1..]
            .iter()
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        let expected: Vec<String> = FIRST_DRAW
            .iter()
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        assert_eq!(first, expected);
        // Calls the model refuses or takes at their edges, then many draws.
        calls.record();
        let e = &mut s.e;
        let data = s.constants;
        let (t0, t1) = (s.textures[0], s.textures[1]);
        assert_eq!(
            e.vcall(device, 4 * 69, &[16, 1, 1]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 65, &[16, t0]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(
            e.vcall(device, 4 * 94, &[255, data, 2]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 109, &[223, data, 2]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(device, 4 * 94, &[3, 0, 1]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 94, &[3, data, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 94, &[0, data, 256]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 109, &[0, data + 4, 224]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 96, &[2, data + 8, 3]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 98, &[1, data + 12, 5]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 111, &[15, data, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 113, &[0, data, 16]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 113, &[1, data, 16]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 65, &[2, t1]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 65, &[2, t1]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 65, &[2, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 65, &[257, t0]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 67, &[1, 1, 4]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 67, &[8, 1, 4]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 100, &[1, 0, 0, 0]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 100, &[16, 0, 0, 0]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(device, 4 * 92, &[0]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 92, &[s.vertex_shaders[3]]).u32(),
            D3D_OK
        );
        // Transforms, the viewport, a material and a light, a clear and a draw from memory.
        assert_eq!(e.vcall(device, 4 * 44, &[256, data]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 44, &[3, data + 68]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(device, 4 * 44, &[4, data]).u32(),
            D3DERR_INVALIDCALL
        );
        let viewport = e.mem.alloc(24);
        for (i, w) in [8, 4, 600, 400, 0.25f32.to_bits(), 1f32.to_bits()]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(viewport + 4 * i as u32, w);
        }
        assert_eq!(e.vcall(device, 4 * 47, &[viewport]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 49, &[data + 20]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 51, &[1, data + 36]).u32(), D3D_OK);
        let rect = e.mem.alloc(16);
        e.mem.set_u32(rect + 8, 10);
        e.mem.set_u32(rect + 12, 12);
        let clear = [1, rect, 1, 0xff10_2030, 1f32.to_bits(), 0];
        assert_eq!(e.vcall(device, 4 * 43, &clear).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 83, &[4, 2, data + 2, 16]).u32(), D3D_OK);
        for i in 1..200 {
            draw(&mut s, device, i);
        }
        assert_eq!(s.e.vcall(device, 4 * 42, &[]).u32(), D3D_OK);
        test_finish(&mut s.e);
        let log = calls.take();
        assert_eq!(log.len(), 22 + 199 * 28 + 1);
        assert!(!log.iter().any(|l| l.contains("unexpected")));
        let digest = log.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, line| {
            line.bytes()
                .chain(*b"\n")
                .fold(h, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
        });
        if std::env::var_os("NV_D3D9_STUB_LOG").is_some() {
            for line in &log {
                eprintln!("{line}");
            }
        }
        assert_eq!(
            digest, 5_257_225_520_366_858_290,
            "the forwarded calls' digest"
        );
        assert_eq!(
            super::super::d3d9backend::stub::logged(&backend.lock().unwrap()),
            0
        );
        // What the model answers the game afterwards: its getters' answers and words, and the
        // objects' counts.
        let answers = model_answers(&mut s);
        if std::env::var_os("NV_D3D9_STUB_LOG").is_some() {
            eprintln!("{answers:08x?}");
        }
        let digest = answers.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &w| {
            (h ^ u64::from(w)).wrapping_mul(0x0100_0000_01b3)
        });
        assert_eq!(answers.len(), 2303);
        // The answers include the objects' addresses (GetTexture, GetStreamSource, ...), which
        // depend on what the layer allocates in the game's memory; the heap holds each block at its
        // exe pool's size (`engine_core::mem::block_bytes`), so a change there re-pins the digest.
        assert_eq!(
            digest, 6_478_585_233_084_394_086,
            "the model's answers' digest"
        );
    }

    /// By default a sampler state or a constant range set again to what it holds does not reach
    /// the real device (`skip_repeats`): the second of two identical draws sends its textures,
    /// render states, shaders, streams and the draw, not its sampler states or constants. A changed
    /// value, one register changed in a range, and a sampler state never set before still go, and
    /// the model answers the game the same as when every call goes.
    #[cfg(windows)]
    #[test]
    fn repeated_states_do_not_reach_the_real_device() {
        use super::super::d3d9real::test_finish;
        let mut s = scene([64, 16, 8, 8]);
        let (calls, _backend) = stand_in(&mut s, false);
        let device = s.device;
        assert_eq!(s.e.vcall(device, 4 * 41, &[]).u32(), D3D_OK);
        draw(&mut s, device, 0);
        test_finish(&mut s.e);
        calls.record();
        draw(&mut s, device, 0);
        test_finish(&mut s.e);
        let log = calls.take();
        let names: Vec<&str> = log
            .iter()
            .map(|l| l.split('(').next().unwrap_or(""))
            .collect();
        assert!(!names.contains(&"SetSamplerState"), "{log:?}");
        assert!(!names.iter().any(|n| n.contains("constant")), "{log:?}");
        for kept in [
            "SetVertexDeclaration",
            "SetVertexShader",
            "SetPixelShader",
            "SetTexture",
            "SetRenderState",
            "SetStreamSource",
            "SetIndices",
            "DrawIndexedPrimitive",
        ] {
            assert!(names.contains(&kept), "{kept} missing: {log:?}");
        }
        assert_eq!(log.len(), 28 - 4 - 12, "{log:?}");
        // A changed sampler value goes, and so does the same value set again after it changed.
        calls.record();
        let e = &mut s.e;
        assert_eq!(e.vcall(device, 4 * 69, &[0, 1, 7]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 69, &[0, 1, 7]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 69, &[0, 1, 1]).u32(), D3D_OK);
        // A sampler state the device never had set goes.
        assert_eq!(e.vcall(device, 4 * 69, &[2, 3, 1]).u32(), D3D_OK);
        // One register changed in a range: the whole range goes, as given.
        let data = e.mem.alloc(32);
        for i in 0..8 {
            e.mem.set_u32(data + 4 * i, 0x3f80_0000 + i);
        }
        assert_eq!(e.vcall(device, 4 * 94, &[60, data, 2]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 94, &[60, data, 2]).u32(), D3D_OK);
        e.mem.set_u32(data + 20, 0x4000_0000);
        assert_eq!(e.vcall(device, 4 * 94, &[60, data, 2]).u32(), D3D_OK);
        // Registers set before, then a range reaching one never set: it goes.
        assert_eq!(e.vcall(device, 4 * 94, &[61, data, 2]).u32(), D3D_OK);
        // A register never set, set to zeros (what the model's empty store holds): it goes, then not again.
        let zeros = e.mem.alloc(16);
        assert_eq!(e.vcall(device, 4 * 94, &[70, zeros, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 94, &[70, zeros, 1]).u32(), D3D_OK);
        test_finish(&mut s.e);
        let log: Vec<String> = calls
            .take()
            .iter()
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        assert_eq!(
            log,
            [
                "SetSamplerState(0, 1, 0x7)",
                "SetSamplerState(0, 1, 0x1)",
                "SetSamplerState(2, 3, 0x1)",
                "vertex_constant_f(60, [3f800000 3f800001 3f800002 3f800003 3f800004 3f800005 3f800006 3f800007], 2)",
                "vertex_constant_f(60, [3f800000 3f800001 3f800002 3f800003 3f800004 40000000 3f800006 3f800007], 2)",
                "vertex_constant_f(61, [3f800000 3f800001 3f800002 3f800003 3f800004 40000000 3f800006 3f800007], 2)",
                "vertex_constant_f(70, [00000000 00000000 00000000 00000000], 1)",
            ]
        );
        // The model holds what the game set, whatever was sent.
        let out = s.e.mem.alloc(32);
        assert_eq!(s.e.vcall(device, 4 * 68, &[0, 1, out]).u32(), D3D_OK);
        assert_eq!(s.e.mem.u32(out), 1);
        assert_eq!(s.e.vcall(device, 4 * 95, &[60, out, 1]).u32(), D3D_OK);
        assert_eq!(s.e.mem.u32(out + 4), 0x3f80_0001);
    }

    /// What one engine did over [`constant_sets_run`]: each call's answer, the stream's commands
    /// as the wire encodes them, and every constant register as the device's bindings hold it.
    type ConstantsRun = (Vec<u32>, Vec<u8>, Vec<Vec<u32>>);

    /// Drives a device through `steps` generated calls (seed `seed`): constant sets of all six
    /// kinds (ranges in and past the registers, null data, exact repeats, ranges that partly
    /// repeat), the data's words changed now and then, render states between them, and drawing cuts
    /// with sets from both sides; the constant sets in one pass (`NV_D3D9_ONE_PASS`) as `one_pass`
    /// says, repeats kept as `keep`.
    fn constant_sets_run(one_pass: bool, keep: bool, seed: u64, steps: u32) -> ConstantsRun {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::{binding, one_pass_for_tests};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        struct Wire(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Backend for Wire {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                d3d9_stream::wire::encode(&cmd, &mut self.0.lock().unwrap());
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let wire = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Wire(wire.clone()))),
        );
        keep_repeats(&mut e, keep);
        one_pass_for_tests(&mut e, one_pass);
        // xorshift64*: the same calls for both engines.
        let mut state = seed | 1;
        let mut next = move |n: u32| -> u32 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
        };
        const SLOTS: [u32; 6] = [94, 96, 98, 109, 111, 113];
        const REGISTERS: [u32; 6] = [256, 16, 16, 224, 16, 16];
        const VALUES: [u32; 5] = [0, 0x3f80_0000, 0x4000_0000, 0xbf80_0000, 7];
        let block = e.mem.alloc(4096 + 1024);
        for i in 0..(4096 + 1024) / 4 {
            e.mem.set_u32(block + 4 * i, VALUES[next(5) as usize]);
        }
        // Zeros never written: registers set for the first time to what the model's empty
        // store already holds (they must still go).
        let zeros = e.mem.alloc(4096);
        let mut answers = Vec::new();
        let mut last = None;
        let mut in_cut = false;
        for _ in 0..steps {
            let pick = next(100);
            let call = match pick {
                0..=69 => {
                    let k = next(6) as usize;
                    let start = next(REGISTERS[k] + 2);
                    let count = if next(50) == 0 { REGISTERS[k] } else { next(9) };
                    let data = match next(40) {
                        0 => 0,
                        1..=4 => zeros,
                        _ => block + 4 * next(256),
                    };
                    Some((SLOTS[k], [start, data, count]))
                }
                70..=84 => {
                    for _ in 0..1 + next(4) {
                        e.mem
                            .set_u32(block + 4 * next(1024 + 256), VALUES[next(5) as usize]);
                    }
                    None
                }
                85..=91 => {
                    let (state, value) = (next(200), next(3));
                    answers.push(e.vcall(dev, 4 * 57, &[state, value]).u32());
                    None
                }
                92..=96 => last,
                _ => {
                    if in_cut {
                        draw_join(&mut e);
                    } else {
                        assert!(draw_cut(&mut e, dev));
                    }
                    in_cut = !in_cut;
                    None
                }
            };
            if let Some((slot, args)) = call {
                let answer = if in_cut && next(2) == 0 {
                    as_drawing_side(|| e.vcall(dev, 4 * slot, &args).u32())
                } else {
                    e.vcall(dev, 4 * slot, &args).u32()
                };
                answers.push(answer);
                last = Some((slot, args));
            }
        }
        if in_cut {
            draw_join(&mut e);
        }
        let mut registers = Vec::new();
        for (k, count) in REGISTERS.iter().enumerate() {
            for r in 0..*count {
                registers.push(binding(&mut e, dev, &format!("constant {k} {r}")));
            }
        }
        let bytes = wire.lock().unwrap().clone();
        (answers, bytes, registers)
    }

    /// The constant sets in one pass (`NV_D3D9_ONE_PASS`, on by default) against the model then
    /// the forwarding as two steps, over generated calls with repeats left out and kept: the same
    /// answers, the same commands to the backend byte for byte, and the same registers in the
    /// model.
    #[test]
    fn constant_sets_in_one_pass_match_the_two_steps() {
        for keep in [false, true] {
            for seed in [1, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
                let two = constant_sets_run(false, keep, seed, 3000);
                let one = constant_sets_run(true, keep, seed, 3000);
                assert_eq!(one.0, two.0, "answers, keep {keep}, seed {seed:#x}");
                assert_eq!(one.2, two.2, "registers, keep {keep}, seed {seed:#x}");
                assert!(
                    one.1 == two.1,
                    "the stream's bytes differ (keep {keep}, seed {seed:#x}): {} against {}",
                    one.1.len(),
                    two.1.len()
                );
                // The run reached what it is for: sets sent, sets left out, sets refused.
                assert!(two.1.len() > 10_000, "{}", two.1.len());
                assert!(two.0.contains(&D3DERR_INVALIDCALL));
            }
        }
    }

    /// One constant set in one pass, by hand: sent once, left out when repeated, sent again when a
    /// word changes; refused (nothing sent, nothing kept) past the registers.
    #[test]
    fn a_constant_set_in_one_pass_sends_what_the_two_steps_send() {
        use super::super::d3d9resource::{binding, one_pass_for_tests};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        type Sent = std::sync::Arc<std::sync::Mutex<Vec<(u8, u32, u32, Vec<u32>)>>>;
        struct Log(Sent);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                if let Cmd::SetConstants {
                    kind,
                    start,
                    count,
                    data,
                    ..
                } = cmd
                {
                    let words = data
                        .bytes()
                        .chunks(4)
                        .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                        .collect();
                    self.0.lock().unwrap().push((kind, start, count, words));
                }
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let sent: Sent = Default::default();
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Log(sent.clone()))),
        );
        keep_repeats(&mut e, false);
        one_pass_for_tests(&mut e, true);
        let data = e.mem.alloc(32);
        for i in 0..8 {
            e.mem.set_u32(data + 4 * i, 0x3f80_0000 + i);
        }
        assert_eq!(e.vcall(dev, 4 * 109, &[3, data, 2]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 109, &[3, data, 2]).u32(), D3D_OK);
        e.mem.set_u32(data + 4, 9);
        assert_eq!(e.vcall(dev, 4 * 109, &[3, data, 2]).u32(), D3D_OK);
        // Booleans: one word a register, packed.
        assert_eq!(e.vcall(dev, 4 * 113, &[14, data, 2]).u32(), D3D_OK);
        // A register never set, set to zeros (what the model's empty store holds): it goes once.
        let zeros = e.mem.alloc(16);
        assert_eq!(e.vcall(dev, 4 * 94, &[70, zeros, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 94, &[70, zeros, 1]).u32(), D3D_OK);
        // Past the pixel float registers (224): refused.
        assert_eq!(
            e.vcall(dev, 4 * 109, &[223, data, 2]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(dev, 4 * 109, &[0, 0, 1]).u32(), D3DERR_INVALIDCALL);
        let first: Vec<u32> = (0..8).map(|i| 0x3f80_0000 + i).collect();
        let mut changed = first.clone();
        changed[1] = 9;
        assert_eq!(
            *sent.lock().unwrap(),
            [
                (3, 3, 2, first),
                (3, 3, 2, changed),
                (5, 14, 2, vec![0x3f80_0000, 9]),
                (0, 70, 1, vec![0; 4]),
            ]
        );
        assert_eq!(
            binding(&mut e, dev, "constant 3 4"),
            [0x3f80_0004, 0x3f80_0005, 0x3f80_0006, 0x3f80_0007, 1]
        );
        assert_eq!(binding(&mut e, dev, "constant 5 15"), [9, 0, 0, 0, 1]);
        assert_eq!(binding(&mut e, dev, "constant 3 223"), [0, 0, 0, 0, 0]);
    }

    /// Every render, texture stage and sampler state of `dev` as main's device holds it, then as
    /// the drawing side's copy holds it (only while a cut is open).
    fn state_tables(e: &mut Engine, dev: u32) -> Vec<Option<u32>> {
        let objects = &device!(e).device_objects;
        let mut out = Vec::new();
        for d in [objects.devices.get(&dev), objects.draw_devices.get(&dev)]
            .into_iter()
            .flatten()
        {
            out.extend_from_slice(&d.render_states.0[..]);
            out.extend_from_slice(&d.stage_states.0[..]);
            out.extend_from_slice(&d.sampler_states.0[..]);
        }
        out
    }

    /// What one engine did over [`state_sets_run`]: each call's answer, the stream's commands as
    /// the wire encodes them, and the state tables ([`state_tables`]) before each join and at the
    /// end.
    type StatesRun = (Vec<u32>, Vec<u8>, Vec<Vec<Option<u32>>>);

    /// Drives a device through `steps` generated calls (seed `seed`): render states, texture stage
    /// states (stages 8 and 9 refused) and sampler states (samplers past the named ones refused),
    /// few values so that many sets repeat, exact repeats of the last call, constant sets between
    /// them, and drawing cuts with sets from both sides; the state sets in one pass
    /// (`NV_D3D9_ONE_PASS`) as `one_pass` says, repeats kept as `keep`.
    fn state_sets_run(one_pass: bool, keep: bool, seed: u64, steps: u32) -> StatesRun {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::one_pass_for_tests;
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        struct Wire(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Backend for Wire {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                d3d9_stream::wire::encode(&cmd, &mut self.0.lock().unwrap());
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let wire = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Wire(wire.clone()))),
        );
        keep_repeats(&mut e, keep);
        one_pass_for_tests(&mut e, one_pass);
        // xorshift64*: the same calls for both engines.
        let mut state = seed | 1;
        let mut next = move |n: u32| -> u32 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
        };
        const SAMPLERS: [u32; 8] = [0, 1, 7, 15, 16, 256, 260, 261];
        const VALUES: [u32; 4] = [0, 1, 2, 0x3f80_0000];
        let data = e.mem.alloc(64);
        e.mem.set_u32(data, 0x3f80_0000);
        let mut answers = Vec::new();
        let mut tables = Vec::new();
        let mut last = None;
        let mut in_cut = false;
        for _ in 0..steps {
            let call = match next(100) {
                0..=29 => Some((57, [next(210), VALUES[next(4) as usize], 0])),
                30..=54 => Some((67, [next(10), 1 + next(32), VALUES[next(4) as usize]])),
                55..=84 => Some((
                    69,
                    [
                        SAMPLERS[next(8) as usize],
                        1 + next(13),
                        VALUES[next(4) as usize],
                    ],
                )),
                85..=87 => Some((94, [next(8), data, 1])),
                88..=95 => last,
                _ => {
                    if in_cut {
                        tables.push(state_tables(&mut e, dev));
                        draw_join(&mut e);
                    } else {
                        assert!(draw_cut(&mut e, dev));
                    }
                    in_cut = !in_cut;
                    None
                }
            };
            if let Some((slot, args)) = call {
                let args = if slot == 57 { &args[..2] } else { &args[..] };
                let answer = if in_cut && next(2) == 0 {
                    as_drawing_side(|| e.vcall(dev, 4 * slot, args).u32())
                } else {
                    e.vcall(dev, 4 * slot, args).u32()
                };
                answers.push(answer);
                last = call;
            }
        }
        if in_cut {
            tables.push(state_tables(&mut e, dev));
            draw_join(&mut e);
        }
        tables.push(state_tables(&mut e, dev));
        let bytes = wire.lock().unwrap().clone();
        (answers, bytes, tables)
    }

    /// The render, texture stage and sampler state sets in one pass (`NV_D3D9_ONE_PASS`, on by
    /// default) against the model then the forwarding as two steps, over generated calls with
    /// repeats left out and kept: the same answers, the same commands to the backend byte for
    /// byte, and the same states in main's device and the drawing side's copy.
    #[test]
    fn state_sets_in_one_pass_match_the_two_steps() {
        for seed in [1, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
            let mut lengths = Vec::new();
            for keep in [false, true] {
                let two = state_sets_run(false, keep, seed, 3000);
                let one = state_sets_run(true, keep, seed, 3000);
                assert_eq!(one.0, two.0, "answers, keep {keep}, seed {seed:#x}");
                assert!(
                    one.2 == two.2,
                    "the states differ (keep {keep}, seed {seed:#x})"
                );
                assert!(
                    one.1 == two.1,
                    "the stream's bytes differ (keep {keep}, seed {seed:#x}): {} against {}",
                    one.1.len(),
                    two.1.len()
                );
                // The run reached what it is for: sets refused, cuts made.
                assert!(two.0.contains(&D3DERR_INVALIDCALL));
                assert!(two.2.len() > 10, "{}", two.2.len());
                lengths.push(two.1.len());
            }
            // Sampler states set again were left out unless kept.
            assert!(lengths[0] < lengths[1], "{lengths:?}");
        }
    }

    /// The state sets in one pass, by hand: a render or texture stage state set again still goes,
    /// a sampler state set again does not (unless it changed); a stage or sampler past the named
    /// ones is refused and nothing goes; the getters answer what was set; and a state main sets
    /// while a cut is open keeps main's value at the join.
    #[test]
    fn a_state_set_in_one_pass_sends_what_the_two_steps_send() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::one_pass_for_tests;
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        type Sent = std::sync::Arc<std::sync::Mutex<Vec<(char, u32, u32, u32)>>>;
        struct Log(Sent);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                let call = match cmd {
                    Cmd::SetRenderState { state, value, .. } => ('r', state, 0, value),
                    Cmd::SetTextureStageState {
                        stage, kind, value, ..
                    } => ('t', stage, kind, value),
                    Cmd::SetSamplerState {
                        sampler,
                        kind,
                        value,
                        ..
                    } => ('s', sampler, kind, value),
                    _ => return Reply::None,
                };
                self.0.lock().unwrap().push(call);
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let sent: Sent = Default::default();
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Log(sent.clone()))),
        );
        keep_repeats(&mut e, false);
        one_pass_for_tests(&mut e, true);
        for _ in 0..2 {
            assert_eq!(e.vcall(dev, 4 * 57, &[7, 1]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 67, &[1, 4, 2]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 69, &[256, 5, 3]).u32(), D3D_OK);
        }
        assert_eq!(e.vcall(dev, 4 * 69, &[256, 5, 0]).u32(), D3D_OK);
        // A sampler state never set before, set to zero: it goes.
        assert_eq!(e.vcall(dev, 4 * 69, &[3, 1, 0]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 67, &[8, 4, 2]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(dev, 4 * 69, &[16, 5, 3]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(
            *sent.lock().unwrap(),
            [
                ('r', 7, 0, 1),
                ('t', 1, 4, 2),
                ('s', 256, 5, 3),
                ('r', 7, 0, 1),
                ('t', 1, 4, 2),
                ('s', 256, 5, 0),
                ('s', 3, 1, 0),
            ]
        );
        let out = e.mem.alloc(4);
        assert_eq!(e.vcall(dev, 4 * 58, &[7, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 1);
        assert_eq!(e.vcall(dev, 4 * 66, &[1, 4, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 2);
        assert_eq!(e.vcall(dev, 4 * 68, &[256, 5, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 0);
        // A cut: main sets render state 7, the drawing side sets 7 and 8: main's 7 and the
        // drawing side's 8 hold after the join.
        assert!(draw_cut(&mut e, dev));
        assert_eq!(e.vcall(dev, 4 * 57, &[7, 5]).u32(), D3D_OK);
        as_drawing_side(|| {
            assert_eq!(e.vcall(dev, 4 * 57, &[7, 6]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 57, &[8, 6]).u32(), D3D_OK);
        });
        draw_join(&mut e);
        assert_eq!(e.vcall(dev, 4 * 58, &[7, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 5);
        assert_eq!(e.vcall(dev, 4 * 58, &[8, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 6);
    }

    /// The textures: each one's address, references and samplers holding it (address order), then
    /// each sampler's texture on main's device and on the drawing side's copy (while a cut is
    /// open).
    fn textures_held(e: &mut Engine, dev: u32) -> Vec<u32> {
        let objects = &device!(e).device_objects;
        let mut textures: Vec<_> = objects
            .textures
            .iter()
            .map(|(a, t)| [*a, t.references, t.bound])
            .collect();
        textures.sort_unstable();
        let mut out: Vec<u32> = textures.into_iter().flatten().collect();
        for d in [objects.devices.get(&dev), objects.draw_devices.get(&dev)]
            .into_iter()
            .flatten()
        {
            let mut bound: Vec<_> = d.textures.iter().map(|(s, t)| [*s, *t]).collect();
            bound.sort_unstable();
            out.push(u32::MAX);
            out.extend(bound.into_iter().flatten());
        }
        out
    }

    /// A device for [`binding_sets_run`] and the hand test: six managed textures, four vertex
    /// buffers and an index buffer made before the stream (so their making is not in it), then the
    /// wire stream (`wire`, the commands as `d3d9_stream::wire` encodes them) with every object
    /// forwarded (so an object's end is a command too), the FVF, the index buffer, `vertex[0]` on
    /// stream 0 and a scene begun; the sets and draws in one pass as `one_pass` says.
    #[allow(clippy::type_complexity)]
    fn binding_device(
        one_pass: bool,
        wire: Box<dyn d3d9_stream::Backend>,
    ) -> (Engine, u32, Vec<u32>, Vec<u32>, u32) {
        use super::super::d3d9resource::one_pass_for_tests;
        let (mut e, dev) = texture_device(Store::Host);
        let out = e.mem.alloc(4);
        let textures: Vec<u32> = (0..6)
            .map(|_| new_texture(&mut e, dev, [4, 4, 1, 0, A8R8G8B8, 1]))
            .collect();
        let make = |e: &mut Engine, slot: u32, [a, b, c, d]: [u32; 4]| {
            assert_eq!(e.vcall(dev, 4 * slot, &[a, b, c, d, out, 0]).u32(), D3D_OK);
            e.mem.u32(out)
        };
        let vertex: Vec<u32> = (0..4)
            .map(|_| make(&mut e, 26, [64, 0, 0x142, 1]))
            .collect();
        let index = make(&mut e, 27, [12, 0, 101, 1]);
        super::super::d3d9real::test_stream(&mut e, dev, d3d9_stream::Stream::direct(wire));
        for &o in textures.iter().chain(&vertex).chain([&index]) {
            super::super::d3d9real::test_forwarded(&mut e, o);
        }
        one_pass_for_tests(&mut e, one_pass);
        assert_eq!(e.vcall(dev, 4 * 89, &[0x142]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 104, &[index]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 100, &[0, vertex[0], 0, 16]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 41, &[]).u32(), D3D_OK);
        (e, dev, textures, vertex, index)
    }

    /// What one engine did over [`binding_sets_run`]: each call's answer, the stream's commands as
    /// the wire encodes them, and what the model held (textures, buffers, streams) before each
    /// join and at the end.
    type BindingsRun = (Vec<u32>, Vec<u8>, Vec<Vec<u32>>);

    /// Drives a device ([`binding_device`]) through `steps` generated calls (seed `seed`):
    /// `SetTexture` (samplers past the named ones refused, null), `SetStreamSource` (streams past
    /// 15 and index buffers refused, null on streams other than 0, the same buffer with another
    /// offset), `DrawPrimitive` and `DrawIndexedPrimitive`, the program letting go of textures and
    /// buffers (so a later set ends them: their end, then the command), exact repeats, and drawing
    /// cuts with calls from both sides; the sets and draws in one pass (`NV_D3D9_ONE_PASS`) as
    /// `one_pass` says.
    fn binding_sets_run(one_pass: bool, seed: u64, steps: u32) -> BindingsRun {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::held_for_tests;
        use d3d9_stream::{Backend, Cmd, Data, Reply};
        struct Wire(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Backend for Wire {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                d3d9_stream::wire::encode(&cmd, &mut self.0.lock().unwrap());
                Reply::None
            }
        }
        let wire = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let (mut e, dev, mut textures, mut vertex, index) =
            binding_device(one_pass, Box::new(Wire(wire.clone())));
        // Stream 0 always holds a buffer (a draw without one is not provided): `keep`, which the
        // program never lets go of, or another set over it.
        let keep = vertex[0];
        // xorshift64*: the same calls for both engines.
        let mut state = seed | 1;
        let mut next = move |n: u32| -> u32 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
        };
        const SAMPLERS: [u32; 6] = [0, 1, 2, 15, 16, 256];
        const STREAMS: [u32; 5] = [0, 1, 2, 15, 16];
        let mut answers = Vec::new();
        let mut held = Vec::new();
        let mut last: Option<(u32, [u32; 6])> = None;
        let mut in_cut = false;
        for _ in 0..steps {
            let call = match next(100) {
                0..=29 => {
                    let t = match next(8) {
                        0 => 0,
                        _ => textures[next(textures.len() as u32) as usize],
                    };
                    Some((65, [SAMPLERS[next(6) as usize], t, 0, 0, 0, 0]))
                }
                30..=54 => {
                    let stream = STREAMS[next(5) as usize];
                    let buffer = match next(10) {
                        0 if stream != 0 => 0,
                        1 => index,
                        2 => keep,
                        _ => vertex[next(vertex.len() as u32) as usize],
                    };
                    Some((100, [stream, buffer, 4 * next(3), 16, 0, 0]))
                }
                55..=64 => Some((81, [1 + next(6), next(4), 1 + next(3), 0, 0, 0])),
                65..=74 => Some((82, [2 + next(5), 0, 0, 4, next(3), 1])),
                75..=79 => {
                    // The program lets go of a texture or a buffer, and sets it no more.
                    if next(2) == 0 && textures.len() > 2 {
                        let t = textures.swap_remove(next(textures.len() as u32) as usize);
                        answers.push(e.vcall(t, 4 * 2, &[]).u32());
                    } else if vertex.len() > 2 {
                        let b = vertex.swap_remove(1 + next(vertex.len() as u32 - 1) as usize);
                        answers.push(e.vcall(b, 4 * 2, &[]).u32());
                    }
                    last = None;
                    None
                }
                80..=93 => last,
                _ => {
                    if in_cut {
                        held.push(textures_held(&mut e, dev));
                        held.push(held_for_tests(&mut e));
                        draw_join(&mut e);
                    } else {
                        assert!(draw_cut(&mut e, dev));
                    }
                    in_cut = !in_cut;
                    None
                }
            };
            if let Some((slot, args)) = call {
                let n = match slot {
                    65 => 2,
                    81 => 3,
                    100 => 4,
                    _ => 6,
                };
                let answer = if in_cut && next(2) == 0 {
                    as_drawing_side(|| e.vcall(dev, 4 * slot, &args[..n]).u32())
                } else {
                    e.vcall(dev, 4 * slot, &args[..n]).u32()
                };
                answers.push(answer);
                last = call;
            }
        }
        if in_cut {
            held.push(textures_held(&mut e, dev));
            held.push(held_for_tests(&mut e));
            draw_join(&mut e);
        }
        held.push(textures_held(&mut e, dev));
        held.push(held_for_tests(&mut e));
        let bytes = wire.lock().unwrap().clone();
        (answers, bytes, held)
    }

    /// `SetTexture`, `SetStreamSource` and the draws in one pass (`NV_D3D9_ONE_PASS`, on by
    /// default) against the model then the forwarding as two steps, over generated calls: the same
    /// answers, the same commands to the backend byte for byte (objects' ends included), and the
    /// same textures, buffers, counts and streams in the model.
    #[test]
    fn binding_sets_and_draws_in_one_pass_match_the_two_steps() {
        for seed in [1, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
            let two = binding_sets_run(false, seed, 3000);
            let one = binding_sets_run(true, seed, 3000);
            assert_eq!(one.0, two.0, "answers, seed {seed:#x}");
            assert!(
                one.2 == two.2,
                "what the model holds differs (seed {seed:#x})"
            );
            assert!(
                one.1 == two.1,
                "the stream's bytes differ (seed {seed:#x}): {} against {}",
                one.1.len(),
                two.1.len()
            );
            // The run reached what it is for: calls refused, cuts made.
            assert!(two.0.contains(&D3DERR_INVALIDCALL));
            assert!(two.2.len() > 20, "{}", two.2.len());
        }
    }

    /// `SetTexture` and `SetStreamSource` in one pass, by hand: each set sent; a texture or a
    /// buffer the program let go of ends when the device lets go of it, and its end reaches the
    /// backend before the set that replaced it; refused calls send nothing; the draws are sent.
    #[test]
    fn a_binding_set_in_one_pass_sends_what_the_two_steps_send() {
        use d3d9_stream::{Backend, Cmd, Data, Reply};
        type Sent = std::sync::Arc<std::sync::Mutex<Vec<String>>>;
        struct Log(Sent);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                let line = match cmd {
                    Cmd::SetTexture {
                        sampler, texture, ..
                    } => format!("texture {sampler} {texture:#x}"),
                    Cmd::SetStreamSource {
                        stream,
                        buffer,
                        offset,
                        ..
                    } => format!("stream {stream} {buffer:#x} {offset}"),
                    Cmd::Destroy { object } => format!("destroy {object:#x}"),
                    Cmd::DrawPrimitive { .. } => "draw".into(),
                    Cmd::DrawIndexedPrimitive { .. } => "indexed draw".into(),
                    _ => return Reply::None,
                };
                self.0.lock().unwrap().push(line);
                Reply::None
            }
        }
        let sent: Sent = Default::default();
        let (mut e, dev, textures, vertex, index) =
            binding_device(true, Box::new(Log(sent.clone())));
        sent.lock().unwrap().clear();
        let (t0, t1, v1) = (textures[0], textures[1], vertex[1]);
        assert_eq!(e.vcall(dev, 4 * 65, &[0, t0]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 65, &[0, t0]).u32(), D3D_OK);
        // The program lets go of t0 while sampler 0 holds it: it lives until replaced.
        assert_eq!(e.vcall(t0, 4 * 2, &[]).u32(), 0);
        assert_eq!(e.vcall(dev, 4 * 65, &[0, t1]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 65, &[16, t1]).u32(), D3DERR_INVALIDCALL);
        assert_eq!(e.vcall(dev, 4 * 100, &[1, v1, 8, 16]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 100, &[1, v1, 12, 16]).u32(), D3D_OK);
        assert_eq!(e.vcall(v1, 4 * 2, &[]).u32(), 0);
        assert_eq!(e.vcall(dev, 4 * 100, &[1, 0, 0, 0]).u32(), D3D_OK);
        assert_eq!(
            e.vcall(dev, 4 * 100, &[16, v1, 0, 16]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(
            e.vcall(dev, 4 * 100, &[2, index, 0, 16]).u32(),
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.vcall(dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 82, &[4, 0, 0, 4, 0, 1]).u32(), D3D_OK);
        assert_eq!(
            *sent.lock().unwrap(),
            [
                format!("texture 0 {t0:#x}"),
                format!("texture 0 {t0:#x}"),
                format!("destroy {t0:#x}"),
                format!("texture 0 {t1:#x}"),
                format!("stream 1 {v1:#x} 8"),
                format!("stream 1 {v1:#x} 12"),
                format!("destroy {v1:#x}"),
                "stream 1 0x0 0".to_string(),
                "draw".to_string(),
                "indexed draw".to_string(),
            ]
        );
        let out = e.mem.alloc(12);
        assert_eq!(e.vcall(dev, 4 * 64, &[0, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), t1);
        assert_eq!(
            e.vcall(dev, 4 * 101, &[1, out, out + 4, out + 8]).u32(),
            D3D_OK
        );
        assert_eq!([e.mem.u32(out), e.mem.u32(out + 4)], [0, 0]);
    }

    /// What one engine did over [`writer_run`]: each call's answer, the stream's bytes, what the
    /// model holds (states, textures, buffers, streams, constant registers) at the end, and how
    /// many device calls went directly.
    type WriterRun = (Vec<u32>, Vec<u8>, Vec<Vec<u32>>, u64);

    /// Drives a device ([`binding_device`], stepped threads, direct calls on) through `steps`
    /// generated calls (seed `seed`) of every kind the typed draw code's writer takes (render,
    /// stage and sampler states, textures, stream sources, both draws, float constants of both
    /// kinds, the integer ones beside them), refused ones among them: through the writer's
    /// functions (`engine_core::real_threads::device_set_render_state` and its kin) when `writer`,
    /// else through `device_vcall` with the same words.
    fn writer_run(writer: bool, seed: u64, steps: u32) -> WriterRun {
        use super::super::d3d9resource::{binding, held_for_tests};
        use d3d9_stream::{Backend, Cmd, Data, Reply};
        use engine_core::real_threads as rt;
        struct Wire(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Backend for Wire {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                d3d9_stream::wire::encode(&cmd, &mut self.0.lock().unwrap());
                Reply::None
            }
        }
        let wire = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let (mut e, dev, textures, vertex, index) =
            binding_device(true, Box::new(Wire(wire.clone())));
        let data = e.mem.alloc(16 * 64);
        for i in 0..4 * 64 {
            e.mem.set_u32(
                data + 4 * i,
                [0, 0x3f80_0000, 7, 0xbf80_0000][(i % 7 % 4) as usize],
            );
        }
        rt::force_direct_for_tests();
        assert!(rt::direct_begin(&e));
        let before = rt::direct_calls();
        // xorshift64*: the same calls for both engines.
        let mut state = seed | 1;
        let mut next = move |n: u32| -> u32 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
        };
        let mut answers = Vec::new();
        for _ in 0..steps {
            let v = [0, 1, 2, 0x3f80_0000][next(4) as usize];
            let (slot, args): (u32, Vec<u32>) = match next(10) {
                0 => (0xe4, vec![next(210), v]),
                1 => (0x10c, vec![next(10), 1 + next(32), v]),
                2 => (
                    0x114,
                    vec![[0, 1, 15, 16, 256][next(5) as usize], 1 + next(13), v],
                ),
                3 => {
                    let t = [0, textures[next(6) as usize]][usize::from(next(8) != 0)];
                    (0x104, vec![[0, 1, 16][next(3) as usize], t])
                }
                4 => {
                    let b = [vertex[next(4) as usize], index][usize::from(next(8) == 0)];
                    (0x190, vec![next(17), b, 4 * next(2), 16])
                }
                5 => (0x144, vec![1 + next(6), next(4), 1 + next(3)]),
                6 => (0x148, vec![2 + next(5), 0, 0, 4, next(3), 1]),
                7 => (0x178, vec![next(260), data + 16 * next(8), 1 + next(4)]),
                8 => (0x1b4, vec![next(230), data + 16 * next(8), 1 + next(4)]),
                _ => (0x180, vec![next(17), data, 1 + next(2)]),
            };
            let a = &args;
            let ret = if !writer {
                rt::device_vcall(&mut e, dev, slot, a)
            } else {
                match slot {
                    0xe4 => rt::device_set_render_state(&mut e, dev, a[0], a[1]),
                    0x10c => rt::device_set_stage_state(&mut e, dev, a[0], a[1], a[2]),
                    0x114 => rt::device_set_sampler_state(&mut e, dev, a[0], a[1], a[2]),
                    0x104 => rt::device_set_texture(&mut e, dev, a[0], a[1]),
                    0x190 => rt::device_set_stream_source(&mut e, dev, a[0], a[1], a[2], a[3]),
                    0x144 => rt::device_draw_primitive(&mut e, dev, a[0], a[1], a[2]),
                    0x148 => rt::device_draw_indexed_primitive(
                        &mut e, dev, a[0], a[1], a[2], a[3], a[4], a[5],
                    ),
                    _ => rt::device_set_constants(&mut e, dev, slot, a[0], a[1], a[2]),
                }
            };
            answers.push(ret.u32());
        }
        let calls = rt::direct_calls() - before;
        rt::direct_end();
        let mut held = vec![
            state_tables(&mut e, dev)
                .iter()
                .map(|s| s.unwrap_or(u32::MAX))
                .collect(),
            textures_held(&mut e, dev),
            held_for_tests(&mut e),
        ];
        for (k, count) in [(0, 256), (1, 16), (3, 224)] {
            for r in 0..count {
                held.push(binding(&mut e, dev, &format!("constant {k} {r}")));
            }
        }
        let bytes = wire.lock().unwrap().clone();
        (answers, bytes, held, calls)
    }

    /// The typed draw code's writer against `device_vcall` (stepped threads, direct calls on):
    /// over generated calls of every kind it takes, the same answers, the same commands to the
    /// backend byte for byte, the same model state and the same count of direct calls.
    #[test]
    fn the_writer_matches_device_calls_by_slot() {
        for seed in [1, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
            let by_slot = writer_run(false, seed, 2000);
            let writer = writer_run(true, seed, 2000);
            assert_eq!(writer.0, by_slot.0, "answers, seed {seed:#x}");
            assert!(writer.2 == by_slot.2, "the model differs (seed {seed:#x})");
            assert!(
                writer.1 == by_slot.1,
                "the stream's bytes differ (seed {seed:#x}): {} against {}",
                writer.1.len(),
                by_slot.1.len()
            );
            assert_eq!(writer.3, by_slot.3, "direct calls, seed {seed:#x}");
            assert_eq!(by_slot.3, 2000, "every call went directly");
            assert!(by_slot.0.contains(&D3DERR_INVALIDCALL));
            assert!(by_slot.1.len() > 10_000, "{}", by_slot.1.len());
        }
    }

    /// Calls the writer must not take: a device vtable word replaced (as a mod's hook does) sends
    /// `SetRenderState` to what the word names, at the very next call and back to the layer's own
    /// once the word is put back; a function registered over the layer's at the slot's address (as
    /// a wrap does) runs in its place; with direct calls off the call goes by the vtable.
    #[test]
    fn the_writer_sends_replaced_slots_where_they_point() {
        use engine_core::real_threads as rt;
        use std::sync::atomic::{AtomicU32, Ordering};
        static HOOKED: AtomicU32 = AtomicU32::new(0);
        let (mut e, dev) = texture_device(Store::Host);
        let hook: crate::AbiFn = |_, a| {
            HOOKED.fetch_add(a[2], Ordering::Relaxed);
            engine_core::abi::Ret::default()
        };
        let elsewhere = CODE_BASE + 0xf000;
        e.register(elsewhere, hook);
        rt::force_direct_for_tests();
        assert!(rt::direct_begin(&e));
        let table = e.mem.u32(dev);
        let word = table + 0xe4;
        assert_eq!(e.mem.u32(word), DEVICE_CODE + 0xe4);
        assert_eq!(rt::device_set_render_state(&mut e, dev, 7, 1).u32(), D3D_OK);
        assert_eq!(render_state(&mut e, dev, 7), 1);
        // A hook in the vtable: the hook gets the call, the model does not.
        e.mem.set_u32(word, elsewhere);
        assert_eq!(rt::device_set_render_state(&mut e, dev, 7, 5).u32(), 0);
        assert_eq!(HOOKED.load(Ordering::Relaxed), 5);
        assert_eq!(render_state(&mut e, dev, 7), 1);
        e.mem.set_u32(word, DEVICE_CODE + 0xe4);
        assert_eq!(rt::device_set_render_state(&mut e, dev, 7, 2).u32(), D3D_OK);
        assert_eq!(render_state(&mut e, dev, 7), 2);
        // A function registered over the layer's at the slot's address.
        e.register(DEVICE_CODE + 0xe4, hook);
        assert_eq!(rt::device_set_render_state(&mut e, dev, 7, 3).u32(), 0);
        assert_eq!(HOOKED.load(Ordering::Relaxed), 8);
        assert_eq!(render_state(&mut e, dev, 7), 2);
        rt::direct_end();
        // Direct calls off: by the vtable (still the registered function).
        assert_eq!(rt::device_set_render_state(&mut e, dev, 7, 4).u32(), 0);
        assert_eq!(HOOKED.load(Ordering::Relaxed), 12);
    }

    /// With real threads (direct calls on, under a device lock the caller holds, as
    /// `direct_device_calls_under_a_held_device_lock_answer_the_same`): the writer's calls answer
    /// and change the model as the calls by slot do.
    #[test]
    fn the_writer_with_real_threads_answers_the_same() {
        use engine_core::real_threads as rt;
        let (mut e, dev) = texture_device(Store::Host);
        rt::start(&mut e).expect("real threads on");
        rt::force_direct_for_tests();
        assert!(rt::direct_begin(&e));
        let before = rt::direct_calls();
        {
            let _device = rt::device_guard(&e);
            assert_eq!(rt::device_set_render_state(&mut e, dev, 8, 2).u32(), D3D_OK);
            assert_eq!(
                rt::device_set_sampler_state(&mut e, dev, 16, 1, 1).u32(),
                D3DERR_INVALIDCALL
            );
            assert_eq!(
                rt::device_set_sampler_state(&mut e, dev, 1, 1, 3).u32(),
                D3D_OK
            );
            let out = e.mem.alloc(4);
            assert_eq!(
                rt::device_vcall(&mut e, dev, 4 * 58, &[8, out]).u32(),
                D3D_OK
            );
            assert_eq!(e.mem.u32(out), 2);
            assert_eq!(
                rt::device_vcall(&mut e, dev, 4 * 68, &[1, 1, out]).u32(),
                D3D_OK
            );
            assert_eq!(e.mem.u32(out), 3);
        }
        assert_eq!(rt::direct_calls() - before, 5);
        rt::direct_end();
        assert!(!rt::direct_holds() && !rt::device_lock_held(&e));
    }

    /// With real threads, every registration after the start goes on the list each game thread
    /// takes in: the first buffer and the first event query register their slots, later ones nothing.
    #[test]
    fn buffers_and_queries_made_after_the_start_register_their_slots_once() {
        use engine_core::real_threads as rt;
        let (mut e, dev) = texture_device(Store::Host);
        d3d9::load_adapter_table(&mut e, &(test_table() + "\nCreateQuery\t8\t0"));
        rt::start(&mut e).expect("real threads on");
        let out = e.mem.alloc(4);
        let make = |e: &mut Engine, slot: u32, args: &[u32]| {
            let _device = rt::device_guard(e);
            assert_eq!(e.vcall(dev, 4 * slot, args).u32(), D3D_OK);
            rt::late_registrations_for_tests(e)
        };
        let buffer = [64, 0, 0x142, 1, out, 0];
        let query = [8, out];
        let start = rt::late_registrations_for_tests(&e);
        let after_buffer = make(&mut e, 26, &buffer);
        assert!(after_buffer > start, "the first buffer registers its slots");
        let after_query = make(&mut e, 118, &query);
        assert!(
            after_query > after_buffer,
            "the first query registers its slots"
        );
        for _ in 0..2 {
            assert_eq!(make(&mut e, 26, &buffer), after_query, "a later buffer");
            assert_eq!(make(&mut e, 118, &query), after_query, "a later query");
        }
    }

    /// The scene's device state as the game can read it back: each getter's answer and the
    /// words it writes, and each object's reference count (`AddRef` then `Release`).
    #[cfg(windows)]
    fn model_answers(s: &mut Scene) -> Vec<u32> {
        let device = s.device;
        let e = &mut s.e;
        let out = e.mem.alloc(0x1000);
        let mut answers = Vec::new();
        let mut get = |e: &mut Engine, slot: u32, args: &[u32], words: u32| {
            e.mem.zero(out, 4 * words);
            answers.push(e.vcall(device, 4 * slot, args).u32());
            answers.extend((0..words).map(|i| e.mem.u32(out + 4 * i)));
        };
        for state in [7, 14, 22, 27] {
            get(e, 58, &[state, out], 1);
        }
        for (sampler, kind) in [(0, 1), (0, 2), (1, 5), (1, 6)] {
            get(e, 68, &[sampler, kind, out], 1);
        }
        get(e, 66, &[1, 1, out], 1);
        for sampler in [0, 1, 2, 257] {
            get(e, 64, &[sampler, out], 1);
        }
        for stream in [0, 1] {
            get(e, 101, &[stream, out, out + 4, out + 8], 3);
        }
        for slot in [105, 88, 93, 108] {
            get(e, slot, &[out], 1);
        }
        get(e, 95, &[0, out, 256], 1024);
        get(e, 110, &[0, out, 224], 896);
        get(e, 97, &[2, out, 3], 12);
        get(e, 99, &[1, out, 5], 5);
        get(e, 112, &[15, out, 1], 4);
        get(e, 114, &[0, out, 16], 16);
        for state in [256, 3, 2] {
            get(e, 45, &[state, out], 16);
        }
        get(e, 48, &[out], 6);
        let objects = [
            &s.textures,
            &s.vertex_buffers,
            &s.index_buffers,
            &s.declarations,
            &s.vertex_shaders,
            &s.pixel_shaders,
        ];
        for &o in objects.iter().flat_map(|o| o.iter()) {
            answers.push(e.vcall(o, 4, &[]).u32());
            answers.push(e.vcall(o, 8, &[]).u32());
        }
        answers
    }

    /// The cost of the platform's Direct3D 9 calls as the game makes them (through
    /// `Engine::vcall`), per call: the call machinery alone (the same calls to an object whose
    /// slots do nothing), the model alone, and the model forwarding to a stand-in real device
    /// (`d3d9backend::stub`); then the forwarded cost by group of calls. The scene has 2048
    /// textures, 1024 vertex and index buffers, 64 shaders of each kind and 32 declarations.
    /// `cargo test --release -p engine-platform --lib cost_of_d3d9 -- --ignored --nocapture`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn cost_of_d3d9_calls() {
        const SIZE: [u32; 4] = [2048, 1024, 64, 32];
        let draws = 2000;
        let frames = 10;
        // Nanoseconds per call of `group` (all of a draw's for `None`), the best of five rounds
        // after a warm-up frame.
        let run = |s: &mut Scene, device: u32, group: Option<usize>| -> f64 {
            let calls = group.map_or(28, |g| GROUPS[g].1);
            let mut best = f64::MAX;
            for round in 0..6 {
                let t = std::time::Instant::now();
                for _ in 0..if round == 0 { 1 } else { frames } {
                    s.e.vcall(s.device, 4 * 41, &[]);
                    for i in 0..draws {
                        match group {
                            None => draw(s, device, i),
                            Some(_) if round == 0 => draw(s, device, i),
                            Some(g) => draw_group(s, device, i, g),
                        }
                    }
                    s.e.vcall(s.device, 4 * 42, &[]);
                }
                let ns = t.elapsed().as_nanos() as f64 / (frames * draws) as f64 / f64::from(calls);
                if round > 0 {
                    best = best.min(ns);
                }
            }
            best
        };
        // The floor: an object whose every slot is a function that does nothing.
        let mut s = scene(SIZE);
        fn nothing(_: &mut Engine, _: &[u32]) -> crate::Ret {
            crate::Ret::default()
        }
        let empty = 0x7e0f_0000;
        s.e.register(empty, nothing);
        let table = s.e.mem.alloc(4 * 128);
        for i in 0..128 {
            s.e.mem.set_u32(table + 4 * i, empty);
        }
        let object = s.e.mem.alloc(8);
        s.e.mem.set_u32(object, table);
        let floor = run(&mut s, object, None);
        let device = s.device;
        let model = run(&mut s, device, None);
        let model_groups: Vec<f64> = (0..GROUPS.len())
            .map(|g| run(&mut s, device, Some(g)))
            .collect();
        let log = std::sync::Arc::default();
        let forwarding = |threaded: bool| {
            let mut s = scene(SIZE);
            let (b, objects) = stand_ins(&s, &log);
            let device = s.device;
            super::super::d3d9real::test_forwarding(
                &mut s.e,
                Box::new(b),
                threaded,
                &[device],
                &objects,
            );
            s
        };
        // The calls recorded for the render thread, which carries them out on its own core.
        let mut t = forwarding(true);
        let device = t.device;
        let recorded = run(&mut t, device, None);
        drop(t);
        let mut s = forwarding(false);
        let device = s.device;
        let forwarded = run(&mut s, device, None);
        eprintln!(
            "cost of a Direct3D 9 call: machinery {floor:.1} ns, model {model:.1} ns, \
             model + forwarding to a stand-in device {forwarded:.1} ns \
             ({draws} draws x 28 calls a frame: {:.2} ms), model + recording for the render \
             thread {recorded:.1} ns ({:.2} ms)",
            forwarded * f64::from(draws as u32 * 28) / 1e6,
            recorded * f64::from(draws as u32 * 28) / 1e6
        );
        for (g, (name, _)) in GROUPS.iter().enumerate() {
            let ns = run(&mut s, device, Some(g));
            eprintln!(
                "  {name}: model {:.1} ns, forwarded {ns:.1} ns a call",
                model_groups[g]
            );
        }
        // A skinned mesh's bone palette: 90 registers in one call.
        let calls = 200_000u32;
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            for i in 0..calls {
                let data = s.constants + 16 * (i % 64);
                s.e.vcall(device, 4 * 94, &[30, data, 90]);
            }
            best = best.min(t.elapsed().as_nanos() as f64 / f64::from(calls));
        }
        eprintln!("  SetVertexShaderConstantF of 90 registers: forwarded {best:.1} ns a call");
    }

    // Texture levels kept outside the game's memory (`Store`, ADR-0015 step 3).

    /// `D3DFMT_A8R8G8B8`, `DXT1`; `D3DLOCK_READONLY`, `D3DLOCK_DISCARD`,
    /// `D3DLOCK_NO_DIRTY_UPDATE`, `D3DLOCK_NOSYSLOCK`.
    const A8R8G8B8: u32 = 0x15;
    const DXT1: u32 = u32::from_le_bytes(*b"DXT1");
    const READONLY: u32 = 0x10;
    const DISCARD: u32 = 0x2000;
    const NO_DIRTY_UPDATE: u32 = 0x8000;
    const NOSYSLOCK: u32 = 0x800;

    /// A device whose levels are kept as `store` says, on the test table with A8R8G8B8 and DXT1
    /// textures (managed, system memory or dynamic) and cube textures accepted (TEST DATA).
    fn texture_device(store: Store) -> (Engine, u32) {
        let (mut e, d3d, present) = d3d();
        set_texture_store(&mut e, store);
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let table = test_table()
            + "\nDomain\td1\t15,31545844"
            + "\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 200 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 0 5\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        (e, device)
    }

    /// `CreateTexture(width, height, levels, usage, format, pool)`: the texture.
    pub(crate) fn new_texture(e: &mut Engine, device: u32, words: [u32; 6]) -> u32 {
        let out = e.mem.alloc(4);
        let [w, h, levels, usage, format, pool] = words;
        let hr = e
            .vcall(device, 4 * 23, &[w, h, levels, usage, format, pool, out, 0])
            .u32();
        assert_eq!(hr, D3D_OK);
        let texture = e.mem.u32(out);
        e.mem.free(out);
        texture
    }

    /// `LockRect` of a texture's level (`face` `Some` for a cube texture's), the rectangle
    /// `rect` or the whole level: the answer, the pitch and the address handed out.
    fn lock(
        e: &mut Engine,
        texture: u32,
        face: Option<u32>,
        level: u32,
        rect: Option<[u32; 4]>,
        flags: u32,
    ) -> (u32, u32, u32) {
        let locked = e.mem.alloc(8);
        let r = rect.map_or(0, |r| {
            let at = e.mem.alloc(16);
            for (i, v) in r.iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, *v);
            }
            at
        });
        let hr = match face {
            Some(f) => e.vcall(texture, 4 * 19, &[f, level, locked, r, flags]),
            None => e.vcall(texture, 4 * 19, &[level, locked, r, flags]),
        }
        .u32();
        let answer = (hr, e.mem.u32(locked), e.mem.u32(locked + 4));
        e.mem.free(locked);
        e.mem.free(r);
        answer
    }

    fn unlock(e: &mut Engine, texture: u32, face: Option<u32>, level: u32) -> u32 {
        match face {
            Some(f) => e.vcall(texture, 4 * 20, &[f, level]),
            None => e.vcall(texture, 4 * 20, &[level]),
        }
        .u32()
    }

    /// The bytes a whole-level `LockRect(D3DLOCK_READONLY)` hands out (`size` of them).
    fn read_level(
        e: &mut Engine,
        texture: u32,
        face: Option<u32>,
        level: u32,
        size: u32,
    ) -> Vec<u8> {
        let (hr, _, at) = lock(e, texture, face, level, None, READONLY);
        assert_eq!(hr, D3D_OK);
        let bytes = e.mem.bytes(at, size);
        assert_eq!(unlock(e, texture, face, level), D3D_OK);
        bytes
    }

    /// A pattern of `size` bytes from `seed`.
    fn pattern(seed: u32, size: u32) -> Vec<u8> {
        (0..size)
            .map(|i| (i.wrapping_mul(31) ^ seed) as u8)
            .collect()
    }

    #[test]
    fn a_level_kept_outside_is_in_the_games_memory_only_while_locked() {
        let (mut e, device) = texture_device(Store::Host);
        let before = e.mem.heap_available();
        // 256 by 256 A8R8G8B8, the full chain (9 levels, 349,524 bytes), managed.
        let texture = new_texture(&mut e, device, [256, 256, 0, 0, A8R8G8B8, 1]);
        let taken = before - e.mem.heap_available();
        assert!(taken < 4096, "only the objects: {taken} bytes");
        let (hr, pitch, at) = lock(&mut e, texture, None, 0, None, 0);
        assert_eq!((hr, pitch), (D3D_OK, 1024));
        assert_eq!(e.mem.block_size(at), Some(256 * 1024), "a staging block");
        assert_eq!(
            e.mem.bytes(at, 256 * 1024),
            vec![0; 256 * 1024],
            "zero until written"
        );
        let bytes = pattern(7, 256 * 1024);
        e.mem.write(at, &bytes);
        // Locked once already: refused, the block stays.
        assert_eq!(
            lock(&mut e, texture, None, 0, None, 0).0,
            D3DERR_INVALIDCALL
        );
        assert_eq!(e.mem.block_size(at), Some(256 * 1024));
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        // Until the next Present the block still holds the level's bytes (code reading through
        // the lock's address just after the unlock reads them); then it is freed.
        assert_eq!(e.mem.bytes(at, 256 * 1024), bytes);
        assert_eq!(unlock(&mut e, texture, None, 0), D3DERR_INVALIDCALL);
        assert_eq!(present(&mut e, device), D3D_OK);
        assert_eq!(e.mem.block_size(at), None, "freed at the Present");
        assert_eq!(before - e.mem.heap_available(), taken, "nothing kept");
        assert_eq!(read_level(&mut e, texture, None, 0, 256 * 1024), bytes);
        // The other levels are their own.
        assert_eq!(
            read_level(&mut e, texture, None, 1, 128 * 512),
            vec![0; 128 * 512]
        );
        // A rectangle: (16, 8) is 8 rows of 1024 bytes and 16 pixels of 4 bytes in.
        let (hr, pitch, at) = lock(&mut e, texture, None, 0, Some([16, 8, 32, 24]), 0);
        assert_eq!((hr, pitch), (D3D_OK, 1024));
        let start = 8 * 1024 + 16 * 4;
        assert_eq!(e.mem.bytes(at, 64), bytes[start..start + 64]);
        e.mem.write(at, &[0xee; 4]);
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        let mut expected = bytes.clone();
        expected[start..start + 4].copy_from_slice(&[0xee; 4]);
        assert_eq!(read_level(&mut e, texture, None, 0, 256 * 1024), expected);
        // Released: every block it had is free.
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 0);
        assert_eq!(present(&mut e, device), D3D_OK);
        assert!(before - e.mem.heap_available() < taken);
    }

    /// `Present()` on the device (outside a scene).
    fn present(e: &mut Engine, device: u32) -> u32 {
        e.vcall(device, 4 * 17, &[0, 0, 0, 0]).u32()
    }

    #[test]
    fn unlocked_staging_blocks_wait_for_the_present_up_to_16_mb() {
        let (mut e, device) = texture_device(Store::Host);
        // Five 4 MB levels unlocked in one frame: 20 MB, so the oldest goes before the Present.
        let mut blocks = Vec::new();
        for i in 0..5 {
            let texture = new_texture(&mut e, device, [1024, 1024, 1, 0, A8R8G8B8, 1]);
            let (_, _, at) = lock(&mut e, texture, None, 0, None, 0);
            e.mem.write(at, &pattern(i, 64));
            assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
            assert_eq!(e.mem.bytes(at, 64), pattern(i, 64), "readable just after");
            blocks.push(at);
        }
        assert_eq!(
            e.mem.block_size(blocks[0]),
            None,
            "the oldest freed past 16 MB"
        );
        for &at in &blocks[1..] {
            assert_eq!(e.mem.block_size(at), Some(4 << 20));
        }
        assert_eq!(present(&mut e, device), D3D_OK);
        for &at in &blocks {
            assert_eq!(e.mem.block_size(at), None);
        }
        // One level bigger than 16 MB still waits for the Present.
        let big = new_texture(&mut e, device, [4096, 2048, 1, 0, A8R8G8B8, 1]);
        let (_, _, at) = lock(&mut e, big, None, 0, None, 0);
        assert_eq!(unlock(&mut e, big, None, 0), D3D_OK);
        assert!(e.mem.block_size(at).is_some());
        assert_eq!(present(&mut e, device), D3D_OK);
        assert_eq!(e.mem.block_size(at), None);
    }

    #[test]
    fn lock_flags_change_nothing_the_game_sees() {
        for store in [Store::Host] {
            let (mut e, device) = texture_device(store);
            // Dynamic in the default pool, and managed.
            for (usage, pool) in [(0x200, 0), (0, 1)] {
                let texture = new_texture(&mut e, device, [8, 8, 1, usage, A8R8G8B8, pool]);
                let size = 8 * 32;
                for (i, flags) in [
                    0,
                    READONLY,
                    DISCARD,
                    NO_DIRTY_UPDATE,
                    NOSYSLOCK,
                    READONLY | NO_DIRTY_UPDATE,
                ]
                .into_iter()
                .enumerate()
                {
                    let before = read_level(&mut e, texture, None, 0, size);
                    let (hr, pitch, at) = lock(&mut e, texture, None, 0, None, flags);
                    assert_eq!((hr, pitch), (D3D_OK, 32), "{store:?} flags {flags:#x}");
                    // The bytes as they were (a discard too), and what is written is kept (a
                    // read-only lock's too: the flags change nothing here).
                    assert_eq!(e.mem.bytes(at, size), before, "{store:?} flags {flags:#x}");
                    let bytes = pattern(i as u32, size);
                    e.mem.write(at, &bytes);
                    assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
                    assert_eq!(read_level(&mut e, texture, None, 0, size), bytes);
                }
            }
        }
    }

    #[test]
    fn mip_levels_cube_faces_and_blocks_are_kept_apart() {
        let (mut e, device) = texture_device(Store::Host);
        // DXT1 16 by 16, three levels: 4 rows of 4 blocks, 2 of 2, 1 of 1 (8 bytes a block).
        let dxt = new_texture(&mut e, device, [16, 16, 3, 0, DXT1, 1]);
        let sizes = [128, 32, 8];
        for (level, size) in sizes.iter().enumerate() {
            let (hr, pitch, at) = lock(&mut e, dxt, None, level as u32, None, 0);
            assert_eq!((hr, pitch), (D3D_OK, [32, 16, 8][level]));
            e.mem.write(at, &pattern(level as u32, *size));
            assert_eq!(unlock(&mut e, dxt, None, level as u32), D3D_OK);
        }
        for (level, size) in sizes.iter().enumerate() {
            assert_eq!(
                read_level(&mut e, dxt, None, level as u32, *size),
                pattern(level as u32, *size)
            );
        }
        // A rectangle of a DXT level starts at its block: (8, 4) is block row 1, block 2.
        let (_, _, at) = lock(&mut e, dxt, None, 0, Some([8, 4, 12, 8]), 0);
        assert_eq!(e.mem.bytes(at, 8), pattern(0, 128)[32 + 16..32 + 24]);
        assert_eq!(unlock(&mut e, dxt, None, 0), D3D_OK);
        // A cube texture of edge 4, two levels: twelve levels of their own.
        let out = e.mem.alloc(4);
        assert_eq!(
            e.vcall(device, 4 * 25, &[4, 2, 0, A8R8G8B8, 1, out, 0])
                .u32(),
            D3D_OK
        );
        let cube = e.mem.u32(out);
        for face in 0..6 {
            for level in 0..2 {
                let (hr, _, at) = lock(&mut e, cube, Some(face), level, None, 0);
                assert_eq!(hr, D3D_OK);
                e.mem
                    .write(at, &pattern(face * 2 + level, [64, 16][level as usize]));
                assert_eq!(unlock(&mut e, cube, Some(face), level), D3D_OK);
            }
        }
        for face in 0..6 {
            for level in 0..2 {
                let size = [64, 16][level as usize];
                assert_eq!(
                    read_level(&mut e, cube, Some(face), level, size),
                    pattern(face * 2 + level, size)
                );
            }
        }
        assert_eq!(
            lock(&mut e, cube, Some(6), 0, None, 0).0,
            D3DERR_INVALIDCALL
        );
    }

    #[test]
    fn default_pool_levels_have_nothing_to_lock_and_a_destroyed_lock_frees_its_block() {
        let (mut e, device) = texture_device(Store::Host);
        let target = new_texture(&mut e, device, [8, 8, 1, 0, A8R8G8B8, 0]);
        assert_eq!(lock(&mut e, target, None, 0, None, 0).0, D3DERR_INVALIDCALL);
        let texture = new_texture(&mut e, device, [64, 64, 1, 0, A8R8G8B8, 1]);
        let (_, _, at) = lock(&mut e, texture, None, 0, None, 0);
        assert!(e.mem.block_size(at).is_some());
        assert_eq!(e.vcall(texture, 8, &[]).u32(), 0);
        assert_eq!(e.mem.block_size(at), None);
    }

    #[test]
    fn managed_levels_keep_their_bytes_across_a_reset() {
        let (mut e, d3d, present) = d3d();
        set_texture_store(&mut e, Store::Host);
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        let table = test_table() + "\nDomain\td1\t15\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        let texture = new_texture(&mut e, device, [4, 4, 1, 0, A8R8G8B8, 1]);
        let (_, _, at) = lock(&mut e, texture, None, 0, None, 0);
        e.mem.write(at, &pattern(3, 64));
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        assert_eq!(e.vcall(device, 4 * 16, &[present]).u32(), D3D_OK);
        assert_eq!(read_level(&mut e, texture, None, 0, 64), pattern(3, 64));
    }

    #[test]
    fn color_fill_reaches_a_dynamic_level_kept_outside() {
        for store in [Store::Host] {
            let (mut e, device) = texture_device(store);
            let texture = new_texture(&mut e, device, [4, 4, 1, 0x200, A8R8G8B8, 0]);
            let out = e.mem.alloc(4);
            assert_eq!(e.vcall(texture, 4 * 18, &[0, out]).u32(), D3D_OK);
            let level = e.mem.u32(out);
            let rect = e.mem.alloc(16);
            for (i, v) in [1u32, 1, 3, 2].iter().enumerate() {
                e.mem.set_u32(rect + 4 * i as u32, *v);
            }
            assert_eq!(
                e.vcall(device, 4 * 35, &[level, rect, 0x1122_3344]).u32(),
                D3D_OK
            );
            let bytes = read_level(&mut e, texture, None, 0, 64);
            let mut expected = vec![0u8; 64];
            for x in 1..3 {
                expected[16 + 4 * x..16 + 4 * x + 4].copy_from_slice(&0x1122_3344u32.to_le_bytes());
            }
            assert_eq!(bytes, expected, "{store:?}");
        }
    }

    /// On a real device (`NV_D3D9=real`), a managed texture's levels keep their bytes in the real
    /// levels: what the game wrote comes back through its next locks (a rectangle's too), the real
    /// level holds it, and a level never written comes back zero. Skipped where Direct3D 9 has no
    /// device (no display adapter, as on CI).
    #[cfg(windows)]
    #[test]
    fn real_levels_keep_the_bytes_of_managed_textures() {
        real_levels_keep_the_bytes(false);
    }

    /// [`real_levels_keep_the_bytes_of_managed_textures`] with the real device on the render
    /// thread: the reads wait for the uploads before them.
    #[cfg(windows)]
    #[test]
    fn real_levels_keep_the_bytes_of_managed_textures_from_the_render_thread() {
        real_levels_keep_the_bytes(true);
    }

    #[cfg(windows)]
    fn real_levels_keep_the_bytes(threaded: bool) {
        let _turn = super::super::d3d9real::real_turn();
        let extra = "\nDomain\td2\t15,31545844\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td2\
                     \nCheckDeviceFormat\t0 1 16 0 5\t0\t\td2";
        let (mut e, device) = device_with(extra, 0x54);
        set_texture_store(&mut e, Store::Host);
        if super::super::d3d9real::test_real_device_on(&mut e, device, 0x54, threaded).is_none() {
            return;
        }
        let texture = new_texture(&mut e, device, [64, 32, 0, 0, A8R8G8B8, 1]);
        let levels = device!(e).device_objects.textures[&texture].levels.clone();
        for &level in &levels {
            assert!(matches!(
                surface_mut(&mut e, level).pixels,
                Some(Pixels::Real { written: false })
            ));
        }
        let bytes = pattern(9, 64 * 32 * 4);
        let (hr, pitch, at) = lock(&mut e, texture, None, 0, None, 0);
        assert_eq!((hr, pitch), (D3D_OK, 256));
        e.mem.write(at, &bytes);
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        assert!(matches!(
            surface_mut(&mut e, levels[0]).pixels,
            Some(Pixels::Real { written: true })
        ));
        assert_eq!(read_level(&mut e, texture, None, 0, 64 * 32 * 4), bytes);
        assert_eq!(
            read_level(&mut e, texture, None, 1, 32 * 16 * 4),
            vec![0; 2048]
        );
        let (_, _, at) = lock(&mut e, texture, None, 0, Some([4, 2, 8, 4]), 0);
        assert_eq!(e.mem.bytes(at, 16), bytes[2 * 256 + 16..2 * 256 + 32]);
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        // The real level itself.
        let block = e.mem.alloc(64 * 32 * 4);
        assert!(super::super::d3d9real::read_surface(
            &mut e,
            levels[0],
            block,
            64 * 32 * 4
        ));
        assert_eq!(e.mem.bytes(block, 64 * 32 * 4), bytes);
        // A cube texture's faces, DXT1.
        let out = e.mem.alloc(4);
        assert_eq!(
            e.vcall(device, 4 * 25, &[8, 1, 0, A8R8G8B8, 1, out, 0])
                .u32(),
            D3D_OK
        );
        let cube = e.mem.u32(out);
        for face in 0..6 {
            let (_, _, at) = lock(&mut e, cube, Some(face), 0, None, 0);
            e.mem.write(at, &pattern(face, 256));
            assert_eq!(unlock(&mut e, cube, Some(face), 0), D3D_OK);
        }
        for face in 0..6 {
            assert_eq!(
                read_level(&mut e, cube, Some(face), 0, 256),
                pattern(face, 256)
            );
        }
        let dxt = new_texture(&mut e, device, [8, 8, 1, 0, DXT1, 1]);
        let (_, pitch, at) = lock(&mut e, dxt, None, 0, None, 0);
        assert_eq!(pitch, 16);
        e.mem.write(at, &pattern(5, 32));
        assert_eq!(unlock(&mut e, dxt, None, 0), D3D_OK);
        assert_eq!(read_level(&mut e, dxt, None, 0, 32), pattern(5, 32));
        assert!(
            device!(e).real.logged_is_empty(),
            "no answer of the real device differed"
        );
    }

    #[test]
    fn the_check_store_reports_a_write_after_the_unlock() {
        let (mut e, device) = texture_device(Store::Check);
        let texture = new_texture(&mut e, device, [4, 4, 1, 0, A8R8G8B8, 1]);
        let (_, _, at) = lock(&mut e, texture, None, 0, None, 0);
        e.mem.write(at, &pattern(1, 64));
        assert_eq!(unlock(&mut e, texture, None, 0), D3D_OK);
        assert_eq!(
            device!(e).device_objects.round_trips,
            [1, 0],
            "read back the same"
        );
        assert!(e.mem.block_size(at).is_some(), "kept until the Present");
        e.mem.set_u32(at + 8, 0xdead_beef);
        let level = device!(e).device_objects.textures[&texture].levels[0];
        assert_eq!(e.vcall(device, 4 * 17, &[0, 0, 0, 0]).u32(), D3D_OK);
        assert!(device!(e)
            .device_objects
            .written_after_unlock
            .contains(&level));
        assert_eq!(e.mem.block_size(at), None, "freed at the Present");
        // The texture has what it held at the unlock.
        assert_eq!(read_level(&mut e, texture, None, 0, 64), pattern(1, 64));
    }

    // Static buffers kept outside the game's memory (`d3d9resource::Kept`, ADR-0015 step 3).

    /// `D3DLOCK_NOOVERWRITE`; `D3DUSAGE_WRITEONLY`, `D3DUSAGE_DYNAMIC`.
    const NOOVERWRITE: u32 = 0x1000;
    const WRITEONLY: u32 = 0x8;
    const DYNAMIC: u32 = 0x200;

    /// A device whose static buffers are kept as `store` says.
    fn buffer_device(store: Store) -> (Engine, u32) {
        let (mut e, d3d, present) = d3d();
        set_buffer_store(&mut e, store);
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let device = e.mem.u32(out);
        (e, device)
    }

    /// `CreateVertexBuffer` (FVF 0x142) or `CreateIndexBuffer` (16-bit): the buffer.
    fn new_buffer(
        e: &mut Engine,
        device: u32,
        index: bool,
        length: u32,
        usage: u32,
        pool: u32,
    ) -> u32 {
        let out = e.mem.alloc(4);
        let hr = if index {
            e.vcall(device, 4 * 27, &[length, usage, 101, pool, out, 0])
        } else {
            e.vcall(device, 4 * 26, &[length, usage, 0x142, pool, out, 0])
        }
        .u32();
        assert_eq!(hr, D3D_OK);
        let buffer = e.mem.u32(out);
        e.mem.free(out);
        buffer
    }

    /// `Lock(offset, size, flags)` of a buffer: the answer and the address handed out.
    fn lock_buffer(e: &mut Engine, buffer: u32, offset: u32, size: u32, flags: u32) -> (u32, u32) {
        let out = e.mem.alloc(4);
        let hr = e.vcall(buffer, 4 * 11, &[offset, size, out, flags]).u32();
        let at = e.mem.u32(out);
        e.mem.free(out);
        (hr, at)
    }

    fn unlock_buffer(e: &mut Engine, buffer: u32) -> u32 {
        e.vcall(buffer, 4 * 12, &[]).u32()
    }

    /// The bytes a whole-buffer `Lock(D3DLOCK_READONLY)` hands out (`length` of them).
    fn read_buffer_bytes(e: &mut Engine, buffer: u32, length: u32) -> Vec<u8> {
        let (hr, at) = lock_buffer(e, buffer, 0, 0, READONLY);
        assert_eq!(hr, D3D_OK);
        let bytes = e.mem.bytes(at, length);
        assert_eq!(unlock_buffer(e, buffer), D3D_OK);
        bytes
    }

    fn buffer_kept(e: &mut Engine, buffer: u32) -> &'static str {
        device!(e).device_objects.buffer_kept(buffer).0
    }

    #[test]
    fn a_static_buffer_is_in_the_games_memory_only_while_locked() {
        let (mut e, device) = buffer_device(Store::Host);
        for index in [false, true] {
            let before = e.mem.heap_available();
            let buffer = new_buffer(&mut e, device, index, 0x10000, WRITEONLY, 1);
            let taken = before - e.mem.heap_available();
            assert!(taken < 0x100, "only the object: {taken}");
            assert_eq!(buffer_kept(&mut e, buffer), "host");
            let (hr, at) = lock_buffer(&mut e, buffer, 0, 0, 0);
            assert_eq!(hr, D3D_OK);
            assert_eq!(e.mem.block_size(at), Some(0x10000), "a staging block");
            assert_eq!(
                e.mem.bytes(at, 0x10000),
                vec![0; 0x10000],
                "zero until written"
            );
            e.mem.write(at, &pattern(7, 0x10000));
            assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
            assert_eq!(unlock_buffer(&mut e, buffer), D3DERR_INVALIDCALL);
            // Readable just after the unlock, freed at the Present.
            assert_eq!(e.mem.bytes(at, 64), pattern(7, 64));
            assert_eq!(present(&mut e, device), D3D_OK);
            assert_eq!(e.mem.block_size(at), None);
            assert_eq!(before - e.mem.heap_available(), taken, "nothing kept");
            assert_eq!(
                read_buffer_bytes(&mut e, buffer, 0x10000),
                pattern(7, 0x10000)
            );
            assert_eq!(present(&mut e, device), D3D_OK);
            assert_eq!(e.vcall(buffer, 8, &[]).u32(), 0);
        }
        // A dynamic buffer stays in the game's memory: the same address each lock.
        let dynamic = new_buffer(&mut e, device, false, 256, DYNAMIC | WRITEONLY, 0);
        assert_eq!(buffer_kept(&mut e, dynamic), "guest");
        let (_, first) = lock_buffer(&mut e, dynamic, 0, 0, DISCARD);
        assert_eq!(unlock_buffer(&mut e, dynamic), D3D_OK);
        let (_, again) = lock_buffer(&mut e, dynamic, 64, 32, NOOVERWRITE);
        assert_eq!(again, first + 64);
        assert_eq!(unlock_buffer(&mut e, dynamic), D3D_OK);
    }

    #[test]
    fn buffer_ranges_nested_locks_and_flags_change_nothing_the_game_sees() {
        for store in [Store::Host] {
            let (mut e, device) = buffer_device(store);
            // Managed, default write-only, system memory, dynamic; vertex and index.
            for (index, usage, pool) in [
                (false, 0, 1),
                (false, WRITEONLY, 0),
                (true, 0, 2),
                (false, DYNAMIC | WRITEONLY, 0),
                (true, WRITEONLY, 1),
            ] {
                let what = format!("{store:?} index {index} usage {usage:#x} pool {pool}");
                let length = 256;
                let buffer = new_buffer(&mut e, device, index, length, usage, pool);
                let mut expected = vec![0u8; length as usize];
                for (i, flags) in [
                    0,
                    READONLY,
                    DISCARD,
                    NOOVERWRITE,
                    NOSYSLOCK,
                    DISCARD | NOSYSLOCK,
                ]
                .into_iter()
                .enumerate()
                {
                    // A range, the whole buffer (0, 0), and from an offset to the end (size 0).
                    for (offset, size) in [(16, 32), (0, 0), (200, 0), (0, length)] {
                        let what = format!("{what} flags {flags:#x} range {offset} {size}");
                        let (hr, at) = lock_buffer(&mut e, buffer, offset, size, flags);
                        assert_eq!(hr, D3D_OK, "{what}");
                        let end = if size == 0 { length } else { offset + size };
                        let range = offset as usize..end as usize;
                        // The bytes as they were (after a discard too), and what is written is
                        // kept (through a read-only lock too: the flags change nothing here).
                        assert_eq!(
                            e.mem.bytes(at, end - offset),
                            expected[range.clone()],
                            "{what}"
                        );
                        let bytes = pattern(i as u32 * 7 + offset, end - offset);
                        e.mem.write(at, &bytes);
                        expected[range].copy_from_slice(&bytes);
                        assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                        assert_eq!(
                            read_buffer_bytes(&mut e, buffer, length),
                            expected,
                            "{what}"
                        );
                    }
                }
                // Nested locks share one block: the inner one at its offset in it, every byte
                // written through either kept at the last unlock.
                let (_, outer) = lock_buffer(&mut e, buffer, 0, 128, 0);
                let (_, inner) = lock_buffer(&mut e, buffer, 96, 64, NOOVERWRITE);
                assert_eq!(inner, outer + 96, "{what}");
                e.mem.write(inner, &pattern(1, 64));
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                assert!(e.mem.block_size(outer).is_some());
                e.mem.write(outer, &pattern(2, 16));
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                expected[96..160].copy_from_slice(&pattern(1, 64));
                expected[..16].copy_from_slice(&pattern(2, 16));
                assert_eq!(
                    read_buffer_bytes(&mut e, buffer, length),
                    expected,
                    "{what}"
                );
                // A range past the end and a null out are refused and leave nothing locked.
                assert_eq!(lock_buffer(&mut e, buffer, 250, 8, 0).0, D3DERR_INVALIDCALL);
                assert_eq!(
                    e.vcall(buffer, 4 * 11, &[0, 0, 0, 0]).u32(),
                    D3DERR_INVALIDCALL
                );
                assert_eq!(unlock_buffer(&mut e, buffer), D3DERR_INVALIDCALL);
                assert_eq!(present(&mut e, device), D3D_OK);
            }
        }
    }

    #[test]
    fn a_buffer_released_while_locked_frees_its_block_and_managed_ones_survive_a_reset() {
        let (mut e, device) = buffer_device(Store::Host);
        let buffer = new_buffer(&mut e, device, false, 4096, 0, 1);
        let (_, at) = lock_buffer(&mut e, buffer, 0, 0, 0);
        assert!(e.mem.block_size(at).is_some());
        assert_eq!(e.vcall(buffer, 8, &[]).u32(), 0);
        assert_eq!(e.mem.block_size(at), None);
        // A managed index buffer's bytes across a Reset.
        let buffer = new_buffer(&mut e, device, true, 64, WRITEONLY, 1);
        let (_, at) = lock_buffer(&mut e, buffer, 0, 64, 0);
        e.mem.write(at, &pattern(3, 64));
        assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
        let present_parameters = e.mem.alloc(PRESENT_SIZE);
        let parameters = device_present_parameters(&e, device).unwrap();
        e.mem.write(present_parameters, &parameters);
        assert_eq!(e.vcall(device, 4 * 16, &[present_parameters]).u32(), D3D_OK);
        assert_eq!(read_buffer_bytes(&mut e, buffer, 64), pattern(3, 64));
    }

    #[test]
    fn the_buffer_check_store_reports_a_write_after_the_last_unlock() {
        let (mut e, device) = buffer_device(Store::Check);
        let buffer = new_buffer(&mut e, device, false, 64, WRITEONLY, 1);
        let (_, at) = lock_buffer(&mut e, buffer, 0, 0, 0);
        e.mem.write(at, &pattern(1, 64));
        assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
        assert_eq!(
            device!(e).device_objects.buffer_kept(buffer).1,
            [1, 0],
            "read back the same"
        );
        assert!(e.mem.block_size(at).is_some(), "kept until the Present");
        e.mem.set_u32(at + 8, 0xdead_beef);
        assert_eq!(present(&mut e, device), D3D_OK);
        assert!(written_after_unlock(&mut e, buffer));
        assert_eq!(e.mem.block_size(at), None, "freed at the Present");
        // The buffer has what it held at the unlock.
        assert_eq!(read_buffer_bytes(&mut e, buffer, 64), pattern(1, 64));
    }

    /// On a real device (`NV_D3D9=real`), static buffers of every pool keep their bytes in host
    /// memory, never read back from the real buffer (the game's are write-only, whose reads
    /// Direct3D leaves undefined): what the game wrote comes back through its next locks, a
    /// whole buffer, a range, nested locks and a write through a read-only lock alike, and
    /// nothing the real device answered differed. Skipped where Direct3D 9 has no device (no
    /// display adapter, as on CI).
    #[cfg(windows)]
    #[test]
    fn static_buffers_on_a_real_device_keep_their_bytes_in_host_memory() {
        static_buffers_keep_their_bytes(false);
    }

    /// The same with the real device on the render thread.
    #[cfg(windows)]
    #[test]
    fn static_buffers_on_a_real_device_keep_their_bytes_from_the_render_thread() {
        static_buffers_keep_their_bytes(true);
    }

    #[cfg(windows)]
    fn static_buffers_keep_their_bytes(threaded: bool) {
        let _turn = super::super::d3d9real::real_turn();
        let (mut e, device) = device_with("", 0x54);
        set_buffer_store(&mut e, Store::Host);
        if super::super::d3d9real::test_real_device_on(&mut e, device, 0x54, threaded).is_none() {
            return;
        }
        for index in [false, true] {
            // Write-only and managed, as the game's geometry chips; system memory; default.
            for (usage, pool) in [(WRITEONLY, 1), (0, 2), (WRITEONLY, 0)] {
                let length = 0x4000;
                let buffer = new_buffer(&mut e, device, index, length, usage, pool);
                assert_eq!(buffer_kept(&mut e, buffer), "host");
                assert_eq!(
                    read_buffer_bytes(&mut e, buffer, length),
                    vec![0; length as usize]
                );
                let mut expected = pattern(4, length);
                let (_, at) = lock_buffer(&mut e, buffer, 0, 0, 0);
                e.mem.write(at, &expected);
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                assert_eq!(read_buffer_bytes(&mut e, buffer, length), expected);
                let (_, outer) = lock_buffer(&mut e, buffer, 0x100, 0x40, 0);
                let (_, inner) = lock_buffer(&mut e, buffer, 0x120, 0x10, NOSYSLOCK);
                assert_eq!(inner, outer + 0x20);
                e.mem.write(outer, &pattern(5, 0x40));
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                expected[0x100..0x140].copy_from_slice(&pattern(5, 0x40));
                let (_, at) = lock_buffer(&mut e, buffer, 0, 0, READONLY);
                e.mem.write(at, &[1, 2, 3]);
                assert_eq!(unlock_buffer(&mut e, buffer), D3D_OK);
                expected[..3].copy_from_slice(&[1, 2, 3]);
                assert_eq!(read_buffer_bytes(&mut e, buffer, length), expected);
                assert_eq!(present(&mut e, device), D3D_OK);
                assert_eq!(e.vcall(buffer, 8, &[]).u32(), 0);
            }
        }
        assert!(
            device!(e).real.logged_is_empty(),
            "no answer of the real device differed"
        );
        eprintln!(
            "static_buffers_on_a_real_device_keep_their_bytes_in_host_memory: ran on a real device"
        );
    }

    // --- Step 2's two producers (`super::super::d3d9draw`) ---

    /// `GetRenderState(state)` as the calling side sees it.
    fn render_state(e: &mut Engine, device: u32, state: u32) -> u32 {
        let out = e.mem.alloc(4);
        assert_eq!(
            get_render_state(e, Ptr::new(device), state, Ptr::new(out)),
            D3D_OK
        );
        let v = e.mem.u32(out);
        e.mem.free(out);
        v
    }

    /// `GetTexture(sampler)` as the calling side sees it (the count it adds given back).
    fn texture_at(e: &mut Engine, device: u32, sampler: u32) -> u32 {
        let out = e.mem.alloc(4);
        assert_eq!(
            get_texture(e, Ptr::new(device), sampler, Ptr::new(out)),
            D3D_OK
        );
        let t = e.mem.u32(out);
        e.mem.free(out);
        if t != 0 {
            texture_release(e, Ptr::new(t));
        }
        t
    }

    /// While a cut is open on the engine's devices only the drawing side leaves repeats out (main's
    /// model and the stream's order differ then), and nobody with `NV_D3D9_REPEATS=keep`.
    #[test]
    fn repeats_are_kept_by_main_while_a_cut_is_open() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        keep_repeats(&mut e, false);
        assert!(skip_repeats(&mut e));
        assert!(draw_cut(&mut e, dev));
        assert!(!skip_repeats(&mut e), "main, cut open");
        as_drawing_side(|| assert!(skip_repeats(&mut e), "the drawing side, cut open"));
        keep_repeats(&mut e, true);
        as_drawing_side(|| assert!(!skip_repeats(&mut e), "the drawing side, kept"));
        keep_repeats(&mut e, false);
        draw_join(&mut e);
        assert!(skip_repeats(&mut e), "after the join");
        keep_repeats(&mut e, true);
        assert!(!skip_repeats(&mut e), "kept");
    }

    /// The drawing side of a cut starts from main's state, changes only its own, and the join
    /// gives main the serial order's state: the drawing side's value where main set nothing after
    /// the cut, main's where it did (also when it set a state again to the value it had). A second
    /// cut while one is open is refused, and so is a cut from the drawing side.
    #[test]
    fn the_drawing_side_has_its_own_state_and_the_join_gives_the_serial_one() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join, draw_open};
        let (mut e, dev) = texture_device(Store::Host);
        let d = Ptr::new(dev);
        for (state, value) in [(7, 1), (8, 1), (9, 1), (10, 1)] {
            set_render_state(&mut e, d, state, value);
        }
        set_viewport_words(&mut e, dev, [0, 0, 320, 240]);
        assert!(draw_cut(&mut e, dev));
        assert!(draw_open(&mut e));
        assert!(!draw_cut(&mut e, dev), "one cut at a time");
        as_drawing_side(|| {
            assert!(!draw_cut(&mut e, dev), "not from the drawing side");
            assert_eq!(render_state(&mut e, dev, 7), 1, "main's state at the cut");
            set_render_state(&mut e, d, 7, 2);
            set_render_state(&mut e, d, 8, 2);
            set_render_state(&mut e, d, 10, 2);
            set_viewport_words(&mut e, dev, [0, 0, 100, 100]);
            assert_eq!(render_state(&mut e, dev, 7), 2);
        });
        // Main, meanwhile: its own state, the drawing side's changes unseen.
        assert_eq!(render_state(&mut e, dev, 7), 1);
        assert_eq!(render_state(&mut e, dev, 10), 1);
        assert_eq!(device(&mut e, d).viewport[2], 320);
        set_render_state(&mut e, d, 8, 3);
        // Set again to the value it has: still main's after the join (it came after the draw).
        set_render_state(&mut e, d, 10, 1);
        as_drawing_side(|| set_render_state(&mut e, d, 9, 5));
        draw_join(&mut e);
        assert!(!draw_open(&mut e));
        assert_eq!(
            render_state(&mut e, dev, 7),
            2,
            "the drawing side's: main left it"
        );
        assert_eq!(render_state(&mut e, dev, 8), 3, "main's: set after the cut");
        assert_eq!(render_state(&mut e, dev, 9), 5, "the drawing side's");
        assert_eq!(
            render_state(&mut e, dev, 10),
            1,
            "main's: set again after the cut"
        );
        assert_eq!(
            device(&mut e, d).viewport[2],
            100,
            "the drawing side's viewport"
        );
        // The next cut starts from the joined state.
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(render_state(&mut e, dev, 8), 3));
        draw_join(&mut e);
    }

    /// A texture both sides bind is held by each: main unbinding and releasing it during the cut
    /// leaves it alive for the drawing side, which still answers it; at the join main's choice
    /// (no texture, set after the cut) stands and the texture goes. One the drawing side binds
    /// alone becomes main's at the join, held once.
    #[test]
    fn a_texture_the_drawing_side_binds_lives_until_the_join() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        let d = Ptr::new(dev);
        let first = new_texture(&mut e, dev, [16, 16, 1, 0, A8R8G8B8, 1]);
        let second = new_texture(&mut e, dev, [16, 16, 1, 0, A8R8G8B8, 1]);
        assert_eq!(set_texture(&mut e, d, 0, first), D3D_OK);
        assert!(draw_cut(&mut e, dev));
        assert_eq!(
            texture(&mut e, Ptr::new(first)).bound,
            2,
            "held by main and the copy"
        );
        // Main lets go of it altogether.
        assert_eq!(set_texture(&mut e, d, 0, 0), D3D_OK);
        assert_eq!(texture_release(&mut e, Ptr::new(first)), 0);
        assert!(
            device!(e).device_objects.textures.contains_key(&first),
            "alive"
        );
        as_drawing_side(|| {
            assert_eq!(texture_at(&mut e, dev, 0), first);
            assert_eq!(set_texture(&mut e, d, 1, second), D3D_OK);
        });
        draw_join(&mut e);
        assert!(
            !device!(e).device_objects.textures.contains_key(&first),
            "main's choice stands and nothing holds it any more"
        );
        assert_eq!(texture_at(&mut e, dev, 0), 0);
        assert_eq!(
            texture_at(&mut e, dev, 1),
            second,
            "the drawing side's binding"
        );
        assert_eq!(texture(&mut e, Ptr::new(second)).bound, 1, "held once");
    }

    /// The bindings at a cut, as the states: the drawing side starts from main's (stream 0, the
    /// indices), its own changes are unseen by main, and the join gives the serial order's: the
    /// drawing side's stream where main set none after the cut, main's indices set after it.
    #[test]
    fn the_drawing_side_has_its_own_bindings_and_the_join_gives_the_serial_ones() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        let a = new_buffer(&mut e, dev, false, 0x100, 0, 0);
        let b = new_buffer(&mut e, dev, false, 0x100, 0, 0);
        let i1 = new_buffer(&mut e, dev, true, 0x100, 0, 0);
        let i2 = new_buffer(&mut e, dev, true, 0x100, 0, 0);
        // `GetStreamSource(0)` and `GetIndices` as the calling side sees them (the count they add
        // given back).
        let bound = |e: &mut Engine, slot: u32| {
            let out = e.mem.alloc(12);
            let args: &[u32] = if slot == 101 {
                &[0, out, out + 4, out + 8]
            } else {
                &[out]
            };
            assert_eq!(e.vcall(dev, 4 * slot, args).u32(), D3D_OK);
            let buffer = e.mem.u32(out);
            e.mem.free(out);
            if buffer != 0 {
                e.vcall(buffer, 4 * 2, &[]);
            }
            buffer
        };
        assert_eq!(e.vcall(dev, 4 * 100, &[0, a, 0, 32]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 104, &[i1]).u32(), D3D_OK);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            assert_eq!(bound(&mut e, 101), a, "main's stream at the cut");
            assert_eq!(bound(&mut e, 105), i1, "main's indices at the cut");
            assert_eq!(e.vcall(dev, 4 * 100, &[0, b, 0, 32]).u32(), D3D_OK);
            assert_eq!(bound(&mut e, 101), b);
        });
        assert_eq!(
            bound(&mut e, 101),
            a,
            "main's own, the drawing side's unseen"
        );
        assert_eq!(e.vcall(dev, 4 * 104, &[i2]).u32(), D3D_OK);
        draw_join(&mut e);
        assert_eq!(
            bound(&mut e, 101),
            b,
            "the drawing side's: main set none after the cut"
        );
        assert_eq!(bound(&mut e, 105), i2, "main's: set after the cut");
    }

    /// A buffer whose last reference the drawing side lets go of during a cut ends only at the
    /// join: main's calls meanwhile still find it alive.
    #[test]
    fn a_buffer_the_drawing_side_releases_ends_at_the_join() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::alive;
        let (mut e, dev) = texture_device(Store::Host);
        let x = new_buffer(&mut e, dev, false, 0x100, 0, 0);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(e.vcall(x, 4 * 2, &[]).u32(), 0, "its last reference"));
        assert!(alive(&mut e, x), "kept until the join");
        draw_join(&mut e);
        assert!(!alive(&mut e, x), "ended at the join");
    }

    /// A lock from the drawing side gets a block of its own holding the range's bytes as they are:
    /// its writes do not reach the buffer's own bytes during the cut, which a lock of main's that
    /// reads nothing (NOOVERWRITE, as the game's buffer manager locks without reading back) finds.
    #[test]
    fn the_drawing_side_locks_a_buffer_in_a_block_of_its_own() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        let x = new_buffer(&mut e, dev, false, 0x100, 0, 0);
        let (hr, main_at) = lock_buffer(&mut e, x, 0, 16, 0);
        assert_eq!(hr, D3D_OK);
        e.mem.set_u32(main_at, 0x1234_5678);
        assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        assert!(draw_cut(&mut e, dev));
        let draw_at = as_drawing_side(|| {
            let (hr, at) = lock_buffer(&mut e, x, 0, 16, 0);
            assert_eq!(hr, D3D_OK);
            assert_eq!(e.mem.u32(at), 0x1234_5678, "the range's bytes as they are");
            e.mem.set_u32(at, 0x9abc_def0);
            assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
            at
        });
        let (hr, again) = lock_buffer(&mut e, x, 0, 16, 0x1000);
        assert_eq!(hr, D3D_OK);
        assert_ne!(
            again, draw_at,
            "main's lock never meets the drawing side's block"
        );
        assert_eq!(e.mem.u32(again), 0x1234_5678, "the buffer's own bytes");
        assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        draw_join(&mut e);
    }

    /// The calls of both sides reach the backend in the serial order: main's before the cut, the
    /// drawing side's (through the cut's slot, while main goes on), then main's after the cut, held
    /// until the join, and main's after the join.
    #[cfg(windows)]
    #[test]
    fn the_backend_sees_the_two_sides_calls_in_the_serial_order() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        struct States(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
        impl Backend for States {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                if let Cmd::SetRenderState { state, value, .. } = cmd {
                    self.0.lock().unwrap().push(format!("{state}={value}"));
                }
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let backend = States(std::sync::Arc::clone(&seen));
        super::super::d3d9real::test_stream(&mut e, dev, Stream::direct(Box::new(backend)));
        // `SetRenderState` through the device's table: the model, then the backend's stream.
        let state = |e: &mut Engine, s: u32, v: u32| {
            assert_eq!(e.vcall(dev, 4 * 57, &[s, v]).u32(), D3D_OK);
        };
        state(&mut e, 7, 1);
        assert!(draw_cut(&mut e, dev));
        state(&mut e, 8, 3);
        as_drawing_side(|| state(&mut e, 9, 2));
        assert_eq!(
            *seen.lock().unwrap(),
            ["7=1", "9=2"],
            "main's after the cut held"
        );
        draw_join(&mut e);
        state(&mut e, 10, 4);
        assert_eq!(*seen.lock().unwrap(), ["7=1", "9=2", "8=3", "10=4"]);
    }

    /// With a cut open the drawing side leaves out a sampler state or constant range set again to what
    /// ITS copy holds (that copy is the stream's state where its commands land), even where main's
    /// model holds something else; main sends every set until the join, a repeat of its own model
    /// too (the drawing side's commands come between in the stream); after the join repeats of the
    /// serial state are left out again.
    #[cfg(windows)]
    #[test]
    fn the_drawing_side_leaves_out_repeats_of_its_own_copy() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        struct Seen(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
        impl Backend for Seen {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                let seen = match cmd {
                    Cmd::SetSamplerState {
                        sampler,
                        kind,
                        value,
                        ..
                    } => format!("s{sampler}/{kind}={value}"),
                    Cmd::SetConstants { start, count, .. } => format!("c{start}x{count}"),
                    _ => return Reply::None,
                };
                self.0.lock().unwrap().push(seen);
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        keep_repeats(&mut e, false);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Seen(std::sync::Arc::clone(&seen)))),
        );
        let sampler = |e: &mut Engine, kind: u32, v: u32| {
            assert_eq!(e.vcall(dev, 4 * 69, &[0, kind, v]).u32(), D3D_OK);
        };
        let data = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_u32(data + 4 * i, 0x3f80_0000 + i);
        }
        let constant = |e: &mut Engine| {
            assert_eq!(e.vcall(dev, 4 * 94, &[60, data, 1]).u32(), D3D_OK);
        };
        sampler(&mut e, 1, 7);
        constant(&mut e);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            // Repeats of the state at the cut: left out.
            sampler(&mut e, 1, 7);
            constant(&mut e);
            // A change goes, then its repeat does not.
            sampler(&mut e, 1, 3);
            sampler(&mut e, 1, 3);
        });
        // Main: a repeat of its own model goes (the stream holds the drawing side's 3 there), and so
        // does every set of a state either side never changed.
        sampler(&mut e, 1, 7);
        sampler(&mut e, 2, 5);
        sampler(&mut e, 2, 5);
        constant(&mut e);
        // The drawing side, after main's sets: still against its own copy (3, not main's 7).
        as_drawing_side(|| sampler(&mut e, 1, 3));
        assert_eq!(
            *seen.lock().unwrap(),
            ["s0/1=7", "c60x1", "s0/1=3"],
            "main's after the cut held; the drawing side's repeats left out"
        );
        draw_join(&mut e);
        // After the join the serial state (main's 7 and 5, the constant) is the model: repeats left out.
        sampler(&mut e, 1, 7);
        sampler(&mut e, 2, 5);
        constant(&mut e);
        assert_eq!(
            *seen.lock().unwrap(),
            ["s0/1=7", "c60x1", "s0/1=3", "s0/1=7", "s0/2=5", "s0/2=5", "c60x1"]
        );
    }

    /// With real threads, a sync call of main's while a cut is open (a surface read back, under
    /// the device lock as a device function holds it) waits for the drawing job, which runs on the
    /// drawing helper and needs that lock for its own calls: the lock is given back meanwhile, and
    /// the reply comes after the drawing side's commands and main's held ones, on the direct and
    /// the threaded runner. A job that ends without closing its slot (one that stopped, say) does
    /// not leave main's call stuck or refused: the slot is closed for it. Under a time limit: a
    /// lock kept through the wait would leave both threads waiting for ever.
    #[cfg(windows)]
    #[test]
    fn mains_sync_call_during_a_cut_waits_for_the_drawing_job_with_real_threads() {
        let (done, finished) = std::sync::mpsc::channel();
        let body = std::thread::Builder::new()
            .name("sync-during-cut".into())
            .stack_size(16 << 20)
            .spawn(move || {
                sync_call_during_a_cut();
                let _ = done.send(());
            })
            .expect("the test's thread");
        match finished.recv_timeout(std::time::Duration::from_secs(30)) {
            Ok(()) => body.join().expect("the test's thread"),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                if let Err(payload) = body.join() {
                    std::panic::resume_unwind(payload);
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                panic!("main's sync call and the drawing job waited for each other (30 s)")
            }
        }
    }

    /// Stepped threads (no device lock): with direct calls on, a call still reaches the device function by its
    /// address and the model takes it.
    #[test]
    fn direct_device_calls_on_stepped_threads_reach_the_device_functions() {
        use engine_core::real_threads::{
            device_vcall, direct_begin, direct_calls, direct_end, direct_holds,
            force_direct_for_tests,
        };
        let (mut e, dev) = texture_device(Store::Host);
        force_direct_for_tests();
        let before = direct_calls();
        assert!(direct_begin(&e));
        assert_eq!(device_vcall(&mut e, dev, 4 * 57, &[7, 5]).u32(), D3D_OK);
        assert_eq!(device_vcall(&mut e, dev, 4 * 57, &[8, 6]).u32(), D3D_OK);
        assert!(!direct_holds(), "no device lock with stepped threads");
        let out = e.mem.alloc(4);
        assert_eq!(device_vcall(&mut e, dev, 4 * 58, &[8, out]).u32(), D3D_OK);
        assert_eq!(e.mem.u32(out), 6);
        assert_eq!(direct_calls() - before, 3, "made directly");
        direct_end();
        assert!(direct_begin(&e), "on again after the end");
        direct_end();
        assert_eq!(render_state(&mut e, dev, 7), 5);
    }

    /// With direct calls on and real threads, under a device lock the caller already holds (this test's device was
    /// made before the threads started, so its functions are behind the kernel lock, as in
    /// `sync_call_during_a_cut`): the same answers, no direct hold taken, nothing left held after.
    #[test]
    fn direct_device_calls_under_a_held_device_lock_answer_the_same() {
        use engine_core::real_threads::{
            device_guard, device_lock_held, device_vcall, direct_begin, direct_end, direct_holds,
            force_direct_for_tests,
        };
        let (mut e, dev) = texture_device(Store::Host);
        engine_core::real_threads::start(&mut e).expect("real threads on");
        force_direct_for_tests();
        assert!(direct_begin(&e));
        assert!(!direct_begin(&e), "one at a time");
        {
            let _device = device_guard(&e);
            assert_eq!(device_vcall(&mut e, dev, 4 * 57, &[8, 2]).u32(), D3D_OK);
            assert_eq!(
                device_vcall(&mut e, dev, 4 * 69, &[16, 1, 1]).u32(),
                D3DERR_INVALIDCALL
            );
            let out = e.mem.alloc(4);
            assert_eq!(device_vcall(&mut e, dev, 4 * 58, &[8, out]).u32(), D3D_OK);
            assert_eq!(e.mem.u32(out), 2);
            assert!(
                !direct_holds(),
                "the caller's own hold: no direct hold taken"
            );
        }
        direct_end();
        assert!(!direct_holds() && !device_lock_held(&e));
    }

    #[cfg(windows)]
    fn sync_call_during_a_cut() {
        use super::super::d3d9draw::{draw_close, draw_cut, draw_join};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Settings, Stream};
        use engine_core::real_threads::{device_guard, join_draw, post_draw};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};
        struct Log(Arc<Mutex<Vec<String>>>);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                match cmd {
                    Cmd::SetRenderState { state, value, .. } => {
                        self.0.lock().unwrap().push(format!("{state}={value}"));
                        Reply::None
                    }
                    Cmd::ReadSurface { size, .. } => {
                        self.0.lock().unwrap().push("read".into());
                        Reply::Bytes(Some(vec![0x5a; size as usize]))
                    }
                    _ => Reply::None,
                }
            }
        }
        const SURFACE: u32 = 0x0bad_5000;
        let (mut e, dev) = texture_device(Store::Host);
        engine_core::real_threads::start(&mut e).expect("real threads on");
        let at = e.mem.alloc(16);
        // `SetRenderState` through the device's table, under the device lock as the game's call
        // takes it (`real_threads::device_call`; this test's table is not in the layer's ranges).
        fn state(e: &mut Engine, dev: u32, s: u32, v: u32) {
            let _device = device_guard(e);
            assert_eq!(e.vcall(dev, 4 * 57, &[s, v]).u32(), D3D_OK);
        }
        for threaded in [false, true] {
            let seen = Arc::new(Mutex::new(Vec::new()));
            let backend = Box::new(Log(Arc::clone(&seen)));
            let stream = if threaded {
                Stream::threaded(backend, Settings::default())
            } else {
                Stream::direct(backend)
            };
            {
                let _device = device_guard(&e);
                super::super::d3d9real::test_stream(&mut e, dev, stream);
                super::super::d3d9real::test_forwarded(&mut e, SURFACE);
            }
            // Twice: a job that closes its slot, and one that ends without closing it.
            for closes in [true, false] {
                seen.lock().unwrap().clear();
                state(&mut e, dev, 7, 1);
                assert!(draw_cut(&mut e, dev));
                let go = Arc::new(AtomicBool::new(false));
                let job_go = Arc::clone(&go);
                assert!(post_draw(
                    &mut e,
                    Box::new(move |w: &mut Engine| {
                        // Only once main is about to make its sync call, and late enough that a
                        // reply not waiting for the job would come first.
                        while !job_go.load(Ordering::SeqCst) {
                            std::thread::yield_now();
                        }
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        state(w, dev, 9, 2);
                        if closes {
                            draw_close(w);
                        }
                    })
                ));
                state(&mut e, dev, 8, 3);
                let read = {
                    let _device = device_guard(&e);
                    go.store(true, Ordering::SeqCst);
                    let read = super::super::d3d9real::read_surface(&mut e, SURFACE, at, 16);
                    assert!(crate::device_held(&e), "the device lock is taken again");
                    read
                };
                let runner = if threaded { "threaded" } else { "direct" };
                let how = if closes { "closed" } else { "left open" };
                assert!(read, "{runner}, slot {how}: the surface read back");
                assert_eq!(e.mem.u32(at), 0x5a5a_5a5a, "{runner}, slot {how}");
                assert_eq!(
                    *seen.lock().unwrap(),
                    ["7=1", "9=2", "8=3", "read"],
                    "{runner}, slot {how}: the drawing side's commands, main's held ones, then \
                     the read"
                );
                assert!(join_draw(&e));
                draw_join(&mut e);
                let _device = device_guard(&e);
                assert_eq!(render_state(&mut e, dev, 9), 2, "the serial order's state");
                assert_eq!(render_state(&mut e, dev, 8), 3);
            }
        }
        draw_finish_and_the_end_of_the_process(&mut e, dev);
    }

    /// The rest of the real-threads test (the drawing helper is one per process, so one test
    /// posts): `draw_finish` joins a job and the cut in one call; at the end of the process a slow
    /// job is waited for, one that never closes its slot is joined, and one that cannot end in
    /// time is left behind after the limit, so the end never hangs.
    #[cfg(windows)]
    fn draw_finish_and_the_end_of_the_process(e: &mut Engine, dev: u32) {
        use super::super::d3d9draw::{draw_close, draw_cut, draw_finish, draw_join, draw_open};
        use engine_core::real_threads::{draw_posted, join_draw, post_draw, DrawAtExit};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        use std::time::{Duration, Instant};
        fn state(e: &mut Engine, dev: u32, s: u32, v: u32) {
            let _device = engine_core::real_threads::device_guard(e);
            assert_eq!(e.vcall(dev, 4 * 57, &[s, v]).u32(), D3D_OK);
        }
        let read_state = |e: &mut Engine, s: u32| {
            let _device = engine_core::real_threads::device_guard(e);
            render_state(e, dev, s)
        };
        // draw_finish: the job's change is main's after one call, the cut closed.
        assert!(draw_cut(e, dev));
        assert!(post_draw(
            e,
            Box::new(move |w: &mut Engine| {
                std::thread::sleep(Duration::from_millis(20));
                state(w, dev, 11, 6);
                draw_close(w);
            })
        ));
        draw_finish(e);
        assert!(!draw_posted() && !draw_open(e), "joined, cut closed");
        assert_eq!(read_state(e, 11), 6);
        // A job posted and taken by the helper (one not taken yet is dropped unrun at the end).
        fn post_running(e: &mut Engine, job: impl FnOnce(&mut Engine) + Send + 'static) {
            let running = Arc::new(AtomicBool::new(false));
            let flag = Arc::clone(&running);
            assert!(post_draw(
                e,
                Box::new(move |w: &mut Engine| {
                    flag.store(true, Ordering::SeqCst);
                    job(w)
                })
            ));
            while !running.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
        }
        // The end of the process, a slow job: waited for, joined.
        assert!(draw_cut(e, dev));
        post_running(e, move |w: &mut Engine| {
            std::thread::sleep(Duration::from_millis(150));
            state(w, dev, 12, 7);
            draw_close(w);
        });
        let started = Instant::now();
        assert_eq!(
            crate::finish_drawing_at_exit(Duration::from_secs(5)),
            DrawAtExit::Joined
        );
        assert!(
            started.elapsed() >= Duration::from_millis(100),
            "it waited for the job"
        );
        assert!(!draw_posted());
        assert_eq!(
            crate::finish_drawing_at_exit(Duration::from_secs(5)),
            DrawAtExit::None,
            "a second call finds nothing"
        );
        draw_join(e);
        // A job that never closes its slot: joined all the same.
        assert!(draw_cut(e, dev));
        post_running(e, move |w: &mut Engine| state(w, dev, 13, 8));
        assert_eq!(
            crate::finish_drawing_at_exit(Duration::from_secs(5)),
            DrawAtExit::Joined
        );
        draw_join(e);
        assert!(!draw_open(e));
        // A job that cannot end in time: left after the limit, no hang.
        let release = Arc::new(AtomicBool::new(false));
        let job_release = Arc::clone(&release);
        post_running(e, move |_| {
            while !job_release.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        let started = Instant::now();
        assert_eq!(
            crate::finish_drawing_at_exit(Duration::from_millis(100)),
            DrawAtExit::StillRunning
        );
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the limit holds"
        );
        release.store(true, Ordering::SeqCst);
        assert!(join_draw(e), "still posted, joined once it ends");
    }

    /// A device with mixed vertex processing (so `SetSoftwareVertexProcessing` takes both
    /// values) on the texture table: three vertex buffers, index buffers, declarations, vertex
    /// and pixel shaders and textures to bind (TEST DATA).
    struct Bound {
        vbs: [u32; 3],
        ibs: [u32; 3],
        decls: [u32; 3],
        vss: [u32; 3],
        pss: [u32; 3],
        textures: [u32; 3],
    }

    fn mixed_device() -> (Engine, u32, Bound) {
        let (mut e, d3d, present) = d3d();
        set_texture_store(&mut e, Store::Host);
        let out = e.mem.alloc(4);
        let mixed = D3DCREATE_MIXED_VERTEXPROCESSING;
        assert_eq!(
            e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, mixed, present, out])
                .u32(),
            D3D_OK
        );
        let dev = e.mem.u32(out);
        // The test table's caps with six user clip planes (`MaxUserClipPlanes`, +0xA4).
        let hex = |b: &[u8]| -> String { b.iter().map(|x| format!("{x:02x}")).collect() };
        let mut caps = vec![0u8; 304];
        caps[..4].copy_from_slice(&1u32.to_le_bytes());
        caps[CAPS_SIMULTANEOUS_RTS..CAPS_SIMULTANEOUS_RTS + 4].copy_from_slice(&4u32.to_le_bytes());
        let plain = hex(&caps);
        caps[0xa4..0xa8].copy_from_slice(&6u32.to_le_bytes());
        let table = test_table().replace(&plain, &hex(&caps))
            + "\nDomain\td1\t15,31545844"
            + "\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1";
        assert!(table.contains(&hex(&caps)), "the caps replaced");
        d3d9::load_adapter_table(&mut e, &table);
        let made = |e: &mut Engine, slot: u32, args: &[u32]| {
            let mut a = args.to_vec();
            a.push(out);
            if matches!(slot, 23 | 26 | 27) {
                // The shared handle.
                a.push(0);
            }
            assert_eq!(e.vcall(dev, 4 * slot, &a).u32(), D3D_OK, "slot {slot}");
            e.mem.u32(out)
        };
        let tokens = |e: &mut Engine, version: u32, v: u32| {
            let f = e.mem.alloc(16);
            for (i, t) in [version, 0x1000 + v, 0x0000_ffff].iter().enumerate() {
                e.mem.set_u32(f + 4 * i as u32, *t);
            }
            f
        };
        let element = |e: &mut Engine, v: u32| {
            let el = e.mem.alloc(16);
            e.mem.set_u16(el + 4, v as u16);
            e.mem.set_u16(el + 8, 0xff);
            e.mem.set_u8(el + 12, 17);
            el
        };
        let mut bound = Bound {
            vbs: [0; 3],
            ibs: [0; 3],
            decls: [0; 3],
            vss: [0; 3],
            pss: [0; 3],
            textures: [0; 3],
        };
        for i in 0..3 {
            bound.vbs[i] = made(&mut e, 26, &[64, 0, 0x142, 1]);
            bound.ibs[i] = made(&mut e, 27, &[64, 0, 101, 1]);
            let el = element(&mut e, i as u32);
            bound.decls[i] = made(&mut e, 86, &[el]);
            let f = tokens(&mut e, 0xfffe_0300, i as u32);
            bound.vss[i] = made(&mut e, 91, &[f]);
            let f = tokens(&mut e, 0xffff_0300, i as u32);
            bound.pss[i] = made(&mut e, 106, &[f]);
            bound.textures[i] = made(&mut e, 23, &[4, 4, 1, 0, A8R8G8B8, 1]);
        }
        (e, dev, bound)
    }

    /// The words a getter writes: `slot` called with `args` and then `out` (where the getter
    /// takes its out pointer last), `n` words read back.
    fn got(e: &mut Engine, dev: u32, slot: u32, args: &[u32], n: u32) -> Vec<u32> {
        let out = e.mem.alloc(4 * n);
        let mut a = args.to_vec();
        a.push(out);
        assert_eq!(
            e.vcall(dev, 4 * slot, &a).u32(),
            D3D_OK,
            "getter slot {slot}"
        );
        let words = (0..n).map(|i| e.mem.u32(out + 4 * i)).collect();
        e.mem.free(out);
        words
    }

    /// `slot` called with `words` written to memory and handed by address after `args`.
    fn with_words(e: &mut Engine, dev: u32, slot: u32, args: &[u32], words: &[u32]) -> u32 {
        let at = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *w);
        }
        let mut a = args.to_vec();
        a.push(at);
        let hr = e.vcall(dev, 4 * slot, &a).u32();
        e.mem.free(at);
        hr
    }

    type Setter = fn(&mut Engine, u32, &Bound, u32);
    type Getter = fn(&mut Engine, u32, &Bound) -> Vec<u32>;

    /// Every piece of the device's state the join merges, set through the device's own calls
    /// (so each setter's note of what main set is tested too) and read from the model as the
    /// calling side sees it: for each, the value set before the cut (A), the drawing side's
    /// change (B) and main's change after the cut (C). Main keeps A during the cut; with no change
    /// of main's the join gives B (the drawing side's, the serial order's); with main's change it
    /// gives C. Where a piece can be absent before the cut (a transform, a clip plane, a texture,
    /// a stream, a constant never set), a pass without A checks the drawing side's value
    /// arriving where main had none.
    #[test]
    fn every_kind_of_state_merges_at_the_join_as_the_serial_order() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::binding;
        fn float_words(v: u32, n: usize) -> Vec<u32> {
            (0..n)
                .map(|i| (v as f32 + i as f32 / 8.0).to_bits())
                .collect()
        }
        fn ok(hr: u32) {
            assert_eq!(hr, D3D_OK);
        }
        fn model(e: &mut Engine, d: u32) -> &mut Device {
            device(e, Ptr::new(d))
        }
        fn constant(e: &mut Engine, d: u32, slot: u32, start: u32, words: &[u32]) {
            let at = e.mem.alloc(16);
            for (i, w) in words.iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, *w);
            }
            ok(e.vcall(d, 4 * slot, &[start, at, 1]).u32());
            e.mem.free(at);
        }
        fn read(e: &mut Engine, f: impl FnOnce(&mut Engine, Ptr) -> u32) -> Vec<u32> {
            let out = e.mem.alloc(4);
            ok(f(e, Ptr::new(out)));
            let v = e.mem.u32(out);
            e.mem.free(out);
            vec![v]
        }
        let cases: Vec<(&str, bool, Setter, Getter)> = vec![
            (
                "render state",
                false,
                |e, d, _, v| ok(e.vcall(d, 4 * 57, &[7, v]).u32()),
                |e, d, _| vec![model(e, d).render_states.0[7].unwrap_or(u32::MAX)],
            ),
            (
                "stage state",
                false,
                |e, d, _, v| ok(e.vcall(d, 4 * 67, &[1, 1, v + 1]).u32()),
                |e, d, _| read(e, |e, o| get_texture_stage_state(e, Ptr::new(d), 1, 1, o)),
            ),
            (
                "sampler state",
                false,
                |e, d, _, v| ok(e.vcall(d, 4 * 69, &[2, 5, v]).u32()),
                |e, d, _| read(e, |e, o| get_sampler_state(e, Ptr::new(d), 2, 5, o)),
            ),
            (
                "transform",
                true,
                |e, d, _, v| ok(with_words(e, d, 44, &[17], &float_words(v, 16))),
                |e, d, _| {
                    model(e, d)
                        .transforms
                        .get(&17)
                        .map_or(Vec::new(), |m| m.to_vec())
                },
            ),
            (
                "clip plane",
                true,
                |e, d, _, v| ok(with_words(e, d, 55, &[1], &float_words(v, 4))),
                |e, d, _| {
                    model(e, d)
                        .clip_planes
                        .get(&1)
                        .map_or(Vec::new(), |p| p.to_vec())
                },
            ),
            (
                "light",
                true,
                |e, d, _, v| {
                    let mut l = float_words(v, 26);
                    l[0] = 1 + v % 3;
                    ok(with_words(e, d, 51, &[2], &l))
                },
                |e, d, _| {
                    model(e, d)
                        .lights
                        .get(&2)
                        .map_or(Vec::new(), |l| l.to_vec())
                },
            ),
            (
                "light enable",
                false,
                |e, d, _, v| ok(e.vcall(d, 4 * 53, &[3, v % 2]).u32()),
                |e, d, _| vec![u32::from(model(e, d).enabled_lights.contains(&3))],
            ),
            (
                "material",
                false,
                |e, d, _, v| ok(with_words(e, d, 49, &[], &float_words(v, 17))),
                |e, d, _| model(e, d).material.map_or(Vec::new(), |m| m.to_vec()),
            ),
            (
                "viewport",
                false,
                |e, d, _, v| set_viewport_words(e, d, [0, 0, 100 * v, 50 * v]),
                |e, d, _| model(e, d).viewport.to_vec(),
            ),
            (
                "scissor",
                false,
                |e, d, _, v| ok(with_words(e, d, 75, &[], &[0, 0, 10 * v, 10 * v])),
                |e, d, _| model(e, d).scissor.to_vec(),
            ),
            (
                "gamma ramp",
                false,
                |e, d, _, v| {
                    let ramp: Vec<u32> = (0..384).map(|i| i * v).collect();
                    with_words(e, d, 21, &[0, 0], &ramp);
                },
                |e, d, _| {
                    model(e, d)
                        .gamma_ramp
                        .as_ref()
                        .map_or(Vec::new(), |r| r.iter().map(|&w| u32::from(w)).collect())
                },
            ),
            (
                "software vertex processing",
                false,
                |e, d, _, v| ok(e.vcall(d, 4 * 77, &[v % 2]).u32()),
                |e, d, _| vec![u32::from(model(e, d).software_vertex_processing)],
            ),
            (
                // A: in a scene; B: the drawing side ends it; C: main ends it and begins another.
                "in scene",
                false,
                |e, d, _, v| {
                    if v != 1 {
                        ok(e.vcall(d, 4 * 42, &[]).u32());
                    }
                    if v != 2 {
                        ok(e.vcall(d, 4 * 41, &[]).u32());
                    }
                },
                |e, d, _| vec![u32::from(model(e, d).in_scene)],
            ),
            (
                "texture",
                true,
                |e, d, b, v| ok(e.vcall(d, 4 * 65, &[3, b.textures[v as usize - 1]]).u32()),
                |e, d, _| vec![texture_at(e, d, 3)],
            ),
            (
                "stream",
                true,
                |e, d, b, v| {
                    ok(e.vcall(d, 4 * 100, &[1, b.vbs[v as usize - 1], 4 * v, 16])
                        .u32())
                },
                |e, d, _| binding(e, d, "stream 1"),
            ),
            (
                "indices",
                false,
                |e, d, b, v| ok(e.vcall(d, 4 * 104, &[b.ibs[v as usize - 1]]).u32()),
                |e, d, _| binding(e, d, "indices"),
            ),
            (
                "declaration",
                false,
                |e, d, b, v| ok(e.vcall(d, 4 * 87, &[b.decls[v as usize - 1]]).u32()),
                |e, d, _| binding(e, d, "declaration"),
            ),
            (
                "FVF",
                false,
                |e, d, _, v| {
                    ok(e.vcall(d, 4 * 89, &[[0x2, 0x12, 0x42][v as usize - 1]])
                        .u32())
                },
                |e, d, _| binding(e, d, "fvf"),
            ),
            (
                "vertex shader",
                false,
                |e, d, b, v| ok(e.vcall(d, 4 * 92, &[b.vss[v as usize - 1]]).u32()),
                |e, d, _| binding(e, d, "vertex shader"),
            ),
            (
                "pixel shader",
                false,
                |e, d, b, v| ok(e.vcall(d, 4 * 107, &[b.pss[v as usize - 1]]).u32()),
                |e, d, _| binding(e, d, "pixel shader"),
            ),
            (
                "vertex float constant",
                true,
                |e, d, _, v| constant(e, d, 94, 10, &float_words(v, 4)),
                |e, d, _| binding(e, d, "constant 0 10"),
            ),
            (
                "vertex integer constant",
                true,
                |e, d, _, v| constant(e, d, 96, 2, &[v, v + 1, v + 2, v + 3]),
                |e, d, _| binding(e, d, "constant 1 2"),
            ),
            (
                "pixel float constant",
                true,
                |e, d, _, v| constant(e, d, 109, 5, &float_words(v, 4)),
                |e, d, _| binding(e, d, "constant 3 5"),
            ),
        ];
        for (name, can_be_absent, set, get) in cases {
            for (before, main_after) in [(true, false), (true, true), (false, false), (false, true)]
            {
                if !before && !can_be_absent {
                    continue;
                }
                let (mut e, dev, b) = mixed_device();
                let what = format!("{name}, set before: {before}, main after: {main_after}");
                if before {
                    set(&mut e, dev, &b, 1);
                }
                let at_cut = get(&mut e, dev, &b);
                assert!(draw_cut(&mut e, dev), "{what}");
                let drawn = as_drawing_side(|| {
                    assert_eq!(get(&mut e, dev, &b), at_cut, "{what}: main's at the cut");
                    set(&mut e, dev, &b, 2);
                    get(&mut e, dev, &b)
                });
                assert_ne!(drawn, at_cut, "{what}: the drawing side's value differs");
                assert_eq!(get(&mut e, dev, &b), at_cut, "{what}: main keeps its own");
                let want = if main_after {
                    set(&mut e, dev, &b, 3);
                    let mine = get(&mut e, dev, &b);
                    assert_ne!(mine, drawn, "{what}: main's value differs");
                    mine
                } else {
                    drawn
                };
                draw_join(&mut e);
                assert_eq!(get(&mut e, dev, &b), want, "{what}: after the join");
            }
        }
    }

    /// The references of `object` (an `AddRef` and its `Release`).
    fn references(e: &mut Engine, object: u32) -> u32 {
        e.vcall(object, 4, &[]);
        e.vcall(object, 4 * 2, &[]).u32()
    }

    /// Render targets and the depth surface at the join, with their references: the copy holds
    /// one of each target it binds; at the join the target not kept lets go of it, so a target
    /// the program released while bound goes exactly when nothing binds it, in both branches
    /// (the drawing side's kept where main set none, main's kept where it set one).
    #[test]
    fn render_targets_and_depth_merge_with_their_references() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let dev = e.mem.u32(out);
        // TEST DATA: A8R8G8B8 render targets (no multisampling) and D24S8 depth surfaces.
        let table = test_table()
            + "\nDomain\td1\t15,16\nCheckDeviceFormat\t0 1 16 1 1\t8876086a\t15=0\td1"
            + "\nDomain\td2\t0,1,2,3,4\nCheckDeviceMultiSampleType\t0 1 15 1\t8876086a/0\t0=0/1,4=0/2\td2"
            + "\nDomain\td3\t4b,50\nCheckDeviceFormat\t0 1 16 2 1\t0\t50=8876086a\td3";
        d3d9::load_adapter_table(&mut e, &table);
        let make = |e: &mut Engine, slot: u32, format: u32| {
            assert_eq!(
                e.vcall(dev, 4 * slot, &[640, 480, format, 0, 0, 0, out, 0])
                    .u32(),
                D3D_OK
            );
            e.mem.u32(out)
        };
        let [t1, t2, t3, t4] = [0; 4].map(|_| make(&mut e, 28, A8R8G8B8));
        let [z1, z2] = [0; 2].map(|_| make(&mut e, 29, 0x4b));
        let surface_alive =
            |e: &mut Engine, s: u32| device!(e).device_objects.surfaces.contains_key(&s);
        // Pass 1: the drawing side switches target 1 and the depth away from main's; main sets
        // none. Main's (t1, z1), released by the program while bound, go at the join.
        assert_eq!(e.vcall(dev, 4 * 37, &[1, t1]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 39, &[z1]).u32(), D3D_OK);
        assert_eq!(
            references(&mut e, t1),
            2,
            "the program's and main's binding"
        );
        assert!(draw_cut(&mut e, dev));
        assert_eq!(references(&mut e, t1), 3, "and the copy's");
        assert_eq!(references(&mut e, z1), 3);
        e.vcall(t1, 4 * 2, &[]);
        e.vcall(z1, 4 * 2, &[]);
        as_drawing_side(|| {
            assert_eq!(e.vcall(dev, 4 * 37, &[1, t2]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 39, &[z2]).u32(), D3D_OK);
            assert_eq!(got(&mut e, dev, 38, &[1], 1)[0], t2);
            e.vcall(t2, 4 * 2, &[]);
            assert_eq!(got(&mut e, dev, 40, &[], 1)[0], z2);
            e.vcall(z2, 4 * 2, &[]);
        });
        assert_eq!(got(&mut e, dev, 38, &[1], 1)[0], t1, "main's own");
        e.vcall(t1, 4 * 2, &[]);
        draw_join(&mut e);
        assert_eq!(got(&mut e, dev, 38, &[1], 1)[0], t2, "the drawing side's");
        e.vcall(t2, 4 * 2, &[]);
        assert_eq!(got(&mut e, dev, 40, &[], 1)[0], z2);
        e.vcall(z2, 4 * 2, &[]);
        assert!(
            !surface_alive(&mut e, t1),
            "main's target goes: nothing holds it"
        );
        assert!(!surface_alive(&mut e, z1), "main's depth goes");
        assert_eq!(
            references(&mut e, t2),
            2,
            "the program's and main's binding, once"
        );
        assert_eq!(references(&mut e, z2), 2);
        // Pass 2: both switch target 1; main's (t3) stands, the drawing side's (t4), released by
        // the program, goes at the join; main unbinding the depth stands too.
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            assert_eq!(e.vcall(dev, 4 * 37, &[1, t4]).u32(), D3D_OK);
        });
        e.vcall(t4, 4 * 2, &[]);
        assert!(surface_alive(&mut e, t4), "the copy holds it");
        assert_eq!(e.vcall(dev, 4 * 37, &[1, t3]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 39, &[0]).u32(), D3D_OK);
        draw_join(&mut e);
        assert_eq!(
            got(&mut e, dev, 38, &[1], 1)[0],
            t3,
            "main's: set after the cut"
        );
        e.vcall(t3, 4 * 2, &[]);
        assert!(!surface_alive(&mut e, t4), "the drawing side's goes");
        assert!(surface_alive(&mut e, t2), "the program's still");
        assert_eq!(
            references(&mut e, t2),
            1,
            "nothing binds it: the program's alone"
        );
        assert_eq!(
            references(&mut e, t3),
            2,
            "the program's and main's binding"
        );
        assert!(surface_alive(&mut e, z2), "still the program's");
        assert_eq!(
            references(&mut e, z2),
            1,
            "main unbound it: the program's alone"
        );
    }

    /// Constants where both sides set overlapping registers: each register is main's where main
    /// set it after the cut, the drawing side's where only it did, and the value before the cut
    /// where neither did.
    #[test]
    fn overlapping_constants_merge_register_by_register() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev, _) = mixed_device();
        let set = |e: &mut Engine, start: u32, count: u32, v: u32| {
            let at = e.mem.alloc(16 * count);
            for i in 0..4 * count {
                e.mem.set_u32(at + 4 * i, v);
            }
            assert_eq!(e.vcall(dev, 4 * 94, &[start, at, count]).u32(), D3D_OK);
        };
        let get = |e: &mut Engine| {
            let at = e.mem.alloc(16 * 8);
            assert_eq!(e.vcall(dev, 4 * 95, &[0, at, 8]).u32(), D3D_OK);
            (0..8).map(|r| e.mem.u32(at + 16 * r)).collect::<Vec<_>>()
        };
        set(&mut e, 0, 8, 1);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| set(&mut e, 2, 5, 2));
        set(&mut e, 4, 2, 3);
        draw_join(&mut e);
        assert_eq!(get(&mut e), [1, 1, 2, 2, 3, 3, 2, 1]);
    }

    /// Main enabling a light only the drawing side set during the cut: the drawing side's light
    /// stands (main's `LightEnable` made a default only in its own copy, and came after the
    /// drawing side's `SetLight` in the serial order); one neither side set gets the default.
    #[test]
    fn mains_light_enable_keeps_the_drawing_sides_light() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev, _) = mixed_device();
        let light: Vec<u32> = (0..26)
            .map(|i| if i == 0 { 1 } else { 0x4000_0000 + i })
            .collect();
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(with_words(&mut e, dev, 51, &[4], &light), D3D_OK));
        assert_eq!(e.vcall(dev, 4 * 53, &[4, 1]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 53, &[6, 1]).u32(), D3D_OK);
        draw_join(&mut e);
        let d = device(&mut e, Ptr::new(dev));
        assert_eq!(
            d.lights.get(&4).map(|l| l.to_vec()),
            Some(light),
            "the drawing side's light"
        );
        assert!(d.enabled_lights.contains(&4), "main's enable");
        assert_eq!(
            d.lights.get(&6),
            Some(&default_light()),
            "the default main's LightEnable made"
        );
        assert!(d.enabled_lights.contains(&6));
    }

    /// A draw from memory on the drawing side (stream 0 left empty with the stride, the device
    /// marked as having drawn from memory) reaches main at the join; one of main's after the cut
    /// keeps main's stream 0.
    #[test]
    fn a_draw_from_memory_on_the_drawing_side_merges_at_the_join() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev, b) = mixed_device();
        let stream0 = |e: &mut Engine| {
            let out = e.mem.alloc(12);
            assert_eq!(
                e.vcall(dev, 4 * 101, &[0, out, out + 4, out + 8]).u32(),
                D3D_OK
            );
            let w = [e.mem.u32(out), e.mem.u32(out + 8)];
            if w[0] != 0 {
                e.vcall(w[0], 4 * 2, &[]);
            }
            w
        };
        assert_eq!(e.vcall(dev, 4 * 89, &[0x2]).u32(), D3D_OK);
        assert_eq!(e.vcall(dev, 4 * 100, &[0, b.vbs[0], 0, 12]).u32(), D3D_OK);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            // Outside a scene before any draw from memory: refused, stream 0 empty, the stride kept.
            assert_eq!(
                e.vcall(dev, 4 * 83, &[4, 1, 0x1000, 24]).u32(),
                D3DERR_INVALIDCALL
            );
            assert_eq!(stream0(&mut e), [0, 24]);
            assert_eq!(e.vcall(dev, 4 * 41, &[]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 83, &[4, 1, 0x1000, 24]).u32(), D3D_OK);
            assert_eq!(e.vcall(dev, 4 * 42, &[]).u32(), D3D_OK);
        });
        assert_eq!(stream0(&mut e), [b.vbs[0], 12], "main's own");
        draw_join(&mut e);
        assert_eq!(stream0(&mut e), [0, 0], "the drawing side's stream 0");
        // Drawn from memory: outside a scene it is taken now.
        assert_eq!(e.vcall(dev, 4 * 83, &[4, 1, 0x1000, 24]).u32(), D3D_OK);
        // Main's stream 0 set after the cut stands.
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            assert_eq!(e.vcall(dev, 4 * 83, &[4, 1, 0x1000, 20]).u32(), D3D_OK);
        });
        assert_eq!(e.vcall(dev, 4 * 100, &[0, b.vbs[1], 0, 16]).u32(), D3D_OK);
        draw_join(&mut e);
        assert_eq!(stream0(&mut e), [b.vbs[1], 16]);
    }

    /// The drawing side's writes into a buffer, for static (kept outside the game's memory) and
    /// dynamic buffers: a later lock of its own in the same cut starts from them (a partial write
    /// keeps the earlier bytes, not the buffer's old ones); at the join they become the buffer's,
    /// except where main locked it after the cut (main's bytes come later in the serial order).
    #[test]
    fn the_drawing_sides_buffer_writes_reach_its_later_locks_and_the_join() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        for dynamic in [false, true] {
            let (mut e, dev) = texture_device(Store::Host);
            let (usage, pool) = if dynamic { (0x200, 0) } else { (0, 1) };
            let x = new_buffer(&mut e, dev, false, 0x100, usage, pool);
            let word = |e: &mut Engine, at: u32| {
                let (hr, p) = lock_buffer(e, x, at, 4, 0);
                assert_eq!(hr, D3D_OK);
                let w = e.mem.u32(p);
                assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
                w
            };
            let put = |e: &mut Engine, at: u32, w: u32| {
                let (hr, p) = lock_buffer(e, x, at, 4, 0);
                assert_eq!(hr, D3D_OK);
                e.mem.set_u32(p, w);
                assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
            };
            for at in [0, 0x10, 0x20] {
                put(&mut e, at, 0x1111_1111);
            }
            assert!(draw_cut(&mut e, dev));
            as_drawing_side(|| {
                // A range lock, then a whole-buffer lock that writes only elsewhere.
                put(&mut e, 0x10, 0x2222_2222);
                put(&mut e, 0x20, 0x2222_2222);
                let (hr, p) = lock_buffer(&mut e, x, 0, 0, 0);
                assert_eq!(hr, D3D_OK);
                assert_eq!(e.mem.u32(p + 0x10), 0x2222_2222, "its own earlier write");
                assert_eq!(e.mem.u32(p), 0x1111_1111, "the buffer's bytes elsewhere");
                e.mem.set_u32(p + 0x30, 0x3333_3333);
                assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
                assert_eq!(word(&mut e, 0x30), 0x3333_3333);
                assert_eq!(
                    word(&mut e, 0x10),
                    0x2222_2222,
                    "kept through the whole lock"
                );
            });
            // (A lock of main's counts as main's write: main reads where the drawing side did not.)
            assert_eq!(word(&mut e, 0), 0x1111_1111, "main: the buffer's own bytes");
            // Main writes 0x20 after the cut: its bytes come later.
            put(&mut e, 0x20, 0x4444_4444);
            draw_join(&mut e);
            let kind = if dynamic { "dynamic" } else { "static" };
            assert_eq!(
                word(&mut e, 0x10),
                0x2222_2222,
                "{kind}: the drawing side's"
            );
            assert_eq!(
                word(&mut e, 0x30),
                0x3333_3333,
                "{kind}: the drawing side's"
            );
            assert_eq!(
                word(&mut e, 0x20),
                0x4444_4444,
                "{kind}: main's, locked later"
            );
            assert_eq!(word(&mut e, 0), 0x1111_1111, "{kind}: untouched");
            // The next cut's drawing side starts from the joined bytes.
            assert!(draw_cut(&mut e, dev));
            as_drawing_side(|| assert_eq!(word(&mut e, 0x30), 0x3333_3333));
            draw_join(&mut e);
        }
    }

    /// A `Present` of main's during the cut leaves the frame's unlocked staging blocks (the
    /// drawing side may still read them) to the join, which frees them.
    #[test]
    fn a_present_during_a_cut_leaves_the_staging_blocks_to_the_join() {
        use super::super::d3d9draw::{draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        let x = new_buffer(&mut e, dev, false, 0x100, 0, 1);
        let (hr, _) = lock_buffer(&mut e, x, 0, 16, 0);
        assert_eq!(hr, D3D_OK);
        assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        let waiting = |e: &mut Engine| device!(e).device_objects.unlocked_staging.len();
        assert_eq!(
            waiting(&mut e),
            1,
            "the static buffer's block waits for a Present"
        );
        assert!(draw_cut(&mut e, dev));
        assert_eq!(present(&mut e, dev), D3D_OK);
        assert_eq!(waiting(&mut e), 1, "kept through main's Present");
        draw_join(&mut e);
        assert_eq!(waiting(&mut e), 0, "freed at the join");
        // Without a Present in the cut, the join frees nothing.
        let (hr, _) = lock_buffer(&mut e, x, 0, 16, 0);
        assert_eq!(hr, D3D_OK);
        assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        assert!(draw_cut(&mut e, dev));
        draw_join(&mut e);
        assert_eq!(waiting(&mut e), 1);
    }

    /// A texture whose last reference the drawing side lets go of (bound nowhere) ends at the
    /// join, not during the cut, where main may still use it.
    #[test]
    fn a_texture_the_drawing_side_releases_ends_at_the_join() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        let (mut e, dev) = texture_device(Store::Host);
        let t = new_texture(&mut e, dev, [16, 16, 1, 0, A8R8G8B8, 1]);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(e.vcall(t, 4 * 2, &[]).u32(), 0, "its last reference"));
        assert!(
            device!(e).device_objects.textures.contains_key(&t),
            "kept until the join"
        );
        draw_join(&mut e);
        assert!(
            !device!(e).device_objects.textures.contains_key(&t),
            "ended at the join"
        );
    }

    /// A Reset while a cut is open joins it first (piece 8 waits before a reset; this covers a
    /// reset it missed, in release builds too): the copy's holds of the back buffer go before the
    /// reset frees it, so the reset succeeds and the device has its new back buffer.
    #[test]
    fn a_reset_during_a_cut_joins_it_first() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_open};
        let (mut e, d3d, present) = d3d();
        let out = e.mem.alloc(4);
        e.vcall(d3d, CREATE_DEVICE, &[0, 1, 0x11c, 0x40, present, out]);
        let dev = e.mem.u32(out);
        let old = got(&mut e, dev, 38, &[0], 1)[0];
        e.vcall(old, 4 * 2, &[]);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(e.vcall(dev, 4 * 57, &[9, 5]).u32(), D3D_OK));
        assert_eq!(e.vcall(dev, 4 * 16, &[present]).u32(), D3D_OK, "the reset");
        assert!(!draw_open(&mut e), "joined");
        let new = got(&mut e, dev, 38, &[0], 1)[0];
        assert!(new != 0 && device!(e).device_objects.surfaces.contains_key(&new));
        e.vcall(new, 4 * 2, &[]);
    }

    /// Main's locks of a buffer the drawing side wrote in the cut, by how they read: one that reads
    /// the buffer (no flags, or READONLY) waits for the drawing job and sees the drawing side's
    /// bytes; a READONLY one does not count as main's write, so the join keeps the drawing side's
    /// bytes there; one with DISCARD or NOOVERWRITE reads nothing and does not wait, and its bytes
    /// stand at the join (main's came later), the drawing side's elsewhere.
    #[test]
    fn mains_locks_during_a_cut_wait_only_when_they_read() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use super::super::d3d9resource::main_lock_waits;
        for dynamic in [false, true] {
            let (mut e, dev) = texture_device(Store::Host);
            let (usage, pool) = if dynamic { (0x200, 0) } else { (0, 1) };
            let x = new_buffer(&mut e, dev, false, 0x100, usage, pool);
            let word = |e: &mut Engine, at: u32, flags: u32| {
                let (hr, p) = lock_buffer(e, x, at, 4, flags);
                assert_eq!(hr, D3D_OK);
                let w = e.mem.u32(p);
                assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
                w
            };
            let put = |e: &mut Engine, at: u32, w: u32, flags: u32| {
                let (hr, p) = lock_buffer(e, x, at, 4, flags);
                assert_eq!(hr, D3D_OK);
                e.mem.set_u32(p, w);
                assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
            };
            // READONLY: waits, reads the drawing side's bytes, and is no write of main's.
            assert!(draw_cut(&mut e, dev));
            as_drawing_side(|| put(&mut e, 0x10, 0x2222_2222, 0));
            let waits = main_lock_waits();
            assert_eq!(
                word(&mut e, 0x10, 0x10),
                0x2222_2222,
                "main reads the drawing side's"
            );
            assert!(main_lock_waits() > waits, "it waited");
            draw_join(&mut e);
            assert_eq!(word(&mut e, 0x10, 0), 0x2222_2222);
            // A READONLY lock of main's before the drawing side writes there: no write of main's,
            // so the join keeps the drawing side's bytes.
            assert!(draw_cut(&mut e, dev));
            assert_eq!(
                word(&mut e, 0x18, 0x10),
                0,
                "main reads the buffer's own bytes"
            );
            as_drawing_side(|| put(&mut e, 0x18, 0x5555_5555, 0x1000));
            draw_join(&mut e);
            assert_eq!(word(&mut e, 0x18, 0), 0x5555_5555, "the drawing side's");
            // DISCARD and NOOVERWRITE: no wait; main's bytes stand in its range.
            for flags in [0x2000, 0x1000] {
                assert!(draw_cut(&mut e, dev));
                as_drawing_side(|| {
                    put(&mut e, 0x20, 0x3333_3333, 0);
                    put(&mut e, 0x30, 0x3333_3333, 0);
                });
                let before = word(&mut e, 0, 0x1000);
                put(&mut e, 0x20, 0x4444_4444, flags);
                assert_eq!(
                    before, 0,
                    "a lock that reads nothing sees the buffer's own bytes"
                );
                draw_join(&mut e);
                assert_eq!(word(&mut e, 0x20, 0), 0x4444_4444, "main's, locked later");
                assert_eq!(word(&mut e, 0x30, 0), 0x3333_3333, "the drawing side's");
            }
        }
    }

    /// The drawing side locking, to read, bytes main locked after the cut would read main's later
    /// bytes: a debug assertion names it (piece 4 keeps the two sides' locks apart).
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "that main locked after the cut")]
    fn a_drawing_lock_reading_mains_later_bytes_is_caught_in_debug_builds() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut};
        let (mut e, dev) = texture_device(Store::Host);
        let x = new_buffer(&mut e, dev, false, 0x100, 0x200, 0);
        assert!(draw_cut(&mut e, dev));
        let (hr, _) = lock_buffer(&mut e, x, 0x40, 16, 0x1000);
        assert_eq!(hr, D3D_OK);
        assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        as_drawing_side(|| {
            // Reading nothing (NOOVERWRITE) is fine; reading (no flags) is not.
            let (hr, _) = lock_buffer(&mut e, x, 0x40, 16, 0x1000);
            assert_eq!(hr, D3D_OK);
            assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
            lock_buffer(&mut e, x, 0x48, 4, 0);
        });
    }

    /// The drawing side's upload of a buffer range reaches the slot with its bytes at the lock's
    /// offset, from its own lock stack: main's lock of the same buffer, open meanwhile, uploads
    /// main's bytes at main's offset afterwards.
    #[cfg(windows)]
    #[test]
    fn the_drawing_sides_buffer_upload_carries_its_bytes_at_its_offset() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        type Uploads = std::sync::Arc<std::sync::Mutex<Vec<(u32, Vec<u8>)>>>;
        struct Log(Uploads);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                if let Cmd::UploadBuffer { offset, data, .. } = cmd {
                    self.0.lock().unwrap().push((offset, data.bytes().to_vec()));
                }
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let x = new_buffer(&mut e, dev, false, 0x100, 0, 1);
        let seen: Uploads = Default::default();
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Log(seen.clone()))),
        );
        super::super::d3d9real::test_forwarded(&mut e, x);
        let (hr, main_at) = lock_buffer(&mut e, x, 0x40, 8, 0);
        assert_eq!(hr, D3D_OK);
        e.mem.set_u32(main_at, 0xaaaa_aaaa);
        e.mem.set_u32(main_at + 4, 0xbbbb_bbbb);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| {
            let (hr, at) = lock_buffer(&mut e, x, 0x18, 8, 0);
            assert_eq!(hr, D3D_OK);
            e.mem.set_u32(at, 0x0102_0304);
            e.mem.set_u32(at + 4, 0x0506_0708);
            assert_eq!(e.vcall(x, 4 * 12, &[]).u32(), D3D_OK);
        });
        assert_eq!(
            *seen.lock().unwrap(),
            [(0x18, vec![4, 3, 2, 1, 8, 7, 6, 5])],
            "the drawing side's bytes at its offset"
        );
        assert_eq!(
            e.vcall(x, 4 * 12, &[]).u32(),
            D3D_OK,
            "main's lock still open"
        );
        draw_join(&mut e);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 2);
        assert_eq!(
            seen[1],
            (0x40, vec![0xaa, 0xaa, 0xaa, 0xaa, 0xbb, 0xbb, 0xbb, 0xbb])
        );
    }

    /// A sync call of main's during a cut with no drawing job posted (the poster did the drawing
    /// itself): the open slot is closed and the call answered, after the slot's commands.
    #[cfg(windows)]
    #[test]
    fn mains_sync_call_during_a_cut_with_no_job_posted_is_answered() {
        use super::super::d3d9draw::{as_drawing_side, draw_cut, draw_join};
        use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
        struct Log(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                match cmd {
                    Cmd::SetRenderState { state, value, .. } => {
                        self.0.lock().unwrap().push(format!("{state}={value}"));
                        Reply::None
                    }
                    Cmd::ReadSurface { size, .. } => {
                        self.0.lock().unwrap().push("read".into());
                        Reply::Bytes(Some(vec![1; size as usize]))
                    }
                    _ => Reply::None,
                }
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            Stream::direct(Box::new(Log(seen.clone()))),
        );
        super::super::d3d9real::test_forwarded(&mut e, 0x0bad_5000);
        let at = e.mem.alloc(8);
        assert!(draw_cut(&mut e, dev));
        as_drawing_side(|| assert_eq!(e.vcall(dev, 4 * 57, &[9, 2]).u32(), D3D_OK));
        assert_eq!(e.vcall(dev, 4 * 57, &[8, 3]).u32(), D3D_OK);
        assert!(super::super::d3d9real::read_surface(
            &mut e,
            0x0bad_5000,
            at,
            8
        ));
        assert_eq!(*seen.lock().unwrap(), ["9=2", "8=3", "read"]);
        draw_join(&mut e);
    }

    /// The viewport's words through `SetViewport`.
    fn set_viewport_words(e: &mut Engine, device: u32, rect: [u32; 4]) {
        let v = e.mem.alloc(24);
        for (i, w) in rect
            .iter()
            .chain(&[0f32.to_bits(), 1f32.to_bits()])
            .enumerate()
        {
            e.mem.set_u32(v + 4 * i as u32, *w);
        }
        assert_eq!(set_viewport(e, Ptr::new(device), Ptr::new(v)), D3D_OK);
        e.mem.free(v);
    }

    /// A state set of the bulk update's tests: the command and its payload's bytes.
    type BulkSet = (d3d9_stream::Cmd<()>, Vec<u8>);

    /// The commands the bulk update's tests' stream got: each with whether it is a state set
    /// (`d3d9_stream::kept::is_state`) and its bytes as the wire encodes it.
    type BulkLog = std::sync::Arc<std::sync::Mutex<Vec<(bool, Vec<u8>)>>>;

    /// What the bulk update's tests bind, made alike on every engine.
    struct BulkWorld {
        e: Engine,
        dev: u32,
        textures: Vec<u32>,
        vertex: Vec<u32>,
        index: Vec<u32>,
        shaders: Vec<(bool, u32)>,
        declarations: Vec<u32>,
        /// Where a per-call set's structure is put (the same address on every engine).
        scratch: u32,
        log: BulkLog,
        /// The native sections' worlds' render targets (the back buffer, two surfaces, a
        /// render-target texture's level), depth surfaces and queries ([`native_world`]).
        targets: Vec<u32>,
        depths: Vec<u32>,
        queries: Vec<u32>,
        /// Surfaces that are no render target, for the copies to name too (REVIEW-1278 nit 3): a
        /// system-memory offscreen surface and a level of a default-pool texture.
        copies: Vec<u32>,
    }

    impl BulkWorld {
        /// Every object of the world, textures first.
        fn objects(&self) -> Vec<u32> {
            let shaders = self.shaders.iter().map(|s| s.1);
            self.textures
                .iter()
                .chain(&self.vertex)
                .chain(&self.index)
                .copied()
                .chain(shaders)
                .chain(self.declarations.iter().copied())
                .collect()
        }
    }

    /// A device ([`texture_device`], its caps naming six user clip planes) with six textures, four
    /// vertex buffers, two index buffers, two vertex and two pixel shaders and two declarations made
    /// before the stream, each forwarded (so an object's end is a command too), then the stream into
    /// the world's log; the per-call sets in one pass as `one_pass` says.
    fn bulk_world(one_pass: bool) -> BulkWorld {
        use super::super::d3d9resource::one_pass_for_tests;
        use d3d9_stream::{Backend, Cmd, Data, Reply};
        struct Log(BulkLog);
        impl Backend for Log {
            fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
                let mut bytes = Vec::new();
                d3d9_stream::wire::encode(&cmd, &mut bytes);
                let state = d3d9_stream::kept::is_state(&cmd);
                self.0.lock().unwrap().push((state, bytes));
                Reply::None
            }
        }
        let (mut e, dev) = texture_device(Store::Host);
        let caps = |planes: u32| {
            let mut caps = vec![0u8; 304];
            caps[..4].copy_from_slice(&1u32.to_le_bytes());
            caps[CAPS_SIMULTANEOUS_RTS..CAPS_SIMULTANEOUS_RTS + 4]
                .copy_from_slice(&4u32.to_le_bytes());
            caps[0xa4..0xa8].copy_from_slice(&planes.to_le_bytes());
            caps.iter().map(|x| format!("{x:02x}")).collect::<String>()
        };
        let table = test_table().replace(&caps(0), &caps(6))
            + "\nDomain\td1\t15,31545844"
            + "\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 200 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 0 5\t0\t\td1";
        d3d9::load_adapter_table(&mut e, &table);
        assert_eq!(max_user_clip_planes(&mut e, Ptr::new(dev)), 6);
        let out = e.mem.alloc(4);
        let textures: Vec<u32> = (0..6)
            .map(|_| new_texture(&mut e, dev, [4, 4, 1, 0, A8R8G8B8, 1]))
            .collect();
        let make = |e: &mut Engine, slot: u32, args: &[u32]| {
            let args: Vec<u32> = args.iter().copied().chain([out, 0]).collect();
            assert_eq!(e.vcall(dev, 4 * slot, &args).u32(), D3D_OK);
            e.mem.u32(out)
        };
        let vertex: Vec<u32> = (0..4)
            .map(|_| make(&mut e, 26, &[64, 0, 0x142, 1]))
            .collect();
        let index: Vec<u32> = (0..2).map(|_| make(&mut e, 27, &[12, 0, 101, 1])).collect();
        let function = e.mem.alloc(16);
        let mut shaders = Vec::new();
        for (pixel, version, slot) in [
            (false, 0xfffe_0300u32, 91),
            (false, 0xfffe_0300, 91),
            (true, 0xffff_0300, 106),
            (true, 0xffff_0300, 106),
        ] {
            for (i, token) in [version, 0x1234 + shaders.len() as u32, 0x0000_ffff]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(function + 4 * i as u32, *token);
            }
            assert_eq!(e.vcall(dev, 4 * slot, &[function, out]).u32(), D3D_OK);
            shaders.push((pixel, e.mem.u32(out)));
        }
        let elements = e.mem.alloc(16);
        e.mem.set_u16(elements + 8, 0xff);
        e.mem.set_u8(elements + 12, 17);
        let declarations: Vec<u32> = (0..2).map(|_| make(&mut e, 86, &[elements])).collect();
        let scratch = e.mem.alloc(0x200);
        let log = BulkLog::default();
        super::super::d3d9real::test_stream(
            &mut e,
            dev,
            d3d9_stream::Stream::direct(Box::new(Log(log.clone()))),
        );
        one_pass_for_tests(&mut e, one_pass);
        let mut world = BulkWorld {
            e,
            dev,
            textures,
            vertex,
            index,
            shaders,
            declarations,
            scratch,
            log,
            targets: Vec::new(),
            depths: Vec::new(),
            queries: Vec::new(),
            copies: Vec::new(),
        };
        for o in world.objects() {
            super::super::d3d9real::test_forwarded(&mut world.e, o);
        }
        world
    }

    /// Everything the model holds for `dev` that a state set changes, in a fixed order: the state
    /// tables, the textures (each one's counts, each sampler's), the clip planes, the material, the
    /// lights and which are on, and the bindings and objects of `super::d3d9resource`.
    fn bulk_model(e: &mut Engine, dev: u32) -> Vec<u32> {
        let mut out: Vec<u32> = state_tables(e, dev)
            .into_iter()
            .flat_map(|v| v.map_or([0, 0], |v| [1, v]))
            .collect();
        out.extend(textures_held(e, dev));
        let d = device!(e)
            .device_objects
            .devices
            .get(&dev)
            .expect("the device");
        let mut planes: Vec<_> = d.clip_planes.iter().map(|(i, p)| (*i, *p)).collect();
        planes.sort_unstable();
        for (i, p) in planes {
            out.push(i);
            out.extend(p);
        }
        out.push(u32::MAX);
        match d.material {
            Some(m) => {
                out.push(1);
                out.extend(m);
            }
            None => out.push(0),
        }
        let mut lights: Vec<_> = d.lights.iter().map(|(i, l)| (*i, *l)).collect();
        lights.sort_unstable();
        for (i, l) in lights {
            out.push(i);
            out.extend(l);
        }
        out.push(u32::MAX);
        out.extend(d.enabled_lights.iter().copied());
        out.push(u32::MAX);
        out.extend(super::super::d3d9resource::model_for_tests(e, dev));
        out
    }

    /// `set` made through the device's vtable, as the game makes it (its structure at the world's
    /// scratch): the answer.
    fn bulk_per_call(w: &mut BulkWorld, set: &BulkSet) -> u32 {
        use d3d9_stream::Cmd;
        let (cmd, payload) = set;
        let (e, dev, at) = (&mut w.e, w.dev, w.scratch);
        e.mem.write(at, payload);
        let (slot, args): (u32, Vec<u32>) = match *cmd {
            Cmd::SetRenderState { state, value, .. } => (57, vec![state, value]),
            Cmd::SetTextureStageState {
                stage, kind, value, ..
            } => (67, vec![stage, kind, value]),
            Cmd::SetSamplerState {
                sampler,
                kind,
                value,
                ..
            } => (69, vec![sampler, kind, value]),
            Cmd::SetTexture {
                sampler, texture, ..
            } => (65, vec![sampler, texture]),
            Cmd::SetVertexDeclaration { declaration, .. } => (87, vec![declaration]),
            Cmd::SetFvf { fvf, .. } => (89, vec![fvf]),
            Cmd::SetShader { pixel, shader, .. } => (if pixel { 107 } else { 92 }, vec![shader]),
            Cmd::SetStreamSource {
                stream,
                buffer,
                offset,
                stride,
                ..
            } => (100, vec![stream, buffer, offset, stride]),
            Cmd::SetIndices { buffer, .. } => (104, vec![buffer]),
            Cmd::SetConstants {
                kind, start, count, ..
            } => {
                let slot = [94, 96, 98, 109, 111, 113][usize::from(kind)];
                (slot, vec![start, at, count])
            }
            Cmd::SetClipPlane { index, plane, .. } => {
                for (i, word) in plane.iter().enumerate() {
                    e.mem.set_u32(at + 4 * i as u32, *word);
                }
                (55, vec![index, at])
            }
            Cmd::SetMaterial { .. } => (49, vec![at]),
            Cmd::SetLight { index, .. } => (51, vec![index, at]),
            Cmd::LightEnable { index, enable, .. } => (53, vec![index, enable]),
            other => panic!("no state set: {}", other.name()),
        };
        e.vcall(dev, 4 * slot, &args).u32()
    }

    /// `sets` through [`bulk_update`], then the objects it let go of ended ([`end_after_bulk`]).
    fn bulk_sets(w: &mut BulkWorld, sets: &[BulkSet]) -> Result<(), Refused> {
        let cmds = sets
            .iter()
            .map(|(c, p)| c.map(|()| d3d9_stream::Data::Bytes(p)));
        let ending = bulk_update(&mut w.e, w.dev, cmds)?;
        end_after_bulk(&mut w.e, ending);
        Ok(())
    }

    /// Sets for the front of a list naming textures the program has released while a sampler still holds them
    /// (Direct3D keeps such a texture alive while it is bound; review of #1227): each set again on its sampler,
    /// and one bound a second time on a sampler holding nothing or a texture still held, so no set of the front
    /// ends an object a later one names.
    fn released_but_bound(
        w: &mut BulkWorld,
        held: &[u32],
        next: &mut impl FnMut(u32) -> u32,
    ) -> Vec<BulkSet> {
        use d3d9_stream::Cmd;
        let device = w.dev;
        let d = device!(w.e)
            .device_objects
            .devices
            .get(&device)
            .expect("the device");
        let mut bound: Vec<(u32, u32)> = d
            .textures
            .iter()
            .map(|(s, t)| (*s, *t))
            .filter(|(_, t)| !held.contains(t))
            .collect();
        bound.sort_unstable();
        let free: Vec<u32> = [0u32, 1, 7, 15, 256, 260]
            .into_iter()
            .filter(|s| d.textures.get(s).is_none_or(|t| held.contains(t)))
            .collect();
        let set = |sampler, texture| -> BulkSet {
            (
                Cmd::SetTexture {
                    device,
                    sampler,
                    texture,
                },
                vec![],
            )
        };
        let mut out: Vec<BulkSet> = bound.iter().map(|&(s, t)| set(s, t)).collect();
        if let (Some(&(_, t)), false) = (bound.first(), free.is_empty()) {
            out.push(set(free[next(free.len() as u32) as usize], t));
        }
        out
    }

    /// `n` generated state sets (`next` the generator) for `dev` over the objects of `w` the program
    /// still holds (`held`): every kind of setter's, few values (so that many sets repeat), objects
    /// and none, the same object again with another offset, constant registers of every kind.
    fn bulk_list(
        w: &BulkWorld,
        held: &[u32],
        next: &mut impl FnMut(u32) -> u32,
        n: u32,
    ) -> Vec<BulkSet> {
        use d3d9_stream::Cmd;
        const SAMPLERS: [u32; 6] = [0, 1, 7, 15, 256, 260];
        const VALUES: [u32; 4] = [0, 1, 2, 0x3f80_0000];
        let device = w.dev;
        let pick = |from: &[u32], next: &mut dyn FnMut(u32) -> u32| -> u32 {
            let live: Vec<u32> = from.iter().copied().filter(|o| held.contains(o)).collect();
            if live.is_empty() || next(5) == 0 {
                0
            } else {
                live[next(live.len() as u32) as usize]
            }
        };
        let words = |count: u32, next: &mut dyn FnMut(u32) -> u32| -> Vec<u8> {
            (0..count)
                .flat_map(|_| VALUES[next(4) as usize].to_le_bytes())
                .collect()
        };
        (0..n)
            .map(|_| -> BulkSet {
                let value = VALUES[next(4) as usize];
                match next(14) {
                    0 => (
                        Cmd::SetRenderState {
                            device,
                            state: next(210),
                            value,
                        },
                        vec![],
                    ),
                    1 => (
                        Cmd::SetTextureStageState {
                            device,
                            stage: next(8),
                            kind: 1 + next(32),
                            value,
                        },
                        vec![],
                    ),
                    2 => (
                        Cmd::SetSamplerState {
                            device,
                            sampler: SAMPLERS[next(6) as usize],
                            kind: 1 + next(13),
                            value,
                        },
                        vec![],
                    ),
                    3 => {
                        let sampler = SAMPLERS[next(6) as usize];
                        let texture = pick(&w.textures, &mut *next);
                        (
                            Cmd::SetTexture {
                                device,
                                sampler,
                                texture,
                            },
                            vec![],
                        )
                    }
                    4 => {
                        let declaration = pick(&w.declarations, &mut *next);
                        (
                            Cmd::SetVertexDeclaration {
                                device,
                                declaration,
                            },
                            vec![],
                        )
                    }
                    5 => (
                        Cmd::SetFvf {
                            device,
                            fvf: [0, 0x142, 0x112][next(3) as usize],
                        },
                        vec![],
                    ),
                    6 => {
                        let pixel = next(2) == 0;
                        let of: Vec<u32> = w
                            .shaders
                            .iter()
                            .filter(|s| s.0 == pixel)
                            .map(|s| s.1)
                            .collect();
                        let shader = pick(&of, &mut *next);
                        (
                            Cmd::SetShader {
                                device,
                                pixel,
                                shader,
                            },
                            vec![],
                        )
                    }
                    7 => {
                        let stream = [0, 1, 15][next(3) as usize];
                        let buffer = pick(&w.vertex, &mut *next);
                        let (offset, stride) = (16 * next(3), [16, 32][next(2) as usize]);
                        (
                            Cmd::SetStreamSource {
                                device,
                                stream,
                                buffer,
                                offset,
                                stride,
                            },
                            vec![],
                        )
                    }
                    8 => (
                        Cmd::SetIndices {
                            device,
                            buffer: pick(&w.index, &mut *next),
                        },
                        vec![],
                    ),
                    9 => {
                        let kind = next(6) as u8;
                        let registers = match kind {
                            0 => 256,
                            3 => 224,
                            _ => 16,
                        };
                        let start = next(registers);
                        let count = 1 + next((registers - start).min(8));
                        let per = if kind % 3 == 2 { 1 } else { 4 };
                        let data = words(per * count, &mut *next);
                        (
                            Cmd::SetConstants {
                                device,
                                kind,
                                start,
                                count,
                                data: (),
                            },
                            data,
                        )
                    }
                    10 => {
                        let plane = [value, VALUES[next(4) as usize], 0, 1];
                        (
                            Cmd::SetClipPlane {
                                device,
                                index: next(6),
                                plane,
                            },
                            vec![],
                        )
                    }
                    11 => (
                        Cmd::SetMaterial {
                            device,
                            material: (),
                        },
                        words(17, &mut *next),
                    ),
                    12 => (
                        Cmd::SetLight {
                            device,
                            index: next(10),
                            light: (),
                        },
                        words(26, &mut *next),
                    ),
                    _ => (
                        Cmd::LightEnable {
                            device,
                            index: next(10),
                            enable: next(3),
                        },
                        vec![],
                    ),
                }
            })
            .collect()
    }

    /// The bulk update against the per-call path over generated lists (several seeds, the per-call
    /// sets in one pass and as two steps): after each list both engines' models hold the same (every
    /// state, texture, binding, register and count); the bulk update sends no state set, and what it
    /// does send (the ends of objects let go of: the program releases some between lists, so later
    /// lists end them) is what the per-call path sends besides its sets, in the same order.
    #[test]
    fn a_bulk_update_leaves_the_model_as_the_per_call_path_does() {
        for seed in [1u64, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee, 77] {
            for one_pass in [true, false] {
                let mut calls = bulk_world(one_pass);
                let mut bulk = bulk_world(true);
                assert_eq!(calls.objects(), bulk.objects(), "the same objects");
                let mut state = seed | 1;
                let mut next = move |n: u32| -> u32 {
                    state ^= state >> 12;
                    state ^= state << 25;
                    state ^= state >> 27;
                    ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
                };
                let mut held = calls.objects();
                let (mut ended, mut sets, mut released) = (0, 0, 0);
                for round in 0..60 {
                    let n = 1 + next(40);
                    let mut list = released_but_bound(&mut calls, &held, &mut next);
                    released += list.len();
                    list.extend(bulk_list(&calls, &held, &mut next, n));
                    for set in &list {
                        assert_eq!(bulk_per_call(&mut calls, set), D3D_OK, "{set:?}");
                    }
                    assert_eq!(bulk_sets(&mut bulk, &list), Ok(()), "round {round}");
                    sets += list.len();
                    let at = format!("seed {seed:#x}, one pass {one_pass}, round {round}");
                    assert!(
                        bulk_model(&mut calls.e, calls.dev) == bulk_model(&mut bulk.e, bulk.dev),
                        "the models differ ({at})"
                    );
                    let others = |log: &BulkLog| -> Vec<Vec<u8>> {
                        let mut log = log.lock().unwrap();
                        let others = log.iter().filter(|c| !c.0).map(|c| c.1.clone()).collect();
                        log.clear();
                        others
                    };
                    let sent = bulk.log.lock().unwrap().iter().filter(|c| c.0).count();
                    assert_eq!(sent, 0, "a state set sent by the bulk update ({at})");
                    let (a, b) = (others(&calls.log), others(&bulk.log));
                    assert_eq!(a, b, "what goes besides the sets ({at})");
                    ended += b.len();
                    // The program lets go of an object now and then (alike on both engines).
                    if next(3) == 0 && !held.is_empty() {
                        let o = held.remove(next(held.len() as u32) as usize);
                        for w in [&mut calls, &mut bulk] {
                            assert_eq!(w.e.vcall(o, 8, &[]).u32(), 0);
                        }
                        let (a, b) = (others(&calls.log), others(&bulk.log));
                        assert_eq!(a, b, "a release's end ({at})");
                    }
                }
                // The run reached what it is for: many sets, objects ended by a later list's sets, released
                // textures still bound set again.
                assert!(sets > 600, "{sets}");
                assert!(
                    released > 0,
                    "no released texture set again (seed {seed:#x})"
                );
                assert!(
                    ended > 0,
                    "no object ended by a bulk update (seed {seed:#x})"
                );
            }
        }
    }

    /// A list the per-call path would refuse anywhere (or stop at) is not taken at all: the model as
    /// it was and nothing sent; nor is one while a drawing cut is open, or for no device of the layer.
    #[test]
    fn a_bulk_update_takes_all_of_a_list_or_none() {
        use d3d9_stream::Cmd;
        let mut w = bulk_world(true);
        let dev = w.dev;
        let good: Vec<BulkSet> = vec![
            (
                Cmd::SetRenderState {
                    device: dev,
                    state: 7,
                    value: 1,
                },
                vec![],
            ),
            (
                Cmd::SetTexture {
                    device: dev,
                    sampler: 0,
                    texture: w.textures[0],
                },
                vec![],
            ),
            (
                Cmd::SetStreamSource {
                    device: dev,
                    stream: 0,
                    buffer: w.vertex[0],
                    offset: 0,
                    stride: 16,
                },
                vec![],
            ),
        ];
        let (vb, texture, shader) = (w.vertex[1], w.textures[1], w.shaders[0].1);
        let bad: Vec<BulkSet> = vec![
            (
                Cmd::SetRenderState {
                    device: dev,
                    state: 256,
                    value: 1,
                },
                vec![],
            ),
            (
                Cmd::SetRenderState {
                    device: dev + 4,
                    state: 7,
                    value: 1,
                },
                vec![],
            ),
            (
                Cmd::SetTextureStageState {
                    device: dev,
                    stage: 8,
                    kind: 1,
                    value: 0,
                },
                vec![],
            ),
            (
                Cmd::SetTextureStageState {
                    device: dev,
                    stage: 0,
                    kind: 33,
                    value: 0,
                },
                vec![],
            ),
            (
                Cmd::SetSamplerState {
                    device: dev,
                    sampler: 16,
                    kind: 1,
                    value: 0,
                },
                vec![],
            ),
            (
                Cmd::SetSamplerState {
                    device: dev,
                    sampler: 0,
                    kind: 14,
                    value: 0,
                },
                vec![],
            ),
            (
                Cmd::SetTexture {
                    device: dev,
                    sampler: 0,
                    texture: vb,
                },
                vec![],
            ),
            (
                Cmd::SetTexture {
                    device: dev,
                    sampler: 261,
                    texture,
                },
                vec![],
            ),
            (
                Cmd::SetShader {
                    device: dev,
                    pixel: true,
                    shader,
                },
                vec![],
            ),
            (
                Cmd::SetVertexDeclaration {
                    device: dev,
                    declaration: shader,
                },
                vec![],
            ),
            (
                Cmd::SetStreamSource {
                    device: dev,
                    stream: 16,
                    buffer: vb,
                    offset: 0,
                    stride: 16,
                },
                vec![],
            ),
            (
                Cmd::SetIndices {
                    device: dev,
                    buffer: vb,
                },
                vec![],
            ),
            (
                Cmd::SetConstants {
                    device: dev,
                    kind: 3,
                    start: 223,
                    count: 2,
                    data: (),
                },
                vec![0; 32],
            ),
            (
                Cmd::SetConstants {
                    device: dev,
                    kind: 0,
                    start: 0,
                    count: 2,
                    data: (),
                },
                vec![0; 16],
            ),
            (
                Cmd::SetConstants {
                    device: dev,
                    kind: 6,
                    start: 0,
                    count: 1,
                    data: (),
                },
                vec![0; 16],
            ),
            (
                Cmd::SetClipPlane {
                    device: dev,
                    index: 6,
                    plane: [0; 4],
                },
                vec![],
            ),
            (
                Cmd::SetMaterial {
                    device: dev,
                    material: (),
                },
                vec![0; 64],
            ),
            (
                Cmd::SetLight {
                    device: dev,
                    index: 0,
                    light: (),
                },
                vec![0; 100],
            ),
            (
                Cmd::DrawPrimitive {
                    device: dev,
                    kind: 4,
                    start: 0,
                    count: 2,
                },
                vec![],
            ),
            (
                Cmd::SetTransform {
                    device: dev,
                    state: 256,
                    matrix: (),
                },
                vec![0; 64],
            ),
            // Bindings of another device (review of #1227: only `Bulk::check` refuses them).
            (
                Cmd::SetStreamSource {
                    device: dev + 4,
                    stream: 0,
                    buffer: vb,
                    offset: 0,
                    stride: 16,
                },
                vec![],
            ),
            (
                Cmd::SetConstants {
                    device: dev + 4,
                    kind: 0,
                    start: 0,
                    count: 1,
                    data: (),
                },
                vec![0; 16],
            ),
        ];
        let before = bulk_model(&mut w.e, dev);
        for set in &bad {
            for at in 0..=good.len() {
                let mut list = good.clone();
                list.insert(at, set.clone());
                assert_eq!(
                    bulk_sets(&mut w, &list),
                    Err(Refused::Command(at)),
                    "{set:?} at {at}"
                );
                assert!(
                    bulk_model(&mut w.e, dev) == before,
                    "the model changed: {set:?} at {at}"
                );
            }
        }
        assert!(w.log.lock().unwrap().is_empty(), "nothing sent");
        // A cut open: refused, nothing changed (main's state and the drawing side's copy); joined: taken.
        assert!(super::super::d3d9draw::draw_cut(&mut w.e, dev));
        let in_cut = bulk_model(&mut w.e, dev);
        assert_eq!(bulk_sets(&mut w, &good), Err(Refused::Cut));
        assert!(bulk_model(&mut w.e, dev) == in_cut);
        super::super::d3d9draw::draw_join(&mut w.e);
        let joined = bulk_model(&mut w.e, dev);
        assert_eq!(bulk_sets(&mut w, &good), Ok(()));
        assert!(bulk_model(&mut w.e, dev) != joined);
        assert_eq!(
            bulk_update(&mut w.e, dev + 4, std::iter::empty()),
            Err(Refused::NoDevice)
        );
    }

    // ---- The native world draw's sections (`native`; measure\dx9-removal DESIGN.md B.10) -------

    use engine_core::native_draw::{in_section, Section};
    use std::collections::BTreeMap;

    /// Words of a native test's call standing for the world's scratch (where the call's bytes go
    /// first) and for the place a `Get` answers into.
    const NATIVE_IN: u32 = 0xffff_ff01;
    const NATIVE_OUT: u32 = 0xffff_ff02;

    /// A call of the native sections' tests, made alike on two engines.
    #[derive(Clone, Debug)]
    enum NativeOp {
        /// A state set through the device's vtable ([`bulk_per_call`]).
        Set(BulkSet),
        /// Another device call: its slot and words ([`NATIVE_IN`], [`NATIVE_OUT`]), the bytes put
        /// at the scratch first.
        Call(u32, Vec<u32>, Vec<u8>),
        /// `GetTexture(sampler)`, the texture it hands out released again.
        GetTexture(u32),
        /// The program lets go of an object.
        Release(u32),
        /// A query's `Issue(flags)`.
        Issue(u32, u32),
    }

    /// A world of [`bulk_world`] for the native sections' tests: wgpu drawing alone (the one
    /// backend a section opens for; on this test's thread), in a scene, with stream 0, a
    /// declaration and the indices bound.
    fn native_world() -> BulkWorld {
        super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(Some(true)));
        // `NV_NATIVE_DRAW=0` on this thread: the tests turn the sections (`Section::open`,
        // `pass_for_tests`) and the resources (`resources_for_tests`) on where they test them, so
        // the default (off since 2026-12-05,
        // `native_drawing_is_off_by_default_and_follows_its_switch`) changes none of them.
        engine_core::native_draw::wanted_for_tests(Some(false));
        let mut w = bulk_world(true);
        let (dev, vb, decl, ib) = (w.dev, w.vertex[0], w.declarations[0], w.index[0]);
        for (slot, args) in [
            (41, vec![]),
            (100, vec![0, vb, 0, 16]),
            (87, vec![decl]),
            (104, vec![ib]),
        ] {
            assert_eq!(w.e.vcall(dev, 4 * slot, &args).u32(), D3D_OK);
        }
        w
    }

    /// A [`native_world`] with [`native_targets`] (whose default-pool surfaces refuse a `Reset`).
    fn native_world_with_targets() -> BulkWorld {
        let mut w = native_world();
        native_targets(&mut w);
        w
    }

    /// The render targets (the back buffer; A8R8G8B8 surfaces of 640x480 and 256x128; a level of a
    /// 128x128 render-target texture), two D24S8 depth surfaces and an occlusion and an event query
    /// of a native sections' world, made and forwarded (stage 2, PR 2.0); the program holds each.
    fn native_targets(w: &mut BulkWorld) {
        let dev = w.dev;
        // TEST DATA, not a capture: A8R8G8B8 render-target surfaces and textures and D24S8 depth
        // surfaces accepted; both query kinds made.
        let caps = |planes: u32| {
            let mut caps = vec![0u8; 304];
            caps[..4].copy_from_slice(&1u32.to_le_bytes());
            caps[CAPS_SIMULTANEOUS_RTS..CAPS_SIMULTANEOUS_RTS + 4]
                .copy_from_slice(&4u32.to_le_bytes());
            caps[0xa4..0xa8].copy_from_slice(&planes.to_le_bytes());
            caps.iter().map(|x| format!("{x:02x}")).collect::<String>()
        };
        let table = test_table().replace(&caps(0), &caps(6))
            + "\nDomain\td1\t15,31545844"
            + "\nCheckDeviceFormat\t0 1 16 0 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 200 3\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 0 5\t0\t\td1"
            + "\nCheckDeviceFormat\t0 1 16 0 1\t0\t\td1"
            + "\nDomain\td7\t15\nCheckDeviceFormat\t0 1 16 1 1\t0\t\td7"
            + "\nCheckDeviceFormat\t0 1 16 1 3\t0\t\td7"
            + "\nDomain\td8\t4b\nCheckDeviceFormat\t0 1 16 2 1\t0\t\td8"
            + "\nCreateQuery\t8\t0\nCreateQuery\t9\t0";
        d3d9::load_adapter_table(&mut w.e, &table);
        let out = w.e.mem.alloc(4);
        let make = |e: &mut Engine, slot: u32, args: &[u32]| {
            let args: Vec<u32> = args.iter().copied().chain([out, 0]).collect();
            assert_eq!(e.vcall(dev, 4 * slot, &args).u32(), D3D_OK, "slot {slot}");
            e.mem.u32(out)
        };
        let back = {
            assert_eq!(w.e.vcall(dev, 4 * 18, &[0, 0, 0, out]).u32(), D3D_OK);
            w.e.mem.u32(out)
        };
        let big = make(&mut w.e, 28, &[640, 480, A8R8G8B8, 0, 0, 0]);
        let small = make(&mut w.e, 28, &[256, 128, A8R8G8B8, 0, 0, 0]);
        let texture = make(&mut w.e, 23, &[128, 128, 1, 1, A8R8G8B8, 0]);
        assert_eq!(w.e.vcall(texture, 4 * 18, &[0, out]).u32(), D3D_OK);
        let level = w.e.mem.u32(out);
        // Copies' other surfaces: system memory (a refused source), a default-pool texture's level
        // (a source taken, a destination refused).
        let memory = make(&mut w.e, 36, &[64, 64, A8R8G8B8, D3DPOOL_SYSTEMMEM]);
        let plain = make(&mut w.e, 23, &[64, 64, 1, 0, A8R8G8B8, 0]);
        assert_eq!(w.e.vcall(plain, 4 * 18, &[0, out]).u32(), D3D_OK);
        let plain_level = w.e.mem.u32(out);
        let depths: Vec<u32> = (0..2)
            .map(|_| make(&mut w.e, 29, &[640, 480, 0x4b, 0, 0, 0]))
            .collect();
        let queries: Vec<u32> = [9, 8]
            .into_iter()
            .map(|kind| {
                assert_eq!(w.e.vcall(dev, 4 * 118, &[kind, out]).u32(), D3D_OK);
                w.e.mem.u32(out)
            })
            .collect();
        w.e.mem.free(out);
        w.copies = vec![memory, plain_level];
        w.targets = vec![back, big, small, level];
        for s in w
            .targets
            .iter()
            .chain(&depths)
            .chain([&texture, &plain, &memory, &plain_level])
        {
            super::super::d3d9real::test_forwarded(&mut w.e, *s);
        }
        w.depths = depths;
        w.queries = queries;
    }

    /// `op` on `w`: the answer and the 16 words a `Get` may have written.
    fn native_run(w: &mut BulkWorld, op: &NativeOp) -> (u32, Vec<u32>) {
        let (at, out) = (w.scratch, w.scratch + 0x180);
        for i in 0..16 {
            w.e.mem.set_u32(out + 4 * i, 0);
        }
        let answer = match op {
            NativeOp::Set(set) => bulk_per_call(w, set),
            NativeOp::Call(slot, words, bytes) => {
                w.e.mem.write(at, bytes);
                let args: Vec<u32> = words
                    .iter()
                    .map(|&x| match x {
                        NATIVE_IN => at,
                        NATIVE_OUT => out,
                        x => x,
                    })
                    .collect();
                w.e.vcall(w.dev, 4 * slot, &args).u32()
            }
            NativeOp::GetTexture(sampler) => {
                let answer = w.e.vcall(w.dev, 4 * 64, &[*sampler, out]).u32();
                let texture = w.e.mem.u32(out);
                if texture != 0 {
                    w.e.vcall(texture, 8, &[]);
                }
                answer
            }
            NativeOp::Release(o) => w.e.vcall(*o, 8, &[]).u32(),
            NativeOp::Issue(q, flags) => w.e.vcall(*q, 4 * 6, &[*flags]).u32(),
        };
        (answer, (0..16).map(|i| w.e.mem.u32(out + 4 * i)).collect())
    }

    /// `op` on both engines: the same answer and words; the answer.
    fn native_both(old: &mut BulkWorld, nat: &mut BulkWorld, op: &NativeOp, at: &str) -> u32 {
        let (a, b) = (native_run(old, op), native_run(nat, op));
        assert_eq!(a, b, "{op:?} ({at})");
        a.0
    }

    /// One generated call over the objects of `w` the program still holds (`held`), a draw only
    /// where `w`'s model would draw (these worlds stay in a scene): every state set of
    /// [`bulk_list`], the few states a half sets again and again, the three draws, viewports (some
    /// past the target), scissor rectangles, transforms (one of an unknown kind), `Get`s of what is
    /// set, and calls the model refuses.
    fn native_op(w: &mut BulkWorld, held: &[u32], next: &mut impl FnMut(u32) -> u32) -> NativeOp {
        use d3d9_stream::Cmd;
        let dev = w.dev;
        let (layout, stream0, indices) = {
            let o = &mut device!(w.e).device_objects;
            let b = super::super::d3d9resource::bindings_in(&mut o.resources.bindings, dev);
            (
                b.declaration != 0 || b.fvf != 0,
                b.streams.contains_key(&0),
                b.indices != 0,
            )
        };
        let set_states: Vec<u32> = {
            let d = &device!(w.e).device_objects.devices[&dev];
            [7u32, 14, 27]
                .into_iter()
                .filter(|s| d.render_states.0[*s as usize].is_some())
                .collect()
        };
        let words = |n: u32, next: &mut dyn FnMut(u32) -> u32| -> Vec<u8> {
            (0..n)
                .flat_map(|_| [0u32, 1, 2, 0x3f80_0000][next(4) as usize].to_le_bytes())
                .collect()
        };
        match next(30) {
            8..=9 => {
                let value = next(3);
                let cmd = match next(3) {
                    0 => Cmd::SetRenderState {
                        device: dev,
                        // 174: the scissor test, which a clear reads.
                        state: [7, 14, 27, 174][next(4) as usize],
                        value,
                    },
                    1 => Cmd::SetTextureStageState {
                        device: dev,
                        stage: next(2),
                        kind: 1 + next(3),
                        value,
                    },
                    _ => Cmd::SetSamplerState {
                        device: dev,
                        sampler: next(2),
                        kind: [1, 5][next(2) as usize],
                        value,
                    },
                };
                NativeOp::Set((cmd, vec![]))
            }
            10..=13 if layout && stream0 => {
                let kind = 1 + next(6);
                if indices && kind != 1 && next(2) == 0 {
                    let words = vec![kind, next(4), 0, 4, 3 * next(3), 1 + next(2)];
                    NativeOp::Call(82, words, vec![])
                } else {
                    NativeOp::Call(81, vec![kind, next(4), 1 + next(3)], vec![])
                }
            }
            14 if layout => {
                let (kind, count) = (1 + next(6), 1 + next(3));
                let stride = [16, 32][next(2) as usize];
                let len = super::super::d3d9resource::vertices_of(kind, count) * stride;
                let vertices = words(len / 4, &mut *next);
                NativeOp::Call(83, vec![kind, count, NATIVE_IN, stride], vertices)
            }
            15 => {
                // Stream 0 again (a draw from memory empties it), or a layout.
                let at = next(4) as usize;
                match w
                    .vertex
                    .iter()
                    .copied()
                    .filter(|v| held.contains(v))
                    .nth(at)
                {
                    Some(vb) if layout => {
                        NativeOp::Call(100, vec![0, vb, 16 * next(2), 16], vec![])
                    }
                    _ => NativeOp::Call(89, vec![0x142], vec![]),
                }
            }
            16 => {
                let rect = [
                    8 * next(8),
                    8 * next(8),
                    64 + 64 * next(10),
                    64 + 64 * next(8),
                ];
                let bytes = rect
                    .iter()
                    .chain(&[0, 0x3f80_0000])
                    .flat_map(|x| x.to_le_bytes())
                    .collect();
                NativeOp::Call(47, vec![NATIVE_IN], bytes)
            }
            17 => {
                let (l, t) = (next(64), next(64));
                let rect = [l, t, l + next(600), t + next(400)];
                let bytes = rect.iter().flat_map(|x| x.to_le_bytes()).collect();
                NativeOp::Call(75, vec![NATIVE_IN], bytes)
            }
            18 => {
                let state = [2, 3, 256, 16, 1][next(5) as usize];
                NativeOp::Call(44, vec![state, NATIVE_IN], words(16, &mut *next))
            }
            19 => match next(5) {
                0 if !set_states.is_empty() => {
                    let state = set_states[next(set_states.len() as u32) as usize];
                    NativeOp::Call(58, vec![state, NATIVE_OUT], vec![])
                }
                1 => NativeOp::Call(48, vec![NATIVE_OUT], vec![]),
                2 => NativeOp::Call(76, vec![NATIVE_OUT], vec![]),
                3 => NativeOp::Call(45, vec![[2, 256][next(2) as usize], NATIVE_OUT], vec![]),
                _ => NativeOp::Call(90, vec![NATIVE_OUT], vec![]),
            },
            20 => NativeOp::GetTexture([0, 1, 7, 15, 256, 260][next(6) as usize]),
            21 => {
                // Refused by the model: a stage past the eighth, a texture as a stream's buffer,
                // a pixel shader as the vertex shader, registers past the last.
                let pixel = w.shaders.iter().find(|s| s.0).map_or(0, |s| s.1);
                match next(4) {
                    0 => NativeOp::Call(67, vec![8, 1, 0], vec![]),
                    1 => NativeOp::Call(100, vec![0, w.textures[0], 0, 16], vec![]),
                    2 => NativeOp::Call(92, vec![pixel], vec![]),
                    _ => NativeOp::Call(94, vec![250, NATIVE_IN, 8], words(32, &mut *next)),
                }
            }
            // Stage 2's calls (PR 2.0; none in [`bulk_world`]'s worlds): targets, depth surfaces
            // (some refused: past the caps' four, a null target 0, a surface of the other kind),
            // clears (some refused, some with rectangles), copies (some refused), queries' `Issue`.
            24 | 25 if !w.targets.is_empty() => {
                let index = [0, 0, 0, 1, 2, 3, 4][next(7) as usize];
                let mut pick: Vec<u32> = w.targets.clone();
                pick.extend([0, w.depths[0]]);
                let surface = pick[next(pick.len() as u32) as usize];
                NativeOp::Call(37, vec![index, surface], vec![])
            }
            26 if !w.depths.is_empty() => {
                let pick = [w.depths[0], w.depths[1], 0, w.targets[1]];
                NativeOp::Call(39, vec![pick[next(4) as usize]], vec![])
            }
            27 | 28 if !w.targets.is_empty() => {
                let flags = [1, 2, 3, 6, 7, 3, 0, 8][next(8) as usize];
                let colour = next(1 << 24);
                let z = [0, 0x3f80_0000, 0x3f00_0000][next(3) as usize];
                let rect = |next: &mut dyn FnMut(u32) -> u32| {
                    let (l, t) = (next(64), next(64));
                    [l, t, l + 1 + next(500), t + 1 + next(400)]
                };
                let (count, rects, bytes) = match next(5) {
                    0 | 1 => (0, 0, vec![]),
                    2 => (1, NATIVE_IN, rect(&mut *next).to_vec()),
                    3 => {
                        let mut r = rect(&mut *next).to_vec();
                        r.extend(rect(&mut *next));
                        (2, NATIVE_IN, r)
                    }
                    // Refused: rectangles without a count.
                    _ => (0, NATIVE_IN, rect(&mut *next).to_vec()),
                };
                let bytes = bytes.iter().flat_map(|x| x.to_le_bytes()).collect();
                let words = vec![count, rects, flags, colour, z, next(256)];
                NativeOp::Call(43, words, bytes)
            }
            29 if !w.targets.is_empty() => match next(3) {
                0 => {
                    let q = w.queries[next(2) as usize];
                    NativeOp::Issue(q, [1, 2][next(2) as usize])
                }
                _ => {
                    // Mostly targets; now and then a surface that is no target (REVIEW-1278 nit 3).
                    let t: Vec<u32> = w.targets.iter().chain(&w.copies).copied().collect();
                    let n = t.len() as u32;
                    let (a, b) = (t[next(n) as usize], t[next(n) as usize]);
                    let with = |next: &mut dyn FnMut(u32) -> u32| {
                        if next(2) == 0 {
                            0
                        } else {
                            NATIVE_IN
                        }
                    };
                    let rects = (with(&mut *next), with(&mut *next));
                    let bytes = [0u32, 0, 64, 64]
                        .iter()
                        .flat_map(|x| x.to_le_bytes())
                        .collect();
                    NativeOp::Call(34, vec![a, rects.0, b, rects.1, next(3)], bytes)
                }
            },
            _ => NativeOp::Set(bulk_list(w, held, &mut *next, 1).remove(0)),
        }
    }

    /// The commands `log` got since it was last emptied (each as the wire encodes it), the log
    /// emptied.
    fn native_drain(log: &BulkLog) -> Vec<Vec<u8>> {
        std::mem::take(&mut *log.lock().unwrap())
            .into_iter()
            .map(|c| c.1)
            .collect()
    }

    /// Each of the encoded commands `bytes` decoded, to `f`.
    fn native_cmds(bytes: &[Vec<u8>], mut f: impl FnMut(d3d9_stream::Cmd<d3d9_stream::Data<'_>>)) {
        let mut all = d3d9_stream::wire::header().to_vec();
        for b in bytes {
            all.extend_from_slice(b);
        }
        for cmd in d3d9_stream::wire::commands(&all).expect("a stream") {
            f(cmd.expect("a command that reads"));
        }
    }

    /// A packet chunk's entries in words (a draw as `draw`).
    fn native_entries(chunk: &[u8]) -> Vec<String> {
        use d3d9_stream::native::{entries, Entry};
        let mut out = Vec::new();
        for entry in entries(chunk) {
            match entry.expect("a packet that reads") {
                Entry::RenderStates(w) => {
                    out.extend(w.groups::<2>().map(|[s, v]| format!("rs {s}={v}")));
                }
                Entry::StageStates(w) => out.extend(
                    w.groups::<2>()
                        .map(|[k, v]| format!("tss {}.{}={v}", k >> 16, k & 0xffff)),
                ),
                Entry::SamplerStates(w) => out.extend(
                    w.groups::<2>()
                        .map(|[k, v]| format!("ss {}.{}={v}", k >> 16, k & 0xffff)),
                ),
                Entry::Textures(w) => {
                    out.extend(w.groups::<2>().map(|[s, h]| format!("tex {s}={h:#x}")));
                }
                Entry::Shader { pixel, shader } => {
                    out.push(format!("shader {}={shader:#x}", u8::from(pixel)));
                }
                Entry::Layout { fvf, word } => {
                    out.push(format!("layout {}={word:#x}", u8::from(fvf)));
                }
                Entry::Streams(w) => out.extend(
                    w.groups::<4>()
                        .map(|[s, h, o, st]| format!("stream {s}={h:#x},{o},{st}")),
                ),
                Entry::Indices(h) => out.push(format!("indices {h:#x}")),
                Entry::Constants {
                    kind, start, count, ..
                } => out.push(format!("const {kind} {start}+{count}")),
                Entry::Viewport(v) => out.push(format!("viewport {v:?}")),
                Entry::Scissor(r) => out.push(format!("scissor {r:?}")),
                Entry::ClipPlane { index, plane } => out.push(format!("clip {index}={plane:?}")),
                Entry::Draw { .. } | Entry::DrawIndexed { .. } | Entry::DrawUp { .. } => {
                    out.push("draw".into());
                }
                Entry::Target { index, surface } => {
                    out.push(format!("target {index}={surface:#x}"))
                }
                Entry::DepthStencil(s) => out.push(format!("depth {s:#x}")),
                Entry::Clear { flags, rects, .. } => out.push(format!(
                    "clear {flags} rects {}",
                    rects.map_or(0, |r| r.len() / 4)
                )),
                Entry::StretchRect {
                    source,
                    destination,
                    ..
                } => out.push(format!("copy {source:#x} {destination:#x}")),
                Entry::QueryIssue { query, flags } => out.push(format!("issue {query:#x} {flags}")),
                Entry::Words { state, .. } => out.push(format!(
                    "words {}",
                    String::from_utf8_lossy(&state.to_le_bytes())
                )),
            }
        }
        out
    }

    /// The encoded commands `bytes` in words: each command's name (an object's end with the
    /// object), a packet chunk with its entries ([`native_entries`]).
    fn native_seen_in(bytes: &[Vec<u8>]) -> Vec<String> {
        use d3d9_stream::Cmd;
        let mut out = Vec::new();
        native_cmds(bytes, |cmd| {
            out.push(match &cmd {
                Cmd::Packets { packets, .. } => {
                    format!("Packets {}", native_entries(&packets.bytes()).join("; "))
                }
                Cmd::Destroy { object } => format!("Destroy {object:#x}"),
                other => other.name().to_string(),
            });
        });
        out
    }

    /// What `log` got since it was last emptied, in words ([`native_seen_in`]), the log emptied.
    fn native_seen(log: &BulkLog) -> Vec<String> {
        native_seen_in(&native_drain(log))
    }

    /// Everything [`bulk_model`] holds, and the viewport, the scissor rectangle, the scene, the
    /// transforms and which vertex layout came last.
    fn native_model(e: &mut Engine, dev: u32) -> Vec<u32> {
        let mut out = bulk_model(e, dev);
        let o = &mut device!(e).device_objects;
        let d = &o.devices[&dev];
        out.extend(d.viewport);
        out.extend(d.scissor);
        out.push(u32::from(d.in_scene));
        let mut transforms: Vec<_> = d.transforms.iter().map(|(s, m)| (*s, *m)).collect();
        transforms.sort_unstable();
        for (s, m) in transforms {
            out.push(s);
            out.extend(m);
        }
        let b = super::super::d3d9resource::bindings_in(&mut o.resources.bindings, dev);
        out.push(u32::from(b.fvf_last));
        // The targets, the depth surface, each surface's count, each query's state.
        let d = &o.devices[&dev];
        out.extend(d.render_targets);
        out.push(d.depth_stencil);
        let mut surfaces: Vec<_> = o.surfaces.iter().map(|(s, x)| (*s, x.references)).collect();
        surfaces.sort_unstable();
        out.extend(surfaces.into_iter().flat_map(|(s, r)| [s, r]));
        out.extend(super::super::d3d9query::states_for_tests(e));
        out
    }

    /// A handle the render side no longer takes as bound (its object ended or another was made
    /// there).
    const SIM_GONE: u32 = 0xdead_0000;

    /// A state block of [`NativeSim`]: the values as the game gave them; a handle 0 (and a layout
    /// word 0) as none.
    #[derive(Default, Clone, PartialEq, Debug)]
    struct SimBlock {
        rs: BTreeMap<u32, u32>,
        tss: BTreeMap<(u32, u32), u32>,
        /// By (slot, kind) in `d3d9_stream::native`'s slots (the samplers drawn with only).
        ss: BTreeMap<(u32, u32), u32>,
        tex: BTreeMap<u32, u32>,
        shaders: [u32; 2],
        layout: Option<(bool, u32)>,
        streams: BTreeMap<u32, (u32, u32, u32)>,
        indices: u32,
        viewport: Option<[u32; 6]>,
        scissor: Option<[i32; 4]>,
        clip: BTreeMap<u32, [u32; 4]>,
    }

    /// An entry of a [`SimBlock`].
    #[derive(Clone, Copy, Debug)]
    enum SimKey {
        Rs(u32),
        Tss(u32, u32),
        Ss(u32, u32),
        Tex(u32),
        Shader(usize),
        Layout,
        Stream(u32),
        Indices,
        Viewport,
        Scissor,
        Clip(u32),
    }

    impl SimBlock {
        fn texture(&mut self, slot: u32, h: u32) {
            if h == 0 {
                self.tex.remove(&slot);
            } else {
                self.tex.insert(slot, h);
            }
        }

        fn stream(&mut self, stream: u32, s: (u32, u32, u32)) {
            if s.0 == 0 {
                self.streams.remove(&stream);
            } else {
                self.streams.insert(stream, s);
            }
        }

        fn set_layout(&mut self, fvf: bool, word: u32) {
            self.layout = (word != 0).then_some((fvf, word));
        }

        /// The object at `h` ended or another was made there.
        fn forget(&mut self, h: u32) {
            for t in self.tex.values_mut().filter(|t| **t == h) {
                *t = SIM_GONE;
            }
            for s in self.streams.values_mut().filter(|s| s.0 == h) {
                s.0 = SIM_GONE;
            }
            let [vs, ps] = &mut self.shaders;
            for x in [&mut self.indices, vs, ps] {
                if *x == h {
                    *x = SIM_GONE;
                }
            }
            if let Some((false, d)) = &mut self.layout {
                if *d == h {
                    *d = SIM_GONE;
                }
            }
        }

        /// Entry `k` as `from` holds it.
        fn copy(&mut self, from: &SimBlock, k: SimKey) {
            fn put<K: Ord + Copy, V: Copy>(to: &mut BTreeMap<K, V>, from: &BTreeMap<K, V>, k: K) {
                match from.get(&k) {
                    Some(v) => {
                        to.insert(k, *v);
                    }
                    None => {
                        to.remove(&k);
                    }
                }
            }
            match k {
                SimKey::Rs(s) => put(&mut self.rs, &from.rs, s),
                SimKey::Tss(s, t) => put(&mut self.tss, &from.tss, (s, t)),
                SimKey::Ss(s, t) => put(&mut self.ss, &from.ss, (s, t)),
                SimKey::Tex(s) => put(&mut self.tex, &from.tex, s),
                SimKey::Shader(p) => self.shaders[p] = from.shaders[p],
                SimKey::Layout => self.layout = from.layout,
                SimKey::Stream(s) => put(&mut self.streams, &from.streams, s),
                SimKey::Indices => self.indices = from.indices,
                SimKey::Viewport => self.viewport = from.viewport,
                SimKey::Scissor => self.scissor = from.scissor,
                SimKey::Clip(i) => put(&mut self.clip, &from.clip, i),
            }
        }
    }

    /// What the card gets, as [`NativeSim`] sees it: a draw with its words (a draw from memory's
    /// vertices after them), the state it is drawn with and a digest of the registers, or another
    /// command that is not a state set (its bytes).
    #[derive(PartialEq, Debug)]
    enum SimSeen {
        Draw {
            what: Vec<u32>,
            block: Box<SimBlock>,
            regs: u64,
        },
        Other(Vec<u8>),
        /// Stage 2's kinds (PR 2.0), a command or a packet's entry alike: a target, the depth
        /// surface, a copy's words, a query's `Issue`, the port's words.
        Target(u32, u32),
        Depth(u32),
        Copy(Vec<u32>),
        Issue(u32, u32),
        Words(u32, Vec<u32>),
        /// A clear's words (the model's answer, flags, colour, z, stencil, the rectangles' words
        /// after a word saying whether it has them) with what it reads of its block: the viewport,
        /// the scissor rectangle and its switch.
        Clear {
            what: Vec<u32>,
            viewport: Option<[u32; 6]>,
            scissor: Option<[i32; 4]>,
            scissor_on: Option<u32>,
        },
    }

    /// The render side as the native sections' tests see it (`d3d9_wgpu`'s device): the Direct3D
    /// 9 side's state block (commands set it), the native one (packets set it; at each chunk's end
    /// every entry the chunk carried is copied into the Direct3D 9 side's, B.10's hand-over), the
    /// register store both feed in order, an object's end or making forgetting its handle in both
    /// blocks, and what reaches the card ([`SimSeen`]). The fixed-function vertex state is left
    /// out (no draw of the game reads it), and so is stream 0 at a draw from memory (not read).
    #[derive(Default)]
    struct NativeSim {
        st: SimBlock,
        native: SimBlock,
        regs: BTreeMap<(u8, u32), [u32; 4]>,
        seen: Vec<SimSeen>,
        packet_draws: usize,
        /// The surfaces' sizes (`SetRenderTarget(0)` sets both blocks' rectangles to its target's).
        sizes: BTreeMap<u32, (u32, u32)>,
        /// Stage 2's kinds seen from packets (the tests' engagement).
        packet_kinds: usize,
    }

    impl NativeSim {
        /// `SetRenderTarget(index, surface)` as the render side takes it (a command or an entry).
        fn target(&mut self, index: u32, surface: u32) {
            if let (0, Some(&(w, h))) = (index, self.sizes.get(&surface)) {
                for b in [&mut self.st, &mut self.native] {
                    b.viewport = Some([0, 0, w, h, 0f32.to_bits(), 1f32.to_bits()]);
                    b.scissor = Some([0, 0, w as i32, h as i32]);
                }
            }
            self.seen.push(SimSeen::Target(index, surface));
        }

        /// A clear (`what`: [`SimSeen::Clear`]'s) reading the native block or the Direct3D 9
        /// side's.
        fn clear(&mut self, native: bool, what: Vec<u32>) {
            let b = if native { &self.native } else { &self.st };
            self.seen.push(SimSeen::Clear {
                what,
                viewport: b.viewport,
                scissor: b.scissor,
                scissor_on: b.rs.get(&174).copied(),
            });
        }

        /// A clear's or a copy's words, each rectangle after a word saying whether it is there.
        fn with_rects(mut what: Vec<u32>, rects: &[Option<&[u32]>]) -> Vec<u32> {
            for r in rects {
                what.push(u32::from(r.is_some()));
                what.extend(r.unwrap_or(&[]));
            }
            what
        }

        fn draw(&mut self, native: bool, what: Vec<u32>, up: bool) {
            use std::hash::{Hash, Hasher};
            let mut block = if native {
                self.native.clone()
            } else {
                self.st.clone()
            };
            if up {
                block.streams.remove(&0);
            }
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.regs.hash(&mut h);
            self.packet_draws += usize::from(native);
            self.seen.push(SimSeen::Draw {
                what,
                block: Box::new(block),
                regs: h.finish(),
            });
        }

        fn constants(&mut self, kind: u8, start: u32, count: u32, data: &[u8]) {
            let word =
                |i: usize| u32::from_le_bytes(data[4 * i..4 * i + 4].try_into().expect("4 bytes"));
            for k in 0..count as usize {
                let r = if kind % 3 == 2 {
                    [word(k), 0, 0, 0]
                } else {
                    [
                        word(4 * k),
                        word(4 * k + 1),
                        word(4 * k + 2),
                        word(4 * k + 3),
                    ]
                };
                self.regs.insert((kind, start + k as u32), r);
            }
        }

        /// A draw from memory's words: the call's, then the vertices it reads.
        fn up_words(kind: u32, count: u32, stride: u32, vertices: &[u8]) -> Vec<u32> {
            let len = (super::super::d3d9resource::vertices_of(kind, count) * stride) as usize;
            let mut what = vec![3, kind, count, stride];
            what.extend(vertices[..len.min(vertices.len())].chunks(4).map(|c| {
                let mut x = [0u8; 4];
                x[..c.len()].copy_from_slice(c);
                u32::from_le_bytes(x)
            }));
            what
        }

        fn take(&mut self, cmd: d3d9_stream::Cmd<d3d9_stream::Data<'_>>) {
            use d3d9_stream::native::slot_of;
            use d3d9_stream::Cmd;
            let drawn = |sampler: u32| slot_of(sampler).filter(|s| *s < 20).map(|s| s as u32);
            if let Some(h) = d3d9_stream::native::made_or_gone(&cmd) {
                self.st.forget(h);
                self.native.forget(h);
            }
            let st = &mut self.st;
            match cmd {
                Cmd::SetRenderState { state, value, .. } if state < 256 => {
                    st.rs.insert(state, value);
                }
                Cmd::SetTextureStageState {
                    stage, kind, value, ..
                } if stage < 8 && kind < 33 => {
                    st.tss.insert((stage, kind), value);
                }
                Cmd::SetSamplerState {
                    sampler,
                    kind,
                    value,
                    ..
                } => {
                    if let Some(s) = drawn(sampler).filter(|_| kind < 14) {
                        st.ss.insert((s, kind), value);
                    }
                }
                Cmd::SetTexture {
                    sampler, texture, ..
                } => {
                    if let Some(s) = drawn(sampler) {
                        st.texture(s, texture);
                    }
                }
                Cmd::SetShader { pixel, shader, .. } => st.shaders[usize::from(pixel)] = shader,
                Cmd::SetVertexDeclaration { declaration, .. } => st.set_layout(false, declaration),
                Cmd::SetFvf { fvf, .. } => st.set_layout(true, fvf),
                Cmd::SetStreamSource {
                    stream,
                    buffer,
                    offset,
                    stride,
                    ..
                } => st.stream(stream, (buffer, offset, stride)),
                Cmd::SetIndices { buffer, .. } => st.indices = buffer,
                Cmd::SetViewport { viewport, .. } => st.viewport = Some(viewport),
                Cmd::SetScissorRect { rect, .. } => st.scissor = Some(rect),
                Cmd::SetClipPlane { index, plane, .. } => {
                    st.clip.insert(index, plane);
                }
                Cmd::SetConstants {
                    kind,
                    start,
                    count,
                    data,
                    ..
                } => self.constants(kind, start, count, &data.bytes()),
                Cmd::DrawPrimitive {
                    kind, start, count, ..
                } => self.draw(false, vec![1, kind, start, count], false),
                Cmd::DrawIndexedPrimitive {
                    kind,
                    base_vertex,
                    min_index,
                    vertices,
                    start_index,
                    count,
                    ..
                } => {
                    let what = vec![
                        2,
                        kind,
                        base_vertex as u32,
                        min_index,
                        vertices,
                        start_index,
                        count,
                    ];
                    self.draw(false, what, false);
                }
                Cmd::DrawPrimitiveUp {
                    kind,
                    count,
                    stride,
                    vertices,
                    ..
                } => {
                    let what = Self::up_words(kind, count, stride, &vertices.bytes());
                    self.draw(false, what, true);
                }
                Cmd::Packets { packets, .. } => self.packets(&packets.bytes()),
                Cmd::SetRenderTarget { index, surface, .. } => self.target(index, surface),
                Cmd::SetDepthStencilSurface { surface, .. } => {
                    self.seen.push(SimSeen::Depth(surface));
                }
                Cmd::Clear {
                    rects,
                    flags,
                    colour,
                    z,
                    stencil,
                    model,
                    ..
                } => {
                    let r = rects.as_ref().map(d3d9_stream::Data::to_words);
                    let what = vec![model, flags, colour, z, stencil];
                    self.clear(false, Self::with_rects(what, &[r.as_deref()]));
                }
                Cmd::StretchRect {
                    source,
                    source_rect,
                    destination,
                    destination_rect,
                    filter,
                    ..
                } => {
                    let (a, b) = (
                        source_rect.as_ref().map(d3d9_stream::Data::to_words),
                        destination_rect.as_ref().map(d3d9_stream::Data::to_words),
                    );
                    let what = vec![source, destination, filter];
                    let what = Self::with_rects(what, &[a.as_deref(), b.as_deref()]);
                    self.seen.push(SimSeen::Copy(what));
                }
                Cmd::QueryIssue { query, flags } => self.seen.push(SimSeen::Issue(query, flags)),
                Cmd::SetTransform { state, matrix, .. }
                    if d3d9_stream::native::is_port_words(state) =>
                {
                    self.seen
                        .push(SimSeen::Words(state, matrix.to_words().into_owned()));
                }
                Cmd::SetTransform { .. }
                | Cmd::SetMaterial { .. }
                | Cmd::SetLight { .. }
                | Cmd::LightEnable { .. } => {}
                other => {
                    let mut bytes = Vec::new();
                    d3d9_stream::wire::encode(&other, &mut bytes);
                    self.seen.push(SimSeen::Other(bytes));
                }
            }
        }

        fn packets(&mut self, chunk: &[u8]) {
            use d3d9_stream::native::{entries, Entry};
            let mut carried = Vec::new();
            for entry in entries(chunk) {
                let n = &mut self.native;
                match entry.expect("a packet that reads") {
                    Entry::RenderStates(w) => {
                        for [s, v] in w.groups::<2>().filter(|[s, _]| *s < 256) {
                            n.rs.insert(s, v);
                            carried.push(SimKey::Rs(s));
                        }
                    }
                    Entry::StageStates(w) => {
                        for [k, v] in w.groups::<2>() {
                            let (s, k) = (k >> 16, k & 0xffff);
                            if s < 8 && k < 33 {
                                n.tss.insert((s, k), v);
                                carried.push(SimKey::Tss(s, k));
                            }
                        }
                    }
                    Entry::SamplerStates(w) => {
                        for [k, v] in w.groups::<2>() {
                            let (s, k) = (k >> 16, k & 0xffff);
                            if s < 20 && k < 14 {
                                n.ss.insert((s, k), v);
                                carried.push(SimKey::Ss(s, k));
                            }
                        }
                    }
                    Entry::Textures(w) => {
                        for [s, h] in w.groups::<2>().filter(|[s, _]| *s < 20) {
                            n.texture(s, h);
                            carried.push(SimKey::Tex(s));
                        }
                    }
                    Entry::Shader { pixel, shader } => {
                        n.shaders[usize::from(pixel)] = shader;
                        carried.push(SimKey::Shader(usize::from(pixel)));
                    }
                    Entry::Layout { fvf, word } => {
                        n.set_layout(fvf, word);
                        carried.push(SimKey::Layout);
                    }
                    Entry::Streams(w) => {
                        for [s, h, o, st] in w.groups::<4>().filter(|[s, ..]| *s < 16) {
                            n.stream(s, (h, o, st));
                            carried.push(SimKey::Stream(s));
                        }
                    }
                    Entry::Indices(h) => {
                        n.indices = h;
                        carried.push(SimKey::Indices);
                    }
                    Entry::Constants {
                        kind,
                        start,
                        count,
                        data,
                    } => self.constants(kind, start, count, data),
                    Entry::Viewport(v) => {
                        n.viewport = Some(v);
                        carried.push(SimKey::Viewport);
                    }
                    Entry::Scissor(r) => {
                        n.scissor = Some(r);
                        carried.push(SimKey::Scissor);
                    }
                    Entry::ClipPlane { index, plane } => {
                        if index < 6 {
                            n.clip.insert(index, plane);
                            carried.push(SimKey::Clip(index));
                        }
                    }
                    Entry::Draw { kind, start, count } => {
                        self.draw(true, vec![1, kind, start, count], false);
                    }
                    Entry::DrawIndexed {
                        kind,
                        base_vertex,
                        min_index,
                        vertices,
                        start_index,
                        count,
                    } => {
                        let what = vec![
                            2,
                            kind,
                            base_vertex as u32,
                            min_index,
                            vertices,
                            start_index,
                            count,
                        ];
                        self.draw(true, what, false);
                    }
                    Entry::DrawUp {
                        kind,
                        count,
                        stride,
                        vertices,
                    } => {
                        let what = Self::up_words(kind, count, stride, vertices);
                        self.draw(true, what, true);
                    }
                    other => {
                        self.packet_kinds += 1;
                        match other {
                            Entry::Target { index, surface } => self.target(index, surface),
                            Entry::DepthStencil(s) => self.seen.push(SimSeen::Depth(s)),
                            Entry::Clear {
                                flags,
                                colour,
                                z,
                                stencil,
                                rects,
                            } => {
                                let r: Option<Vec<u32>> =
                                    rects.map(|w| (0..w.len()).map(|i| w.get(i)).collect());
                                // A clear the model answers `D3D_OK` (0) only.
                                let what = vec![0, flags, colour, z, stencil];
                                self.clear(true, Self::with_rects(what, &[r.as_deref()]));
                            }
                            Entry::StretchRect {
                                source,
                                source_rect,
                                destination,
                                destination_rect,
                                filter,
                            } => {
                                let what = vec![source, destination, filter];
                                let (a, b) = (source_rect.as_ref(), destination_rect.as_ref());
                                let rects = [a.map(|r| &r[..]), b.map(|r| &r[..])];
                                self.seen
                                    .push(SimSeen::Copy(Self::with_rects(what, &rects)));
                            }
                            Entry::QueryIssue { query, flags } => {
                                self.seen.push(SimSeen::Issue(query, flags));
                            }
                            Entry::Words { state, matrix } => {
                                self.seen.push(SimSeen::Words(state, matrix.to_vec()));
                            }
                            _ => unreachable!("the state and draw entries above"),
                        }
                    }
                }
            }
            for k in carried {
                self.st.copy(&self.native, k);
            }
        }
    }

    /// A [`NativeSim`] for `w`'s device: both blocks at the device's viewport and scissor
    /// rectangle (where the render side starts: the back buffer's).
    fn native_sim(w: &mut BulkWorld) -> NativeSim {
        let d = &device_ref!(w.e).device_objects.devices[&w.dev];
        let (viewport, scissor) = (d.viewport, d.scissor.map(|x| x as i32));
        let mut sim = NativeSim::default();
        for b in [&mut sim.st, &mut sim.native] {
            b.viewport = Some(viewport);
            b.scissor = Some(scissor);
        }
        let surfaces = &device_ref!(w.e).device_objects.surfaces;
        sim.sizes = surfaces
            .iter()
            .map(|(s, x)| (*s, (x.desc[6], x.desc[7])))
            .collect();
        sim
    }

    /// Both worlds' commands since the last compare into their [`NativeSim`]s, and what reached
    /// the card compared.
    fn native_compare(sims: &mut [NativeSim; 2], old: &BulkWorld, nat: &BulkWorld, at: &str) {
        for (sim, w) in sims.iter_mut().zip([old, nat]) {
            native_cmds(&native_drain(&w.log), |cmd| sim.take(cmd));
        }
        let [a, b] = sims;
        let (a, b) = (std::mem::take(&mut a.seen), std::mem::take(&mut b.seen));
        if let Some(i) = (0..a.len().max(b.len())).find(|&i| a.get(i) != b.get(i)) {
            panic!(
                "what reached the card differs at its draw or command {i} ({at}):\nold path: {:?}\nsection: {:?}",
                a.get(i),
                b.get(i)
            );
        }
    }

    /// Two engines alike, one making each round's calls in a native section (as a world-draw
    /// half is), the other the old way: every call answers the same; after each section and after
    /// the calls between sections both models hold the same (every state, texture, binding,
    /// register, count, viewport, scissor rectangle, transform); and the render side draws the
    /// same: each draw with the same state and registers, every other command (an object's end)
    /// in the same place among the draws ([`NativeSim`]). The calls cover every kind a section
    /// takes, the boundaries (calls it does not take: clip planes, materials, lights, `Get`s,
    /// releases, an object a taken set ends) and the calls between sections, which set the
    /// Direct3D 9 side's block alone (the few states a half sets again and again among them).
    #[test]
    fn a_native_section_draws_and_leaves_the_model_as_the_old_path_does() {
        for seed in [1u64, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
            let mut old = native_world_with_targets();
            let mut nat = native_world_with_targets();
            assert_eq!(old.objects(), nat.objects(), "the same objects");
            assert_eq!(old.scratch, nat.scratch, "the same scratch");
            let mut sims = [native_sim(&mut old), native_sim(&mut nat)];
            let mut state = seed | 1;
            let mut next = move |n: u32| -> u32 {
                state ^= state >> 12;
                state ^= state << 25;
                state ^= state >> 27;
                ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
            };
            let mut held = old.objects();
            for round in 0..60 {
                for inside in [true, false] {
                    let at = format!("seed {seed:#x}, round {round}, in a section {inside}");
                    let section = inside.then(|| Section::open(&mut nat.e));
                    assert_eq!(in_section(), inside, "{at}");
                    if inside {
                        for set in released_but_bound(&mut old, &held, &mut next) {
                            native_both(&mut old, &mut nat, &NativeOp::Set(set), &at);
                        }
                    }
                    let n = if inside { 1 + next(40) } else { next(10) };
                    for _ in 0..n {
                        // The program lets go of an object now and then (never of the first
                        // vertex buffer, declaration and index buffer, so draws go on).
                        let kept = [old.vertex[0], old.declarations[0], old.index[0]];
                        let free: Vec<usize> = (0..held.len())
                            .filter(|&i| !kept.contains(&held[i]))
                            .collect();
                        let op = if next(30) == 0 && !free.is_empty() {
                            let at = free[next(free.len() as u32) as usize];
                            NativeOp::Release(held.remove(at))
                        } else {
                            native_op(&mut old, &held, &mut next)
                        };
                        native_both(&mut old, &mut nat, &op, &at);
                    }
                    if let Some(s) = section {
                        s.end(&mut nat.e);
                    }
                    assert!(!in_section(), "{at}");
                    assert!(
                        native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
                        "the models differ ({at})"
                    );
                    native_compare(&mut sims, &old, &nat, &at);
                }
            }
            // The run reached what it is for: many draws from packets, boundaries in sections.
            let (_, boundaries, _, chunks, _) =
                super::native::counts_for_tests(device_ref!(nat.e)).expect("a section made");
            let draws = sims[1].packet_draws;
            assert!(draws > 100, "{draws} draws from packets (seed {seed:#x})");
            assert!(boundaries[0] > 20, "{boundaries:?} (seed {seed:#x})");
            assert!(chunks > 40, "{chunks} chunks (seed {seed:#x})");
            // Stage 2's calls among them (PR 2.0): taken as entries.
            let kinds = sims[1].packet_kinds;
            assert!(
                kinds > 30,
                "{kinds} targets, clears, copies, queries from packets"
            );
        }
    }

    /// A section opens only where wgpu alone draws, no drawing cut is open and the backend has
    /// the device, never beside the drawing thread; its end closes it. A half whose guard drops
    /// without its end (a panic) clears this thread's flag only: the section stays open in the
    /// device state, and the next open ends it first (the model given its state, its packets
    /// sent).
    #[test]
    fn a_native_section_opens_only_where_it_may() {
        use super::super::d3d9real::TEST_WGPU_DRAWS;
        let mut w = native_world();
        let dev = w.dev;
        let open = |w: &BulkWorld| device_ref!(w.e).device_objects.native_open;
        // The drawing thread on: none.
        let s = Section::begin(&mut w.e, true);
        assert!(!in_section() && !open(&w));
        s.end(&mut w.e);
        // The real Direct3D 9 drawing (`NV_D3D9=real`, the tee, Windows' fallback): refused.
        TEST_WGPU_DRAWS.with(|t| t.set(Some(false)));
        let s = Section::open(&mut w.e);
        assert!(!in_section() && !open(&w));
        s.end(&mut w.e);
        TEST_WGPU_DRAWS.with(|t| t.set(Some(true)));
        // A drawing cut open: refused.
        assert!(super::super::d3d9draw::draw_cut(&mut w.e, dev));
        let s = Section::open(&mut w.e);
        assert!(!in_section() && !open(&w));
        s.end(&mut w.e);
        super::super::d3d9draw::draw_join(&mut w.e);
        // Wgpu alone and no cut: open, and closed by its end.
        let s = Section::open(&mut w.e);
        assert!(in_section() && open(&w));
        s.end(&mut w.e);
        assert!(!in_section() && !open(&w));
        // A device the backend does not have (no backend here): refused.
        let (mut e, _) = texture_device(Store::Host);
        let s = Section::open(&mut e);
        assert!(!in_section());
        s.end(&mut e);
        // A half that panics.
        native_drain(&w.log);
        let s = Section::open(&mut w.e);
        assert_eq!(w.e.vcall(dev, 4 * 57, &[7, 2]).u32(), D3D_OK);
        assert_eq!(w.e.vcall(dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        drop(s);
        assert!(!in_section() && open(&w));
        assert!(native_drain(&w.log).is_empty(), "nothing sent yet");
        let s = Section::open(&mut w.e);
        let seen = native_seen(&w.log);
        assert!(
            seen.len() == 1 && seen[0].contains("rs 7=2") && seen[0].ends_with("draw"),
            "{seen:?}"
        );
        assert!(in_section() && open(&w));
        s.end(&mut w.e);
        let model = device!(w.e).device_objects.devices[&dev].render_states.0[7];
        assert_eq!(model, Some(2));
    }

    /// Inside a section the taken calls send nothing and leave the model's tables alone (an
    /// object's bound count is kept at the call); any other reach of the device state is a
    /// boundary: the model takes the section's state and the packets go ahead of what that call
    /// sends. The next taken call loads what the call between may change (here the clip plane)
    /// and sends the handles and rectangles again, not the states; without a boundary between, a
    /// draw's packet carries only what changed. A texture a taken set ends goes after the packets
    /// holding that set.
    #[test]
    fn a_boundary_hands_the_model_the_sections_state_and_sends_its_packets_first() {
        let mut w = native_world();
        let (dev, t0, t1) = (w.dev, w.textures[0], w.textures[1]);
        let (vb, decl, ib) = (w.vertex[0], w.declarations[0], w.index[0]);
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        native_drain(&w.log);
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 57, &[7, 2]), D3D_OK);
        assert_eq!(call(&mut w, 65, &[0, t0]), D3D_OK);
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        assert!(native_drain(&w.log).is_empty(), "taken calls send nothing");
        {
            let o = &device_ref!(w.e).device_objects;
            assert_eq!(
                o.devices[&dev].render_states.0[7], None,
                "the model's table not yet"
            );
            assert_eq!(o.devices[&dev].textures.get(&0), None);
            assert_eq!(o.textures[&t0].bound, 1, "counted at the call");
        }
        // A clip plane (no section takes it): the boundary first.
        let plane = [1f32, 0.0, 0.0, -0.25].map(f32::to_bits);
        for (i, word) in plane.iter().enumerate() {
            w.e.mem.set_u32(w.scratch + 4 * i as u32, *word);
        }
        let at = w.scratch;
        assert_eq!(call(&mut w, 55, &[0, at]), D3D_OK);
        let seen = native_seen(&w.log);
        assert_eq!(seen.len(), 2, "{seen:?}");
        assert!(
            seen[0].contains("rs 7=2")
                && seen[0].contains(&format!("tex 0={t0:#x}"))
                && seen[0].ends_with("draw"),
            "{seen:?}"
        );
        assert_eq!(seen[1], "SetClipPlane");
        {
            let o = &device_ref!(w.e).device_objects;
            assert_eq!(o.devices[&dev].render_states.0[7], Some(2));
            assert_eq!(o.devices[&dev].textures.get(&0), Some(&t0));
            assert_eq!(o.textures[&t0].bound, 1, "counted once");
        }
        // The next draw loads the plane and sends the handles and rectangles again.
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        // No boundary before the next: only what changed.
        assert_eq!(call(&mut w, 57, &[7, 1]), D3D_OK);
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        s.end(&mut w.e);
        let seen = native_seen(&w.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let entries: Vec<&str> = seen[0].trim_start_matches("Packets ").split("; ").collect();
        let first = entries.iter().position(|e| *e == "draw").expect("a draw");
        let again = &entries[..first];
        for want in [
            format!("tex 0={t0:#x}"),
            "tex 1=0x0".into(),
            format!("stream 0={vb:#x},0,16"),
            format!("layout 0={decl:#x}"),
            format!("indices {ib:#x}"),
            format!("clip 0={plane:?}"),
        ] {
            assert!(
                again.contains(&want.as_str()),
                "{want} sent again: {again:?}"
            );
        }
        assert!(again.iter().any(|e| e.starts_with("viewport")), "{again:?}");
        assert!(again.iter().any(|e| e.starts_with("scissor")), "{again:?}");
        assert!(
            !again.iter().any(|e| e.starts_with("rs ")),
            "no state again: {again:?}"
        );
        assert_eq!(entries[first + 1..], ["rs 7=1", "draw"]);
        // A `Get` is a boundary too (its packets sent first) and answers the section's state.
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 65, &[1, t1]), D3D_OK);
        let out = w.scratch + 0x100;
        assert_eq!(call(&mut w, 64, &[1, out]), D3D_OK);
        assert_eq!(w.e.mem.u32(out), t1);
        let seen = native_seen(&w.log);
        assert!(
            seen.len() == 1 && seen[0].contains(&format!("tex 1={t1:#x}")),
            "{seen:?}"
        );
        assert_eq!(
            device_ref!(w.e).device_objects.devices[&dev]
                .textures
                .get(&1),
            Some(&t1)
        );
        assert_eq!(
            w.e.vcall(t1, 8, &[]).u32(),
            1,
            "the reference `GetTexture` added"
        );
        // A texture the program let go of while bound ends when a taken set unbinds it.
        assert_eq!(w.e.vcall(t1, 8, &[]).u32(), 0, "released, still bound");
        assert_eq!(call(&mut w, 65, &[1, 0]), D3D_OK);
        let seen = native_seen(&w.log);
        s.end(&mut w.e);
        assert_eq!(seen.len(), 2, "{seen:?}");
        assert!(seen[0].contains("tex 1=0x0"), "{seen:?}");
        assert_eq!(seen[1], format!("Destroy {t1:#x}"));
    }

    /// A clear inside a half is an entry of the section's packets (stage 2, PR 2.0; a boundary
    /// before): with the new lighting on, its words (the scene's colour and depth clear: the world,
    /// the camera and the sun shadows' frame; the depth-only clear: the camera and the sun shadows'
    /// frame) go in right before it, after the draws before them, and nothing reaches the stream
    /// until the section hands its packets over, in that order (as when the world draw came as
    /// commands). A clear the model refuses (a depth clear with no depth surface) goes the old way
    /// after the boundary. Clears of the depth inside a half are counted for the log either way (a
    /// colour clear is not, nor one outside a half).
    #[test]
    fn a_clear_in_a_section_is_an_entry_after_the_new_lightings_words() {
        let mut w = native_world_with_targets();
        let depth = w.depths[0];
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        native_drain(&w.log);
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 39, &[depth]), D3D_OK);
        for (flags, z) in [(3, 2), (2, 1)] {
            assert_eq!(call(&mut w, 57, &[7, z]), D3D_OK);
            assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
            let taken = super::native::sunny_clear_taken_for_tests(&mut w.e, w.dev, flags);
            assert_eq!(taken, Some(D3D_OK));
            assert!(native_drain(&w.log).is_empty(), "taken: nothing sent yet");
            assert!(in_section(), "the half goes on");
        }
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        s.end(&mut w.e);
        let seen = native_seen(&w.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let order: Vec<&str> = seen[0]
            .trim_start_matches("Packets ")
            .split("; ")
            .filter(|e| {
                ["depth", "rs 7=", "draw", "words", "clear"]
                    .iter()
                    .any(|k| e.starts_with(k))
            })
            .collect();
        let depth_entry = format!("depth {depth:#x}");
        assert_eq!(
            order,
            [
                &depth_entry,
                "rs 7=2",
                "draw",
                "words NVSW",
                "words NVSV",
                "words NVSB",
                "clear 3 rects 0",
                "rs 7=1",
                "draw",
                "words NVAO",
                "words NVSS",
                "clear 2 rects 0",
                "draw"
            ],
            "{seen:?}"
        );
        let clears = |w: &mut BulkWorld| {
            super::native::clears_for_tests(device_ref!(w.e)).expect("a section made")
        };
        assert_eq!(clears(&mut w), [1, 1], "the two taken above");
        assert_eq!(
            device_ref!(w.e).device_objects.devices[&w.dev].depth_stencil,
            depth,
            "the model took the depth surface at the hand-over"
        );
        // No depth surface: the depth clears refused, the old way; the colour clear taken.
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 39, &[0]), D3D_OK);
        for flags in [3, 2, 6, 1] {
            call(&mut w, 43, &[0, 0, flags, 0, 0, 0]);
        }
        assert_eq!(
            clears(&mut w),
            [3, 2],
            "depth only (2, 6), colour and depth (3)"
        );
        s.end(&mut w.e);
        // Each refused clear after the boundary its packets (the load before the refusal sends
        // the handles and rectangles again), then the clear as a command.
        let seen = native_seen(&w.log);
        let commands: Vec<&String> = seen.iter().filter(|c| !c.starts_with("Packets")).collect();
        assert_eq!(commands, ["Clear", "Clear", "Clear"], "{seen:?}");
        assert!(seen[0].contains("depth 0x0"), "{seen:?}");
        assert_eq!(seen[1], "Clear", "{seen:?}");
        assert!(
            seen.last().is_some_and(|c| c.ends_with("clear 1 rects 0")),
            "{seen:?}"
        );
        call(&mut w, 43, &[0, 0, 2, 0, 0, 0]);
        assert_eq!(clears(&mut w), [3, 2], "outside a half: not counted");
    }

    /// Targets set in a section are entries of its packets (stage 2, PR 2.0): the surfaces counted
    /// at the call, the model's tables given them at the hand-over (a viewport set after target 0
    /// kept, the scissor rectangle target 0's whole), a viewport checked against the section's
    /// target 0, a `GetRenderTarget` a boundary answering the section's. A surface the program let
    /// go of while it is a target ends when a set lets go of it: that set goes the old way, after
    /// the boundary, and the surface's end comes before it, as without a section.
    #[test]
    fn targets_set_in_a_section_are_entries_the_model_takes_at_the_hand_over() {
        let mut w = native_world_with_targets();
        let (dev, back, big, small) = (w.dev, w.targets[0], w.targets[1], w.targets[2]);
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        let refs = |w: &BulkWorld, s: u32| device_ref!(w.e).device_objects.surfaces[&s].references;
        let viewport = |w: &mut BulkWorld, width: u32| {
            for (i, word) in [0, 0, width, 100, 0, 0x3f80_0000].iter().enumerate() {
                w.e.mem.set_u32(w.scratch + 4 * i as u32, *word);
            }
            let at = w.scratch;
            w.e.vcall(w.dev, 4 * 47, &[at]).u32()
        };
        native_drain(&w.log);
        let (b0, s0) = (refs(&w, back), refs(&w, small));
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 37, &[0, small]), D3D_OK);
        assert_eq!(
            viewport(&mut w, 300),
            D3DERR_INVALIDCALL,
            "past the 256 of target 0"
        );
        assert_eq!(viewport(&mut w, 200), D3D_OK);
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        assert!(native_drain(&w.log).is_empty(), "taken calls send nothing");
        assert_eq!((refs(&w, back), refs(&w, small)), (b0 - 1, s0 + 1));
        let model = |w: &BulkWorld| {
            let d = &device_ref!(w.e).device_objects.devices[&dev];
            (d.render_targets[0], d.viewport, d.scissor)
        };
        assert_eq!(model(&w).0, back, "the model's table not yet");
        s.end(&mut w.e);
        let seen = native_seen(&w.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let order: Vec<&str> = seen[0]
            .trim_start_matches("Packets ")
            .split("; ")
            .filter(|e| {
                ["target", "viewport", "draw"]
                    .iter()
                    .any(|k| e.starts_with(k))
            })
            .collect();
        let target = format!("target 0={small:#x}");
        let one = 1f32.to_bits();
        let set = format!("viewport [0, 0, 200, 100, 0, {one}]");
        assert_eq!(order, [&target, &set, "draw"], "{seen:?}");
        let whole = [0, 0, 256, 128];
        assert_eq!(model(&w), (small, [0, 0, 200, 100, 0, one], whole));
        // A `Get` inside a section: a boundary, the section's target.
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 37, &[0, back]), D3D_OK);
        let out = w.scratch + 0x100;
        assert_eq!(call(&mut w, 38, &[0, out]), D3D_OK);
        assert_eq!(w.e.mem.u32(out), back);
        w.e.vcall(back, 8, &[]);
        assert_eq!(model(&w).2, [0, 0, 640, 480], "target 0's rectangles");
        // Target 1, let go of by the program, ends at the set that lets go of it: the old way.
        assert_eq!(call(&mut w, 37, &[1, big]), D3D_OK);
        assert_eq!(
            w.e.vcall(big, 8, &[]).u32(),
            1,
            "the program's reference given back"
        );
        // (The `Release` reached the device state: a boundary, the target's entry sent.)
        let seen = native_seen(&w.log);
        let target = format!("target 1={big:#x}");
        assert!(seen.last().is_some_and(|c| c.contains(&target)), "{seen:?}");
        assert_eq!(call(&mut w, 37, &[1, 0]), D3D_OK);
        let seen = native_seen(&w.log);
        s.end(&mut w.e);
        assert_eq!(seen.len(), 3, "{seen:?}");
        assert!(seen[0].starts_with("Packets"), "{seen:?}");
        assert_eq!(
            seen[1..],
            [format!("Destroy {big:#x}"), "SetRenderTarget".into()]
        );
        let (_, _, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(w.e)).expect("a section made");
        assert_eq!(fallbacks, 1);
        assert!(!device_ref!(w.e).device_objects.surfaces.contains_key(&big));
    }

    /// The frame's other passes are sections of their own kinds (stage 2, PR 2.1): the shadow maps
    /// (a light's map as `MTRenderFrustumDepthMap` draws it through the renderer: the map's target
    /// and depth surface set, the viewport, a white clear of all three, draws into it, then the
    /// back buffer, the scene's depth surface and the screen's viewport set back) and the water (a
    /// copy of the scene, a reflection target cleared and drawn into, the back buffer set back),
    /// with a world-draw half between them that samples the shadow map's texture. Every call is the
    /// section's (nothing reaches the stream before its end, no boundary, nothing the old way),
    /// each answers as on an engine without sections, both models hold the same after each
    /// section, and the render side gets the same ([`NativeSim`]). The log counts each kind of
    /// section and each kind of entry taken inside it.
    #[test]
    fn the_shadow_maps_and_the_water_are_sections_of_their_own_kinds() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let mut sims = [native_sim(&mut old), native_sim(&mut nat)];
        let (back, big, small, map) = (
            nat.targets[0],
            nat.targets[1],
            nat.targets[2],
            nat.targets[3],
        );
        let (scene_depth, map_depth) = (nat.depths[0], nat.depths[1]);
        let map_texture = device_ref!(nat.e).device_objects.surfaces[&map].container;
        assert_ne!(map_texture, 0, "the map is a texture's level");
        // TEST DATA, not a capture: the map's viewport (128 square) and the screen's (640x480).
        let viewport = |w: u32, h: u32| {
            let words = [0u32, 0, w, h, 0, 1f32.to_bits()];
            let bytes = words.iter().flat_map(|x| x.to_le_bytes()).collect();
            NativeOp::Call(47, vec![NATIVE_IN], bytes)
        };
        let call = |slot: u32, words: &[u32]| NativeOp::Call(slot, words.to_vec(), vec![]);
        let one = 1f32.to_bits();
        let shadow_maps = [
            call(37, &[0, map]),
            call(39, &[map_depth]),
            viewport(128, 128),
            call(43, &[0, 0, 7, 0xffff_ffff, one, 0]),
            call(57, &[7, 1]),
            call(81, &[4, 0, 1]),
            call(57, &[14, 0]),
            call(81, &[4, 0, 1]),
            call(37, &[0, back]),
            call(39, &[scene_depth]),
            viewport(640, 480),
        ];
        let half = [
            call(65, &[0, map_texture]),
            call(57, &[14, 1]),
            call(81, &[4, 0, 1]),
            call(65, &[0, 0]),
        ];
        let water = [
            call(34, &[back, 0, big, 0, 2]),
            call(37, &[0, small]),
            call(43, &[0, 0, 1, 0x0020_4060, 0, 0]),
            call(81, &[4, 0, 1]),
            call(37, &[0, back]),
            viewport(640, 480),
        ];
        // What the worlds sent before (their bindings) into the sims' blocks, not compared.
        for (sim, w) in sims.iter_mut().zip([&old, &nat]) {
            native_cmds(&native_drain(&w.log), |cmd| sim.take(cmd));
            sim.seen.clear();
        }
        let map_target = format!("target 0={map:#x}");
        let back_target = format!("target 0={back:#x}");
        let small_target = format!("target 0={small:#x}");
        let (map_depth_entry, scene_depth_entry) = (
            format!("depth {map_depth:#x}"),
            format!("depth {scene_depth:#x}"),
        );
        let copy = format!("copy {back:#x} {big:#x}");
        let expected: [(Pass, &[NativeOp], Vec<&str>); 3] = [
            (
                Pass::ShadowMaps,
                &shadow_maps,
                vec![
                    map_target.as_str(),
                    map_depth_entry.as_str(),
                    "clear 7 rects 0",
                    "draw",
                    "draw",
                    back_target.as_str(),
                    scene_depth_entry.as_str(),
                ],
            ),
            (Pass::Half, &half, vec!["draw"]),
            (
                Pass::Water,
                &water,
                vec![
                    copy.as_str(),
                    small_target.as_str(),
                    "clear 1 rects 0",
                    "draw",
                    back_target.as_str(),
                ],
            ),
        ];
        for (pass, calls, order) in expected {
            let at = format!("{pass:?}");
            let s = Section::open_as(&mut nat.e, pass);
            assert!(in_section(), "{at}");
            for op in calls {
                assert_eq!(native_both(&mut old, &mut nat, op, &at), D3D_OK, "{op:?}");
            }
            assert!(
                native_drain(&nat.log).is_empty(),
                "nothing sent before the end ({at})"
            );
            s.end(&mut nat.e);
            assert!(!in_section(), "{at}");
            assert!(
                native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
                "the models differ ({at})"
            );
            let bytes = native_drain(&nat.log);
            let seen = native_seen_in(&bytes);
            assert_eq!(seen.len(), 1, "one chunk of packets ({at}): {seen:?}");
            let entries: Vec<&str> = seen[0]
                .trim_start_matches("Packets ")
                .split("; ")
                .filter(|e| {
                    ["target", "depth", "clear", "draw", "copy"]
                        .iter()
                        .any(|k| e.starts_with(k))
                })
                .collect();
            assert_eq!(entries, order, "{at}: {seen:?}");
            native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
            native_cmds(&bytes, |cmd| sims[1].take(cmd));
            let [a, b] = &mut sims;
            let (a, b) = (std::mem::take(&mut a.seen), std::mem::take(&mut b.seen));
            assert!(!a.is_empty(), "{at}");
            assert_eq!(a, b, "what reached the card ({at})");
        }
        let (_, boundaries, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            (boundaries, fallbacks),
            ([0, 0], 0),
            "every call the section's"
        );
        let (passes, entries) =
            super::native::passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            passes,
            [1, 1, 1, 0, 0, 0, 0, 0, 0, 0],
            "one of each of the three kinds"
        );
        // [targets, depth surfaces, clears, copies, query issues, the new lighting's words]
        assert_eq!(entries[Pass::ShadowMaps.index()], [2, 2, 1, 0, 0, 0]);
        assert_eq!(entries[Pass::Half.index()], [0; 6]);
        assert_eq!(entries[Pass::Water.index()], [2, 0, 1, 1, 0, 0]);
    }

    /// The first person and the extra scenes are sections of their own kinds too (stage 2, PR 2.2).
    /// An extra scene drawn into a rendered texture as `00b6c0d0` draws one for JIP's rendered
    /// textures, the local map or the Pip-Boy's screen (the caller sets the texture's level as
    /// target 0 and clears it outside the scene's draw; inside, the camera's viewport and the
    /// draws), the back buffer set back between sections, a world-draw half that samples the
    /// texture, then the first person (`00875110`: the depth-only clear before the arms, then the
    /// arms' draws). Every call of the sections is theirs (nothing reaches the stream before a
    /// section's end, no boundary, nothing the old way), each answers as on an engine without
    /// sections, both models hold the same after each section and the render side gets the same
    /// ([`NativeSim`]). Then a first-person section with the new lighting's sun shadows on: the
    /// clear taken (its words, then the clear) and JIP's `ToggleDepthClear` point in a frame that
    /// skips it (the words alone), each between the arms' draws; the log counts each kind of
    /// section and the entries in the first person's row.
    #[test]
    fn the_first_person_and_an_extra_scene_are_sections_of_their_own_kinds() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let mut sims = [native_sim(&mut old), native_sim(&mut nat)];
        let (back, map) = (nat.targets[0], nat.targets[3]);
        let (scene_depth, map_depth) = (nat.depths[0], nat.depths[1]);
        let map_texture = device_ref!(nat.e).device_objects.surfaces[&map].container;
        assert_ne!(map_texture, 0, "the rendered texture's level");
        // TEST DATA, not a capture: the rendered texture's viewport (128 square) and the screen's.
        let viewport = |w: u32, h: u32| {
            let words = [0u32, 0, w, h, 0, 1f32.to_bits()];
            let bytes = words.iter().flat_map(|x| x.to_le_bytes()).collect();
            NativeOp::Call(47, vec![NATIVE_IN], bytes)
        };
        let call = |slot: u32, words: &[u32]| NativeOp::Call(slot, words.to_vec(), vec![]);
        let one = 1f32.to_bits();
        // Before the scene and after it, outside any section: the texture's target and depth
        // surface set and cleared; the back buffer and the scene's depth surface set back.
        let into_texture = [
            call(37, &[0, map]),
            call(39, &[map_depth]),
            call(43, &[0, 0, 3, 0x0010_2030, one, 0]),
        ];
        let back_again = [
            call(37, &[0, back]),
            call(39, &[scene_depth]),
            viewport(640, 480),
        ];
        let scene = [
            viewport(128, 128),
            call(57, &[7, 1]),
            call(81, &[4, 0, 1]),
            call(57, &[14, 0]),
            call(81, &[4, 0, 1]),
        ];
        let half = [
            call(65, &[0, map_texture]),
            call(57, &[14, 1]),
            call(81, &[4, 0, 1]),
            call(65, &[0, 0]),
        ];
        let first_person = [
            call(43, &[0, 0, 2, 0, one, 0]),
            call(57, &[7, 1]),
            call(81, &[4, 0, 1]),
            call(81, &[4, 0, 1]),
        ];
        // What the worlds sent before (their bindings) into the sims' blocks, not compared.
        for (sim, w) in sims.iter_mut().zip([&old, &nat]) {
            native_cmds(&native_drain(&w.log), |cmd| sim.take(cmd));
            sim.seen.clear();
        }
        let outside = |old: &mut BulkWorld, nat: &mut BulkWorld, ops: &[NativeOp], at: &str| {
            for op in ops {
                assert_eq!(native_both(old, nat, op, at), D3D_OK, "{op:?}");
            }
        };
        let expected: [(Pass, &[NativeOp], Vec<&str>); 3] = [
            (Pass::Scene, &scene, vec!["draw", "draw"]),
            (Pass::Half, &half, vec!["draw"]),
            (
                Pass::FirstPerson,
                &first_person,
                vec!["clear 2 rects 0", "draw", "draw"],
            ),
        ];
        for (pass, calls, order) in expected {
            let at = format!("{pass:?}");
            if pass == Pass::Scene {
                outside(&mut old, &mut nat, &into_texture, "into the texture");
                native_compare(&mut sims, &old, &nat, "into the texture");
            }
            let s = Section::open_as(&mut nat.e, pass);
            assert!(in_section(), "{at}");
            for op in calls {
                assert_eq!(native_both(&mut old, &mut nat, op, &at), D3D_OK, "{op:?}");
            }
            assert!(
                native_drain(&nat.log).is_empty(),
                "nothing sent before the end ({at})"
            );
            s.end(&mut nat.e);
            assert!(!in_section(), "{at}");
            if pass == Pass::Scene {
                outside(&mut old, &mut nat, &back_again, "back again");
            }
            assert!(
                native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
                "the models differ ({at})"
            );
            let bytes = native_drain(&nat.log);
            let seen = native_seen_in(&bytes);
            let packets: Vec<&String> = seen.iter().filter(|c| c.starts_with("Packets")).collect();
            assert_eq!(packets.len(), 1, "one chunk of packets ({at}): {seen:?}");
            let entries: Vec<&str> = packets[0]
                .trim_start_matches("Packets ")
                .split("; ")
                .filter(|e| {
                    ["target", "depth", "clear", "draw", "copy", "words"]
                        .iter()
                        .any(|k| e.starts_with(k))
                })
                .collect();
            assert_eq!(entries, order, "{at}: {seen:?}");
            native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
            native_cmds(&bytes, |cmd| sims[1].take(cmd));
            let [a, b] = &mut sims;
            let (a, b) = (std::mem::take(&mut a.seen), std::mem::take(&mut b.seen));
            assert!(!a.is_empty(), "{at}");
            assert_eq!(a, b, "what reached the card ({at})");
        }
        let (_, boundaries, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            (boundaries, fallbacks),
            ([0, 0], 0),
            "every call the sections'"
        );
        let clears = super::native::clears_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(clears, [1, 0], "the first person's depth-only clear");
        let (passes, entries) =
            super::native::passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            passes,
            [1, 0, 0, 1, 1, 0, 0, 0, 0, 0],
            "a half, the first person, a scene"
        );
        // [targets, depth surfaces, clears, copies, query issues, the new lighting's words]
        assert_eq!(entries[Pass::Scene.index()], [0; 6], "draws alone");
        assert_eq!(entries[Pass::Half.index()], [0; 6]);
        assert_eq!(entries[Pass::FirstPerson.index()], [0, 0, 1, 0, 0, 0]);
        // Draws and packet words by kind of section (REVIEW-1282 nit 3).
        let draws = |w: &BulkWorld| {
            super::native::draws_for_tests(device_ref!(w.e)).expect("a section made")
        };
        let (by_kind, words, named) = draws(&nat);
        assert_eq!(
            by_kind,
            [1, 0, 0, 2, 2, 0, 0, 0, 0, 0],
            "[halves, shadows, water, first, scenes, image space, menus, interface, movies, frame]"
        );
        for (k, w) in words.iter().enumerate() {
            assert_eq!(*w > 0, by_kind[k] > 0, "words sent by kind {k}: {words:?}");
        }
        assert_eq!(named, [0, 0], "no target or copy inside the half");
        // The first person with the sun shadows on: the clear's words before it, JIP's skipped
        // point's words alone; both among the arms' draws, in order.
        let draw =
            |w: &mut BulkWorld| assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        let s = Section::open_as(&mut nat.e, Pass::FirstPerson);
        draw(&mut nat);
        let taken = super::native::sunny_clear_taken_for_tests(&mut nat.e, nat.dev, 2);
        assert_eq!(taken, Some(D3D_OK), "the depth-only clear taken");
        draw(&mut nat);
        super::super::d3d9real::depth_clear_skipped_sunny_for_tests(&mut nat.e);
        draw(&mut nat);
        assert!(
            native_drain(&nat.log).is_empty(),
            "nothing sent before the end"
        );
        s.end(&mut nat.e);
        let seen = native_seen(&nat.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let order: Vec<&str> = seen[0]
            .trim_start_matches("Packets ")
            .split("; ")
            .filter(|e| ["draw", "words", "clear"].iter().any(|k| e.starts_with(k)))
            .collect();
        assert_eq!(
            order,
            [
                "draw",
                "words NVAO",
                "words NVSS",
                "clear 2 rects 0",
                "draw",
                "words NVAO",
                "words NVSS",
                "draw"
            ],
            "{seen:?}"
        );
        let (passes, entries) =
            super::native::passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(passes, [1, 0, 0, 2, 1, 0, 0, 0, 0, 0]);
        assert_eq!(
            entries[Pass::FirstPerson.index()],
            [0, 0, 2, 0, 0, 4],
            "two depth-only clears, four words"
        );
        assert_eq!(
            draws(&nat).0,
            [1, 0, 0, 5, 2, 0, 0, 0, 0, 0],
            "three more in the first person"
        );
    }

    /// The image space and the 3D menus are sections of their own kinds too (stage 3, PR 3.1). The
    /// image space as the scene's effects chain draws it: an effect into a rendered texture's level,
    /// the next onto the back buffer sampling that texture, the scene copied; a 3D menu as
    /// `007fba00` draws one: its texture's level and depth surface set and cleared (colour and
    /// depth), its scene, the back buffer and the scene's depth surface set back, its screen effect
    /// sampling the texture. Every call of the sections is theirs (nothing reaches the stream before
    /// a section's end, no boundary, nothing the old way), each answers as on an engine without
    /// sections, both models hold the same after each section and the render side gets the same
    /// ([`NativeSim`]); the log counts each kind of section, its entries and its draws. Draws outside
    /// any section are counted for the log apart (what still goes the old way), from memory apart.
    #[test]
    fn the_image_space_and_a_3d_menu_are_sections_of_their_own_kinds() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let mut sims = [native_sim(&mut old), native_sim(&mut nat)];
        let (back, big, map) = (nat.targets[0], nat.targets[1], nat.targets[3]);
        let (scene_depth, map_depth) = (nat.depths[0], nat.depths[1]);
        let map_texture = device_ref!(nat.e).device_objects.surfaces[&map].container;
        assert_ne!(map_texture, 0, "the rendered texture's level");
        // TEST DATA, not a capture: the rendered texture's viewport (128 square) and the screen's.
        let viewport = |w: u32, h: u32| {
            let words = [0u32, 0, w, h, 0, 1f32.to_bits()];
            let bytes = words.iter().flat_map(|x| x.to_le_bytes()).collect();
            NativeOp::Call(47, vec![NATIVE_IN], bytes)
        };
        let call = |slot: u32, words: &[u32]| NativeOp::Call(slot, words.to_vec(), vec![]);
        let one = 1f32.to_bits();
        let image_space = [
            call(37, &[0, map]),
            viewport(128, 128),
            call(81, &[4, 0, 1]),
            call(37, &[0, back]),
            viewport(640, 480),
            call(65, &[0, map_texture]),
            call(81, &[4, 0, 1]),
            call(65, &[0, 0]),
            call(34, &[back, 0, big, 0, 2]),
        ];
        let menu = [
            call(37, &[0, map]),
            call(39, &[map_depth]),
            viewport(128, 128),
            call(43, &[0, 0, 3, 0x0010_2030, one, 0]),
            call(57, &[7, 1]),
            call(81, &[4, 0, 1]),
            call(37, &[0, back]),
            call(39, &[scene_depth]),
            viewport(640, 480),
            call(65, &[0, map_texture]),
            call(81, &[4, 0, 1]),
            call(65, &[0, 0]),
        ];
        // What the worlds sent before (their bindings) into the sims' blocks, not compared.
        for (sim, w) in sims.iter_mut().zip([&old, &nat]) {
            native_cmds(&native_drain(&w.log), |cmd| sim.take(cmd));
            sim.seen.clear();
        }
        let expected: [(Pass, &[NativeOp], Vec<&str>); 2] = [
            (
                Pass::ImageSpace,
                &image_space,
                vec!["target", "draw", "target", "draw", "copy"],
            ),
            (
                Pass::Menu,
                &menu,
                vec![
                    "target",
                    "depth",
                    "clear 3 rects 0",
                    "draw",
                    "target",
                    "depth",
                    "draw",
                ],
            ),
        ];
        for (pass, calls, order) in expected {
            let at = format!("{pass:?}");
            let s = Section::open_as(&mut nat.e, pass);
            assert!(in_section(), "{at}");
            for op in calls {
                assert_eq!(native_both(&mut old, &mut nat, op, &at), D3D_OK, "{op:?}");
            }
            assert!(
                native_drain(&nat.log).is_empty(),
                "nothing sent before the end ({at})"
            );
            s.end(&mut nat.e);
            assert!(!in_section(), "{at}");
            assert!(
                native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
                "the models differ ({at})"
            );
            let bytes = native_drain(&nat.log);
            let seen = native_seen_in(&bytes);
            let packets: Vec<&String> = seen.iter().filter(|c| c.starts_with("Packets")).collect();
            assert_eq!(packets.len(), 1, "one chunk of packets ({at}): {seen:?}");
            // Each entry by its kind (a clear in full: its flags and rectangles).
            let entries: Vec<&str> = packets[0]
                .trim_start_matches("Packets ")
                .split("; ")
                .filter_map(|e| match e.split(' ').next() {
                    Some("clear") => Some(e),
                    Some(k @ ("target" | "depth" | "draw" | "copy" | "words")) => Some(k),
                    _ => None,
                })
                .collect();
            assert_eq!(entries, order, "{at}: {seen:?}");
            native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
            native_cmds(&bytes, |cmd| sims[1].take(cmd));
            let [a, b] = &mut sims;
            let (a, b) = (std::mem::take(&mut a.seen), std::mem::take(&mut b.seen));
            assert!(!a.is_empty(), "{at}");
            assert_eq!(a, b, "what reached the card ({at})");
        }
        let (_, boundaries, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            (boundaries, fallbacks),
            ([0, 0], 0),
            "every call the sections'"
        );
        let clears = super::native::clears_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(clears, [0, 1], "the menu's colour and depth clear");
        let (passes, entries) =
            super::native::passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            passes,
            [0, 0, 0, 0, 0, 1, 1, 0, 0, 0],
            "the image space, a 3D menu"
        );
        // [targets, depth surfaces, clears, copies, query issues, the new lighting's words]
        assert_eq!(entries[Pass::ImageSpace.index()], [2, 0, 0, 1, 0, 0]);
        assert_eq!(entries[Pass::Menu.index()], [2, 2, 1, 0, 0, 0]);
        let (draws, words, named) =
            super::native::draws_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(draws, [0, 0, 0, 0, 0, 2, 2, 0, 0, 0], "two draws in each");
        for (k, w) in words.iter().enumerate() {
            assert_eq!(*w > 0, draws[k] > 0, "words sent by kind {k}: {words:?}");
        }
        assert_eq!(named, [0, 0], "no target or copy inside a half");
        // Outside any section: a draw and a draw from memory (last: it leaves stream 0 empty),
        // counted apart; a section's draw between them not counted.
        let before = super::native::outside_for_tests();
        assert_eq!(nat.e.vcall(nat.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        let s = Section::open_as(&mut nat.e, Pass::ImageSpace);
        assert_eq!(nat.e.vcall(nat.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        s.end(&mut nat.e);
        let vertices = nat.e.mem.alloc(0x60);
        nat.e.vcall(nat.dev, 4 * 83, &[4, 1, vertices, 0x20]);
        let after = super::native::outside_for_tests();
        assert_eq!(
            [
                after[0] - before[0],
                after[1] - before[1],
                after[2] - before[2]
            ],
            [1, 1, 0],
            "[indexed and plain, from memory, clears]: the section's draw not counted"
        );
    }

    /// PR 3.2: the interface, a movie's frame and the frame's own calls are sections of their own
    /// kinds. The frame's own calls as the world frame makes them: the margins' scissor set and on,
    /// then (the sun's occlusion query) a draw; the interface as `00713fb0` draws it: the viewport,
    /// the menu strips' two clears (colour, a rectangle each), a menu's draw, the reset (the
    /// viewport, alpha blending off, no shaders, then `00b6b730`'s end of the frame and its present:
    /// `EndScene` and `Present`, REVIEW-1297 nit 1) and a state set after it; a movie's frame (in the
    /// next frame's scene) as `Movie::Update` draws it: the
    /// clear, the letterbox viewport, the fixed-function layout, the frame's texture and its draw
    /// from memory; the frame's own calls again: the scissor off, the viewport, the side bars' two
    /// clears. Every other call is the sections' (one chunk at each end, nothing the old way); the
    /// interface's `EndScene` and `Present` go the old way (the `EndScene` a boundary that hands the
    /// packets before it over in one chunk, ahead of the `Present`), and the state set after them
    /// goes in a second chunk. Each call
    /// answers as without sections, both models hold the same and the render side gets the same;
    /// the log counts the three kinds, their entries and draws, and nothing outside.
    #[test]
    fn the_interface_a_movie_frame_and_the_frame_s_own_calls_are_sections_of_their_own_kinds() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let mut sims = [native_sim(&mut old), native_sim(&mut nat)];
        let map = nat.targets[3];
        let map_texture = device_ref!(nat.e).device_objects.surfaces[&map].container;
        // TEST DATA, not a capture: the screen (640x480), the movie's letterbox (640x360 at 60).
        let words_in = |slot: u32, before: &[u32], words: &[u32], after: &[u32]| {
            let bytes = words.iter().flat_map(|x| x.to_le_bytes()).collect();
            let mut all = before.to_vec();
            all.push(NATIVE_IN);
            all.extend_from_slice(after);
            NativeOp::Call(slot, all, bytes)
        };
        let viewport = |y: u32, h: u32| words_in(47, &[], &[0, y, 640, h, 0, 1f32.to_bits()], &[]);
        let one = 1f32.to_bits();
        let black = 0xff00_0000;
        let clear_rect = |r: [u32; 4]| words_in(43, &[1], &r, &[1, black, one, 0]);
        let call = |slot: u32, words: &[u32]| NativeOp::Call(slot, words.to_vec(), vec![]);
        // XYZRHW | TEX1: four vertices of 24 bytes, a strip of two triangles.
        let vertices = (0..24u32).flat_map(|x| x.to_le_bytes()).collect();
        let frame_start = [
            words_in(75, &[], &[80, 0, 560, 480], &[]),
            call(57, &[174, 1]),
            call(81, &[4, 0, 1]),
        ];
        let interface = [
            viewport(0, 480),
            clear_rect([0, 0, 640, 40]),
            clear_rect([0, 440, 640, 480]),
            call(81, &[4, 0, 1]),
            viewport(0, 480),
            call(57, &[0x1b, 0]),
            call(107, &[0]),
            call(92, &[0]),
            // 00b6b730 (the CALL at 007147c4): the renderer's +0x180 and +0x184.
            call(42, &[]),
            call(17, &[0, 0, 0, 0]),
            call(57, &[7, 1]),
        ];
        let movie = [
            call(43, &[0, 0, 1, black, one, 0]),
            viewport(60, 360),
            call(89, &[0x104]),
            call(65, &[0, map_texture]),
            NativeOp::Call(83, vec![5, 2, NATIVE_IN, 24], vertices),
            call(65, &[0, 0]),
        ];
        let frame_end = [
            call(57, &[174, 0]),
            viewport(0, 480),
            clear_rect([0, 0, 80, 480]),
            clear_rect([560, 0, 640, 480]),
        ];
        for (sim, w) in sims.iter_mut().zip([&old, &nat]) {
            native_cmds(&native_drain(&w.log), |cmd| sim.take(cmd));
            sim.seen.clear();
        }
        let before = super::native::outside_for_tests();
        let expected: [(Pass, &[NativeOp], Vec<&str>); 4] = [
            (Pass::Frame, &frame_start, vec!["draw"]),
            (
                Pass::Interface,
                &interface,
                vec!["clear 1 rects 1", "clear 1 rects 1", "draw"],
            ),
            (Pass::Movie, &movie, vec!["clear 1 rects 0", "draw"]),
            (
                Pass::Frame,
                &frame_end,
                vec!["clear 1 rects 1", "clear 1 rects 1"],
            ),
        ];
        for (k, (pass, calls, order)) in expected.into_iter().enumerate() {
            let at = format!("{k}: {pass:?}");
            let s = Section::open_as(&mut nat.e, pass);
            assert!(in_section(), "{at}");
            // The interface's reset ends the frame and presents it inside its section.
            let presents = pass == Pass::Interface;
            for op in calls {
                assert_eq!(native_both(&mut old, &mut nat, op, &at), D3D_OK, "{op:?}");
            }
            let mut bytes = native_drain(&nat.log);
            if presents {
                // The packets so far went ahead of the frame's end and its present (REVIEW-1297
                // nit 1: the HUD in this frame, not the next).
                let seen = native_seen_in(&bytes);
                assert!(
                    seen.len() == 3 && seen[0].starts_with("Packets"),
                    "{at}: {seen:?}"
                );
                assert_eq!(seen[1..], ["EndScene", "Present"], "{at}");
            } else {
                assert!(bytes.is_empty(), "nothing sent before the end ({at})");
            }
            s.end(&mut nat.e);
            assert!(!in_section(), "{at}");
            assert!(
                native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
                "the models differ ({at})"
            );
            bytes.extend(native_drain(&nat.log));
            let seen = native_seen_in(&bytes);
            let packets: Vec<&String> = seen.iter().filter(|c| c.starts_with("Packets")).collect();
            assert_eq!(
                packets.len(),
                1 + usize::from(presents),
                "one chunk of packets, two around a present ({at}): {seen:?}"
            );
            if presents {
                let present = seen.iter().position(|c| c == "Present");
                let last = seen.iter().rposition(|c| c.starts_with("Packets"));
                assert!(
                    last > present,
                    "the second chunk after the present: {seen:?}"
                );
                assert!(
                    packets[1].split("; ").any(|e| e.ends_with("rs 7=1")),
                    "the state set after the present in the second chunk: {seen:?}"
                );
            }
            let entries: Vec<&str> = packets[0]
                .trim_start_matches("Packets ")
                .split("; ")
                .filter_map(|e| match e.split(' ').next() {
                    Some("clear") => Some(e),
                    Some(k @ ("target" | "depth" | "draw" | "copy" | "words")) => Some(k),
                    _ => None,
                })
                .collect();
            assert_eq!(entries, order, "{at}: {seen:?}");
            native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
            native_cmds(&bytes, |cmd| sims[1].take(cmd));
            let [a, b] = &mut sims;
            let (a, b) = (std::mem::take(&mut a.seen), std::mem::take(&mut b.seen));
            assert!(!a.is_empty(), "{at}");
            assert_eq!(a, b, "what reached the card ({at})");
            if presents {
                // The next frame's scene, outside any section, for the movie's frame.
                assert_eq!(native_both(&mut old, &mut nat, &call(41, &[]), &at), D3D_OK);
                native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
                native_cmds(&native_drain(&nat.log), |cmd| sims[1].take(cmd));
            }
        }
        let (_, boundaries, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            (boundaries, fallbacks),
            ([1, 0], 0),
            "every call the sections' but the interface's EndScene (a boundary of this thread: it \
             hands the packets over; the Present after it has none to hand over)"
        );
        let (passes, entries) =
            super::native::passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            passes,
            [0, 0, 0, 0, 0, 0, 0, 1, 1, 2],
            "the interface, a movie's frame, the frame's own calls twice"
        );
        // [targets, depth surfaces, clears, copies, query issues, the new lighting's words]
        assert_eq!(entries[Pass::Interface.index()], [0, 0, 2, 0, 0, 0]);
        assert_eq!(entries[Pass::Movie.index()], [0, 0, 1, 0, 0, 0]);
        assert_eq!(entries[Pass::Frame.index()], [0, 0, 2, 0, 0, 0]);
        let (draws, words, _) =
            super::native::draws_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            draws,
            [0, 0, 0, 0, 0, 0, 0, 1, 1, 1],
            "one draw in each kind"
        );
        for (k, w) in words.iter().enumerate() {
            assert_eq!(*w > 0, draws[k] > 0, "words sent by kind {k}: {words:?}");
        }
        let after = super::native::outside_for_tests();
        assert_eq!(
            [
                after[0] - before[0],
                after[1] - before[1],
                after[2] - before[2]
            ],
            [0, 0, 0],
            "nothing outside the sections"
        );
    }

    /// PR 3.2: a draw or a clear outside any section (once a section has opened in the process) is
    /// counted by kind and its caller named once: the kind and the eight innermost guest functions
    /// called by address (the device's own function, then the game's callers); the same caller
    /// again is counted, not named again; another caller (here one that differs from the first
    /// only past the renderer's funnel and the interface) is named.
    #[test]
    fn draws_and_clears_outside_any_section_are_counted_and_their_callers_named_once() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        // A section opened once in the process (the counts start then).
        Section::open_as(&mut w.e, Pass::Frame).end(&mut w.e);
        let named_before = super::native::outside_named_for_tests().len();
        let before = super::native::outside_for_tests();
        // TEST DATA, not a capture: the loading screen's thread's interface (its clear and its
        // menu's draw) and the frame's interface.
        let stack = |w: &mut BulkWorld, frames: &[u32]| {
            w.e.call_stack.clear();
            w.e.call_stack.extend_from_slice(frames);
        };
        let loading = [0x00aa_64d0, 0x0078_d490, 0x0071_3fb0, 0x00b6_b890];
        let frame = [0x0086_e650, 0x0070_28b0, 0x0071_3fb0, 0x00b6_b890];
        let clear = |w: &mut BulkWorld| {
            assert_eq!(w.e.vcall(w.dev, 4 * 43, &[0, 0, 1, 0, 0, 0]).u32(), D3D_OK);
        };
        stack(&mut w, &loading);
        clear(&mut w);
        clear(&mut w);
        assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        stack(&mut w, &frame);
        clear(&mut w);
        let vertices = w.e.mem.alloc(0x60);
        w.e.vcall(w.dev, 4 * 83, &[4, 1, vertices, 0x20]);
        w.e.call_stack.clear();
        let after = super::native::outside_for_tests();
        assert_eq!(
            [
                after[0] - before[0],
                after[1] - before[1],
                after[2] - before[2]
            ],
            [1, 1, 3],
            "[indexed and plain, from memory, clears]"
        );
        let named = super::native::outside_named_for_tests();
        // Innermost the device's own function (the frame the call pushes), then the game's.
        assert!(
            named[named_before..]
                .iter()
                .all(|(_, f)| f[0] != 0 && f[5..] == [0; 3]),
            "{named:x?}"
        );
        let callers: Vec<(u8, &[u32])> = named[named_before..]
            .iter()
            .map(|(kind, f)| (*kind, &f[1..5]))
            .collect();
        let (loading, frame): (Vec<u32>, Vec<u32>) = (
            loading.iter().rev().copied().collect(),
            frame.iter().rev().copied().collect(),
        );
        assert_eq!(
            callers,
            [
                (2, &loading[..]),
                (0, &loading[..]),
                (2, &frame[..]),
                (1, &frame[..]),
            ],
            "each kind and caller once"
        );
    }

    /// REVIEW-1336 low 3: the sections' report every 4096 sections is a line only where it is asked
    /// for (`NV_NATIVE_DRAW_CHECK` or `NV_NATIVE_DRAW_STATS`), not in every player's log; the counts
    /// it covers begin again either way.
    #[test]
    fn the_sections_report_is_a_line_only_when_asked_for() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        let passes = |w: &BulkWorld| {
            super::native::passes_for_tests(device_ref!(w.e)).map_or([0; Pass::KINDS], |p| p.0)
        };
        for print in [false, true] {
            let section = Section::open_as(&mut w.e, Pass::Interface);
            section.end(&mut w.e);
            assert_eq!(passes(&w)[Pass::Interface.index()], 1, "print {print}");
            let line = super::native::report_for_tests(device!(w.e), print).expect("a section");
            assert_eq!(passes(&w), [0; Pass::KINDS], "begun again (print {print})");
            match line {
                None => assert!(!print, "a line asked for"),
                Some(line) => {
                    assert!(print, "no line unless asked for: {line}");
                    assert!(line.starts_with("NV_NATIVE_DRAW: "), "{line}");
                    assert!(line.contains(" 1 interface,"), "{line}");
                }
            }
        }
    }

    /// REVIEW-1339 low 1: the gates players depend on, through the section's open at the report's
    /// boundary (every 4096 sections): with the lines not asked for (no `NV_NATIVE_DRAW_STATS`, no
    /// check) the open writes neither the sections' nor the native resources' line, with them asked
    /// for it writes both; the report's counts begin again either way. And the words that ask.
    #[test]
    fn the_open_writes_the_report_lines_only_when_asked_for() {
        use engine_core::native_draw::{self as nd, NewBuffer, Pass};
        let mut w = native_world_with_targets();
        let passes = |w: &BulkWorld| {
            super::native::passes_for_tests(device_ref!(w.e)).map_or([0; Pass::KINDS], |p| p.0)
        };
        // A resource made natively, so the resources' line has something to say.
        nd::resources_for_tests(Some(true));
        let out = w.scratch + 0x80;
        let buffer = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        assert_eq!(
            nd::create_buffer(&mut w.e, w.dev, buffer, out),
            Some(D3D_OK)
        );
        let first = Section::open_as(&mut w.e, Pass::Interface);
        first.end(&mut w.e);
        for print in [false, true] {
            super::native::reports_for_tests(Some(print));
            // Two sections before the boundary: none of them reports.
            super::native::sections_for_tests(device!(w.e), 3).expect("a section");
            super::native::written_for_tests();
            for _ in 0..2 {
                let section = Section::open_as(&mut w.e, Pass::Interface);
                section.end(&mut w.e);
            }
            assert!(passes(&w)[Pass::Interface.index()] >= 2, "print {print}");
            assert_eq!(super::native::written_for_tests(), Vec::<String>::new());
            let section = Section::open_as(&mut w.e, Pass::Interface);
            section.end(&mut w.e);
            let written = super::native::written_for_tests();
            let count = |start: &str| written.iter().filter(|l| l.starts_with(start)).count();
            assert_eq!(
                [
                    count("NV_NATIVE_DRAW: 4096 sections (of the last 4096:"),
                    count("NV_NATIVE_DRAW: resources made natively")
                ],
                if print { [1, 1] } else { [0, 0] },
                "print {print}: {written:?}"
            );
            assert_eq!(
                passes(&w),
                [0; Pass::KINDS],
                "begun again at the boundary (print {print})"
            );
        }
        super::native::reports_for_tests(None);
        nd::resources_for_tests(None);
        // The words: the check, or NV_NATIVE_DRAW_STATS's on words in any case.
        let wanted = super::native::reports_wanted_for_tests;
        assert!(wanted(true, None));
        for word in [None, Some(""), Some("0"), Some("off"), Some("no")] {
            assert!(!wanted(false, word), "{word:?}");
        }
        for word in ["1", "on", "ON", "True", " yes "] {
            assert!(wanted(false, Some(word)), "{word}");
        }
    }

    /// REVIEW-1297 low 1: a section another thread left open by unwinding out of it (the guard's drop
    /// without its end: a panic, a C++ throw, the thread's exit) is ended by this thread's next open,
    /// which then opens: its packets handed over (the model as without sections), not every later
    /// section refused.
    #[test]
    fn a_section_another_thread_unwound_out_of_is_ended_by_the_next_open() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let open = |w: &BulkWorld| device_ref!(w.e).device_objects.native_open;
        let passes = |w: &BulkWorld| {
            super::native::passes_for_tests(device_ref!(w.e)).map_or([0; Pass::KINDS], |p| p.0)
        };
        // TEST DATA, not a capture: a draw in each section.
        let draw = NativeOp::Call(81, vec![4, 0, 1], vec![]);
        nat.e.kernel.threads.current = 3;
        let loading = Section::open_as(&mut nat.e, Pass::Interface);
        assert!(open(&nat));
        assert_eq!(native_both(&mut old, &mut nat, &draw, "loading"), D3D_OK);
        // The loading thread unwinds out of its section: the guard's drop, no end.
        drop(loading);
        assert!(open(&nat), "still open: only the platform ends it");
        nat.e.kernel.threads.current = 0;
        let half = Section::open_as(&mut nat.e, Pass::Half);
        assert_eq!(passes(&nat)[Pass::Half.index()], 1, "main's opens");
        assert_eq!(native_both(&mut old, &mut nat, &draw, "main"), D3D_OK);
        half.end(&mut nat.e);
        assert!(!open(&nat));
        assert!(
            native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
            "the models differ"
        );
        // The record is gone with the section: a live section of the loading thread refuses again.
        nat.e.kernel.threads.current = 3;
        let loading = Section::open_as(&mut nat.e, Pass::Interface);
        nat.e.kernel.threads.current = 0;
        let s = Section::open_as(&mut nat.e, Pass::Half);
        assert_eq!(
            passes(&nat)[Pass::Half.index()],
            1,
            "refused while it lives: no second half"
        );
        s.end(&mut nat.e);
        nat.e.kernel.threads.current = 3;
        loading.end(&mut nat.e);
        nat.e.kernel.threads.current = 0;
    }

    /// REVIEW-1303 nit 1: a record of an unwind names the section it left, not only its thread. The
    /// loading thread's outer guard opens a section, a nested one on the same thread ends it and
    /// opens its own, which ends normally; then the outer guard unwinds (its record names a section
    /// already ended). That thread's next section lives: main's open is refused while it does (a
    /// record by thread alone would hand it over), and opens once it has ended.
    #[test]
    fn an_unwind_s_record_hands_over_only_the_section_it_left() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        let open = |w: &BulkWorld| device_ref!(w.e).device_objects.native_open;
        let passes = |w: &BulkWorld| {
            super::native::passes_for_tests(device_ref!(w.e)).map_or([0; Pass::KINDS], |p| p.0)
        };
        w.e.kernel.threads.current = 3;
        let outer = Section::open_as(&mut w.e, Pass::Interface);
        let nested = Section::open_as(&mut w.e, Pass::Interface);
        assert_eq!(
            passes(&w)[Pass::Interface.index()],
            2,
            "the nested one opens"
        );
        nested.end(&mut w.e);
        assert!(
            !open(&w),
            "the nested one's end ends the platform's section"
        );
        // The outer guard unwinds: its record names the section the nested open ended.
        drop(outer);
        let live = Section::open_as(&mut w.e, Pass::Interface);
        assert!(open(&w));
        w.e.kernel.threads.current = 0;
        let half = Section::open_as(&mut w.e, Pass::Half);
        assert!(open(&w), "the loading thread's live section still open");
        assert_eq!(
            passes(&w)[Pass::Half.index()],
            0,
            "a record of an earlier section hands over no live one"
        );
        half.end(&mut w.e);
        w.e.kernel.threads.current = 3;
        live.end(&mut w.e);
        assert!(!open(&w));
        w.e.kernel.threads.current = 0;
        let half = Section::open_as(&mut w.e, Pass::Half);
        assert_eq!(passes(&w)[Pass::Half.index()], 1, "main's opens after");
        half.end(&mut w.e);
        assert!(!open(&w));
    }

    /// PR 3.2: one section a device at a time. A section of the interface opened by another thread
    /// (the loading screen's draws while main loads) refuses this thread's (no section opens, the
    /// counts unchanged, the other's still open); after it ends, this thread's opens. A section a
    /// panic left open on this same thread is ended by its next open.
    #[test]
    fn a_section_open_on_another_thread_refuses_this_thread_s() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        let open = |w: &BulkWorld| device_ref!(w.e).device_objects.native_open;
        let passes = |w: &BulkWorld| {
            super::native::passes_for_tests(device_ref!(w.e)).map_or([0; Pass::KINDS], |p| p.0)
        };
        // The loading screen's thread (its index 3 here) opens the interface's section.
        w.e.kernel.threads.current = 3;
        let loading = Section::open_as(&mut w.e, Pass::Interface);
        assert!(open(&w));
        assert_eq!(passes(&w)[Pass::Interface.index()], 1);
        // Main (index 0): its half and its scene are refused while that one is open.
        w.e.kernel.threads.current = 0;
        for pass in [Pass::Half, Pass::Scene] {
            let s = Section::open_as(&mut w.e, pass);
            assert!(open(&w), "{pass:?}: the other thread's still open");
            assert_eq!(passes(&w)[pass.index()], 0, "{pass:?}: none opened");
            s.end(&mut w.e);
            assert!(open(&w), "{pass:?}: a refused section ends nothing");
        }
        w.e.kernel.threads.current = 3;
        loading.end(&mut w.e);
        assert!(!open(&w));
        w.e.kernel.threads.current = 0;
        let half = Section::open_as(&mut w.e, Pass::Half);
        assert!(open(&w));
        assert_eq!(passes(&w)[Pass::Half.index()], 1, "main's opens after");
        // Left open (as by a panic: the guard's drop clears only the thread's flag), then this
        // thread opens again: the one left open ends first.
        std::mem::forget(half);
        let again = Section::open_as(&mut w.e, Pass::Scene);
        assert!(open(&w));
        assert_eq!(passes(&w)[Pass::Scene.index()], 1);
        again.end(&mut w.e);
        assert!(!open(&w));
    }

    /// The host's reads of the Present count between main's frames (the hitch log's every frame, the
    /// frame log's) while the loading screen's thread has its interface section open with a draw not
    /// yet sent: no boundary of that section. A boundary there sent and emptied the packets that
    /// thread was writing into, from the host's thread (a run that opened the credits stopped on an
    /// empty recorder); its packets stay its own, sent once at its end.
    #[test]
    fn the_hosts_present_count_reads_leave_another_thread_s_section_alone() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        native_drain(&w.log);
        w.e.kernel.threads.current = 3;
        let loading = Section::open_as(&mut w.e, Pass::Interface);
        assert!(device_ref!(w.e).device_objects.native_open);
        assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        // The host's thread between main's frames.
        w.e.kernel.threads.current = 0;
        let _ = super::super::d3d9real::present_count(&mut w.e);
        let _ = super::super::d3d9real::presents(&mut w.e);
        assert!(
            native_seen(&w.log).is_empty(),
            "the loading screen's packets sent by the host's reads"
        );
        assert!(device_ref!(w.e).device_objects.native_open);
        w.e.kernel.threads.current = 3;
        loading.end(&mut w.e);
        let seen = native_seen(&w.log);
        assert!(
            seen.len() == 1 && seen[0].starts_with("Packets ") && seen[0].ends_with("draw"),
            "one chunk at the section's end: {seen:?}"
        );
        w.e.kernel.threads.current = 0;
    }

    /// The host's Present-count reads take the device lock: while another thread holds it (the
    /// loading screen's thread inside its section's half), they wait for it, so they never run beside
    /// that thread's writes into its section.
    #[test]
    fn the_hosts_present_count_reads_wait_for_the_device_lock() {
        use engine_core::real_threads as rt;
        let (mut e, _dev) = texture_device(Store::Host);
        rt::start(&mut e).expect("real threads on");
        let reads: [(&str, fn(&mut Engine)); 2] = [
            ("present_count", |e| {
                let _ = super::super::d3d9real::present_count(e);
            }),
            ("presents", |e| {
                let _ = super::super::d3d9real::presents(e);
            }),
        ];
        for (name, read) in reads {
            let (held, holder) = rt::device_holder_for_tests(&e).expect("real threads");
            held.recv_timeout(std::time::Duration::from_secs(5))
                .expect("the other thread holds the device lock");
            read(&mut e);
            assert!(
                holder.join().expect("the holding thread"),
                "{name}: read without waiting for the device lock"
            );
            assert!(!rt::device_lock_held(&e), "{name}: given back after");
        }
    }

    /// REVIEW-1286 low 1: the decals' occlusion query begins and ends in the main loop's decal
    /// update, outside every pass, around their scene (`00b6c0d0`), which is an extra scene's
    /// section of its own: the query's `Issue`s stay commands on both sides of the section's one
    /// chunk of packets (the render side counts that chunk's draws: `d3d9-wgpu`'s
    /// `an_occlusion_query_issued_outside_a_section_counts_its_packets_draws`), the answers and the
    /// models as without sections. The log names the scene's caller once.
    #[test]
    fn an_occlusion_query_around_a_scene_section_is_commands_around_its_packets() {
        use engine_core::native_draw::Pass;
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let query = nat.queries[0];
        native_drain(&old.log);
        native_drain(&nat.log);
        // TEST DATA, not a capture: the decal's scene, two draws.
        let draw = NativeOp::Call(81, vec![4, 0, 1], vec![]);
        assert_eq!(
            native_both(&mut old, &mut nat, &NativeOp::Issue(query, 2), "begin"),
            D3D_OK
        );
        // The scene's caller as the decal update calls it (`004a04c0` -> `00b6c0d0`).
        nat.e
            .call_stack
            .extend([0x004a_0030, 0x004a_04c0, 0x00b6_c0d0]);
        let s = Section::open_as(&mut nat.e, Pass::Scene);
        for _ in 0..2 {
            assert_eq!(native_both(&mut old, &mut nat, &draw, "scene"), D3D_OK);
        }
        s.end(&mut nat.e);
        nat.e.call_stack.clear();
        assert_eq!(
            native_both(&mut old, &mut nat, &NativeOp::Issue(query, 1), "end"),
            D3D_OK
        );
        let seen: Vec<String> = native_seen(&nat.log)
            .into_iter()
            .filter(|c| c.starts_with("Query") || c.starts_with("Packets"))
            .map(|c| {
                if c.starts_with("Packets") {
                    let draws = c.matches("draw").count();
                    format!("Packets with {draws} draws")
                } else {
                    c
                }
            })
            .collect();
        assert_eq!(
            seen,
            ["QueryIssue", "Packets with 2 draws", "QueryIssue"],
            "commands around the section's one chunk"
        );
        assert!(
            native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev),
            "the models differ"
        );
        let named =
            super::native::named_passes_for_tests(device_ref!(nat.e)).expect("a section made");
        assert_eq!(
            named,
            [(Pass::Scene, [0x00b6_c0d0, 0x004a_04c0, 0x004a_0030, 0])]
        );
    }

    /// The tokens of a shader function (`version`, one word, the end token) at `at`, and a
    /// declaration of a position element and the end at `at + 0x40` (TEST DATA, not a capture).
    fn native_resource_data(e: &mut Engine, at: u32, version: u32) {
        for (i, token) in [version, 0x4321, 0x0000_ffff].into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, token);
        }
        for (i, byte) in [0u8, 0, 0, 0, 2, 0, 0, 0, 0xff, 0, 0, 0, 17, 0, 0, 0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u8(at + 0x40 + i as u32, byte);
        }
    }

    /// Stage 4, PR 4.1: with the native resources on, a vertex shader, a pixel shader and a
    /// declaration made through `engine_core::native_draw` (no device slot) are the model's objects
    /// with the trapping table: the same handles and the same commands to the stream, byte for
    /// byte, as the device's slots make; bound and drawn in a section as before (the same packets
    /// and model); counted and given back through the layer to the same answers and the same end
    /// (a release while bound keeps the object until the device lets go). A null function or out
    /// answers as the device's slot does. Off, nothing is made through the layer.
    #[test]
    fn shaders_and_declarations_made_natively_are_the_device_s_own() {
        use engine_core::native_draw as nd;
        let mut old = native_world();
        let mut nat = native_world();
        native_drain(&old.log);
        native_drain(&nat.log);
        let mut made = [[0u32; 3]; 2];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let native = side == 1;
            nd::resources_for_tests(Some(native));
            let (at, out) = (w.scratch, w.scratch + 0x80);
            for (i, (pixel, version, slot)) in
                [(false, 0xfffe_0300u32, 91u32), (true, 0xffff_0300, 106)]
                    .into_iter()
                    .enumerate()
            {
                native_resource_data(&mut w.e, at, version);
                let hr = match nd::create_shader(&mut w.e, w.dev, pixel, at, out) {
                    Some(hr) => hr,
                    None => {
                        assert!(!native, "made natively when on");
                        w.e.vcall(w.dev, 4 * slot, &[at, out]).u32()
                    }
                };
                assert_eq!(hr, D3D_OK);
                made[side][i] = w.e.mem.u32(out);
            }
            let hr = match nd::create_declaration(&mut w.e, w.dev, at + 0x40, out) {
                Some(hr) => hr,
                None => w.e.vcall(w.dev, 4 * 86, &[at + 0x40, out]).u32(),
            };
            assert_eq!(hr, D3D_OK);
            made[side][2] = w.e.mem.u32(out);
            if native {
                for f in [0, at] {
                    let refused =
                        nd::create_shader(&mut w.e, w.dev, false, f, out * u32::from(f == 0));
                    assert_eq!(refused, Some(D3DERR_INVALIDCALL), "as the device's slot");
                }
                assert_eq!(
                    nd::create_declaration(&mut w.e, w.dev, 0, out),
                    Some(D3DERR_INVALIDCALL)
                );
            }
            nd::resources_for_tests(None);
        }
        assert_eq!(made[0], made[1], "the same handles");
        for object in made[1] {
            assert!(nd::is_native(&nat.e, object), "{object:#x}");
            assert!(
                !nd::is_native(&old.e, object),
                "{object:#x}: the old world's"
            );
            assert_eq!(
                nat.e.mem.u32(nat.e.mem.u32(object)),
                super::super::d3d9resource::NATIVE_CODE,
                "the trapping table"
            );
            assert_eq!(
                nat.e.mem.u32(object),
                super::super::d3d9resource::NATIVE_TABLE,
                "its page, outside the heap"
            );
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(
            native_seen_in(&nat_cmds),
            ["CreateShader", "CreateShader", "CreateDeclaration"]
        );
        assert_eq!(old_cmds, nat_cmds, "the same commands, byte for byte");
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut nat.e),
            ([1, 1, 1, 0, 0, 0, 0], 0, 0, 0, [0; 7])
        );
        // Bound and drawn in a world-draw half: the same packets and the same model.
        let [vs, ps, decl] = made[1];
        for w in [&mut old, &mut nat] {
            let s = Section::open_as(&mut w.e, engine_core::native_draw::Pass::Half);
            for (slot, args) in [
                (92, vec![vs]),
                (107, vec![ps]),
                (87, vec![decl]),
                (81, vec![4, 0, 1]),
            ] {
                assert_eq!(
                    w.e.vcall(w.dev, 4 * slot, &args).u32(),
                    D3D_OK,
                    "slot {slot}"
                );
            }
            // Another kind refused, as by the model.
            assert_eq!(w.e.vcall(w.dev, 4 * 107, &[vs]).u32(), D3DERR_INVALIDCALL);
            s.end(&mut w.e);
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert!(
            native_seen_in(&nat_cmds)
                .iter()
                .any(|c| c.contains(&format!("shader 0={vs:#x}")) && c.contains("draw")),
            "{:?}",
            native_seen_in(&nat_cmds)
        );
        assert_eq!(old_cmds, nat_cmds, "the same packets");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Counted and given back: the program's count, a release while bound (the object lives on
        // until the device lets go), then the device's.
        for w in [&mut old, &mut nat] {
            assert_eq!(nd::add_ref(&mut w.e, vs).u32(), 2);
            assert_eq!(nd::release(&mut w.e, vs).u32(), 1);
            assert_eq!(nd::release(&mut w.e, vs).u32(), 0, "none: still bound");
            assert!(super::super::d3d9resource::alive(&mut w.e, vs));
            assert_eq!(w.e.vcall(w.dev, 4 * 92, &[0]).u32(), D3D_OK);
            assert!(
                !super::super::d3d9resource::alive(&mut w.e, vs),
                "gone at the unbinding"
            );
            assert_eq!(nd::release(&mut w.e, decl).u32(), 0, "bound: lives on");
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert!(native_seen_in(&nat_cmds).contains(&format!("Destroy {vs:#x}")));
        assert_eq!(old_cmds, nat_cmds, "the same end");
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut nat.e),
            ([1, 1, 1, 0, 0, 0, 0], 1, 3, 1, [0; 7])
        );
    }

    /// Stage 4, PR 4.1: a native creation, `AddRef` and `Release` count the stepped threads' time
    /// slice as the device's slot and the object's own slots did, so a stepped run hands over
    /// between threads where it does without the native resources (the picture proofs repeat).
    #[test]
    fn native_resources_count_the_time_slice_as_the_old_calls() {
        use engine_core::native_draw as nd;
        fn hook(_: &mut Engine, _: u32) {}
        let mut spent = [[0u64; 6]; 2];
        for (side, native) in [false, true].into_iter().enumerate() {
            let mut w = native_world();
            let (at, out) = (w.scratch, w.scratch + 0x80);
            nd::resources_for_tests(Some(native));
            w.e.slice_hook = Some(hook);
            w.e.slice_left = 1000;
            let mut made = Vec::new();
            for (k, (slot, version)) in [(91u32, 0xfffe_0300u32), (106, 0xffff_0300), (86, 0)]
                .into_iter()
                .enumerate()
            {
                native_resource_data(&mut w.e, at, version);
                let made_here = match k {
                    0 | 1 => nd::create_shader(&mut w.e, w.dev, k == 1, at, out),
                    _ => nd::create_declaration(&mut w.e, w.dev, at + 0x40, out),
                };
                if made_here.is_none() {
                    let args = if k == 2 { [at + 0x40, out] } else { [at, out] };
                    w.e.vcall(w.dev, 4 * slot, &args);
                }
                made.push(w.e.mem.u32(out));
                spent[side][k] = 1000 - w.e.slice_left;
            }
            nd::add_ref(&mut w.e, made[0]);
            spent[side][3] = 1000 - w.e.slice_left;
            nd::release(&mut w.e, made[1]);
            spent[side][4] = 1000 - w.e.slice_left;
            nd::release(&mut w.e, made[2]);
            spent[side][5] = 1000 - w.e.slice_left;
            assert_eq!(made.iter().all(|o| nd::is_native(&w.e, *o)), native);
            w.e.slice_hook = None;
            nd::resources_for_tests(None);
        }
        assert!(spent[0][0] > 0, "{spent:?}");
        assert_eq!(spent[0], spent[1], "the slice spent after each step");
    }

    /// Stage 4, PR 4.1: a native shader's or declaration's old Direct3D 9 interface traps: any of
    /// its slots called through its table stops the run, naming the object, the slot and the guest
    /// callers; a creation through the device's slot while the run makes them natively is counted
    /// for the log (what still makes them the old way).
    #[test]
    fn a_native_object_s_old_interface_traps_and_the_old_way_is_counted() {
        use engine_core::native_draw as nd;
        let mut w = native_world();
        let (at, out) = (w.scratch, w.scratch + 0x80);
        native_resource_data(&mut w.e, at, 0xffff_0300);
        nd::resources_for_tests(Some(true));
        assert_eq!(
            nd::create_shader(&mut w.e, w.dev, true, at, out),
            Some(D3D_OK)
        );
        let ps = w.e.mem.u32(out);
        for (slot, name) in [
            (0, "QueryInterface"),
            (4, "AddRef"),
            (8, "Release"),
            (0xc, "GetDevice"),
            (0x10, "GetFunction"),
        ] {
            w.e.call_stack.extend([0x00e6_99c0, 0x00e8_98c0]);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                w.e.vcall(ps, slot, &[0, 0])
            }));
            w.e.call_stack.clear();
            let message = r.expect_err("the trap stops the run");
            let text = message
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_default();
            assert!(text.contains("TRAP: a native pixel shader"), "{text}");
            assert!(
                text.contains(&format!("({name}, slot {slot:#x})")),
                "{text}"
            );
            assert!(text.contains("00e898c0 < 00e699c0"), "{text}");
        }
        // The device's slot while on: made the old way, counted.
        assert_eq!(w.e.vcall(w.dev, 4 * 91, &[at, out]).u32(), D3D_OK);
        assert!(!nd::is_native(&w.e, w.e.mem.u32(out)));
        nd::resources_for_tests(None);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e),
            ([0, 1, 0, 0, 0, 0, 0], 0, 0, 0, [1, 0, 0, 0, 0, 0, 0])
        );
        // Off: the device's slot is not counted.
        assert_eq!(w.e.vcall(w.dev, 4 * 106, &[at, out]).u32(), D3D_OK);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e).4,
            [1, 0, 0, 0, 0, 0, 0]
        );
    }

    /// Stage 4, PR 4.2: with the native resources on, a dynamic vertex buffer and a managed index
    /// buffer made through `engine_core::native_draw` (no device slot) are the model's objects with
    /// the trapping table: the same handles, memory and commands, byte for byte, as the device's
    /// slots make. Locked, written, unlocked and described through the layer (outside a section and
    /// inside one, where the lock is still the boundary before its upload) they give the same
    /// answers, the same packets and uploads in the same order and the same model; counted and given
    /// back to the same end. Arguments the device's slot refuses are refused the same way.
    #[test]
    fn buffers_made_natively_are_the_device_s_own() {
        use engine_core::native_draw::{self as nd, NewBuffer};
        let vertex = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        let index = NewBuffer {
            index: true,
            length: 0x10,
            usage: 8,
            format: 101,
            pool: 1,
            shared: 0,
        };
        let mut old = native_world();
        let mut nat = native_world();
        native_drain(&old.log);
        native_drain(&nat.log);
        let mut made = [[0u32; 2]; 2];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let native = side == 1;
            nd::resources_for_tests(Some(native));
            let out = w.scratch + 0x80;
            for (i, b) in [vertex, index].into_iter().enumerate() {
                let hr = match nd::create_buffer(&mut w.e, w.dev, b, out) {
                    Some(hr) => hr,
                    None => {
                        assert!(!native, "made natively when on");
                        let slot = if b.index { 27 } else { 26 };
                        let args = [b.length, b.usage, b.format, b.pool, out, b.shared];
                        w.e.vcall(w.dev, 4 * slot, &args).u32()
                    }
                };
                assert_eq!(hr, D3D_OK);
                made[side][i] = w.e.mem.u32(out);
            }
            if native {
                for bad in [
                    NewBuffer {
                        length: 0,
                        ..vertex
                    },
                    NewBuffer {
                        shared: 4,
                        ..vertex
                    },
                    NewBuffer { pool: 7, ..vertex },
                    NewBuffer { pool: 1, ..vertex },
                    NewBuffer {
                        format: 0x42,
                        ..index
                    },
                ] {
                    assert_eq!(
                        nd::create_buffer(&mut w.e, w.dev, bad, out),
                        Some(D3DERR_INVALIDCALL),
                        "{bad:?}: as the device's slot"
                    );
                }
                assert_eq!(
                    nd::create_buffer(&mut w.e, w.dev, vertex, 0),
                    Some(D3DERR_INVALIDCALL)
                );
            }
            nd::resources_for_tests(None);
        }
        assert_eq!(made[0], made[1], "the same handles");
        for buffer in made[1] {
            assert!(nd::is_native(&nat.e, buffer), "{buffer:#x}");
            assert!(
                !nd::is_native(&old.e, buffer),
                "{buffer:#x}: the old world's"
            );
            assert_eq!(
                nat.e.mem.u32(buffer),
                super::super::d3d9resource::NATIVE_TABLE,
                "the trapping table"
            );
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(native_seen_in(&nat_cmds), ["CreateBuffer", "CreateBuffer"]);
        assert_eq!(old_cmds, nat_cmds, "the same commands, byte for byte");
        // Locked, written, unlocked and described outside a section: the same answers and uploads.
        let [vb, ib] = made[1];
        let lock_and_write = |w: &mut BulkWorld, buffer: u32, at: u32, size: u32, flags: u32| {
            let out = w.scratch + 0x90;
            let hr = nd::lock(&mut w.e, buffer, at, size, out, flags).u32();
            if hr == D3D_OK {
                let bits = w.e.mem.u32(out);
                for i in 0..size / 4 {
                    w.e.mem.set_u32(bits + 4 * i, 0x1111 * (at + i + 1));
                }
            }
            (hr, nd::unlock(&mut w.e, buffer).u32())
        };
        let mut seen = Vec::new();
        for w in [&mut old, &mut nat] {
            let desc = w.scratch + 0xa0;
            let mut answers = vec![
                lock_and_write(w, vb, 0, 0x20, 0x2000),
                lock_and_write(w, vb, 0x20, 0x10, 0x1000),
                lock_and_write(w, ib, 0, 0, 0),
                lock_and_write(w, ib, 8, 0x10, 0),
            ];
            answers.push((nd::unlock(&mut w.e, ib).u32(), 0));
            for buffer in [vb, ib] {
                answers.push((nd::buffer_desc(&mut w.e, buffer, desc).u32(), 0));
                answers.extend((0..6).map(|i| (w.e.mem.u32(desc + 4 * i), 1)));
            }
            seen.push(answers);
        }
        assert_eq!(seen[0], seen[1], "the same answers");
        assert_eq!(seen[1][2], (D3D_OK, D3D_OK), "the whole buffer");
        assert_eq!(seen[1][3].0, D3DERR_INVALIDCALL, "past the end");
        assert_eq!(seen[1][4].0, D3DERR_INVALIDCALL, "not locked");
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(
            native_seen_in(&nat_cmds),
            ["UploadBuffer", "UploadBuffer", "UploadBuffer"]
        );
        assert_eq!(old_cmds, nat_cmds, "the same uploads, byte for byte");
        // Drawn in a world-draw half, the vertex buffer rewritten between two draws: the lock is a
        // boundary, its upload after the first draw's packets; the same model.
        for w in [&mut old, &mut nat] {
            let s = Section::open_as(&mut w.e, engine_core::native_draw::Pass::Half);
            for (slot, args) in [
                (100, vec![0, vb, 0, 16]),
                (104, vec![ib]),
                (81, vec![4, 0, 1]),
            ] {
                assert_eq!(
                    w.e.vcall(w.dev, 4 * slot, &args).u32(),
                    D3D_OK,
                    "slot {slot}"
                );
            }
            assert_eq!(lock_and_write(w, vb, 0, 0x10, 0x2000), (D3D_OK, D3D_OK));
            assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
            s.end(&mut w.e);
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        let order: Vec<String> = native_seen_in(&nat_cmds)
            .into_iter()
            .map(|c| {
                if c.starts_with("Packets") {
                    format!("Packets with {} draws", c.matches("draw").count())
                } else {
                    c
                }
            })
            .collect();
        assert_eq!(
            order,
            [
                "Packets with 1 draws",
                "UploadBuffer",
                "Packets with 1 draws"
            ],
            "the upload between the two draws"
        );
        assert_eq!(old_cmds, nat_cmds, "the same packets and uploads");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Counted and given back: a release while bound keeps the buffer until the device lets go.
        for w in [&mut old, &mut nat] {
            assert_eq!(nd::add_ref(&mut w.e, vb).u32(), 2);
            assert_eq!(nd::release(&mut w.e, vb).u32(), 1);
            assert_eq!(nd::release(&mut w.e, vb).u32(), 0, "none: still bound");
            assert!(super::super::d3d9resource::alive(&mut w.e, vb));
            assert_eq!(w.e.vcall(w.dev, 4 * 100, &[0, 0, 0, 0]).u32(), D3D_OK);
            assert!(!super::super::d3d9resource::alive(&mut w.e, vb), "gone");
            assert_eq!(nd::release(&mut w.e, ib).u32(), 0, "bound: lives on");
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert!(native_seen_in(&nat_cmds).contains(&format!("Destroy {vb:#x}")));
        assert_eq!(old_cmds, nat_cmds, "the same end");
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut nat.e),
            ([0, 0, 0, 1, 1, 0, 0], 1, 3, 1, [0; 7])
        );
        assert_eq!(
            super::super::d3d9resource::native_buffer_calls_for_tests(&mut nat.e),
            [5, 6, 2]
        );
        assert_eq!(
            super::super::d3d9resource::native_buffer_calls_for_tests(&mut old.e),
            [0, 0, 0]
        );
    }

    thread_local! {
        /// The addresses the stepped threads' time slice was handed ([`slice_noted`]).
        static SLICED: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// A time slice's hook that writes down the address it was handed (REVIEW-1303 low 4: a
    /// stepped run switches threads only at the layer's own addresses, so the address matters).
    fn slice_noted(_: &mut Engine, at: u32) {
        SLICED.with(|s| s.borrow_mut().push(at));
    }

    /// Stage 4, PRs 4.1 and 4.2 (REVIEW-1303 low 4): a native shader's, declaration's or buffer's
    /// creation, a buffer's lock, unlock and description, and an `AddRef` and `Release` count the
    /// stepped threads' time slice as the device's slot and the object's own slots did, and hand the
    /// slice the same addresses (the slice spent at every step: the hook fires each time).
    #[test]
    fn native_resources_hand_the_time_slice_the_old_calls_addresses() {
        use engine_core::native_draw::{self as nd, NewBuffer};
        let mut noted = Vec::new();
        for native in [false, true] {
            let mut w = native_world();
            let (at, out) = (w.scratch, w.scratch + 0x80);
            nd::resources_for_tests(Some(native));
            SLICED.with(|s| s.borrow_mut().clear());
            w.e.slice_hook = Some(slice_noted);
            w.e.slice_left = 0;
            let mut made = Vec::new();
            for (k, (slot, version)) in [(91u32, 0xfffe_0300u32), (106, 0xffff_0300), (86, 0)]
                .into_iter()
                .enumerate()
            {
                native_resource_data(&mut w.e, at, version);
                let here = match k {
                    0 | 1 => nd::create_shader(&mut w.e, w.dev, k == 1, at, out),
                    _ => nd::create_declaration(&mut w.e, w.dev, at + 0x40, out),
                };
                if here.is_none() {
                    let args = if k == 2 { [at + 0x40, out] } else { [at, out] };
                    w.e.vcall(w.dev, 4 * slot, &args);
                }
                made.push(w.e.mem.u32(out));
            }
            for index in [false, true] {
                let b = NewBuffer {
                    index,
                    length: 0x40,
                    usage: 0x208,
                    format: if index { 101 } else { 0x142 },
                    pool: 0,
                    shared: 0,
                };
                if nd::create_buffer(&mut w.e, w.dev, b, out).is_none() {
                    let args = [b.length, b.usage, b.format, b.pool, out, 0];
                    w.e.vcall(w.dev, 4 * (26 + u32::from(index)), &args);
                }
                made.push(w.e.mem.u32(out));
            }
            nd::lock(&mut w.e, made[3], 0, 8, out, 0x2000);
            nd::unlock(&mut w.e, made[3]);
            nd::buffer_desc(&mut w.e, made[4], out);
            nd::add_ref(&mut w.e, made[0]);
            nd::release(&mut w.e, made[1]);
            nd::release(&mut w.e, made[4]);
            assert_eq!(made.iter().all(|o| nd::is_native(&w.e, *o)), native);
            w.e.slice_hook = None;
            nd::resources_for_tests(None);
            noted.push(SLICED.with(|s| std::mem::take(&mut *s.borrow_mut())));
        }
        assert_eq!(noted[0].len(), 11, "{:x?}", noted[0]);
        assert_eq!(noted[0], noted[1], "the same addresses, step for step");
        use super::super::d3d9resource::{INDEX_BUFFER_CODE, VERTEX_BUFFER_CODE};
        assert_eq!(
            noted[1][5..9],
            [
                VERTEX_BUFFER_CODE + 0x2c,
                VERTEX_BUFFER_CODE + 0x30,
                INDEX_BUFFER_CODE + 0x34,
                super::super::d3d9resource::VERTEX_SHADER_CODE + 4,
            ],
            "the buffer's and the shader's own slots"
        );
    }

    /// Stage 4, PR 4.3 (REVIEW-1371 low 3): a native texture's and cube texture's creation, a
    /// texture's kind, level of detail, level count, level description, level, lock and unlock, a
    /// level's description, lock and unlock, a cube face, its lock and unlock, and an `AddRef` and
    /// `Release` hand the stepped threads' time slice the same addresses as the device's slots and
    /// the old objects' own slots did, step for step.
    #[test]
    fn native_textures_hand_the_time_slice_the_old_calls_addresses() {
        use super::super::d3d9::D3D9_CODE;
        use engine_core::native_draw::{self as nd, NewTexture};
        // TEST DATA: a dynamic texture (its level locked twice) and a managed cube texture.
        let dynamic = NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 1,
            usage: 0x200,
            format: 0x15,
            pool: 0,
            shared: 0,
        };
        let cube = NewTexture {
            cube: true,
            usage: 0,
            pool: 1,
            ..dynamic
        };
        let mut noted = Vec::new();
        for native in [false, true] {
            let mut w = native_world();
            let (out, rect) = (w.scratch + 0x80, w.scratch + 0xc0);
            nd::resources_for_tests(Some(native));
            SLICED.with(|s| s.borrow_mut().clear());
            w.e.slice_hook = Some(slice_noted);
            w.e.slice_left = 0;
            assert_eq!(
                nd::make_texture(&mut w.e, w.dev, dynamic, out).u32(),
                D3D_OK
            );
            let tex = w.e.mem.u32(out);
            assert_eq!(nd::make_texture(&mut w.e, w.dev, cube, out).u32(), D3D_OK);
            let cub = w.e.mem.u32(out);
            nd::texture_type(&mut w.e, tex);
            nd::set_lod(&mut w.e, tex, 0);
            nd::level_count(&mut w.e, tex);
            nd::level_desc(&mut w.e, tex, 0, rect);
            nd::surface_level(&mut w.e, tex, 0, out);
            let level = w.e.mem.u32(out);
            nd::lock_rect(&mut w.e, tex, 0, out, 0, 0);
            nd::unlock_rect(&mut w.e, tex, 0);
            nd::surface_desc(&mut w.e, level, rect);
            nd::surface_lock(&mut w.e, level, out, 0, 0);
            nd::surface_unlock(&mut w.e, level);
            nd::cube_surface(&mut w.e, cub, 0, 0, out);
            let face = w.e.mem.u32(out);
            nd::cube_lock_rect(&mut w.e, cub, 0, 0, out, 0, 0);
            nd::cube_unlock_rect(&mut w.e, cub, 0, 0);
            nd::add_ref(&mut w.e, tex);
            nd::release(&mut w.e, level);
            nd::release(&mut w.e, face);
            nd::release(&mut w.e, cub);
            assert_eq!(
                [tex, cub, level, face]
                    .iter()
                    .all(|o| nd::is_native(&w.e, *o)),
                native
            );
            w.e.slice_hook = None;
            nd::resources_for_tests(None);
            noted.push(SLICED.with(|s| std::mem::take(&mut *s.borrow_mut())));
        }
        let (t, c, s) = (TEXTURE_CODE, CUBE_CODE, SURFACE_CODE);
        assert_eq!(
            noted[0],
            [
                // Each creation asks the adapter its display mode and the format, as the slot does.
                DEVICE_CODE + 0x5c,
                D3D9_CODE + 0x20,
                D3D9_CODE + 0x28,
                DEVICE_CODE + 0x64,
                D3D9_CODE + 0x20,
                D3D9_CODE + 0x28,
                t + 0x28,
                t + 0x2c,
                t + 0x34,
                t + 0x44,
                t + 0x48,
                t + 0x4c,
                t + 0x50,
                s + 0x30,
                s + 0x34,
                s + 0x38,
                c + 0x48,
                c + 0x4c,
                c + 0x50,
                t + 4,
                s + 8,
                s + 8,
                c + 8,
            ],
            "the old way's addresses"
        );
        assert_eq!(noted[0], noted[1], "the same addresses, step for step");
    }

    /// REVIEW-1371 medium 1: every slot of the native textures' trapping tables (a texture's, a
    /// cube texture's and a level's) is code in the layer's device ranges, so with real threads a
    /// call through their old interface takes the device lock, never the kernel lock first (main
    /// inside a world-draw half's hold against a loading thread's D3DX load).
    #[test]
    fn every_native_texture_trap_is_in_the_device_ranges() {
        use super::native_texture::{NATIVE_CUBE_TABLE, NATIVE_LEVEL_TABLE, NATIVE_TEXTURE_TABLE};
        use engine_core::native_draw::{self as nd, NewTexture};
        let mut w = native_world();
        let out = w.scratch + 0x80;
        // The tables are filled with the trapping page, at the first native object.
        nd::resources_for_tests(Some(true));
        let t = NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 1,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        assert_eq!(nd::create_texture(&mut w.e, w.dev, t, out), Some(D3D_OK));
        nd::resources_for_tests(None);
        assert_eq!(w.e.mem.u32(w.e.mem.u32(out)), NATIVE_TEXTURE_TABLE);
        for (table, slots) in [
            (NATIVE_TEXTURE_TABLE, TEXTURE_SLOTS.len()),
            (NATIVE_CUBE_TABLE, TEXTURE_SLOTS.len()),
            (NATIVE_LEVEL_TABLE, SURFACE_SLOTS.len()),
        ] {
            for slot in 0..slots as u32 {
                let code = w.e.mem.u32(table + 4 * slot);
                assert!(
                    super::super::d3d9::DEVICE_CALLS
                        .iter()
                        .any(|r| r.contains(&code)),
                    "table {table:#x} slot {slot}: {code:#x} outside the device ranges"
                );
            }
        }
    }

    /// REVIEW-1303 low 3: a create slot a mod registered over, or whose vtable word a mod replaced,
    /// makes the object itself: the layer makes nothing natively there (`create_*` answer `None` and
    /// the caller goes through the slot, the mod's function answering), the other slots stay native.
    #[test]
    fn a_create_slot_a_mod_took_over_is_left_to_the_mod() {
        use engine_core::native_draw::{self as nd, NewBuffer};
        fn mods(_: &mut Engine, _: &[u32]) -> crate::Ret {
            crate::abi::RetVal::into_ret(0x1234u32)
        }
        let mut w = native_world();
        let (at, out) = (w.scratch, w.scratch + 0x80);
        nd::resources_for_tests(Some(true));
        let vb = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        let ib = NewBuffer {
            index: true,
            format: 101,
            ..vb
        };
        w.e.register(super::DEVICE_CODE + 0x68, mods);
        assert_eq!(
            nd::create_buffer(&mut w.e, w.dev, vb, out),
            None,
            "registered over"
        );
        assert_eq!(
            nd::make_buffer(&mut w.e, w.dev, vb, out).u32(),
            0x1234,
            "the mod's answer"
        );
        assert_eq!(
            nd::create_buffer(&mut w.e, w.dev, ib, out),
            Some(D3D_OK),
            "another slot"
        );
        // A vtable word replaced: the pixel shader's slot holds the vertex shader's function.
        let vtable = w.e.mem.u32(w.dev);
        w.e.mem.set_u32(vtable + 0x1a8, super::DEVICE_CODE + 0x16c);
        native_resource_data(&mut w.e, at, 0xffff_0300);
        assert_eq!(
            nd::create_shader(&mut w.e, w.dev, true, at, out),
            None,
            "word replaced"
        );
        assert_eq!(
            nd::create_shader(&mut w.e, w.dev, false, at, out),
            Some(D3D_OK)
        );
        nd::resources_for_tests(None);
    }

    /// Stage 4, PR 4.2: a native buffer's old Direct3D 9 interface traps: any of its 14 slots called
    /// through its table stops the run, naming the buffer, the slot and the guest callers; a buffer
    /// made through the device's slot while the run makes them natively is counted for the log.
    #[test]
    fn a_native_buffer_s_old_interface_traps_and_the_old_way_is_counted() {
        use engine_core::native_draw::{self as nd, NewBuffer};
        let mut w = native_world();
        let out = w.scratch + 0x80;
        nd::resources_for_tests(Some(true));
        let index = NewBuffer {
            index: true,
            length: 0x10,
            usage: 0x208,
            format: 101,
            pool: 0,
            shared: 0,
        };
        assert_eq!(nd::create_buffer(&mut w.e, w.dev, index, out), Some(D3D_OK));
        let ib = w.e.mem.u32(out);
        for (slot, name) in super::super::d3d9resource::BUFFER_SLOTS.iter().enumerate() {
            let slot = 4 * slot as u32;
            w.e.call_stack.extend([0x00e7_0140, 0x00e8_f200]);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                w.e.vcall(ib, slot, &[0, 0, 0, 0])
            }));
            w.e.call_stack.clear();
            let message = r.expect_err("the trap stops the run");
            let text = message
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_default();
            assert!(text.contains("TRAP: a native index buffer"), "{text}");
            assert!(
                text.contains(&format!("({name}, slot {slot:#x})")),
                "{text}"
            );
            assert!(text.contains("00e8f200 < 00e70140"), "{text}");
        }
        // The device's slot while on: made the old way, counted.
        let args = [0x20, 0x208, 0x142, 0, out, 0];
        assert_eq!(w.e.vcall(w.dev, 4 * 26, &args).u32(), D3D_OK);
        assert!(!nd::is_native(&w.e, w.e.mem.u32(out)));
        nd::resources_for_tests(None);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e),
            ([0, 0, 0, 0, 1, 0, 0], 0, 0, 0, [0, 0, 0, 1, 0, 0, 0])
        );
        // Off: the device's slot is not counted.
        let args = [0x20, 0x208, 101, 0, out, 0];
        assert_eq!(w.e.vcall(w.dev, 4 * 27, &args).u32(), D3D_OK);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e).4,
            [0, 0, 0, 1, 0, 0, 0]
        );
    }

    /// Stage 4, PR 4.3: textures and cube textures made natively are the device's own: the same
    /// handles, levels, commands and model as the device's slots make (the D3DX loader's, the texture
    /// data's, the dynamic ones and the movie's tiles all come here). Asked (kind, levels, a level's
    /// description, the level of detail), their levels taken, described, locked, written and unlocked
    /// through the layer (a whole texture's level, a level surface, a cube face; outside a section
    /// and inside one, where the lock is still a boundary) they give the same answers, the same
    /// uploads and the same model; their levels are native too; given back to the same end. A texture
    /// drawn into (usage 1 or 2) is left to the device's slot (PR 4.4), and arguments the device's
    /// slot refuses are refused the same way.
    #[test]
    fn textures_made_natively_are_the_device_s_own() {
        use super::super::d3d9resource as res;
        use super::native_texture::{NATIVE_CUBE_TABLE, NATIVE_LEVEL_TABLE, NATIVE_TEXTURE_TABLE};
        use engine_core::native_draw::{self as nd, NewTexture};
        let plain = NewTexture {
            cube: false,
            width: 16,
            height: 8,
            levels: 3,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        let dynamic = NewTexture {
            levels: 1,
            usage: 0x200,
            pool: 0,
            ..plain
        };
        let cube = NewTexture {
            cube: true,
            width: 8,
            height: 8,
            levels: 2,
            ..plain
        };
        // With the targets' formats accepted, so that a drawn-into texture would be made natively if
        // the layer let it.
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        native_drain(&old.log);
        native_drain(&nat.log);
        let mut made = [[0u32; 3]; 2];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let native = side == 1;
            nd::resources_for_tests(Some(native));
            let out = w.scratch + 0x80;
            for (i, t) in [plain, dynamic, cube].into_iter().enumerate() {
                let hr = match nd::create_texture(&mut w.e, w.dev, t, out) {
                    Some(hr) => hr,
                    None => {
                        assert!(!native, "made natively when on");
                        nd::make_texture(&mut w.e, w.dev, t, out).u32()
                    }
                };
                assert_eq!(hr, D3D_OK);
                made[side][i] = w.e.mem.u32(out);
            }
            if native {
                for usage in [1, 2] {
                    let target = NewTexture {
                        usage,
                        pool: 0,
                        ..plain
                    };
                    assert_eq!(
                        nd::create_texture(&mut w.e, w.dev, target, out),
                        None,
                        "drawn into: the device's"
                    );
                }
                for bad in [
                    NewTexture { width: 0, ..plain },
                    NewTexture { shared: 4, ..plain },
                    NewTexture { levels: 9, ..plain },
                    NewTexture {
                        usage: 0x200,
                        pool: 1,
                        ..plain
                    },
                ] {
                    assert_eq!(
                        nd::create_texture(&mut w.e, w.dev, bad, out),
                        Some(D3DERR_INVALIDCALL),
                        "{bad:?}: as the device's slot"
                    );
                }
                assert_eq!(
                    nd::create_texture(&mut w.e, w.dev, plain, 0),
                    Some(D3DERR_INVALIDCALL)
                );
            }
            nd::resources_for_tests(None);
        }
        assert_eq!(made[0], made[1], "the same handles");
        let tables = [
            NATIVE_TEXTURE_TABLE,
            NATIVE_TEXTURE_TABLE,
            NATIVE_CUBE_TABLE,
        ];
        for (texture, table) in made[1].into_iter().zip(tables) {
            assert!(nd::is_native(&nat.e, texture), "{texture:#x}");
            assert!(
                !nd::is_native(&old.e, texture),
                "{texture:#x}: the old world's"
            );
            assert_eq!(nat.e.mem.u32(texture), table, "the trapping table");
            let levels = device!(nat.e).device_objects.textures[&texture]
                .levels
                .clone();
            assert!(!levels.is_empty());
            for level in levels {
                assert_eq!(nat.e.mem.u32(level), NATIVE_LEVEL_TABLE, "its levels' too");
                assert!(nd::is_native(&nat.e, level));
            }
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        let creates: Vec<String> = native_seen_in(&nat_cmds)
            .into_iter()
            .filter(|c| c.starts_with("Create"))
            .collect();
        assert_eq!(
            creates,
            ["CreateTexture", "CreateTexture", "CreateCubeTexture"]
        );
        assert_eq!(old_cmds, nat_cmds, "the same commands, byte for byte");
        // Asked, locked, written and unlocked outside a section: the same answers and uploads.
        let [tex, dyn_tex, cube_tex] = made[1];
        let write = |e: &mut Engine, locked: u32, seed: u32| {
            let bits = e.mem.u32(locked + 4);
            for i in 0..4 {
                e.mem
                    .set_u32(bits + 4 * i, seed.wrapping_mul(0x0101_0101) ^ i);
            }
        };
        let mut seen = Vec::new();
        for w in [&mut old, &mut nat] {
            let (desc, locked, out) = (w.scratch + 0xa0, w.scratch + 0xc0, w.scratch + 0xd0);
            let e = &mut w.e;
            let mut a = vec![
                nd::texture_type(e, tex).u32(),
                nd::texture_type(e, cube_tex).u32(),
                nd::level_count(e, tex).u32(),
                nd::level_count(e, cube_tex).u32(),
                nd::level_desc(e, tex, 1, desc).u32(),
            ];
            a.extend((0..8).map(|i| e.mem.u32(desc + 4 * i)));
            a.push(nd::level_desc(e, tex, 3, desc).u32());
            a.push(nd::set_lod(e, tex, 1).u32());
            a.push(nd::set_lod(e, tex, 0).u32());
            // Level 1 taken (counted with its texture), described, locked, written and unlocked.
            a.push(nd::surface_level(e, tex, 1, out).u32());
            let level = e.mem.u32(out);
            a.push(level);
            a.push(nd::surface_desc(e, level, desc).u32());
            a.extend((0..8).map(|i| e.mem.u32(desc + 4 * i)));
            a.push(nd::surface_lock(e, level, locked, 0, 0).u32());
            write(e, locked, 1);
            a.push(nd::surface_unlock(e, level).u32());
            a.push(nd::surface_unlock(e, level).u32());
            // The texture's level 0, the dynamic one discarded, a cube face.
            a.push(nd::lock_rect(e, tex, 0, locked, 0, 0).u32());
            a.push(e.mem.u32(locked));
            write(e, locked, 2);
            a.push(nd::unlock_rect(e, tex, 0).u32());
            a.push(nd::unlock_rect(e, tex, 0).u32());
            a.push(nd::lock_rect(e, dyn_tex, 0, locked, 0, 0x2000).u32());
            write(e, locked, 3);
            a.push(nd::unlock_rect(e, dyn_tex, 0).u32());
            a.push(nd::cube_surface(e, cube_tex, 2, 1, out).u32());
            let face = e.mem.u32(out);
            a.push(face);
            a.push(nd::cube_lock_rect(e, cube_tex, 3, 0, locked, 0, 0).u32());
            write(e, locked, 4);
            a.push(nd::cube_unlock_rect(e, cube_tex, 3, 0).u32());
            a.push(nd::release(e, level).u32());
            a.push(nd::release(e, face).u32());
            seen.push(a);
        }
        assert_eq!(seen[0], seen[1], "the same answers");
        assert_eq!(
            seen[1][..4],
            [D3DRTYPE_TEXTURE, D3DRTYPE_CUBETEXTURE, 3, 2],
            "kinds and levels"
        );
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(old_cmds, nat_cmds, "the same uploads, byte for byte");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Drawn in a world-draw half, the texture rewritten between two draws: the same commands
        // in the same order.
        for w in [&mut old, &mut nat] {
            let locked = w.scratch + 0xc0;
            let s = Section::open_as(&mut w.e, engine_core::native_draw::Pass::Half);
            assert_eq!(w.e.vcall(w.dev, 4 * 65, &[0, tex]).u32(), D3D_OK);
            assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
            // Level 2: a level written once is not locked again here (its bytes are the renderer's
            // then, and the test's renderer gives none back).
            assert_eq!(nd::lock_rect(&mut w.e, tex, 2, locked, 0, 0).u32(), D3D_OK);
            write(&mut w.e, locked, 5);
            assert_eq!(nd::unlock_rect(&mut w.e, tex, 2).u32(), D3D_OK);
            assert_eq!(w.e.vcall(w.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
            s.end(&mut w.e);
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(old_cmds, nat_cmds, "the same packets and uploads");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Given back: a release while bound keeps the texture until the device lets go of it.
        for w in [&mut old, &mut nat] {
            assert_eq!(nd::release(&mut w.e, tex).u32(), 0, "none: still bound");
            assert_eq!(w.e.vcall(w.dev, 4 * 65, &[0, 0]).u32(), D3D_OK);
            assert_eq!(nd::release(&mut w.e, dyn_tex).u32(), 0);
            assert_eq!(nd::release(&mut w.e, cube_tex).u32(), 0);
        }
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        for texture in made[1] {
            assert!(native_seen_in(&nat_cmds).contains(&format!("Destroy {texture:#x}")));
        }
        assert_eq!(old_cmds, nat_cmds, "the same end");
        let counts = res::native_counts_for_tests(&mut nat.e);
        assert_eq!(
            (counts.0, counts.1, counts.2),
            ([0, 0, 0, 0, 0, 2, 1], 0, 5)
        );
        assert_eq!(counts.4, [0; 7], "nothing the old way");
        // Locks: the level's, the texture's, the dynamic one's, the face's and the section's; the
        // other calls through the layer: 2 kinds, 2 level counts, 2 descriptions, 2 levels of
        // detail, 2 levels taken, a level's description, 2 level unlocks (one not locked), 4 texture unlocks
        // (one not locked, one the section's) and the face's unlock.
        assert_eq!(res::native_texture_calls_for_tests(&mut nat.e), [5, 18]);
        assert_eq!(res::native_texture_calls_for_tests(&mut old.e), [0, 0]);
    }

    /// Stage 4, PR 4.3: a native texture's, cube texture's and texture level's old Direct3D 9
    /// interface traps: each slot called through its table stops the run (with the check, as in
    /// these tests), naming the object, the slot and the guest callers. A texture or cube texture
    /// made through the device's slots while the run makes them natively is counted for the log;
    /// one drawn into (PR 4.4's) is not.
    #[test]
    fn a_native_texture_s_old_interface_traps_and_the_old_way_is_counted() {
        use engine_core::native_draw::{self as nd, NewTexture};
        let mut w = native_world_with_targets();
        let out = w.scratch + 0x80;
        nd::resources_for_tests(Some(true));
        let plain = NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 2,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        assert_eq!(
            nd::create_texture(&mut w.e, w.dev, plain, out),
            Some(D3D_OK)
        );
        let texture = w.e.mem.u32(out);
        let cube = NewTexture {
            cube: true,
            ..plain
        };
        assert_eq!(nd::create_texture(&mut w.e, w.dev, cube, out), Some(D3D_OK));
        let cube_texture = w.e.mem.u32(out);
        let level = device!(w.e).device_objects.textures[&texture].levels[1];
        for (object, kind, slots) in [
            (texture, "texture (", &TEXTURE_SLOTS[..]),
            (cube_texture, "cube texture (", &TEXTURE_SLOTS[..]),
            (level, "texture's level (", &SURFACE_SLOTS[..]),
        ] {
            for (slot, name) in slots.iter().enumerate() {
                let slot = 4 * slot as u32;
                w.e.call_stack.extend([0x00e7_0140, 0x00e6_8a80]);
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    w.e.vcall(object, slot, &[0, 0, 0, 0, 0])
                }));
                w.e.call_stack.clear();
                let message = r.expect_err("the trap stops the run");
                let text = message
                    .downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_default();
                assert!(text.contains(&format!("TRAP: a native {kind}")), "{text}");
                assert!(
                    text.contains(&format!("({name}, slot {slot:#x})")),
                    "{text}"
                );
                assert!(text.contains("00e68a80 < 00e70140"), "{text}");
            }
        }
        // The device's slots while on: made the old way, counted; drawn into, not counted.
        let args = [8, 8, 1, 0, 0x15, 1, out, 0];
        assert_eq!(w.e.vcall(w.dev, 4 * 23, &args).u32(), D3D_OK);
        assert!(!nd::is_native(&w.e, w.e.mem.u32(out)));
        assert_eq!(
            w.e.vcall(w.dev, 4 * 25, &[8, 1, 0, 0x15, 1, out, 0]).u32(),
            D3D_OK
        );
        assert!(!nd::is_native(&w.e, w.e.mem.u32(out)));
        w.e.vcall(w.dev, 4 * 23, &[8, 8, 1, 1, 0x15, 0, out, 0]);
        nd::resources_for_tests(None);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e),
            ([0, 0, 0, 0, 0, 1, 1], 0, 0, 0, [0, 0, 0, 0, 0, 1, 1])
        );
        // Off: the device's slots are not counted.
        assert_eq!(w.e.vcall(w.dev, 4 * 23, &args).u32(), D3D_OK);
        assert_eq!(
            super::super::d3d9resource::native_counts_for_tests(&mut w.e).4,
            [0, 0, 0, 0, 0, 1, 1]
        );
    }

    /// REVIEW-1319 low 2: without the check (a player's run on a path the census missed), a native
    /// vertex buffer's, index buffer's and declaration's old interface goes on as the old object's
    /// slots did: slots 0-3 and 9-13 of a buffer and 0-4 of a declaration, called through their
    /// tables, give the old objects' answers and out words, the same commands and the same model,
    /// counted by the layer; each caller named once. A buffer's slots 4-8 and a declaration's 5-13
    /// (which the old objects did not provide) still stop the run. A forwarded `Lock` counts the
    /// stepped threads' time slice once, as the old buffer's vtable `Lock` does (neither address a
    /// platform import, the one thing a stepped switch reads from it).
    #[test]
    fn without_the_check_a_native_object_s_old_interface_goes_on_as_the_old_slots() {
        use super::super::d3d9resource as res;
        use engine_core::native_draw::{self as nd, NewBuffer};
        let vertex = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        let index = NewBuffer {
            index: true,
            length: 0x10,
            usage: 8,
            format: 101,
            pool: 1,
            shared: 0,
        };
        let mut old = native_world();
        let mut nat = native_world();
        // [vertex buffer, index buffer, declaration] of each world.
        let mut made = [[0u32; 3]; 2];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            nd::resources_for_tests(Some(side == 1));
            let out = w.scratch + 0x80;
            for (i, b) in [vertex, index].into_iter().enumerate() {
                let hr = nd::create_buffer(&mut w.e, w.dev, b, out).unwrap_or_else(|| {
                    let args = [b.length, b.usage, b.format, b.pool, out, b.shared];
                    let slot = 26 + u32::from(b.index);
                    w.e.vcall(w.dev, 4 * slot, &args).u32()
                });
                assert_eq!(hr, D3D_OK);
                made[side][i] = w.e.mem.u32(out);
            }
            native_resource_data(&mut w.e, w.scratch, 0);
            let at = w.scratch + 0x40;
            let hr = nd::create_declaration(&mut w.e, w.dev, at, out)
                .unwrap_or_else(|| w.e.vcall(w.dev, 4 * 86, &[at, out]).u32());
            assert_eq!(hr, D3D_OK);
            made[side][2] = w.e.mem.u32(out);
            nd::resources_for_tests(None);
            assert!(made[side]
                .iter()
                .all(|o| nd::is_native(&w.e, *o) == (side == 1)));
        }
        assert_eq!(made[0], made[1], "the same handles");
        native_drain(&old.log);
        native_drain(&nat.log);
        // TEST DATA, not a capture: a guest caller of the old interface.
        let caller = [0x0012_3450, 0x0012_3460];
        res::trap_stops_for_tests(Some(false));
        let mut seen = [Vec::new(), Vec::new()];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let (iid, out) = (w.scratch + 0xc0, w.scratch + 0xd0);
            w.e.mem.write(iid, &super::IID_IUNKNOWN);
            let [vb, ib, decl] = made[side];
            let buffer_calls = |out: u32| -> [(u32, Vec<u32>); 9] {
                [
                    (0, vec![iid, out]),
                    (1, vec![]),
                    (2, vec![]),
                    (3, vec![out]),
                    (9, vec![]),
                    (10, vec![]),
                    (11, vec![0, 0x10, out, 0]),
                    (12, vec![]),
                    (13, vec![out]),
                ]
            };
            let mut calls: Vec<(u32, u32, Vec<u32>)> = Vec::new();
            for buffer in [vb, ib] {
                calls.extend(buffer_calls(out).into_iter().map(|(s, a)| (buffer, s, a)));
            }
            for (slot, args) in [
                (0, vec![iid, out]),
                (1, vec![]),
                (2, vec![]),
                (3, vec![out]),
                (4, vec![0, out]),
            ] {
                calls.push((decl, slot, args));
            }
            for (object, slot, args) in calls {
                w.e.mem.write(out, &[0; 0x18]);
                w.e.call_stack.extend(caller);
                let answer = w.e.vcall(object, 4 * slot, &args).u32();
                w.e.call_stack.clear();
                let words: Vec<u32> = (0..6).map(|i| w.e.mem.u32(out + 4 * i)).collect();
                if slot == 11 && answer == D3D_OK {
                    // The locked bytes written, for the unlock's upload.
                    let bits = w.e.mem.u32(out);
                    for i in 0..4 {
                        w.e.mem.set_u32(bits + 4 * i, 0x7171 * (i + 1));
                    }
                }
                seen[side].push((object, slot, answer, words));
            }
        }
        assert_eq!(seen[0], seen[1], "the old objects' answers and out words");
        assert!(
            seen[1]
                .iter()
                .filter(|s| [0, 3, 4, 11, 12, 13].contains(&s.1))
                .all(|s| s.2 == D3D_OK),
            "{:x?}",
            seen[1]
        );
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert!(
            native_seen_in(&nat_cmds).contains(&"UploadBuffer".to_string()),
            "{:?}",
            native_seen_in(&nat_cmds)
        );
        assert_eq!(old_cmds, nat_cmds, "the same commands, byte for byte");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Counted through the layer: two buffers' lock, unlock and description; each object's count
        // raised and given back once.
        assert_eq!(res::native_buffer_calls_for_tests(&mut nat.e), [2, 2, 2]);
        let counts = res::native_counts_for_tests(&mut nat.e);
        assert_eq!((counts.1, counts.2), (3, 3), "{counts:?}");
        // Each caller named once: the same caller again adds nothing, another is named.
        let named = |frame: u32| {
            res::traps_named_for_tests()
                .iter()
                .filter(|(_, frames)| frames.contains(&frame))
                .count()
        };
        assert_eq!(named(caller[1]), 10, "nine buffer slots and GetDeclaration");
        let bits = nat.scratch + 0xd0;
        nat.e.call_stack.extend(caller);
        assert_eq!(
            nat.e.vcall(made[1][0], 0x2c, &[0, 0x10, bits, 0]).u32(),
            D3D_OK
        );
        nat.e.call_stack.clear();
        nat.e.call_stack.extend([0x0012_3450, 0x0012_3470]);
        assert_eq!(nat.e.vcall(made[1][0], 0x30, &[]).u32(), D3D_OK);
        nat.e.call_stack.clear();
        assert_eq!(named(caller[1]), 10, "the same caller again");
        assert_eq!(named(0x0012_3470), 1, "another caller");
        // What the old objects did not provide still stops the run.
        let [vb, ib, decl] = made[1];
        let stops = |w: &mut BulkWorld, object: u32, slot: u32| {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                w.e.vcall(object, 4 * slot, &[0, 0, 0, 0])
            }));
            w.e.call_stack.clear();
            let text = r
                .err()
                .and_then(|m| m.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            text.contains("TRAP: a native")
        };
        for slot in 4..=8 {
            assert!(stops(&mut nat, vb, slot), "vertex buffer slot {slot}");
            assert!(stops(&mut nat, ib, slot), "index buffer slot {slot}");
        }
        for slot in 5..=13 {
            assert!(stops(&mut nat, decl, slot), "declaration slot {slot}");
        }
        // The time slice: one step for a forwarded `Lock`, as for the old buffer's.
        let mut noted = Vec::new();
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let bits = w.scratch + 0xd0;
            SLICED.with(|s| s.borrow_mut().clear());
            w.e.slice_hook = Some(slice_noted);
            w.e.slice_left = 0;
            let answer = w.e.vcall(made[side][0], 0x2c, &[0, 0x10, bits, 0]).u32();
            w.e.slice_hook = None;
            assert_eq!(answer, D3D_OK);
            assert_eq!(w.e.vcall(made[side][0], 0x30, &[]).u32(), D3D_OK);
            noted.push(SLICED.with(|s| std::mem::take(&mut *s.borrow_mut())));
        }
        assert_eq!(
            noted,
            [
                vec![res::VERTEX_BUFFER_CODE + 0x2c],
                vec![res::NATIVE_CODE + 0x2c]
            ],
            "one step each"
        );
        for at in [res::VERTEX_BUFFER_CODE + 0x2c, res::NATIVE_CODE + 0x2c] {
            assert!(!old.e.platform_calls.contains(&at), "{at:08x}");
        }
        res::trap_stops_for_tests(Some(true));
    }

    /// Stage 4, PR 4.3, as REVIEW-1319 low 2 for the buffers: without the check (a player's run on a
    /// path the census missed), a native texture's, cube texture's and texture level's old interface
    /// goes on as the old objects' slots did: every slot the old objects provided, called through
    /// their tables, gives the old answers and out words, the same commands and the same model,
    /// counted by the layer; each caller named once. The slots the old objects did not provide still
    /// stop the run.
    #[test]
    fn without_the_check_a_native_texture_s_old_interface_goes_on_as_the_old_slots() {
        use super::super::d3d9resource as res;
        use engine_core::native_draw::{self as nd, NewTexture};
        let plain = NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 2,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        let cube = NewTexture {
            cube: true,
            ..plain
        };
        let mut old = native_world();
        let mut nat = native_world();
        // [texture, cube texture, the texture's level 1] of each world (its level 0 is locked through the
        // texture: a level written once is not locked again here).
        let mut made = [[0u32; 3]; 2];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            nd::resources_for_tests(Some(side == 1));
            let out = w.scratch + 0x80;
            for (i, t) in [plain, cube].into_iter().enumerate() {
                assert_eq!(nd::make_texture(&mut w.e, w.dev, t, out).u32(), D3D_OK);
                made[side][i] = w.e.mem.u32(out);
            }
            made[side][2] = device!(w.e).device_objects.textures[&made[side][0]].levels[1];
            nd::resources_for_tests(None);
            assert!(made[side]
                .iter()
                .all(|o| nd::is_native(&w.e, *o) == (side == 1)));
        }
        assert_eq!(made[0], made[1], "the same handles");
        native_drain(&old.log);
        native_drain(&nat.log);
        // TEST DATA, not a capture: guest callers of the old interfaces, one per object.
        let callers = [
            [0x0012_3480, 0x0012_3490],
            [0x0012_3480, 0x0012_34b0],
            [0x0012_3480, 0x0012_34a0],
        ];
        res::trap_stops_for_tests(Some(false));
        let mut seen = [Vec::new(), Vec::new()];
        for (side, w) in [&mut old, &mut nat].into_iter().enumerate() {
            let (iid, out) = (w.scratch + 0xc0, w.scratch + 0xd0);
            w.e.mem.write(iid, &super::IID_IUNKNOWN);
            let [tex, cube_tex, level] = made[side];
            let calls: Vec<(usize, u32, u32, Vec<u32>)> = [
                (0, 0, vec![iid, out]),
                (0, 1, vec![]),
                (0, 2, vec![]),
                (0, 3, vec![out]),
                (0, 7, vec![1]),
                (0, 8, vec![]),
                (0, 9, vec![]),
                (0, 10, vec![]),
                (0, 11, vec![1]),
                (0, 12, vec![]),
                (0, 13, vec![]),
                (0, 17, vec![1, out]),
                (0, 18, vec![1, out]),
                (0, 19, vec![0, out, 0, 0]),
                (0, 20, vec![0]),
                (1, 10, vec![]),
                (1, 13, vec![]),
                (1, 18, vec![4, 1, out]),
                (1, 19, vec![2, 0, out, 0, 0]),
                (1, 20, vec![2, 0]),
                (2, 0, vec![iid, out]),
                (2, 1, vec![]),
                (2, 2, vec![]),
                (2, 3, vec![out]),
                (2, 10, vec![]),
                (2, 11, vec![iid, out]),
                (2, 12, vec![out]),
                (2, 13, vec![out, 0, 0]),
                (2, 14, vec![]),
            ]
            .into_iter()
            .map(|(i, slot, args)| (i, [tex, cube_tex, level][i], slot, args))
            .collect();
            for (i, object, slot, args) in calls {
                w.e.mem.write(out, &[0; 0x20]);
                w.e.call_stack.extend(callers[i]);
                let answer = w.e.vcall(object, 4 * slot, &args).u32();
                w.e.call_stack.clear();
                let words: Vec<u32> = (0..8).map(|i| w.e.mem.u32(out + 4 * i)).collect();
                let lock = (i < 2 && slot == 19) || (i == 2 && slot == 13);
                if lock && answer == D3D_OK {
                    // The locked bytes written, for the unlock's upload.
                    let bits = w.e.mem.u32(out + 4);
                    for k in 0..4 {
                        w.e.mem.set_u32(bits + 4 * k, 0x7272 * (k + 1) + slot);
                    }
                }
                seen[side].push((object, slot, answer, words));
            }
        }
        assert_eq!(seen[0], seen[1], "the old objects' answers and out words");
        let answer = |object: u32, slot: u32| {
            seen[1]
                .iter()
                .find(|s| s.0 == object && s.1 == slot)
                .map(|s| s.2)
        };
        let [tex, cube_tex, level] = made[1];
        for (object, slot) in [(tex, 0), (tex, 17), (tex, 19), (cube_tex, 19), (level, 13)] {
            assert_eq!(
                answer(object, slot),
                Some(D3D_OK),
                "{object:#x} slot {slot}"
            );
        }
        assert_eq!(answer(tex, 10), Some(D3DRTYPE_TEXTURE));
        assert_eq!(answer(cube_tex, 10), Some(D3DRTYPE_CUBETEXTURE));
        let (old_cmds, nat_cmds) = (native_drain(&old.log), native_drain(&nat.log));
        assert_eq!(old_cmds, nat_cmds, "the same commands, byte for byte");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
        // Counted through the layer: three locks; the kinds, level counts, the description, the
        // levels taken, the level of detail and the unlocks; two counts raised and given back.
        assert_eq!(res::native_texture_calls_for_tests(&mut nat.e), [3, 12]);
        let counts = res::native_counts_for_tests(&mut nat.e);
        assert_eq!((counts.1, counts.2), (2, 2), "{counts:?}");
        // Each caller named once per slot: the same caller again adds nothing.
        let named = |frame: u32| {
            res::traps_named_for_tests()
                .iter()
                .filter(|(_, frames)| frames.contains(&frame))
                .count()
        };
        assert_eq!(named(0x0012_3490), 15, "the texture's fifteen slots");
        assert_eq!(named(0x0012_34b0), 5, "the cube texture's five");
        assert_eq!(named(0x0012_34a0), 9, "the level's nine");
        nat.e.call_stack.extend(callers[0]);
        assert_eq!(nat.e.vcall(tex, 4 * 13, &[]).u32(), 2);
        nat.e.call_stack.clear();
        assert_eq!(named(0x0012_3490), 15, "the same caller again");
        // What the old objects did not provide still stops the run.
        let stops = |w: &mut BulkWorld, object: u32, slot: u32| {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                w.e.vcall(object, 4 * slot, &[0, 0, 0, 0, 0])
            }));
            w.e.call_stack.clear();
            let text = r
                .err()
                .and_then(|m| m.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            text.contains("TRAP: a native")
        };
        for slot in [4, 5, 6, 14, 15, 16, 21] {
            assert!(stops(&mut nat, tex, slot), "texture slot {slot}");
            assert!(stops(&mut nat, cube_tex, slot), "cube texture slot {slot}");
        }
        for slot in [4, 5, 6, 7, 8, 9, 15, 16] {
            assert!(stops(&mut nat, level, slot), "level slot {slot}");
        }
        res::trap_stops_for_tests(Some(true));
    }

    /// `NV_NATIVE_DRAW` unset is off (on from DESIGN F PR 1.3 until 2026-12-05). With it on, where
    /// wgpu alone draws, a world-draw half's section and a pass's open and the resources are made
    /// natively; off keeps the old way, and so does the real Direct3D 9 drawing (`NV_D3D9=real`,
    /// the tee, Windows' fallback) whatever the switch says. PR 4.3's textures are made natively
    /// only with `NV_NATIVE_TEXTURES` as well (off by default till a quiet comparison clears them).
    #[test]
    fn native_drawing_is_off_by_default_and_follows_its_switch() {
        use super::super::d3d9resource as res;
        use engine_core::native_draw::{self as nd, NewBuffer, NewTexture, Pass};
        let mut w = native_world();
        let default = nd::parse(std::env::var("NV_NATIVE_DRAW").ok().as_deref());
        let textures = nd::parse(std::env::var("NV_NATIVE_TEXTURES").ok().as_deref());
        // TEST DATA: a managed 8x8 texture of one level.
        let t = NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 1,
            usage: 0,
            format: 0x15,
            pool: 1,
            shared: 0,
        };
        let b = NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        let out = w.scratch + 0x80;
        // (NV_NATIVE_DRAW pinned, wgpu alone draws, native)
        for (pin, wgpu, on) in [
            (None, true, default),
            (Some(false), true, false),
            (None, false, false),
            (Some(true), true, true),
            (Some(true), false, false),
        ] {
            nd::wanted_for_tests(pin);
            super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(Some(wgpu)));
            let case = format!("{pin:?}, wgpu {wgpu}");
            assert_eq!(nd::wanted(), pin.unwrap_or(default), "{case}");
            let s = Section::begin(&mut w.e, false);
            assert_eq!(nd::in_section(), on, "a half's section, {case}");
            s.end(&mut w.e);
            let opened = nd::pass(&mut w.e, Pass::Water, |_| nd::in_section());
            assert_eq!(opened, on, "a pass's section, {case}");
            assert_eq!(nd::resources_on(&w.e), on, "{case}");
            match nd::create_buffer(&mut w.e, w.dev, b, out) {
                Some(hr) => {
                    assert!(on, "{case}");
                    assert_eq!(hr, D3D_OK);
                    assert!(nd::is_native(&w.e, w.e.mem.u32(out)), "{case}");
                }
                None => assert!(!on, "{case}"),
            }
            // PR 4.3: the textures only with NV_NATIVE_TEXTURES too (unset: off); otherwise made
            // through the device's slot, and not counted as made the old way.
            assert_eq!(nd::textures_on(&w.e), on && textures, "{case}");
            let old_way = |w: &mut BulkWorld| res::native_counts_for_tests(&mut w.e).4[5];
            let before = old_way(&mut w);
            match nd::create_texture(&mut w.e, w.dev, t, out) {
                Some(hr) => {
                    assert!(on && textures, "a texture, {case}");
                    assert_eq!(hr, D3D_OK);
                    assert!(nd::is_native(&w.e, w.e.mem.u32(out)), "{case}");
                }
                None => {
                    assert!(!(on && textures), "a texture, {case}");
                    assert_eq!(nd::make_texture(&mut w.e, w.dev, t, out).u32(), D3D_OK);
                    assert!(!nd::is_native(&w.e, w.e.mem.u32(out)), "{case}");
                    assert_eq!(old_way(&mut w), before, "not the old way, {case}");
                }
            }
        }
        nd::wanted_for_tests(Some(false));
        assert!(
            !default || std::env::var_os("NV_NATIVE_DRAW").is_some(),
            "NV_NATIVE_DRAW unset is off"
        );
        assert!(
            !textures || std::env::var_os("NV_NATIVE_TEXTURES").is_some(),
            "NV_NATIVE_TEXTURES unset is off"
        );
    }

    /// REVIEW-1286 low 1: the log names each caller of an extra scene's, the image space's or a 3D
    /// menu's section once (the pass's function and its caller, from the guest call stack), not
    /// the halves' or the other passes' sections, and not the same caller twice.
    #[test]
    fn each_caller_of_a_scene_an_effect_or_a_menu_is_named_once() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        let open = |w: &mut BulkWorld, pass: Pass, stack: &[u32]| {
            w.e.call_stack.clear();
            w.e.call_stack.extend_from_slice(stack);
            let s = Section::open_as(&mut w.e, pass);
            s.end(&mut w.e);
            w.e.call_stack.clear();
        };
        // TEST DATA, not a capture: callers as the exe's (the Pip-Boy's menu, the chain, the HUD).
        let pipboy = [0x0087_0bd0, 0x0087_5110, 0x00b6_c0d0];
        open(&mut w, Pass::Scene, &pipboy);
        open(&mut w, Pass::Scene, &pipboy);
        open(&mut w, Pass::ImageSpace, &[0x0087_5fd0, 0x00b5_5ac0]);
        open(&mut w, Pass::Menu, &[0x0070_9b40, 0x0077_f0d0]);
        open(&mut w, Pass::Scene, &[0x0077_f0d0, 0x00b6_c0d0]);
        open(&mut w, Pass::Half, &[0x0087_0bd0, 0x00b6_ba20]);
        open(&mut w, Pass::Water, &[0x0087_0bd0, 0x004e_1bc0]);
        open(&mut w, Pass::Menu, &[0x0070_9b40, 0x0077_f0d0]);
        // PR 3.2 (REVIEW-1290 nit 1): the key is the four innermost frames, so a caller that
        // differs only at the third (the interface through `Interface::Click` from the main loop and
        // from the menu frame `0086ff70`, as the route's log names them) is named again; the new
        // kinds are named, the water's late pass is not.
        open(
            &mut w,
            Pass::Interface,
            &[0x0086_a850, 0x0086_e650, 0x0070_28b0, 0x0071_3fb0],
        );
        open(
            &mut w,
            Pass::Interface,
            &[0x0045_3dc0, 0x0086_ff70, 0x0070_28b0, 0x0071_3fb0],
        );
        open(&mut w, Pass::Movie, &[0x00ec_0f20, 0x00ec_1060]);
        open(
            &mut w,
            Pass::Frame,
            &[0x0087_0bd0, 0x0087_3200, 0x0064_26a0],
        );
        open(
            &mut w,
            Pass::Water,
            &[0x0087_0bd0, 0x0087_5e40, 0x00b6_5550],
        );
        let named =
            super::native::named_passes_for_tests(device_ref!(w.e)).expect("a section made");
        assert_eq!(
            named,
            [
                (Pass::Scene, [0x00b6_c0d0, 0x0087_5110, 0x0087_0bd0, 0]),
                (Pass::ImageSpace, [0x00b5_5ac0, 0x0087_5fd0, 0, 0]),
                (Pass::Menu, [0x0077_f0d0, 0x0070_9b40, 0, 0]),
                (Pass::Scene, [0x00b6_c0d0, 0x0077_f0d0, 0, 0]),
                (
                    Pass::Interface,
                    [0x0071_3fb0, 0x0070_28b0, 0x0086_e650, 0x0086_a850]
                ),
                (
                    Pass::Interface,
                    [0x0071_3fb0, 0x0070_28b0, 0x0086_ff70, 0x0045_3dc0]
                ),
                (Pass::Movie, [0x00ec_1060, 0x00ec_0f20, 0, 0]),
                (Pass::Frame, [0x0064_26a0, 0x0087_3200, 0x0087_0bd0, 0]),
            ]
        );
    }

    /// REVIEW-1282 low 1: the log names the callers of the targets set and the copies made inside
    /// world-draw halves (the game code behind the halves' shape of two targets and one copy), the
    /// first three of each for the run; those in the other passes are taken as entries, unnamed.
    #[test]
    fn targets_and_copies_inside_a_half_name_their_callers() {
        use engine_core::native_draw::Pass;
        let mut w = native_world_with_targets();
        let (back, big, small) = (w.targets[0], w.targets[1], w.targets[2]);
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        let named = |w: &BulkWorld| {
            super::native::draws_for_tests(device_ref!(w.e))
                .expect("a section made")
                .2
        };
        // TEST DATA, not a capture: a target swapped, the scene copied, the back buffer set back.
        let shape = |w: &mut BulkWorld| {
            assert_eq!(call(w, 37, &[0, small]), D3D_OK);
            assert_eq!(call(w, 34, &[back, 0, big, 0, 2]), D3D_OK);
            assert_eq!(call(w, 37, &[0, back]), D3D_OK);
        };
        native_drain(&w.log);
        let s = Section::open_as(&mut w.e, Pass::Water);
        shape(&mut w);
        s.end(&mut w.e);
        native_drain(&w.log);
        assert_eq!(named(&w), [0, 0], "the water's: not named");
        for round in 1..=4u8 {
            let s = Section::open(&mut w.e);
            shape(&mut w);
            assert!(native_drain(&w.log).is_empty(), "taken: nothing sent yet");
            s.end(&mut w.e);
            native_drain(&w.log);
            assert_eq!(
                named(&w),
                [(2 * round).min(3), round.min(3)],
                "round {round}"
            );
        }
        let (_, entries) =
            super::native::passes_for_tests(device_ref!(w.e)).expect("a section made");
        assert_eq!(entries[Pass::Half.index()], [8, 0, 0, 4, 0, 0]);
        assert_eq!(entries[Pass::Water.index()], [2, 0, 0, 1, 0, 0]);
    }

    /// REVIEW-1278 low 2: an occlusion query's `BEGIN` and `END` taken by a section (entries of its
    /// packets) count the `END` its answers wait for, as the old way counts it: after the section
    /// both engines have one `END` counted, and `GetData` answers "not in yet" and then the count
    /// the render side posts for that `END`, alike. Without the count, the section's query would
    /// answer "not in yet" for ever.
    #[test]
    fn an_occlusion_query_ended_in_a_section_is_counted_and_answers_as_without_one() {
        let mut old = native_world_with_targets();
        let mut nat = native_world_with_targets();
        let q = nat.queries[0];
        assert_eq!(q, old.queries[0], "the occlusion query, alike");
        let boards: Vec<_> = [&mut old, &mut nat]
            .into_iter()
            .map(|w| {
                super::super::d3d9real::test_forwarded(&mut w.e, q);
                super::super::d3d9real::query_answers_for_tests(&mut w.e, q)
            })
            .collect();
        native_drain(&old.log);
        native_drain(&nat.log);
        let s = Section::open(&mut nat.e);
        for op in [
            NativeOp::Issue(q, 2),
            NativeOp::Call(81, vec![4, 0, 1], vec![]),
            NativeOp::Issue(q, 1),
        ] {
            assert_eq!(native_both(&mut old, &mut nat, &op, "the query"), D3D_OK);
        }
        assert!(native_drain(&nat.log).is_empty(), "taken: nothing sent yet");
        s.end(&mut nat.e);
        let seen = native_seen(&nat.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let order: Vec<&str> = seen[0]
            .trim_start_matches("Packets ")
            .split("; ")
            .filter(|e| e.starts_with("issue") || e.starts_with("draw"))
            .collect();
        let (begin, end) = (format!("issue {q:#x} 2"), format!("issue {q:#x} 1"));
        assert_eq!(order, [begin.as_str(), "draw", end.as_str()], "{seen:?}");
        for w in [&mut old, &mut nat] {
            let ends = super::super::d3d9real::query_ends_for_tests(&mut w.e, q);
            assert_eq!(ends, Some(1), "one END counted");
        }
        let get = |w: &mut BulkWorld| {
            let out = w.scratch + 0x100;
            w.e.mem.set_u32(out, 0);
            let answer = w.e.vcall(q, 4 * 7, &[out, 4, 0]).u32();
            (answer, w.e.mem.u32(out))
        };
        for w in [&mut old, &mut nat] {
            assert_eq!(get(w), (1, 0), "S_FALSE before the render side's count");
        }
        for b in &boards {
            let n = b.ended(q);
            assert_eq!(n, 1);
            b.post(q, n, 42);
        }
        for w in [&mut old, &mut nat] {
            assert_eq!(get(w), (D3D_OK, 42), "the count of that END");
        }
    }

    /// REVIEW-1278 nit 1: a render-target texture's level set as a target in a section, the
    /// program's references to the texture given back, then the set that lets go of the level: that
    /// release would end the texture, so the set goes the old way after the boundary, and the
    /// texture's end comes before it, as without a section (the shadow maps and the water's
    /// reflections are such textures).
    #[test]
    fn a_target_texture_let_go_of_ends_at_the_set_that_lets_go_of_its_level() {
        let mut w = native_world_with_targets();
        let level = w.targets[3];
        let texture = device_ref!(w.e).device_objects.surfaces[&level].container;
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        let refs = |w: &BulkWorld| device_ref!(w.e).device_objects.textures[&texture].references;
        native_drain(&w.log);
        let s = Section::open(&mut w.e);
        let before = refs(&w);
        assert_eq!(call(&mut w, 37, &[1, level]), D3D_OK);
        assert_eq!(
            refs(&w),
            before + 1,
            "the level's texture counted at the call"
        );
        // The program gives back what it holds: the level, then the texture (each a boundary).
        w.e.vcall(level, 8, &[]);
        while refs(&w) > 1 {
            w.e.vcall(texture, 8, &[]);
        }
        assert_eq!(refs(&w), 1, "the target's own reference left");
        assert_eq!(call(&mut w, 37, &[1, 0]), D3D_OK);
        s.end(&mut w.e);
        let seen = native_seen(&w.log);
        let target = format!("target 1={level:#x}");
        assert!(
            seen.iter()
                .any(|c| c.starts_with("Packets") && c.contains(&target)),
            "{seen:?}"
        );
        let destroy = format!("Destroy {texture:#x}");
        let at = seen
            .iter()
            .position(|c| *c == destroy)
            .expect("the texture ended");
        assert_eq!(seen[at + 1..], ["SetRenderTarget"], "{seen:?}");
        assert!(!device_ref!(w.e)
            .device_objects
            .textures
            .contains_key(&texture));
        let (_, _, fallbacks, _, _) =
            super::native::counts_for_tests(device_ref!(w.e)).expect("a section made");
        assert_eq!(fallbacks, 1);
    }

    /// REVIEW-1278 nit 2: the new lighting's marks at JIP's skipped depth clear (the frame's camera
    /// and sun, the sun shadows' frame) are commands outside a section and entries of its packets
    /// inside one, between the draws around them, with nothing sent before the section's end.
    #[test]
    fn the_skipped_depth_clears_words_are_entries_between_the_draws_in_a_section() {
        use engine_core::native_draw::Pass;
        let mut w = native_world();
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        native_drain(&w.log);
        super::super::d3d9real::depth_clear_skipped_sunny_for_tests(&mut w.e);
        let seen = native_seen(&w.log);
        assert_eq!(seen, ["SetTransform", "SetTransform"], "outside: commands");
        let s = Section::open(&mut w.e);
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        super::super::d3d9real::depth_clear_skipped_sunny_for_tests(&mut w.e);
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        assert!(
            native_drain(&w.log).is_empty(),
            "nothing sent before the end"
        );
        s.end(&mut w.e);
        let seen = native_seen(&w.log);
        assert_eq!(seen.len(), 1, "{seen:?}");
        let order: Vec<&str> = seen[0]
            .trim_start_matches("Packets ")
            .split("; ")
            .filter(|e| e.starts_with("draw") || e.starts_with("words"))
            .collect();
        assert_eq!(
            order,
            ["draw", "words NVAO", "words NVSS", "draw"],
            "{seen:?}"
        );
        let (_, entries) =
            super::native::passes_for_tests(device_ref!(w.e)).expect("a section made");
        assert_eq!(entries[Pass::Half.index()], [0, 0, 0, 0, 0, 2], "two words");
    }

    /// A state a section sets back to what the render side's native block holds, after the calls
    /// between sections set another (the Direct3D 9 side's block and the model alone), is sent
    /// all the same: the render side's hand-over gives the Direct3D 9 side's block the section's
    /// value (the model's too), so a draw after the section sees it.
    #[test]
    fn a_state_set_back_to_what_the_native_block_holds_is_sent_again() {
        let mut w = native_world();
        let mut sim = native_sim(&mut w);
        let call =
            |w: &mut BulkWorld, slot: u32, args: &[u32]| w.e.vcall(w.dev, 4 * slot, args).u32();
        for (section, value) in [(true, 2), (false, 1), (true, 2)] {
            let s = section.then(|| Section::open(&mut w.e));
            assert_eq!(call(&mut w, 57, &[7, value]), D3D_OK);
            assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
            if let Some(s) = s {
                s.end(&mut w.e);
            }
        }
        assert_eq!(call(&mut w, 81, &[4, 0, 1]), D3D_OK);
        let bytes = native_drain(&w.log);
        let packets: Vec<String> = native_seen_in(&bytes)
            .into_iter()
            .filter(|c| c.starts_with("Packets"))
            .collect();
        assert_eq!(packets.len(), 2, "{packets:?}");
        assert!(packets[1].contains("rs 7=2"), "{packets:?}");
        native_cmds(&bytes, |cmd| sim.take(cmd));
        let Some(SimSeen::Draw { block, .. }) = sim.seen.last() else {
            panic!("a draw last")
        };
        assert_eq!(block.rs.get(&7), Some(&2), "the draw after the section");
    }

    /// Calls a section cannot take as the model would go the old way after the boundary, and its
    /// next taken call loads everything again: a draw from memory without a stride (the model
    /// answers it, stream 0 keeping its buffer with no offset or stride), as on an engine without
    /// the section. Calls the model refuses the section refuses as the model does, without going
    /// the old way.
    #[test]
    fn calls_a_section_cannot_take_go_the_old_way() {
        let mut old = native_world();
        let mut nat = native_world();
        let vb = nat.vertex[0];
        native_drain(&nat.log);
        let counts =
            |w: &BulkWorld| super::native::counts_for_tests(device_ref!(w.e)).expect("a section");
        let s = Section::open(&mut nat.e);
        let state = NativeOp::Call(57, vec![7, 2], vec![]);
        assert_eq!(native_both(&mut old, &mut nat, &state, "a state"), D3D_OK);
        let up = NativeOp::Call(83, vec![4, 1, NATIVE_IN, 0], vec![0; 48]);
        let answer = native_both(&mut old, &mut nat, &up, "no stride");
        assert_eq!(answer, D3DERR_INVALIDCALL);
        let (reload, _, fallbacks, ..) = counts(&nat);
        assert_eq!((reload, fallbacks), (2, 1));
        let seen = native_seen(&nat.log);
        assert!(seen.len() == 1 && seen[0].contains("rs 7=2"), "{seen:?}");
        let refused = [
            NativeOp::Call(67, vec![8, 1, 0], vec![]),
            NativeOp::Call(100, vec![0, nat.textures[0], 0, 16], vec![]),
            NativeOp::Call(94, vec![250, NATIVE_IN, 8], vec![0; 128]),
        ];
        for op in &refused {
            let answer = native_both(&mut old, &mut nat, op, "refused");
            assert_eq!(answer, D3DERR_INVALIDCALL, "{op:?}");
        }
        let draw = NativeOp::Call(81, vec![4, 0, 1], vec![]);
        assert_eq!(native_both(&mut old, &mut nat, &draw, "a draw"), D3D_OK);
        assert_eq!(counts(&nat).2, 1, "refused calls stay in the section");
        s.end(&mut nat.e);
        let seen = native_seen(&nat.log);
        let want = format!("stream 0={vb:#x},0,0");
        assert!(seen.len() == 1 && seen[0].contains(&want), "{seen:?}");
        assert!(native_model(&mut old.e, old.dev) == native_model(&mut nat.e, nat.dev));
    }

    // ---- A section's calls taken at the device entry (`engine_core::real_threads`) ------------

    /// One engine's run of [`entry_run`].
    struct EntryRun {
        /// Each call's answer (a read's word after it).
        answers: Vec<u32>,
        /// The stream's commands.
        commands: Vec<Vec<u8>>,
        /// The model after the section.
        model: Vec<u32>,
        /// The calls the device entry took.
        taken: u64,
        /// Of those, the ones written straight into the section.
        direct: u64,
        /// With the check on: the ones checked against the taking function, the declines of the
        /// direct writes checked to change nothing, and those that differed.
        checked: u64,
        declined: u64,
        differed: u64,
    }

    /// A world of [`native_world`] with real threads, its half holding the device lock as in play,
    /// through `steps` generated calls (seed `seed`) inside a section, made as the typed draw code
    /// makes them (the device functions of `engine_core::real_threads`, and on a coin flip the same
    /// call through `device_vcall` with its words): every slot a section takes, refused ones among
    /// them, a clip plane (no section takes it: a boundary) and a render state read between; then
    /// each kind of binding letting go for good of an object the program released while bound. The
    /// device entry's taking of them on or off (`entry`), and its direct writes into the section
    /// (`direct`), and those writes checked against the layer's taking functions instead (`check`:
    /// `NV_NATIVE_DRAW_CHECK`).
    fn entry_run(entry: bool, direct: bool, check: bool, seed: u64, steps: u32) -> EntryRun {
        use engine_core::real_threads as rt;
        let mut w = native_world();
        let dev = w.dev;
        let data = w.e.mem.alloc(16 * 64);
        for i in 0..4 * 64 {
            let word = [0, 0x3f80_0000, 7, 0xbf80_0000][(i % 7 % 4) as usize];
            w.e.mem.set_u32(data + 4 * i, word);
        }
        let out = w.e.mem.alloc(16);
        let rect = w.e.mem.alloc(24);
        rt::start(&mut w.e).expect("real threads on");
        rt::force_direct_for_tests();
        engine_core::native_draw::entry_for_tests(entry);
        engine_core::native_draw::direct_for_tests(direct);
        engine_core::native_draw::check_for_tests(check);
        native_drain(&w.log);
        let before = rt::native_entry_calls();
        let stack = w.e.call_stack.len();
        assert!(rt::direct_begin(&w.e));
        let s = Section::open(&mut w.e);
        assert!(in_section());
        // xorshift64*: the same calls for both engines.
        let mut state = seed | 1;
        let mut next = move |n: u32| -> u32 {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            ((state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) % u64::from(n.max(1))) as u32
        };
        let (shaders, decls) = (w.shaders.clone(), w.declarations.clone());
        let (textures, vertex, index) = (w.textures.clone(), w.vertex.clone(), w.index.clone());
        let mut answers = Vec::new();
        for _ in 0..steps {
            let e = &mut w.e;
            let v = [0, 1, 2, 0x3f80_0000][next(4) as usize];
            // The same call through `device_vcall` with its words (the entry's arms by slot).
            let words = next(2) == 0;
            let ret = match next(19) {
                0 => {
                    let state = next(210);
                    if words {
                        rt::device_vcall(e, dev, 0xe4, &[state, v])
                    } else {
                        rt::device_set_render_state(e, dev, state, v)
                    }
                }
                1 => {
                    let (stage, kind) = (next(10), 1 + next(32));
                    if words {
                        rt::device_vcall(e, dev, 0x10c, &[stage, kind, v])
                    } else {
                        rt::device_set_stage_state(e, dev, stage, kind, v)
                    }
                }
                2 => {
                    let sampler = [0, 1, 15, 16, 256][next(5) as usize];
                    let kind = 1 + next(13);
                    if words {
                        rt::device_vcall(e, dev, 0x114, &[sampler, kind, v])
                    } else {
                        rt::device_set_sampler_state(e, dev, sampler, kind, v)
                    }
                }
                3 => {
                    let t = [0, textures[next(6) as usize]][usize::from(next(8) != 0)];
                    let sampler = [0, 1, 16][next(3) as usize];
                    if words {
                        rt::device_vcall(e, dev, 0x104, &[sampler, t])
                    } else {
                        rt::device_set_texture(e, dev, sampler, t)
                    }
                }
                4 => {
                    let b = [vertex[next(4) as usize], index[0]][usize::from(next(8) == 0)];
                    let (stream, offset) = (next(17), 4 * next(2));
                    if words {
                        rt::device_vcall(e, dev, 0x190, &[stream, b, offset, 16])
                    } else {
                        rt::device_set_stream_source(e, dev, stream, b, offset, 16)
                    }
                }
                5 => {
                    let (kind, start, count) = (1 + next(6), next(4), 1 + next(3));
                    if words {
                        rt::device_vcall(e, dev, 0x144, &[kind, start, count])
                    } else {
                        rt::device_draw_primitive(e, dev, kind, start, count)
                    }
                }
                6 => {
                    let (kind, start) = (2 + next(5), next(3));
                    if words {
                        rt::device_vcall(e, dev, 0x148, &[kind, 0, 0, 4, start, 1])
                    } else {
                        rt::device_draw_indexed_primitive(e, dev, kind, 0, 0, 4, start, 1)
                    }
                }
                7 => {
                    let slot = [0x178, 0x1b4, 0x180, 0x188, 0x1bc, 0x1c4][next(6) as usize];
                    let (start, at, count) = (next(260), data + 16 * next(8), 1 + next(4));
                    if words {
                        rt::device_vcall(e, dev, slot, &[start, at, count])
                    } else {
                        rt::device_set_constants(e, dev, slot, start, at, count)
                    }
                }
                8..=12 => {
                    let (slot, object) = match next(5) {
                        0 => (
                            0x170,
                            [0, shaders[0].1, shaders[1].1, shaders[2].1][next(4) as usize],
                        ),
                        1 => (
                            0x1ac,
                            [0, shaders[2].1, shaders[3].1, shaders[0].1][next(4) as usize],
                        ),
                        2 => (0x15c, decls[next(2) as usize]),
                        3 => (0x164, [0x142, 0x102][next(2) as usize]),
                        _ => (0x1a0, [index[0], index[1], vertex[0]][next(3) as usize]),
                    };
                    if words {
                        rt::device_vcall(e, dev, slot, &[object])
                    } else {
                        rt::device_set_binding(e, dev, slot, object)
                    }
                }
                13 => {
                    let size = [1, 2, 100_000][next(3) as usize];
                    for (i, x) in [0, 0, size, 1, 0, 0x3f80_0000].into_iter().enumerate() {
                        e.mem.set_u32(rect + 4 * i as u32, x);
                    }
                    rt::device_vcall(e, dev, 0xbc, &[[rect, 0][usize::from(next(8) == 0)]])
                }
                14 => {
                    for (i, x) in [0, 0, 1 + next(4), 1 + next(4)].into_iter().enumerate() {
                        e.mem.set_u32(rect + 4 * i as u32, x);
                    }
                    rt::device_vcall(e, dev, 0x12c, &[rect])
                }
                15 => {
                    let kind = [2, 3, 256, 0][next(4) as usize];
                    let matrix = [data + 16 * next(8), 0][usize::from(next(8) == 0)];
                    if words {
                        rt::device_vcall(e, dev, 0xb0, &[kind, matrix])
                    } else {
                        rt::device_set_transform(e, dev, kind, matrix)
                    }
                }
                16 => {
                    // A draw from memory leaves stream 0 empty: bound again after it (a draw
                    // without stream 0 is one the model does not provide).
                    let r =
                        rt::device_vcall(e, dev, 0x14c, &[4, 1, data, [0, 16][next(2) as usize]]);
                    answers.push(r.u32());
                    rt::device_set_stream_source(e, dev, 0, vertex[0], 0, 16)
                }
                17 => rt::device_vcall(e, dev, 0xdc, &[next(8), data]),
                _ => {
                    // A read of a state set first (the model provides no default for one never set).
                    let s = [7, 22, 27][next(3) as usize];
                    answers.push(rt::device_set_render_state(e, dev, s, v).u32());
                    let r = rt::device_vcall(e, dev, 0xe8, &[s, out]);
                    answers.push(e.mem.u32(out));
                    r
                }
            };
            answers.push(ret.u32());
        }
        // Each kind of binding lets go for good of an object the program released while it was
        // bound there alone: its end (and the boundary that makes) goes the layer's function's way.
        // A taken render state between the release (a boundary) and the unbinding loads the
        // section again, so the unbinding finds it loaded.
        let e = &mut w.e;
        for sampler in [1, 16] {
            answers.push(rt::device_set_texture(e, dev, sampler, 0).u32());
        }
        for stream in 1..16 {
            answers.push(rt::device_set_stream_source(e, dev, stream, 0, 0, 0).u32());
        }
        let ends: [(u32, u32, u32, u32); 6] = [
            (0x104, 0, textures[5], textures[0]),
            (0x190, 0, vertex[3], vertex[0]),
            (0x1a0, 0, index[1], index[0]),
            (0x170, 0, shaders[1].1, shaders[0].1),
            (0x1ac, 0, shaders[3].1, shaders[2].1),
            (0x15c, 0, decls[1], decls[0]),
        ];
        for (slot, at, object, then) in ends {
            let bind = |e: &mut Engine, object: u32| match slot {
                0x104 => rt::device_set_texture(e, dev, at, object),
                0x190 => rt::device_set_stream_source(e, dev, at, object, 0, 16),
                _ => rt::device_set_binding(e, dev, slot, object),
            };
            answers.push(bind(e, object).u32());
            answers.push(e.vcall(object, 8, &[]).u32());
            answers.push(rt::device_set_render_state(e, dev, 7, slot).u32());
            answers.push(bind(e, then).u32());
            let o = &device_ref!(e).device_objects;
            let lives = if slot == 0x104 {
                o.textures.contains_key(&object)
            } else {
                o.resources.objects.contains_key(&object)
            };
            assert!(!lives, "{object:#x} ended (slot {slot:#x})");
        }
        s.end(&mut w.e);
        rt::direct_end();
        // Every call taken at the entry left the lock's depth and the call stack as it found them.
        assert!(
            !rt::device_lock_held(&w.e),
            "the device lock given back after the half"
        );
        assert_eq!(
            w.e.call_stack.len(),
            stack,
            "the call stack as before the half"
        );
        let (direct_writes, (checked, declined, differed)) = {
            let _device = rt::device_guard(&w.e);
            let state = device_ref!(w.e);
            (
                super::native::direct_writes_for_tests(state),
                super::native::checks_for_tests(state),
            )
        };
        let taken = rt::native_entry_calls() - before + direct_writes + checked;
        assert_eq!(
            direct_writes + checked > 200,
            direct && entry,
            "direct writes: {direct_writes}, checked: {checked}"
        );
        assert_eq!(direct_writes == 0, check || !direct || !entry);
        engine_core::native_draw::entry_for_tests(true);
        engine_core::native_draw::direct_for_tests(true);
        engine_core::native_draw::check_for_tests(false);
        let model = {
            let _device = rt::device_guard(&w.e);
            native_model(&mut w.e, dev)
        };
        EntryRun {
            answers,
            commands: native_drain(&w.log),
            model,
            taken,
            direct: direct_writes,
            checked,
            declined,
            differed,
        }
    }

    /// With real threads and the half holding the device lock, a section's calls taken at the
    /// device entry answer, send and leave the model exactly as the same calls through the layer's
    /// functions: over generated calls of every slot a section takes (refused ones, boundaries and
    /// reads between, objects ending), the same answers, the same commands byte for byte and the
    /// same model; the same again with the direct writes into the section (PR 1.2) on; and again
    /// with those writes checked call by call against the taking functions (`NV_NATIVE_DRAW_CHECK`):
    /// every one of them checked, none different.
    #[test]
    fn a_section_takes_calls_at_the_device_entry_as_the_layer_does() {
        let _watchdog = Watchdog::new(300);
        entry_step("the generated calls");
        for seed in [3, 0x9e37_79b9_7f4a_7c15, 0x00c0_ffee] {
            let usual = entry_run(false, false, false, seed, 1500);
            let entry = entry_run(true, false, false, seed, 1500);
            // The check first: a direct write unlike its taking function is named here, before
            // the run that keeps what the direct writes did.
            let checked = entry_run(true, true, true, seed, 1500);
            assert_eq!(
                checked.differed, 0,
                "direct writes unlike the taking function (seed {seed:#x}): see the log"
            );
            let direct = entry_run(true, true, false, seed, 1500);
            assert_eq!(
                direct.taken, entry.taken,
                "taken at the entry, seed {seed:#x}"
            );
            // The rest: refusals, and the calls after a boundary or a fallback (a load due).
            assert!(
                direct.direct * 5 > direct.taken * 2,
                "taken calls written straight in: {} of {}",
                direct.direct,
                direct.taken
            );
            for (run, name) in [
                (&entry, "entry"),
                (&direct, "direct"),
                (&checked, "checked"),
            ] {
                assert_eq!(
                    run.answers, usual.answers,
                    "answers, {name}, seed {seed:#x}"
                );
                assert!(
                    run.commands == usual.commands,
                    "the commands differ, {name}, seed {seed:#x}"
                );
                assert!(
                    run.model == usual.model,
                    "the model differs, {name}, seed {seed:#x}"
                );
            }
            assert_eq!(usual.taken, 0, "nothing taken at the entry with it off");
            assert!(entry.taken > 1000, "taken at the entry: {}", entry.taken);
            assert_eq!(
                (checked.checked, checked.differed, checked.taken),
                (direct.direct, 0, direct.taken),
                "every direct write checked, none different (seed {seed:#x})"
            );
            // The declines checked to change nothing: at least the six objects let go of for
            // good at the end and the six loads after their releases.
            assert!(
                checked.declined >= 12,
                "declines checked: {} (seed {seed:#x})",
                checked.declined
            );
            assert!(usual.answers.contains(&D3DERR_INVALIDCALL));
            assert!(usual.commands.len() > 10, "{}", usual.commands.len());
        }
        // Here, not in tests of their own: the entry's switches are the process's.
        entry_step("a slot registered over");
        entry_leaves_a_slot_registered_over();
        let usual = entry_looks_again(false);
        let taken = entry_looks_again(true);
        assert_eq!(taken.0, usual.0, "answers through the changes");
        assert!(
            taken.1 == usual.1,
            "the commands differ through the changes"
        );
        assert!(taken.2 == usual.2, "the model differs through the changes");
        entry_step("another thread's calls in a half");
        let (w, setup) = another_threads_calls_in_a_half();
        entry_step("another thread's section and main's half");
        let w = another_threads_section_and_main_s_half(w, setup);
        entry_step("a native object counted without the device lock held");
        let w = a_native_count_takes_the_device_lock(w);
        entry_step("another thread unwound out of its section");
        another_thread_unwound_out_of_its_section(w);
    }

    /// A slot that a mod's function is registered over, or whose vtable word a mod replaced, goes
    /// the usual way inside a section too, with the device entry's taking and its direct writes on:
    /// the entry takes only the layer's own functions (the writer's and [`native_own`]'s), so the
    /// mod's function answers. A slot written straight in under the current registrations whose
    /// vtable word is then replaced with no registration between (the word is compared at every
    /// call); then each of the typed draw code's device functions and `device_vcall` over
    /// registered slots and a replaced word, also once this thread has seen the registrations.
    fn entry_leaves_a_slot_registered_over() {
        use engine_core::real_threads as rt;
        fn mods(_: &mut Engine, _: &[u32]) -> crate::Ret {
            crate::abi::RetVal::into_ret(0x1234u32)
        }
        let mut w = native_world();
        let dev = w.dev;
        rt::start(&mut w.e).expect("real threads on");
        rt::force_direct_for_tests();
        engine_core::native_draw::entry_for_tests(true);
        engine_core::native_draw::direct_for_tests(true);
        let data = w.e.mem.alloc(64);
        let vtable = w.e.mem.u32(dev);
        let slot_at = |e: &Engine, slot: u32| e.mem.u32(vtable.wrapping_add(slot));
        let direct = |e: &Engine| {
            let _device = rt::device_guard(e);
            super::native::direct_writes_for_tests(device_ref!(e))
        };
        let taken = |e: &Engine| rt::native_entry_calls() + direct(e);
        native_drain(&w.log);
        assert!(rt::direct_begin(&w.e));
        let s = Section::open(&mut w.e);
        assert!(in_section());
        // The half's first call takes the device lock and keeps it (as in play): the usual way.
        assert_eq!(
            rt::device_vcall(&mut w.e, dev, 0x164, &[0x102]).u32(),
            D3D_OK
        );
        let before = taken(&w.e);
        assert_eq!(
            rt::device_vcall(&mut w.e, dev, 0x164, &[0x142]).u32(),
            D3D_OK
        );
        assert_eq!(taken(&w.e), before + 1, "a slot still the layer's is taken");
        // Each kind of direct write engages: one call of each, each written straight in.
        {
            let e = &mut w.e;
            let (tex, vb, ib, decl) = (w.textures[1], w.vertex[1], w.index[1], w.declarations[1]);
            let (vs, ps) = (w.shaders[1].1, w.shaders[3].1);
            let kinds: [(&str, &dyn Fn(&mut Engine) -> crate::Ret); 19] = [
                ("transform", &|e| {
                    rt::device_set_transform(e, dev, 256, data)
                }),
                ("render state", &|e| {
                    rt::device_set_render_state(e, dev, 7, 1)
                }),
                ("stage state", &|e| {
                    rt::device_set_stage_state(e, dev, 0, 1, 2)
                }),
                ("sampler state", &|e| {
                    rt::device_set_sampler_state(e, dev, 0, 5, 2)
                }),
                ("texture", &|e| rt::device_set_texture(e, dev, 0, tex)),
                ("stream source", &|e| {
                    rt::device_set_stream_source(e, dev, 0, vb, 0, 16)
                }),
                ("FVF", &|e| rt::device_set_binding(e, dev, 0x164, 0x142)),
                ("declaration", &|e| {
                    rt::device_set_binding(e, dev, 0x15c, decl)
                }),
                ("vertex shader", &|e| {
                    rt::device_set_binding(e, dev, 0x170, vs)
                }),
                ("indices", &|e| rt::device_set_binding(e, dev, 0x1a0, ib)),
                ("pixel shader", &|e| {
                    rt::device_set_binding(e, dev, 0x1ac, ps)
                }),
                ("vertex F", &|e| {
                    rt::device_set_constants(e, dev, 0x178, 0, data, 1)
                }),
                ("vertex I", &|e| {
                    rt::device_set_constants(e, dev, 0x180, 0, data, 1)
                }),
                ("vertex B", &|e| {
                    rt::device_set_constants(e, dev, 0x188, 0, data, 1)
                }),
                ("pixel F", &|e| {
                    rt::device_set_constants(e, dev, 0x1b4, 0, data, 1)
                }),
                ("pixel I", &|e| {
                    rt::device_set_constants(e, dev, 0x1bc, 0, data, 1)
                }),
                ("pixel B", &|e| {
                    rt::device_set_constants(e, dev, 0x1c4, 0, data, 1)
                }),
                ("draw", &|e| rt::device_draw_primitive(e, dev, 4, 0, 1)),
                ("indexed draw", &|e| {
                    rt::device_draw_indexed_primitive(e, dev, 4, 0, 0, 4, 0, 1)
                }),
            ];
            for (kind, call) in kinds {
                let d = direct(e);
                assert_eq!(call(e).u32(), D3D_OK, "{kind}");
                assert_eq!(direct(e), d + 1, "{kind} written straight in");
            }
        }
        // A mod's function registered elsewhere, and seen: then SetRenderState written straight in
        // under the new registrations.
        let elsewhere = 0x7e0e_0000;
        w.e.register(elsewhere, mods);
        assert_eq!(
            rt::device_vcall(&mut w.e, dev, 0x164, &[0x102]).u32(),
            D3D_OK
        );
        let d0 = direct(&w.e);
        assert_eq!(
            rt::device_set_render_state(&mut w.e, dev, 7, 0).u32(),
            D3D_OK
        );
        assert_eq!(direct(&w.e), d0 + 1, "SetRenderState written straight in");
        // That slot's vtable word replaced with no registration between: the mod's function answers.
        let word = slot_at(&w.e, 0xe4);
        w.e.mem.set_u32(vtable.wrapping_add(0xe4), elsewhere);
        let t0 = taken(&w.e);
        assert_eq!(
            rt::device_set_render_state(&mut w.e, dev, 7, 1).u32(),
            0x1234,
            "a replaced word"
        );
        assert_eq!(
            rt::device_vcall(&mut w.e, dev, 0xe4, &[7, 1]).u32(),
            0x1234,
            "a replaced word (by its words)"
        );
        assert_eq!(taken(&w.e), t0, "a replaced word is not taken");
        w.e.mem.set_u32(vtable.wrapping_add(0xe4), word);
        // SetFVF's word replaced, and a mod's function registered over the other slots the typed
        // draw code's device functions call.
        w.e.mem.set_u32(vtable.wrapping_add(0x164), elsewhere);
        let (tex, vb) = (w.textures[0], w.vertex[0]);
        for slot in [
            0xb0, 0xe4, 0x104, 0x10c, 0x114, 0x144, 0x148, 0x15c, 0x170, 0x178, 0x180, 0x190,
            0x1a0, 0x1ac, 0x1b4,
        ] {
            let at = slot_at(&w.e, slot);
            w.e.register(at, mods);
        }
        let (decl, vs, ps, ib) = (
            w.declarations[0],
            w.shaders[0].1,
            w.shaders[2].1,
            w.index[0],
        );
        let t1 = taken(&w.e);
        for round in 0..2 {
            let e = &mut w.e;
            let answers = [
                rt::device_vcall(e, dev, 0x164, &[0x142]),
                rt::device_set_render_state(e, dev, 7, 1),
                rt::device_set_texture(e, dev, 0, tex),
                rt::device_set_stage_state(e, dev, 0, 1, 2),
                rt::device_set_sampler_state(e, dev, 0, 5, 2),
                rt::device_draw_primitive(e, dev, 4, 0, 1),
                rt::device_draw_indexed_primitive(e, dev, 4, 0, 0, 4, 0, 1),
                rt::device_set_vertex_constants(e, dev, 0, data, 1),
                rt::device_set_stream_source(e, dev, 0, vb, 0, 16),
                rt::device_set_pixel_constants(e, dev, 0, data, 1),
                rt::device_vcall(e, dev, 0x15c, &[decl]),
                rt::device_set_binding(e, dev, 0x15c, decl),
                rt::device_set_binding(e, dev, 0x170, vs),
                rt::device_set_binding(e, dev, 0x1ac, ps),
                rt::device_set_binding(e, dev, 0x1a0, ib),
                rt::device_set_transform(e, dev, 256, data),
                rt::device_set_constants(e, dev, 0x180, 0, data, 1),
            ]
            .map(|r| r.u32());
            assert_eq!(
                answers, [0x1234; 17],
                "the mods' functions answer (round {round})"
            );
        }
        assert_eq!(
            taken(&w.e),
            t1,
            "nothing a mod replaced or registered over is taken"
        );
        s.end(&mut w.e);
        rt::direct_end();
        assert!(!rt::device_lock_held(&w.e), "the device lock given back");
    }

    /// Where the device entry's tests with other threads are ([`entry_step`]), for [`Watchdog`].
    static ENTRY_STEP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

    /// The device entry's test is at `step` now (named by [`Watchdog`] if it never ends).
    fn entry_step(step: impl Into<String>) {
        *ENTRY_STEP.lock().unwrap_or_else(|p| p.into_inner()) = step.into();
    }

    /// A test with other threads that cannot hang a run: unless dropped (the test ended, passed or
    /// failed) within its limit, the process ends with a failure, naming the step it was at
    /// ([`entry_step`]).
    struct Watchdog(std::sync::Arc<std::sync::atomic::AtomicBool>);

    impl Watchdog {
        fn new(seconds: u64) -> Watchdog {
            use std::sync::atomic::Ordering::SeqCst;
            let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let seen = std::sync::Arc::clone(&done);
            std::thread::spawn(move || {
                let until = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
                while !seen.load(SeqCst) {
                    if std::time::Instant::now() > until {
                        let step = ENTRY_STEP.lock().unwrap_or_else(|p| p.into_inner()).clone();
                        // Straight to the process's standard error: a test's captured output goes
                        // with the process.
                        let line = format!(
                            "a device entry test still runs after {seconds} s, at: {step}\n"
                        );
                        let _ = std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes());
                        std::process::exit(101);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            });
            Watchdog(done)
        }
    }

    impl Drop for Watchdog {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// The way one call inside a section went ([`entry_way`]).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Way {
        /// Written straight into the section (`native_draw::Direct`).
        Direct,
        /// Through the layer's function at the device entry.
        Entry,
        /// The usual way (the device entry did not take it).
        Usual,
    }

    /// The calls written straight into `e`'s section so far, and those made through the layer's
    /// function at the device entry.
    fn entry_counts(e: &Engine) -> (u64, u64) {
        let _device = engine_core::real_threads::device_guard(e);
        (
            super::native::direct_writes_for_tests(device_ref!(e)),
            engine_core::real_threads::native_entry_calls(),
        )
    }

    /// `call` on `e`: its answer and the way it went.
    fn entry_way(e: &mut Engine, call: impl FnOnce(&mut Engine) -> crate::Ret) -> (u32, Way) {
        let before = entry_counts(e);
        let answer = call(e).u32();
        let after = entry_counts(e);
        let way = match (after.0 - before.0, after.1 - before.1) {
            (1, 0) => Way::Direct,
            (0, 1) => Way::Entry,
            (0, 0) => Way::Usual,
            other => panic!("one call counted as {other:?}"),
        };
        (answer, way)
    }

    /// Each condition the device entry looks at once a half ([`engine_core::real_threads`]'s
    /// `READY`) changed in the middle of a half, and the calls after it: with the device entry on
    /// (`on`), each goes the way the change calls for, and every answer, command and the model are
    /// those of the same calls with it off (the caller compares the two runs). In turn: a thread
    /// that waits for the device lock (the half gives its hold up at the next call, for the rest of
    /// the half: no call is taken after it, and the lock is not held between calls); the kernel
    /// lock given back for pure work (a wait does the same), which gives the hold back (another
    /// thread takes the device lock meanwhile; the next call takes the hold again, the one after is
    /// written straight in); the recorder turned on (no call taken while it notes them) and off; a
    /// `Reset` (a call the entry does not take: the next set loads the section again through the
    /// layer's function, then straight in again); the device's vtable moved to a copy (its words
    /// the layer's: straight in) and one word of the copy replaced (that slot the usual way, the
    /// others straight in); and a registration over a slot by another thread while this one keeps
    /// its hold (seen at the next call: the mod's function answers there). After each section's
    /// end, one call before the half's end (the usual way: the section's end looked again).
    fn entry_looks_again(on: bool) -> (Vec<u32>, Vec<Vec<u8>>, Vec<u32>) {
        use engine_core::real_threads as rt;
        use Way::{Direct, Entry, Usual};
        fn mods(_: &mut Engine, _: &[u32]) -> crate::Ret {
            crate::abi::RetVal::into_ret(0x1234u32)
        }
        let mut w = native_world();
        let dev = w.dev;
        let (tex, vb, ib, decl) = (
            w.textures.clone(),
            w.vertex[0],
            w.index[0],
            w.declarations[0],
        );
        rt::start(&mut w.e).expect("real threads on");
        rt::force_direct_for_tests();
        engine_core::native_draw::entry_for_tests(on);
        engine_core::native_draw::direct_for_tests(on);
        native_drain(&w.log);
        let mut answers = Vec::new();
        // A call, the way it must go with the entry on (always the usual way with it off).
        let mut go =
            |e: &mut Engine, want: Way, at: &str, call: &dyn Fn(&mut Engine) -> crate::Ret| {
                let (answer, way) = entry_way(e, call);
                assert_eq!(way, if on { want } else { Usual }, "{at}");
                answers.push(answer);
                answer
            };
        let state = |v: u32| move |e: &mut Engine| rt::device_set_render_state(e, dev, 7, v);
        let half = |e: &mut Engine| {
            assert!(rt::direct_begin(e));
            let s = Section::open(e);
            assert!(in_section());
            s
        };
        let end = |e: &mut Engine, s: Section| {
            s.end(e);
            // Between the section's end and the half's (nothing runs there in the game): the
            // section's end looked again, so the usual way (the answer is the mod's after the
            // registration over the slot).
            assert_eq!(
                entry_way(e, state(0x77)).1,
                Usual,
                "after the section's end"
            );
            rt::direct_end();
            assert!(
                !rt::device_lock_held(e),
                "the device lock given back after the half"
            );
        };
        let taker = |e: &Engine| rt::device_taker_for_tests(e).expect("real threads");
        let wait = std::time::Duration::from_secs(5);

        entry_step(format!("a waiting thread (entry on {on})"));
        // A thread waits for the device lock.
        let s = half(&mut w.e);
        go(
            &mut w.e,
            Usual,
            "the half's first call takes the hold",
            &state(1),
        );
        go(&mut w.e, Direct, "then straight in", &state(2));
        let (got, other) = taker(&w.e);
        assert!(rt::device_waited_for_tests(&w.e), "the other thread waits");
        go(&mut w.e, Usual, "a thread waits: the usual way", &state(3));
        got.recv_timeout(wait)
            .expect("the waiting thread got the lock");
        other.join().expect("the other thread");
        assert!(
            !rt::direct_holds() && !rt::device_lock_held(&w.e),
            "given up for the half"
        );
        go(&mut w.e, Usual, "after the hold went", &state(4));
        go(&mut w.e, Usual, "after the hold went", &|e| {
            rt::device_set_texture(e, dev, 0, tex[1])
        });
        assert!(!rt::device_lock_held(&w.e), "not held between calls");
        end(&mut w.e, s);

        entry_step(format!("the kernel lock given back (entry on {on})"));
        // The kernel lock given back for pure work, as a wait does.
        let s = half(&mut w.e);
        go(&mut w.e, Usual, "the half's first call", &state(5));
        go(&mut w.e, Direct, "straight in", &state(6));
        let taken_meanwhile = rt::without_kernel_lock(&w.e, || {
            let (got, other) = taker(&w.e);
            let got = got.recv_timeout(wait).is_ok();
            // Joined only once it had the lock (bounded): otherwise the test fails below.
            if got {
                other.join().expect("the other thread");
            }
            got
        });
        assert!(
            taken_meanwhile,
            "another thread took the device lock meanwhile"
        );
        assert!(!rt::direct_holds(), "the hold given back");
        go(&mut w.e, Usual, "the hold taken again", &state(7));
        assert!(rt::direct_holds());
        go(&mut w.e, Direct, "straight in again", &state(8));
        end(&mut w.e, s);

        entry_step(format!("the recorder (entry on {on})"));
        // The recorder.
        let s = half(&mut w.e);
        go(&mut w.e, Usual, "the half's first call", &state(9));
        go(&mut w.e, Direct, "straight in", &state(10));
        rt::device_record_begin();
        go(&mut w.e, Usual, "noted by the recorder", &state(11));
        go(&mut w.e, Usual, "noted by the recorder", &|e| {
            rt::device_set_texture(e, dev, 0, tex[2])
        });
        assert_eq!(rt::device_record_end().len(), 2, "both calls noted");
        go(
            &mut w.e,
            Direct,
            "the recorder off: straight in",
            &state(12),
        );
        end(&mut w.e, s);

        entry_step(format!("a Reset (entry on {on})"));
        // A `Reset`, then the scene and the bindings again.
        let present = w.e.mem.alloc(PRESENT_SIZE);
        for i in 0..PRESENT_SIZE / 4 {
            w.e.mem.set_u32(present + 4 * i, 0);
        }
        for (field, value) in [
            (PP_WIDTH, 640),
            (PP_HEIGHT, 480),
            (PP_WINDOW, 0x11c),
            (PP_WINDOWED, 1),
        ] {
            w.e.mem.set_u32(present + field, value);
        }
        let s = half(&mut w.e);
        go(&mut w.e, Usual, "the half's first call", &state(13));
        go(&mut w.e, Direct, "straight in", &state(14));
        let reset = go(&mut w.e, Usual, "Reset", &|e| {
            rt::device_vcall(e, dev, 0x40, &[present])
        });
        assert_eq!(reset, D3D_OK, "the Reset");
        go(&mut w.e, Usual, "BeginScene", &|e| {
            rt::device_vcall(e, dev, 0xa4, &[])
        });
        go(&mut w.e, Entry, "the section loaded again", &|e| {
            rt::device_set_stream_source(e, dev, 0, vb, 0, 16)
        });
        go(&mut w.e, Direct, "then straight in", &|e| {
            rt::device_set_binding(e, dev, 0x15c, decl)
        });
        go(&mut w.e, Direct, "then straight in", &|e| {
            rt::device_set_binding(e, dev, 0x1a0, ib)
        });
        go(&mut w.e, Direct, "then straight in", &|e| {
            rt::device_draw_indexed_primitive(e, dev, 4, 0, 0, 4, 0, 1)
        });
        end(&mut w.e, s);

        entry_step(format!("the vtable moved (entry on {on})"));
        // The device's vtable moved to a copy, then one word of the copy replaced.
        let vtable = w.e.mem.u32(dev);
        let copy = w.e.mem.alloc(4 * 119);
        for i in 0..119 {
            let word = w.e.mem.u32(vtable + 4 * i);
            w.e.mem.set_u32(copy + 4 * i, word);
        }
        let elsewhere = 0x7e0e_0100;
        w.e.register(elsewhere, mods);
        let s = half(&mut w.e);
        go(&mut w.e, Usual, "the half's first call", &state(15));
        go(&mut w.e, Direct, "straight in", &state(16));
        w.e.mem.set_u32(dev, copy);
        go(
            &mut w.e,
            Direct,
            "a copy of the table: straight in",
            &state(17),
        );
        w.e.mem.set_u32(copy + 0xe4, elsewhere);
        let answer = go(&mut w.e, Usual, "a word of the copy replaced", &state(18));
        assert_eq!(answer, 0x1234, "the mod's function answers");
        go(&mut w.e, Direct, "the others straight in", &|e| {
            rt::device_set_texture(e, dev, 0, tex[3])
        });
        w.e.mem.set_u32(dev, vtable);
        go(&mut w.e, Direct, "the table given back", &state(19));
        end(&mut w.e, s);

        entry_step(format!("another thread's registration (entry on {on})"));
        // Another thread registers a function over SetRenderState's slot while this one holds.
        let s = half(&mut w.e);
        go(&mut w.e, Usual, "the half's first call", &state(20));
        go(&mut w.e, Direct, "straight in", &state(21));
        let at = w.e.mem.u32(vtable + 0xe4);
        rt::register_on_another_thread_for_tests(&w.e, at, mods);
        assert!(rt::direct_holds(), "the hold kept");
        let answer = go(
            &mut w.e,
            Usual,
            "registered over by another thread",
            &state(22),
        );
        assert_eq!(answer, 0x1234, "the mod's function answers");
        go(&mut w.e, Direct, "the others straight in", &|e| {
            rt::device_set_texture(e, dev, 0, tex[4])
        });
        end(&mut w.e, s);

        engine_core::native_draw::entry_for_tests(true);
        engine_core::native_draw::direct_for_tests(true);
        let model = {
            let _device = rt::device_guard(&w.e);
            native_model(&mut w.e, dev)
        };
        (answers, native_drain(&w.log), model)
    }

    /// Another game thread's device calls in the middle of a half (as the drawing helper's are,
    /// a pool helper's here, while main waits for it): main's wait gives its hold back, the other
    /// thread's call reaches the model with a boundary from another thread first (main's section
    /// hands its state over and loads everything again at its next taken call), and main's next
    /// call takes the hold again; the one after is written straight in. The model ends with both
    /// threads' states. (One pool a process: this world alone forks; it is handed on with what its
    /// log held before these calls, for [`another_threads_section_and_main_s_half`].)
    fn another_threads_calls_in_a_half() -> (BulkWorld, Vec<Vec<u8>>) {
        use engine_core::real_threads as rt;
        let mut w = native_world();
        let dev = w.dev;
        rt::start(&mut w.e).expect("real threads on");
        // As in main's frames, where the game forks: not inside the kernel lock (start returns
        // holding it), which the helper's calls may take while main waits for it.
        rt::end_start_hold_for_tests(&w.e);
        rt::force_direct_for_tests();
        let setup = native_drain(&w.log);
        let state = |v: u32| move |e: &mut Engine| rt::device_set_render_state(e, dev, 7, v);
        assert!(rt::direct_begin(&w.e));
        let s = Section::open(&mut w.e);
        assert_eq!(entry_way(&mut w.e, state(1)), (D3D_OK, Way::Usual));
        assert_eq!(entry_way(&mut w.e, state(2)), (D3D_OK, Way::Direct));
        let other: &(dyn Fn(&mut Engine, usize) + Sync) = &|h: &mut Engine, i: usize| {
            if i == 1 {
                // Under the device lock, as a game thread's device call takes it (a pool helper's
                // engine does not wrap the device functions in it).
                let _device = rt::device_guard(h).expect("real threads");
                assert_eq!(rt::device_set_render_state(h, dev, 9, 3).u32(), D3D_OK);
            }
        };
        entry_step("the fork");
        assert!(rt::fork_join(&mut w.e, 1, other), "the helper ran");
        entry_step("after the fork");
        assert!(!rt::direct_holds(), "main's wait gave the hold back");
        let others = {
            let _device = rt::device_guard(&w.e);
            super::native::counts_for_tests(device_ref!(w.e))
                .expect("a section")
                .1[1]
        };
        assert_eq!(others, 1, "a boundary from another thread");
        assert_eq!(
            entry_way(&mut w.e, state(4)),
            (D3D_OK, Way::Usual),
            "the hold again"
        );
        assert!(rt::direct_holds());
        assert_eq!(
            entry_way(&mut w.e, state(5)),
            (D3D_OK, Way::Direct),
            "then straight in"
        );
        s.end(&mut w.e);
        rt::direct_end();
        {
            let _device = rt::device_guard(&w.e);
            let rs = &device_ref!(w.e).device_objects.devices[&dev]
                .render_states
                .0;
            assert_eq!((rs[7], rs[9]), (Some(5), Some(3)), "both threads' states");
        }
        (w, setup)
    }

    /// The loading screen's thread's interface calls for [`another_threads_section_and_main_s_half`]
    /// (TEST DATA, not a capture): the viewport (640x480, its words at `scratch`), a clear of the
    /// target and a draw, each made by `call` (device, slot, words).
    fn interface_calls(
        e: &mut Engine,
        dev: u32,
        scratch: u32,
        call: fn(&mut Engine, u32, u32, &[u32]) -> u32,
    ) {
        for (i, word) in [0, 0, 640, 480, 0, 1f32.to_bits()].into_iter().enumerate() {
            e.mem.set_u32(scratch + 4 * i as u32, word);
        }
        for (slot, args) in [
            (47, vec![scratch]),
            (43, vec![0, 0, 1, 0xff00_0000, 1f32.to_bits(), 0]),
            (81, vec![4, 0, 1]),
        ] {
            assert_eq!(call(e, dev, 4 * slot, &args), D3D_OK, "slot {slot}");
        }
    }

    /// REVIEW-1297 low 2: with real threads, another game thread's interface section (the loading
    /// screen's thread draws while main loads) and main's half on two OS threads at once. Main's
    /// open waits for the device lock only until that thread's next device call gives its hold up
    /// (not until its section ends), opens no section (this OS thread's own `in_section` false)
    /// and makes its calls the old way, boundaries from another thread of the open section; once
    /// that thread has ended its section, main's next half opens. The model and what reached the
    /// card are the same as the same calls made in that order without sections. `w` is the world
    /// that forked before (one pool a process), `setup` what its log held before its calls there.
    fn another_threads_section_and_main_s_half(mut w: BulkWorld, setup: Vec<Vec<u8>>) -> BulkWorld {
        use engine_core::native_draw::{self as nd, Pass};
        use engine_core::real_threads as rt;
        use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
        let (dev, scratch) = (w.dev, w.scratch);
        // The loading thread's calls as the game's draw code makes them (`device_vcall`: in its
        // section the device lock held from its first call, given up when another thread waits).
        let game: fn(&mut Engine, u32, u32, &[u32]) -> u32 =
            |e, dev, slot, args| rt::device_vcall(e, dev, slot, args).u32();
        // Main's outside a section, each under the device lock as a game thread's device call
        // takes it (this world's device functions were registered before its real threads began,
        // so its engines do not wrap them in it).
        let main_call: fn(&mut Engine, u32, u32, &[u32]) -> u32 = |e, dev, slot, args| {
            let _device = rt::device_guard(e);
            rt::device_vcall(e, dev, slot, args).u32()
        };
        // The same world without sections, as `another_threads_calls_in_a_half` left `w`.
        let mut old = native_world();
        for (state, value) in [(7, 1), (7, 2), (9, 3), (7, 4), (7, 5)] {
            assert_eq!(old.e.vcall(old.dev, 4 * 57, &[state, value]).u32(), D3D_OK);
        }
        let mut sims = [native_sim(&mut old), {
            let _device = rt::device_guard(&w.e);
            native_sim(&mut w)
        }];
        native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
        native_cmds(&setup, |cmd| sims[1].take(cmd));
        native_cmds(&native_drain(&w.log), |cmd| sims[1].take(cmd));
        for sim in &mut sims {
            sim.seen.clear();
        }
        // [boundaries from this thread, from others], the halves and the interface sections.
        let counts = |e: &Engine| {
            let _device = rt::device_guard(e);
            let state = device_ref!(e);
            let (_, boundaries, ..) = super::native::counts_for_tests(state).expect("a section");
            let (passes, _) = super::native::passes_for_tests(state).expect("a section");
            (
                boundaries,
                passes[Pass::Half.index()],
                passes[Pass::Interface.index()],
            )
        };
        let before = counts(&w.e);
        // 1: the other thread's section open and its calls made; 2: its next call (main waits
        // for the device lock); 3: that call made; 4: main's calls made.
        let step = AtomicU8::new(0);
        let until = |n: u8, what: &str| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while step.load(SeqCst) < n {
                assert!(std::time::Instant::now() < deadline, "never came: {what}");
                std::thread::yield_now();
            }
        };
        let main_s = std::sync::Mutex::new(None);
        let job: &(dyn Fn(&mut Engine, usize) + Sync) = &|h: &mut Engine, i: usize| {
            if i == 1 {
                // The loading screen's thread.
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(Some(true)));
                nd::pass_for_tests(h, Pass::Interface, |h| {
                    assert!(nd::in_section(), "the other thread's section opens");
                    interface_calls(h, dev, scratch, game);
                    assert!(rt::direct_holds(), "its calls hold the device lock");
                    step.store(1, SeqCst);
                    assert!(
                        rt::device_waited_for_tests(h),
                        "main waits for the device lock"
                    );
                    step.store(2, SeqCst);
                    // Its next call gives the hold up for the rest of the section.
                    assert_eq!(game(h, dev, 4 * 57, &[14, 1]), D3D_OK);
                    assert!(!rt::direct_holds(), "the hold given up");
                    step.store(3, SeqCst);
                    until(4, "main's calls");
                });
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(None));
            } else {
                until(1, "the other thread's section");
                let (at_open, opened) = nd::pass_for_tests(h, Pass::Half, |h| {
                    let at_open = step.load(SeqCst);
                    let opened = nd::in_section();
                    until(3, "the other thread's next call");
                    assert_eq!(main_call(h, dev, 4 * 57, &[7, 6]), D3D_OK);
                    assert_eq!(main_call(h, dev, 4 * 81, &[4, 0, 1]), D3D_OK);
                    (at_open, opened)
                });
                *main_s.lock().unwrap() = Some((at_open, opened, counts(h)));
                step.store(4, SeqCst);
            }
        };
        assert!(rt::fork_join(&mut w.e, 1, job), "the helper ran");
        let (at_open, opened, during) = main_s.lock().unwrap().take().expect("main's part ran");
        assert!(
            (2..=3).contains(&at_open),
            "main's open waited for the other thread's next call only: step {at_open}"
        );
        assert!(!opened, "no section for main while the other's is open");
        assert_eq!(during.1, before.1, "no half opened");
        assert_eq!(
            during.2,
            before.2 + 1,
            "the other thread's interface section"
        );
        assert!(
            during.0[1] > before.0[1],
            "main's calls are boundaries from another thread: {:?} -> {:?}",
            before.0,
            during.0
        );
        // The other thread's section ended: main's next half opens.
        let s = Section::open_as(&mut w.e, Pass::Half);
        assert!(nd::in_section(), "main's half opens");
        assert_eq!(main_call(&mut w.e, dev, 4 * 81, &[4, 0, 1]), D3D_OK);
        s.end(&mut w.e);
        assert_eq!(counts(&w.e).1, before.1 + 1, "one half");
        // The same calls in the same order, no sections.
        interface_calls(&mut old.e, old.dev, old.scratch, |e, dev, slot, args| {
            e.vcall(dev, slot, args).u32()
        });
        for (slot, args) in [(57, vec![14, 1]), (57, vec![7, 6]), (81, vec![4, 0, 1])] {
            assert_eq!(old.e.vcall(old.dev, 4 * slot, &args).u32(), D3D_OK);
        }
        assert_eq!(old.e.vcall(old.dev, 4 * 81, &[4, 0, 1]).u32(), D3D_OK);
        let model = {
            let _device = rt::device_guard(&w.e);
            native_model(&mut w.e, dev)
        };
        assert!(
            native_model(&mut old.e, old.dev) == model,
            "the models differ"
        );
        let bytes = native_drain(&w.log);
        let seen = native_seen_in(&bytes);
        assert!(
            seen.first()
                .is_some_and(|c| c.starts_with("Packets") && c.contains("draw"))
                && seen.last().is_some_and(|c| c.starts_with("Packets")),
            "the other thread's packets ahead of main's calls, main's half's last: {seen:?}"
        );
        native_cmds(&native_drain(&old.log), |cmd| sims[0].take(cmd));
        native_cmds(&bytes, |cmd| sims[1].take(cmd));
        let [a, b] = &mut sims;
        assert!(!a.seen.is_empty());
        assert_eq!(a.seen, b.seen, "what reached the card");
        w
    }

    /// REVIEW-1303 medium 1 and REVIEW-1319 low 1: with real threads, every native entry takes the
    /// device lock before it reaches the layer's state (the time slice's look-up of the object
    /// included), as the old path's device entry does. Main, outside any section and without the
    /// lock, counts a native declaration, and makes a native vertex buffer, locks, writes, unlocks and
    /// describes it; then, while another game thread holds its interface section, main's count and
    /// main's lock each wait for the lock and are one boundary from another thread of that section.
    /// The trap of its old interface takes the lock first too. First the device's create slots are
    /// registered again after the start (as the game's are): still the layer's own, a declaration and
    /// a vertex buffer made natively. Last (REVIEW-1319 low 3), inside a world-draw half whose calls
    /// hold the device lock, a thread waiting for it gets it at each native entry a half reaches (a
    /// lock, an unlock, a description, a count raised and given back, the three creations; PR 4.3: a
    /// texture's lock, unlock, level description and creation), as at an old buffer's `Lock` through
    /// its table. `w` is the world that forked before (one pool a process).
    fn a_native_count_takes_the_device_lock(mut w: BulkWorld) -> BulkWorld {
        use engine_core::native_draw as nd;
        use engine_core::real_threads as rt;
        let (dev, scratch) = (w.dev, w.scratch);
        nd::resources_for_tests(Some(true));
        native_resource_data(&mut w.e, scratch, 0);
        // The game's device is made after the threads start, so its functions are registered then,
        // and real threads wrap a device function in the device lock's own wrapper: its create slots
        // are still the layer's own (REVIEW-1303 low 3's test; the whole mods route made nothing
        // natively when it saw only the kernel lock's wrapper).
        for (slot, own) in super::CREATE {
            let addr = super::DEVICE_CODE + 4 * slot;
            w.e.register(addr, own);
            assert!(
                rt::registered_behind_lock(&w.e, addr)
                    .is_some_and(|f| engine_core::abi::same_fn(f, own)),
                "create slot {slot} seen through its wrapper"
            );
        }
        let decl = {
            let _device = rt::device_guard(&w.e);
            let made = nd::create_declaration(&mut w.e, dev, scratch + 0x40, scratch + 0x80);
            assert_eq!(made, Some(D3D_OK));
            w.e.mem.u32(scratch + 0x80)
        };
        let b = nd::NewBuffer {
            index: false,
            length: 0x40,
            usage: 0x208,
            format: 0x142,
            pool: 0,
            shared: 0,
        };
        let vb = {
            let _device = rt::device_guard(&w.e);
            assert_eq!(
                nd::create_buffer(&mut w.e, dev, b, scratch + 0x90),
                Some(D3D_OK)
            );
            w.e.mem.u32(scratch + 0x90)
        };
        // REVIEW-1319 low 1: one made without the test's hold of the device lock: the creation takes
        // it (the debug build stops a reach of the layer's state without it).
        assert!(!rt::device_lock_held(&w.e), "main holds no device lock");
        assert_eq!(
            nd::create_buffer(&mut w.e, dev, b, scratch + 0x94),
            Some(D3D_OK)
        );
        let vb2 = w.e.mem.u32(scratch + 0x94);
        // PR 4.3: a dynamic texture the same way (a default-pool level keeps its bytes in the game's
        // memory, so it is locked again and again here).
        let t = nd::NewTexture {
            cube: false,
            width: 8,
            height: 8,
            levels: 1,
            usage: 0x200,
            format: 0x15,
            pool: 0,
            shared: 0,
        };
        assert_eq!(
            nd::create_texture(&mut w.e, dev, t, scratch + 0xe0),
            Some(D3D_OK)
        );
        let tex = w.e.mem.u32(scratch + 0xe0);
        nd::resources_for_tests(None);
        assert!(nd::is_native(&w.e, decl));
        assert!(nd::is_native(&w.e, vb));
        assert!(nd::is_native(&w.e, vb2));
        assert!(nd::is_native(&w.e, tex));
        assert!(!rt::device_lock_held(&w.e), "main holds no device lock");
        assert_eq!(nd::add_ref(&mut w.e, decl).u32(), 2);
        assert_eq!(nd::release(&mut w.e, decl).u32(), 1);
        // Locked, written, unlocked and described the same way: each takes the lock and gives it back.
        let (bits, desc) = (scratch + 0x98, scratch + 0xa0);
        assert_eq!(nd::lock(&mut w.e, vb2, 0, 0x10, bits, 0x2000).u32(), D3D_OK);
        let at = w.e.mem.u32(bits);
        for i in 0..4 {
            w.e.mem.set_u32(at + 4 * i, 0x5151 * (i + 1));
        }
        assert_eq!(nd::unlock(&mut w.e, vb2).u32(), D3D_OK);
        assert_eq!(nd::buffer_desc(&mut w.e, vb2, desc).u32(), D3D_OK);
        assert_eq!(
            (w.e.mem.u32(desc + 4), w.e.mem.u32(desc + 0x10)),
            (6, 0x40),
            "a vertex buffer of 0x40 bytes"
        );
        assert!(!rt::device_lock_held(&w.e), "given back");
        // Its old interface reached without the lock (a path a census missed): the trap looks the
        // object up under the device lock too (in tests it then stops the run, naming the object).
        let depth = w.e.call_stack.len();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            w.e.vcall(decl, 4 * 3, &[scratch + 0xc0])
        }));
        w.e.call_stack.truncate(depth);
        let stop = r.expect_err("the trap stops the run in tests");
        let text = stop
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| stop.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        assert!(
            text.contains("TRAP: a native vertex declaration"),
            "the trap, not the state reached unlocked: {text}"
        );
        assert!(
            !rt::device_lock_held(&w.e),
            "given back as the trap unwound"
        );
        // Beside another thread's section: main's count, then main's lock, each its one reach there.
        let (n, before, during) =
            beside_another_threads_section(&mut w, &|h: &mut Engine| nd::add_ref(h, decl).u32());
        assert_eq!(n, 2, "counted by the layer");
        assert_eq!(
            during[1],
            before[1] + 1,
            "the count: one boundary from another thread: {before:?} -> {during:?}"
        );
        assert_eq!(nd::release(&mut w.e, decl).u32(), 1);
        let (hr, before, during) = beside_another_threads_section(&mut w, &|h: &mut Engine| {
            nd::lock(h, vb2, 0, 0x10, bits, 0).u32()
        });
        assert_eq!(hr, D3D_OK);
        assert_eq!(
            during[1],
            before[1] + 1,
            "the lock: one boundary from another thread: {before:?} -> {during:?}"
        );
        assert_eq!(nd::unlock(&mut w.e, vb2).u32(), D3D_OK);
        // REVIEW-1319 low 3: in a world-draw half whose first call took the device lock and keeps
        // it, another thread begins to wait for it; main's next device function gives the hold up,
        // so the waiting thread gets the lock then: an old buffer's `Lock` through its table (the
        // device lock's wrapper, `device_call`) and a native buffer's lock through the layer alike.
        // REVIEW-1336 low 2: and so does every other native entry a half reaches: the unlock, the
        // description, a count raised and one given back, and the three creations.
        #[derive(Clone, Copy, Debug)]
        enum Entry {
            OldLock,
            Lock,
            Unlock,
            Desc,
            AddRef,
            Release,
            Shader,
            Declaration,
            Buffer,
            TextureLock,
            TextureUnlock,
            LevelDesc,
            Texture,
        }
        let old = w.vertex[0];
        assert!(!nd::is_native(&w.e, old), "made the old way");
        // A vertex shader's function at `scratch`, the declaration's elements at `scratch + 0x40`.
        native_resource_data(&mut w.e, scratch, 0xfffe_0300);
        let made = scratch + 0xd0;
        let (locked, level_desc) = (scratch + 0x120, scratch + 0x100);
        for entry in [
            Entry::OldLock,
            Entry::Lock,
            Entry::Unlock,
            Entry::Desc,
            Entry::AddRef,
            Entry::Release,
            Entry::Shader,
            Entry::Declaration,
            Entry::Buffer,
            Entry::TextureLock,
            Entry::TextureUnlock,
            Entry::LevelDesc,
            Entry::Texture,
        ] {
            // What the entry needs before the half: a lock to undo, a count to give back, the
            // native resources on for a creation.
            match entry {
                Entry::Unlock => {
                    assert_eq!(nd::lock(&mut w.e, vb2, 0, 0x10, bits, 0).u32(), D3D_OK);
                }
                Entry::TextureUnlock => {
                    assert_eq!(nd::lock_rect(&mut w.e, tex, 0, locked, 0, 0).u32(), D3D_OK);
                }
                Entry::Release => assert_eq!(nd::add_ref(&mut w.e, decl).u32(), 2),
                Entry::Shader | Entry::Declaration | Entry::Buffer | Entry::Texture => {
                    nd::resources_for_tests(Some(true));
                }
                _ => {}
            }
            assert!(rt::direct_begin(&w.e));
            assert_eq!(
                rt::device_vcall(&mut w.e, dev, 4 * 57, &[7, 6]).u32(),
                D3D_OK
            );
            assert!(rt::direct_holds(), "the half holds the device lock");
            let (got, taker) = rt::device_taker_for_tests(&w.e).expect("real threads");
            let waited = rt::device_waited_for_tests(&w.e);
            let (answer, want) = match entry {
                Entry::OldLock => (w.e.vcall(old, 0x2c, &[0, 0x10, bits, 0]).u32(), D3D_OK),
                Entry::Lock => (nd::lock(&mut w.e, vb2, 0, 0x10, bits, 0).u32(), D3D_OK),
                Entry::Unlock => (nd::unlock(&mut w.e, vb2).u32(), D3D_OK),
                Entry::Desc => (nd::buffer_desc(&mut w.e, vb2, desc).u32(), D3D_OK),
                Entry::AddRef => (nd::add_ref(&mut w.e, decl).u32(), 2),
                Entry::Release => (nd::release(&mut w.e, decl).u32(), 1),
                Entry::Shader => (
                    nd::create_shader(&mut w.e, dev, false, scratch, made).expect("native"),
                    D3D_OK,
                ),
                Entry::Declaration => (
                    nd::create_declaration(&mut w.e, dev, scratch + 0x40, made).expect("native"),
                    D3D_OK,
                ),
                Entry::Buffer => (
                    nd::create_buffer(&mut w.e, dev, b, made).expect("native"),
                    D3D_OK,
                ),
                Entry::TextureLock => (nd::lock_rect(&mut w.e, tex, 0, locked, 0, 0).u32(), D3D_OK),
                Entry::TextureUnlock => (nd::unlock_rect(&mut w.e, tex, 0).u32(), D3D_OK),
                Entry::LevelDesc => (nd::level_desc(&mut w.e, tex, 0, level_desc).u32(), D3D_OK),
                Entry::Texture => (
                    nd::create_texture(&mut w.e, dev, t, made).expect("native"),
                    D3D_OK,
                ),
            };
            let in_time = got.recv_timeout(std::time::Duration::from_secs(5)).is_ok();
            let held = rt::direct_holds();
            rt::direct_end();
            taker.join().expect("the waiting thread");
            // Undone after the half: the lock, the count raised, the object made.
            let undone = match entry {
                Entry::OldLock => w.e.vcall(old, 0x30, &[]).u32(),
                Entry::Lock => nd::unlock(&mut w.e, vb2).u32(),
                Entry::TextureLock => nd::unlock_rect(&mut w.e, tex, 0).u32(),
                Entry::AddRef => u32::from(nd::release(&mut w.e, decl).u32() != 1),
                Entry::Shader | Entry::Declaration | Entry::Buffer | Entry::Texture => {
                    nd::resources_for_tests(None);
                    let object = w.e.mem.u32(made);
                    assert!(nd::is_native(&w.e, object), "{entry:?} made natively");
                    nd::release(&mut w.e, object).u32()
                }
                _ => D3D_OK,
            };
            assert!(waited, "the other thread waits ({entry:?})");
            assert_eq!((answer, undone), (want, D3D_OK), "{entry:?}");
            assert!(
                in_time,
                "the waiting thread got the device lock at main's {entry:?}"
            );
            assert!(!held, "the half's hold given up ({entry:?})");
            assert!(!rt::device_lock_held(&w.e));
        }
        w
    }

    /// `main`, one reach of the device's state on main, while another game thread holds its interface
    /// section (the loading screen's): main waits for the device lock until that thread's next call
    /// gives its hold up, and its reach is a boundary from another thread of that section. Main's
    /// answer, and the section's boundaries [this thread's, others'] before and when main's reach is
    /// done. `w` is the world that forked before (one pool a process).
    fn beside_another_threads_section(
        w: &mut BulkWorld,
        main: &(dyn Fn(&mut Engine) -> u32 + Sync),
    ) -> (u32, [u64; 2], [u64; 2]) {
        use engine_core::native_draw::{self as nd, Pass};
        use engine_core::real_threads as rt;
        use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
        let (dev, scratch) = (w.dev, w.scratch);
        let game: fn(&mut Engine, u32, u32, &[u32]) -> u32 =
            |e, dev, slot, args| rt::device_vcall(e, dev, slot, args).u32();
        let boundaries = |e: &Engine| {
            let _device = rt::device_guard(e);
            let (_, boundaries, ..) =
                super::native::counts_for_tests(device_ref!(e)).expect("a section");
            boundaries
        };
        let before = boundaries(&w.e);
        let step = AtomicU8::new(0);
        let until = |n: u8, what: &str| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while step.load(SeqCst) < n {
                assert!(std::time::Instant::now() < deadline, "never came: {what}");
                std::thread::yield_now();
            }
        };
        let main_s = std::sync::Mutex::new(None);
        let job: &(dyn Fn(&mut Engine, usize) + Sync) = &|h: &mut Engine, i: usize| {
            if i == 1 {
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(Some(true)));
                nd::pass_for_tests(h, Pass::Interface, |h| {
                    assert!(nd::in_section(), "the other thread's section opens");
                    interface_calls(h, dev, scratch, game);
                    step.store(1, SeqCst);
                    assert!(
                        rt::device_waited_for_tests(h),
                        "main waits for the device lock"
                    );
                    assert_eq!(game(h, dev, 4 * 57, &[14, 1]), D3D_OK);
                    until(2, "main's reach");
                });
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(None));
            } else {
                until(1, "the other thread's section");
                let answer = main(h);
                *main_s.lock().unwrap() = Some((answer, boundaries(h)));
                step.store(2, SeqCst);
            }
        };
        assert!(rt::fork_join(&mut w.e, 1, job), "the helper ran");
        let (answer, during) = main_s.lock().unwrap().take().expect("main's part ran");
        (answer, before, during)
    }

    /// REVIEW-1297 low 1 on two OS threads (REVIEW-1303 nit 1): another game thread unwinds out of
    /// its interface section (a panic inside its pass, caught by its job), so the section stays
    /// open with that thread's record; main's next half, on its own OS thread, ends it in its place
    /// and opens, and its call goes into main's section. `w` is the world that forked before (one
    /// pool a process).
    fn another_thread_unwound_out_of_its_section(mut w: BulkWorld) {
        use engine_core::native_draw::{self as nd, Pass};
        use engine_core::real_threads as rt;
        let (dev, scratch) = (w.dev, w.scratch);
        let game: fn(&mut Engine, u32, u32, &[u32]) -> u32 =
            |e, dev, slot, args| rt::device_vcall(e, dev, slot, args).u32();
        // [open, halves, interface sections].
        let state = |e: &Engine| {
            let _device = rt::device_guard(e);
            let s = device_ref!(e);
            let (passes, _) = super::native::passes_for_tests(s).expect("a section");
            [
                s.device_objects.native_open as u64,
                passes[Pass::Half.index()],
                passes[Pass::Interface.index()],
            ]
        };
        let before = state(&w.e);
        assert_eq!(before[0], 0, "none open before");
        let job: &(dyn Fn(&mut Engine, usize) + Sync) = &|h: &mut Engine, i: usize| {
            if i == 1 {
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(Some(true)));
                let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    nd::pass_for_tests(h, Pass::Interface, |h| {
                        assert!(nd::in_section(), "the other thread's section opens");
                        interface_calls(h, dev, scratch, game);
                        panic!("TEST DATA: the other thread unwinds out of its section");
                    })
                }));
                assert!(unwound.is_err(), "it unwound");
                assert!(!nd::in_section(), "the guard's drop clears its flag");
                assert!(!rt::direct_holds(), "and gives the device lock up");
                super::super::d3d9real::TEST_WGPU_DRAWS.with(|t| t.set(None));
            }
        };
        assert!(rt::fork_join(&mut w.e, 1, job), "the helper ran");
        let left = state(&w.e);
        assert_eq!(left[0], 1, "left open: only the platform ends it");
        assert_eq!(left[2], before[2] + 1, "the other thread's section");
        let s = Section::open_as(&mut w.e, Pass::Half);
        assert!(nd::in_section(), "main's half opens in its place");
        {
            let _device = rt::device_guard(&w.e);
            assert_eq!(
                rt::device_vcall(&mut w.e, dev, 4 * 81, &[4, 0, 1]).u32(),
                D3D_OK
            );
        }
        let during = state(&w.e);
        assert_eq!(during[1], before[1] + 1, "one half");
        s.end(&mut w.e);
        assert_eq!(state(&w.e)[0], 0, "main's half ended it");
    }

    /// The check of the direct writes (`NV_NATIVE_DRAW_CHECK`) finds a direct write that stores
    /// other than the taking function, and one that takes a call the taking function sends the old
    /// way; one that stores the same passes. Either way the section holds what the taking function
    /// did.
    #[test]
    fn the_check_finds_a_direct_write_unlike_the_taking_function() {
        let mut w = native_world();
        let dev = w.dev;
        let s = Section::open(&mut w.e);
        // The first taken call loads the section.
        assert_eq!(w.e.vcall(dev, 4 * 57, &[7, 1]).u32(), D3D_OK);
        let checks = |w: &BulkWorld| super::native::checks_for_tests(device_ref!(w.e));
        let wrong = super::native::check_a_wrong_write_for_tests;
        assert!(wrong(&mut w.e, dev, (7, 2), (7, 2)), "answered");
        assert_eq!(checks(&w), (1, 0, 0), "the same store");
        assert!(wrong(&mut w.e, dev, (7, 3), (7, 4)), "answered");
        assert_eq!(checks(&w), (2, 0, 1), "another value stored");
        assert!(wrong(&mut w.e, dev, (8, 1), (7, 1)), "answered");
        assert_eq!(checks(&w), (3, 0, 2), "another state stored");
        // A refusal goes the device entry's way, which gives the game the refusal's answer.
        assert!(
            !super::native::check_a_refused_call_for_tests(&mut w.e, dev),
            "refused: not answered here"
        );
        assert_eq!(checks(&w), (4, 0, 3), "a call the taking function refuses");
        assert!(!wrong(&mut w.e, dev, (300, 1), (7, 1)), "sent the old way");
        assert_eq!(
            checks(&w),
            (5, 0, 4),
            "a call the taking function sends the old way"
        );
        s.end(&mut w.e);
        let rs = &device_ref!(w.e).device_objects.devices[&dev]
            .render_states
            .0;
        assert_eq!(
            (rs[7], rs[8]),
            (Some(3), Some(1)),
            "what the taking functions stored"
        );
    }

    /// The check of the direct writes (`NV_NATIVE_DRAW_CHECK`) finds a direct write that changes
    /// something and then declines: a state stored, a packet written, an object's bound count
    /// raised, a load made due (a field of the section outside its recording context). Each is a
    /// counted difference and is put back, so the call goes on as without the write (the section
    /// still loaded, holding what it held, the count as before); a decline that changes nothing is
    /// counted as a decline only.
    #[test]
    fn the_check_finds_a_direct_write_that_declines_after_changing_something() {
        use super::native::Planted;
        let mut w = native_world();
        let dev = w.dev;
        let t = w.textures[0];
        let s = Section::open(&mut w.e);
        // The first taken call loads the section.
        assert_eq!(w.e.vcall(dev, 4 * 57, &[7, 1]).u32(), D3D_OK);
        let checks = |w: &BulkWorld| super::native::checks_for_tests(device_ref!(w.e));
        let bound = |w: &BulkWorld| {
            device_ref!(w.e)
                .device_objects
                .textures
                .get(&t)
                .map(|t| t.bound)
        };
        let planted = super::native::check_a_planted_decline_for_tests;
        let was = bound(&w);
        assert!(was.is_some(), "a texture of this layer");
        assert!(!planted(&mut w.e, dev, Planted::Nothing), "declined");
        assert_eq!(checks(&w), (0, 1, 0), "a decline that changes nothing");
        for (i, p) in [
            Planted::Stored,
            Planted::Packet,
            Planted::Counted(t),
            Planted::Load,
        ]
        .into_iter()
        .enumerate()
        {
            assert!(!planted(&mut w.e, dev, p), "declined ({p:?})");
            let i = i as u64;
            assert_eq!(checks(&w), (0, 2 + i, 1 + i), "found: {p:?}");
            assert_eq!(bound(&w), was, "the count put back ({p:?})");
        }
        // Put back: the section still loaded (the same store written straight in and checked
        // alike) and holding what it held.
        assert!(super::native::check_a_wrong_write_for_tests(
            &mut w.e,
            dev,
            (7, 2),
            (7, 2)
        ));
        assert_eq!(checks(&w), (1, 5, 4), "loaded, nothing left over");
        s.end(&mut w.e);
        let rs = &device_ref!(w.e).device_objects.devices[&dev]
            .render_states
            .0;
        assert_eq!(rs[7], Some(2), "what the taking function stored");
    }

    /// The check finds a direct write that takes a call as the taking function does and also changes
    /// a field of the section outside its recording context (a load made due): only the compare of
    /// the fields after a taken write sees it (REVIEW-1276 nit 2). A counted difference; the game
    /// keeps the taking function's state (no load due, the state stored).
    #[test]
    fn the_check_finds_a_direct_write_that_takes_a_call_and_changes_a_field() {
        let mut w = native_world();
        let dev = w.dev;
        let s = Section::open(&mut w.e);
        assert_eq!(w.e.vcall(dev, 4 * 57, &[7, 2]).u32(), D3D_OK);
        let checks = |w: &BulkWorld| super::native::checks_for_tests(device_ref!(w.e));
        assert!(super::native::check_a_planted_take_for_tests(&mut w.e, dev));
        assert_eq!(checks(&w), (1, 0, 1), "taken, and found");
        let (reload, ..) = super::native::counts_for_tests(device_ref!(w.e)).expect("a section");
        assert_eq!(reload, 0, "the taking function's fields kept");
        s.end(&mut w.e);
        let rs = &device_ref!(w.e).device_objects.devices[&dev]
            .render_states
            .0;
        assert_eq!(rs[7], Some(1), "what the taking function stored");
    }

    /// The cost of a native section's calls with real threads and the half holding the device lock
    /// as in play, per call, over frames of 350 draws of 16 calls each made as the typed draw code
    /// makes them (two shaders, three constant sets, three render states, two textures, two sampler
    /// states, the stream, the indices, the declaration, the draw): the usual way without a section
    /// (the model, and the commands into a threaded stream to a backend that does nothing); a
    /// section reached through the layer's functions (the device entry's taking off: PR 1.1 as first
    /// built); a section taken at the device entry through the layer's functions (direct writes
    /// off); the same with the direct writes on (PR 1.2: every call here written straight in); and
    /// the recording context's stores alone.
    /// `cargo test --release -p engine-platform --lib cost_of_native_section_calls -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cost_of_native_section_calls() {
        use d3d9_stream::native::{ModelSink, Recorder};
        use d3d9_stream::{Backend, Cmd, Data, Reply};
        use engine_core::real_threads as rt;
        struct Null;
        impl Backend for Null {
            fn execute(&mut self, _: Cmd<Data<'_>>) -> Reply {
                Reply::None
            }
        }
        struct NoModel;
        impl ModelSink for NoModel {
            fn render_state(&mut self, _: u32, _: u32) {}
            fn stage_state(&mut self, _: u32, _: u32, _: u32) {}
            fn sampler_state(&mut self, _: u32, _: u32, _: u32) {}
            fn texture(&mut self, _: u32, _: u32) {}
            fn shader(&mut self, _: bool, _: u32) {}
            fn declaration(&mut self, _: u32) {}
            fn fvf(&mut self, _: u32) {}
            fn layout(&mut self, _: bool) {}
            fn stream(&mut self, _: u32, _: u32, _: u32, _: u32, _: Option<u32>) {}
            fn indices(&mut self, _: u32) {}
            fn constants(&mut self, _: u8, _: u32, _: &[[u32; 4]]) {}
            fn target(&mut self, _: u32, _: u32) {}
            fn depth_stencil(&mut self, _: u32) {}
            fn viewport(&mut self, _: [u32; 6]) {}
            fn scissor(&mut self, _: d3d9_stream::Rect) {}
            fn transform(&mut self, _: u32, _: &[u32; 16]) {}
            fn drawn_from_memory(&mut self) {}
        }
        const DRAWS: usize = 350;
        const CALLS: usize = 16;
        const FRAMES: usize = 20;
        let mut w = native_world();
        let dev = w.dev;
        let stream =
            d3d9_stream::Stream::threaded(Box::new(Null), d3d9_stream::Settings::default());
        super::super::d3d9real::test_stream(&mut w.e, dev, stream);
        let data = w.e.mem.alloc(16 * 16);
        for i in 0..64 {
            w.e.mem.set_u32(data + 4 * i, 0x3f80_0000 + i);
        }
        let host: Vec<u8> = (0..256).map(|i| i as u8).collect();
        rt::start(&mut w.e).expect("real threads on");
        rt::force_direct_for_tests();
        let vs = [w.shaders[0].1, w.shaders[1].1];
        let ps = [w.shaders[2].1, w.shaders[3].1];
        let (tex, vb, ib, decl) = (
            w.textures.clone(),
            w.vertex.clone(),
            w.index.clone(),
            w.declarations.clone(),
        );
        let frame = |e: &mut Engine, section: bool| {
            assert!(rt::direct_begin(e));
            let s = section.then(|| Section::open(e));
            for i in 0..DRAWS {
                let n = i as u32;
                rt::device_set_binding(e, dev, 0x170, vs[i % 2]);
                rt::device_set_binding(e, dev, 0x1ac, ps[i % 2]);
                rt::device_set_vertex_constants(e, dev, 0, data + 16 * (n % 8), 8);
                rt::device_set_vertex_constants(e, dev, 8, data, 4);
                rt::device_set_pixel_constants(e, dev, 0, data + 16 * (n % 5), 4);
                rt::device_set_render_state(e, dev, 7, n & 1);
                rt::device_set_render_state(e, dev, 27, n >> 1 & 1);
                rt::device_set_render_state(e, dev, 22, 1 + n % 3);
                rt::device_set_texture(e, dev, 0, tex[i % 6]);
                rt::device_set_texture(e, dev, 1, tex[(i + 1) % 6]);
                rt::device_set_sampler_state(e, dev, 0, 5, 1 + (n & 1));
                rt::device_set_sampler_state(e, dev, 1, 6, 2);
                rt::device_set_stream_source(e, dev, 0, vb[i % 4], 0, 16);
                rt::device_set_binding(e, dev, 0x1a0, ib[i % 2]);
                rt::device_set_binding(e, dev, 0x15c, decl[i % 2]);
                rt::device_draw_indexed_primitive(e, dev, 4, 0, 0, 4, 0, 1);
            }
            if let Some(s) = s {
                assert!(in_section());
                s.end(e);
            }
            rt::direct_end();
        };
        let mut rec = Recorder::new();
        let rec_frame = |rec: &mut Recorder| {
            for i in 0..DRAWS {
                let n = i as u32;
                rec.set_shader(false, vs[i % 2]);
                rec.set_shader(true, ps[i % 2]);
                rec.set_constants(0, 0, 8, &host[16 * (i % 8)..][..128]);
                rec.set_constants(0, 8, 4, &host[..64]);
                rec.set_constants(3, 0, 4, &host[16 * (i % 5)..][..64]);
                rec.set_render_state(7, n & 1);
                rec.set_render_state(27, n >> 1 & 1);
                rec.set_render_state(22, 1 + n % 3);
                rec.set_texture(0, tex[i % 6]);
                rec.set_texture(1, tex[(i + 1) % 6]);
                rec.set_sampler_state(0, 5, 1 + (n & 1));
                rec.set_sampler_state(1, 6, 2);
                rec.set_stream(0, vb[i % 4], 0, 16);
                rec.set_indices(ib[i % 2]);
                rec.set_layout(false, decl[i % 2]);
                rec.draw_indexed(4, 0, 0, 4, 0, 1);
            }
            assert!(!rec.packets().is_empty());
            rec.clear_packets();
            rec.hand_over(&mut NoModel);
        };
        // Nanoseconds a call: the best of five rounds of `FRAMES` frames after a warm-up frame.
        let time = |run: &mut dyn FnMut()| -> f64 {
            run();
            (0..5)
                .map(|_| {
                    let t = std::time::Instant::now();
                    for _ in 0..FRAMES {
                        run();
                    }
                    t.elapsed().as_nanos() as f64 / (FRAMES * DRAWS * CALLS) as f64
                })
                .fold(f64::MAX, f64::min)
        };
        let usual = time(&mut || frame(&mut w.e, false));
        engine_core::native_draw::entry_for_tests(false);
        let before = rt::native_entry_calls();
        let layer = time(&mut || frame(&mut w.e, true));
        assert_eq!(rt::native_entry_calls(), before);
        engine_core::native_draw::entry_for_tests(true);
        engine_core::native_draw::direct_for_tests(false);
        let entry = time(&mut || frame(&mut w.e, true));
        engine_core::native_draw::direct_for_tests(true);
        assert!(rt::native_entry_calls() > before);
        let direct = time(&mut || frame(&mut w.e, true));
        let stores = time(&mut || rec_frame(&mut rec));
        let ms = |ns: f64| ns * 8800.0 / 1e6;
        eprintln!(
            "a native section's call, ns (ms at 8,800 calls a frame): the usual way {usual:.1} ({:.3}), \
             section through the layer's functions {layer:.1} ({:.3}), section taken at the device \
             entry {entry:.1} ({:.3}), with the direct writes {direct:.1} ({:.3}), the recording \
             context's stores alone {stores:.1} ({:.3})",
            ms(usual),
            ms(layer),
            ms(entry),
            ms(direct),
            ms(stores)
        );
    }
}
